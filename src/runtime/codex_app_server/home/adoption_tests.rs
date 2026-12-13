// Mirror ownership across launches, including state first introduced by a newer CLI.
// The real home, busy readers and database sidecars are all synthetic.
use super::Home;
use std::fs;
use std::path::PathBuf;

fn homes() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("real");
    let mirror = temp.path().join("codex-home");
    fs::create_dir_all(real.join("sessions")).unwrap();
    fs::write(real.join("state_5.sqlite"), "synthetic").unwrap();
    (temp, real, mirror)
}

#[test]
fn adoption_waits_for_the_last_reader_and_handles_later_files() {
    let (temp, real, mirror) = homes();
    let first = Home::create(&real, temp.path()).unwrap();
    let last = Home::create(&real, temp.path()).unwrap();
    let files = ["turn_metadata_1.sqlite", "turn_metadata_1.sqlite-wal", "turn_metadata_1.sqlite-shm"];
    for name in files {
        fs::write(mirror.join(name), name).unwrap();
    }
    drop(first);
    let before = super::tests::tree_snapshot(temp.path());
    let busy = Home::create(&real, temp.path()).err().unwrap();
    assert!(busy.to_string().contains("local state invisible"));
    assert_eq!(before, super::tests::tree_snapshot(temp.path()));
    drop(last);
    let next = Home::create(&real, temp.path()).unwrap();
    for name in files {
        assert_eq!(fs::read_link(mirror.join(name)).unwrap(), real.canonicalize().unwrap().join(name));
        assert_eq!(fs::read_to_string(real.join(name)).unwrap(), name);
    }
    for name in ["session_index.jsonl", "session_index.jsonl.lock", "future.state"] {
        fs::write(next.path.join(name), name).unwrap();
    }
    drop(next);
    let refreshed = Home::create(&real, temp.path()).unwrap();
    for name in ["session_index.jsonl", "session_index.jsonl.lock", "future.state"] {
        assert!(refreshed.path.join(name).is_symlink());
        assert_eq!(fs::read_to_string(real.join(name)).unwrap(), name);
    }
}

#[test]
fn adoption_preflights_all_destinations_including_dangling_links() {
    for dangling in [false, true] {
        let (temp, real, mirror) = homes();
        drop(Home::create(&real, temp.path()).unwrap());
        fs::write(mirror.join("a-new"), "pending").unwrap();
        fs::write(mirror.join("z-conflict"), "local").unwrap();
        if dangling {
            std::os::unix::fs::symlink("absent", real.join("z-conflict")).unwrap();
        } else {
            fs::write(real.join("z-conflict"), "real").unwrap();
        }
        let before = super::tests::tree_snapshot(temp.path());
        assert!(Home::create(&real, temp.path()).is_err());
        assert_eq!(before, super::tests::tree_snapshot(temp.path()));
    }
}

#[test]
fn adoption_never_attaches_local_wal_to_an_existing_real_database() {
    let (temp, real, mirror) = homes();
    drop(Home::create(&real, temp.path()).unwrap());
    fs::write(mirror.join("state_5.sqlite-wal"), "foreign").unwrap();
    let before = super::tests::tree_snapshot(temp.path());
    assert!(Home::create(&real, temp.path()).is_err());
    assert_eq!(before, super::tests::tree_snapshot(temp.path()));
}

#[test]
fn adoption_rejects_non_state_entries_without_moving_other_files() {
    for name in ["auth.json", "hooks.json", "AGENTS.md", "AGENTS.override.md", "config.toml-dir", "cache"] {
        let (temp, real, mirror) = homes();
        drop(Home::create(&real, temp.path()).unwrap());
        fs::write(mirror.join("new.state"), "pending").unwrap();
        if matches!(name, "cache" | "config.toml-dir") {
            fs::create_dir(mirror.join(name)).unwrap();
        } else {
            fs::write(mirror.join(name), "local").unwrap();
        }
        let before = super::tests::tree_snapshot(temp.path());
        assert!(Home::create(&real, temp.path()).is_err());
        assert_eq!(before, super::tests::tree_snapshot(temp.path()));
    }
}

