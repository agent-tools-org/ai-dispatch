// CLI batch flows for dependency skips, completion summaries and retry selection.
// Retains existing E2E assertions with controlled agent executables.
use super::aid_cmd_in;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[cfg(unix)]
#[test]
fn board_shows_skipped_batch_task_when_dependency_fails() {
    let temp_dir = TempDir::new().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    write_fake_codex(&bin_dir, "#!/bin/sh\nexit 1\n");

    let batch_path = write_batch(&temp_dir, DEPENDENT_TASKS);

    let path = std::env::var("PATH").unwrap_or_default();
    let test_path = format!("{}:{}", bin_dir.display(), path);

    let batch_output = aid_cmd_in(temp_dir.path())
        .env("PATH", &test_path)
        .args(["batch", batch_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(batch_output.status.success());

    let stderr = String::from_utf8_lossy(&batch_output.stderr);
    let skip_line = stderr
        .lines()
        .find(|line| line.contains("[batch] Skipping task B ("))
        .unwrap();
    let skipped_task_id = skip_line
        .split('(')
        .nth(1)
        .and_then(|part| part.split(')').next())
        .unwrap();

    let board_output = aid_cmd_in(temp_dir.path())
        .args(["board"])
        .output()
        .unwrap();
    assert!(board_output.status.success());

    let stdout = String::from_utf8_lossy(&board_output.stdout);
    assert!(stdout.contains(skipped_task_id));
    assert!(stdout.contains("SKIP"));
}

#[cfg(unix)]
#[test]
fn batch_completion_summary_prints_stats() {
    let temp_dir = TempDir::new().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    write_fake_codex(&bin_dir, "#!/bin/sh\nexit 0\n");

    let batch_path = write_batch(&temp_dir, TWO_TASKS);

    let path = std::env::var("PATH").unwrap_or_default();
    let test_path = format!("{}:{}", bin_dir.display(), path);

    let output = aid_cmd_in(temp_dir.path())
        .env("PATH", &test_path)
        .args(["batch", batch_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("done"));
    assert!(stderr.contains("failed"));
    assert!(stderr.contains("skipped"));
    assert!(stderr.contains("Cost:") || stderr.contains("Time:"));
}

#[cfg(unix)]
#[test]
fn batch_retry_with_no_failures_succeeds() {
    let temp_dir = TempDir::new().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    write_fake_codex(&bin_dir, RETRY_CODEX);

    let batch_path = write_batch(&temp_dir, TWO_TASKS);

    let path = std::env::var("PATH").unwrap_or_default();
    let test_path = format!("{}:{}", bin_dir.display(), path);

    let batch_output = aid_cmd_in(temp_dir.path())
        .env("PATH", &test_path)
        .args(["batch", batch_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(batch_output.status.success());

    let batch_stderr = String::from_utf8_lossy(&batch_output.stderr);
    let workgroup_id = batch_stderr
        .lines()
        .find_map(|line| {
            let marker = "Auto-created workgroup ";
            let (_, rest) = line.split_once(marker)?;
            rest.split_whitespace().next().map(str::to_string)
        })
        .unwrap();

    let retry_output = aid_cmd_in(temp_dir.path())
        .env("PATH", &test_path)
        .args(["batch", "retry", &workgroup_id])
        .output()
        .unwrap();
    assert!(
        retry_output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&retry_output.stdout),
        String::from_utf8_lossy(&retry_output.stderr)
    );

    let stdout = String::from_utf8_lossy(&retry_output.stdout);
    let stderr = String::from_utf8_lossy(&retry_output.stderr);
    assert!(stdout.contains("No retryable tasks") || stderr.contains("No retryable tasks"));
}

#[cfg(unix)]
fn write_fake_codex(bin_dir: &Path, script: &str) {
    let path = bin_dir.join("codex");
    crate::common::write_executable(&path, script);
}

fn write_batch(home: &TempDir, tasks: &str) -> PathBuf {
    let path = home.path().join("batch.toml");
    std::fs::write(&path, tasks).unwrap();
    path
}

#[cfg(unix)]
const RETRY_CODEX: &str = r#"#!/bin/sh
if [ "$1" = "--version" ]; then
  echo "codex-cli 0.147.0"
  exit 0
fi
if [ "$1" = "exec" ] && [ "$2" = "--help" ]; then
  echo "      --ignore-user-config"
  exit 0
fi
printf '%s\n' '{"type":"thread.started","thread_id":"batch-retry-fixture"}'
printf '%s\n' '{"type":"item.completed","item":{"type":"agent_message","text":"ok"}}'
printf '%s\n' '{"type":"turn.completed","usage":{"input_tokens":1,"cached_input_tokens":0,"output_tokens":1}}'
"#;

const DEPENDENT_TASKS: &str = concat!(
    "[[task]]\n",
    "name = \"A\"\n",
    "agent = \"codex\"\n",
    "prompt = \"task A\"\n",
    "\n",
    "[[task]]\n",
    "name = \"B\"\n",
    "agent = \"codex\"\n",
    "prompt = \"task B\"\n",
    "depends_on = [\"A\"]\n",
);

const TWO_TASKS: &str = concat!(
    "[[task]]\n",
    "name = \"A\"\n",
    "agent = \"codex\"\n",
    "prompt = \"task A\"\n",
    "\n",
    "[[task]]\n",
    "name = \"B\"\n",
    "agent = \"codex\"\n",
    "prompt = \"task B\"\n",
);

#[cfg(unix)]
#[test]
fn batch_retry_respects_external_lock_then_recovers_one_queued_fallback() {
    let home = TempDir::new().unwrap();
    let retry = || aid_cmd_in(home.path()).args(["batch", "retry", "wg-resume"]).output().unwrap();
    assert!(retry().status.success());
    let db = rusqlite::Connection::open(home.path().join("aid.db")).unwrap();
    let agents = home.path().join("agents");
    std::fs::create_dir_all(&agents).unwrap();
    std::fs::write(agents.join("resume-peer.toml"), concat!(
        "[agent]\nid = 'resume-peer'\ndisplay_name = 'Resume Peer'\n",
        "command = '/bin/sh'\nprompt_mode = 'arg'\ninteractive_input = false\n",
        "fixed_args = ['-c', 'echo resumed']\n",
    )).unwrap();
    let saved = serde_json::json!({
        "dir": home.path(), "cascade": ["resume-peer"], "coordinated_fallback": "t-expired",
        "read_only": true, "skills": ["__aid_no_skill__"]
    });
    db.execute(
        "INSERT INTO tasks (id, agent, prompt, status, workgroup_id, pending_reason,
                            created_at, dispatch_args)
         VALUES ('t-expired', 'offline-primary', 'inspect', 'failed', 'wg-resume', 'wait_timeout', ?1, ?2)",
        [chrono::Local::now().to_rfc3339(), saved.to_string()],
    ).unwrap();
    let lease = std::fs::File::open(home.path().join("batch-locks/wg-resume.lock")).unwrap();
    lease.lock_shared().unwrap();
    let blocked = retry();
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("wg-resume is busy"));
    let count = || db.query_row("SELECT COUNT(*) FROM tasks", [], |row| row.get::<_, i64>(0)).unwrap();
    assert_eq!(count(), 1);
    drop(lease);
    let resumed = retry();
    assert!(resumed.status.success(), "{}", String::from_utf8_lossy(&resumed.stderr));
    let child: String = db.query_row(
        "SELECT id FROM tasks WHERE parent_task_id='t-expired' AND agent='resume-peer'",
        [], |row| row.get(0),
    ).unwrap();
    let wait = aid_cmd_in(home.path()).args(["wait", &child, "--timeout", "15"]).output().unwrap();
    assert!(wait.status.success(), "{}", String::from_utf8_lossy(&wait.stderr));
    assert!(retry().status.success());
    assert_eq!(count(), 2);
}

#[cfg(unix)]
fn cascade_batch(home: &TempDir, fallback: &str, dependent: bool, parallel: bool) -> std::process::Output {
    let dir = home.path().join("agents");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, code) in [("chain-source", 1), ("chain-mid", 1), ("chain-end", 0), ("chain-next", 0)] {
        std::fs::write(dir.join(format!("{name}.toml")), format!(
            "[agent]\nid = '{name}'\ndisplay_name = '{name}'\ncommand = '/bin/sh'\n\
             prompt_mode = 'arg'\ninteractive_input = false\n\
             fixed_args = ['-c', 'echo {name} >> {}/calls; echo finished; exit {code}']\n",
            home.path().display(),
        )).unwrap();
    }
    let next = if dependent {
        "[[task]]\nname = 'next'\nagent = 'chain-next'\nprompt = 'next'\ndepends_on = ['first']\n"
    } else {
        ""
    };
    let file = write_batch(home, &format!(
        "[defaults]\ndir = '{}'\nno_skill = true\nverify = 'true'\n\
         [[task]]\nname = 'first'\nid = 't-chain-source'\nagent = 'chain-source'\n\
         group = 'wg-chain'\nprompt = 'first'\nfallback = '{fallback}'\n{next}",
        home.path().display(),
    ));
    let mut cmd = aid_cmd_in(home.path());
    cmd.arg("batch").arg(file).args(["--wait", "--yes"]);
    if parallel {
        cmd.arg("--parallel");
    }
    cmd.output().unwrap()
}

#[cfg(unix)]
#[test]
fn chain_round_success_releases_dependents_and_suppresses_ancestor_retries() {
    let home = TempDir::new().unwrap();
    let output = cascade_batch(&home, "chain-mid,chain-end", true, false);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("2/2 done, 0 failed, 0 skipped"), "{stderr}");
    let retry = aid_cmd_in(home.path()).args(["batch", "retry", "wg-chain"]).output().unwrap();
    assert!(retry.status.success(), "{}", String::from_utf8_lossy(&retry.stderr));
    assert_eq!(std::fs::read_to_string(home.path().join("calls")).unwrap(),
        "chain-source\nchain-mid\nchain-end\nchain-next\n");
}

#[cfg(unix)]
#[test]
fn chain_round_parallel_wait_follows_successful_fallback() {
    let home = TempDir::new().unwrap();
    let output = cascade_batch(&home, "chain-end", false, true);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("1/1 done, 0 failed, 0 skipped"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn chain_round_sequential_wait_reports_exhausted_chain() {
    let home = TempDir::new().unwrap();
    let output = cascade_batch(&home, "chain-mid", true, false);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("0/2 done, 1 failed, 1 skipped"), "{stderr}");
    assert!(!output.status.success(), "{stderr}");
    let db = rusqlite::Connection::open(home.path().join("aid.db")).unwrap();
    let child: String = db.query_row(
        "SELECT id FROM tasks WHERE parent_task_id='t-chain-source'", [], |row| row.get(0),
    ).unwrap();
    assert!(stderr.contains(&format!("Failed: {child} (first)")), "{stderr}");
}
