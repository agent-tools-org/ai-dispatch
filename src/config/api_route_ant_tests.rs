// ant-profile helper resolution: binary lookup, config-dir pinning and quoting.
// Uses temporary directories only; never reads a real ant profile.
use super::*;
use std::os::unix::fs::PermissionsExt;

fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let ant = bin.join("ant");
    std::fs::write(&ant, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&ant, std::fs::Permissions::from_mode(0o755)).unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(home.join(".config/anthropic/configs")).unwrap();
    std::fs::write(home.join(".config/anthropic/configs/default.json"), "{}").unwrap();
    (root, bin, home)
}

#[test]
fn helper_pins_config_dir_and_absolute_binary() {
    let (_root, bin, home) = fixture();
    let path = std::env::join_paths(["relative".into(), bin.clone()]).unwrap();
    let command = helper_command_with("default", Some(path), None, Some(home.clone().into())).unwrap();
    assert_eq!(
        command,
        format!(
            "ANTHROPIC_CONFIG_DIR='{}' '{}' auth print-credentials --access-token --profile default",
            home.join(".config/anthropic").display(),
            bin.join("ant").display(),
        )
    );
}

#[test]
fn operator_config_dir_wins_over_home() {
    let (root, bin, home) = fixture();
    let custom = root.path().join("custom");
    std::fs::create_dir_all(custom.join("configs")).unwrap();
    std::fs::write(custom.join("configs/work.json"), "{}").unwrap();
    let command = helper_command_with(
        "work",
        Some(bin.into()),
        Some(custom.clone().into()),
        Some(home.into()),
    )
    .unwrap();
    assert!(command.starts_with(&format!("ANTHROPIC_CONFIG_DIR='{}' ", custom.display())));
    assert!(command.ends_with("--profile work"));
}

#[test]
fn missing_binary_profile_or_home_fail_before_launch() {
    let (root, bin, home) = fixture();
    let missing_ant = helper_command_with("default", Some(root.path().into()), None, Some(home.clone().into()));
    assert!(format!("{:#}", missing_ant.unwrap_err()).contains("`ant` CLI on PATH"));
    let missing_profile = helper_command_with("other", Some(bin.clone().into()), None, Some(home.into()));
    assert!(format!("{:#}", missing_profile.unwrap_err()).contains("ant auth login --profile other"));
    let relative_home = helper_command_with("default", Some(bin.clone().into()), None, Some("home".into()));
    assert!(relative_home.is_err());
    let relative_dir = helper_command_with("default", Some(bin.into()), Some("cfg".into()), None);
    assert!(format!("{:#}", relative_dir.unwrap_err()).contains("must be absolute"));
}

#[test]
fn non_executable_ant_is_skipped() {
    let (_root, bin, home) = fixture();
    std::fs::set_permissions(bin.join("ant"), std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(helper_command_with("default", Some(bin.into()), None, Some(home.into())).is_err());
}

#[test]
fn quote_rejects_shell_breaking_paths() {
    assert_eq!(quote(Path::new("/a b/ant")).unwrap(), "'/a b/ant'");
    for bad in ["/a'b", "/a\nb", "/a\rb"] {
        assert!(quote(Path::new(bad)).is_err());
    }
}