#[test]
fn adoption_never_moves_state_between_distinct_codex_homes() {
    let (temp, real, mirror) = homes();
    drop(Home::create(&real, temp.path()).unwrap());
    fs::write(mirror.join("future.state"), "pending").unwrap();
    let other = temp.path().join("another-home");
    fs::create_dir_all(other.join("sessions")).unwrap();
    fs::write(other.join("state_5.sqlite"), "other").unwrap();
    let before = super::tests::tree_snapshot(temp.path());
    assert!(Home::create(&other, temp.path()).is_err());
    assert_eq!(before, super::tests::tree_snapshot(temp.path()));
}

#[test]
fn adoption_retry_recovers_interrupted_links_without_overwriting_another_file() {
    let (temp, real, mirror) = homes();
    drop(Home::create(&real, temp.path()).unwrap());
    let name = "session_index.jsonl";
    fs::write(mirror.join(name), "original").unwrap();
    fs::hard_link(mirror.join(name), real.join(name)).unwrap();
    let lease = fs::File::open(&mirror).unwrap();
    lease.lock_shared().unwrap();
    assert!(Home::create(&real, temp.path()).is_err());
    assert!(!mirror.join(name).is_symlink());
    drop(lease);
    let home = Home::create(&real, temp.path()).unwrap();
    assert!(home.path.join(name).is_symlink());
    assert_eq!(fs::read_to_string(real.join(name)).unwrap(), "original");
}

#[test]
fn adoption_retry_finishes_database_links_after_each_interruption() {
    let names = ["turn_metadata_1.sqlite-wal", "turn_metadata_1.sqlite-shm", "turn_metadata_1.sqlite"];
    for step in 1..2 * names.len() {
        let (temp, real, mirror) = homes();
        drop(Home::create(&real, temp.path()).unwrap());
        for (i, name) in names.iter().enumerate() {
            fs::write(mirror.join(name), name).unwrap();
            if i < step {
                fs::hard_link(mirror.join(name), real.join(name)).unwrap();
            }
            if i + names.len() < step {
                fs::remove_file(mirror.join(name)).unwrap();
            }
        }
        let home = Home::create(&real, temp.path()).unwrap();
        for name in names {
            assert!(home.path.join(name).is_symlink(), "step {step}, {name}");
            assert_eq!(fs::read_to_string(real.join(name)).unwrap(), name);
        }
    }
}

#[test]
fn adoption_retry_rejects_identical_bytes_in_independent_files_and_stale_journals() {
    for conflict in ["new.sqlite", "new.sqlite-wal", "new.sqlite-shm", "new.sqlite-journal"] {
        let (temp, real, mirror) = homes();
        drop(Home::create(&real, temp.path()).unwrap());
        fs::write(mirror.join("new.sqlite"), "same").unwrap();
        fs::write(real.join(conflict), "same").unwrap();
        let before = super::tests::tree_snapshot(temp.path());
        assert!(Home::create(&real, temp.path()).is_err());
        assert_eq!(before, super::tests::tree_snapshot(temp.path()));
    }
}

#[test]
fn adoption_retry_does_not_follow_a_destination_link_back_into_the_mirror() {
    let (temp, real, mirror) = homes();
    drop(Home::create(&real, temp.path()).unwrap());
    let name = "session_index.jsonl";
    fs::write(mirror.join(name), "original").unwrap();
    std::os::unix::fs::symlink(mirror.join(name), real.join(name)).unwrap();
    let before = super::tests::tree_snapshot(temp.path());
    assert!(Home::create(&real, temp.path()).is_err());
    assert_eq!(before, super::tests::tree_snapshot(temp.path()));
}
