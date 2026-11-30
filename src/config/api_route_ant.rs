// apiKeyHelper for [[api_route]] entries backed by an `ant auth login` profile.
// Tasks run with an isolated HOME, so the helper pins the operator's ant config dir.
use anyhow::{Context, Result, bail};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(super) fn helper_command(profile: &str) -> Result<String> {
    helper_command_with(
        profile,
        std::env::var_os("PATH"),
        std::env::var_os("ANTHROPIC_CONFIG_DIR"),
        crate::agent::home_isolation::resolve_real_home().ok().map(Into::into),
    )
}

fn helper_command_with(
    profile: &str,
    path: Option<OsString>,
    config_env: Option<OsString>,
    home: Option<OsString>,
) -> Result<String> {
    let binary = resolve_binary(path)?;
    let config_dir = config_dir(config_env, home)?;
    if !config_dir.join("configs").join(format!("{profile}.json")).is_file() {
        bail!(
            "ant profile '{profile}' is not logged in under {}; run `ant auth login --profile {profile}`",
            config_dir.display()
        );
    }
    Ok(format!(
        "ANTHROPIC_CONFIG_DIR={} {} auth print-credentials --access-token --profile {profile}",
        quote(&config_dir)?,
        quote(&binary)?,
    ))
}

fn resolve_binary(path: Option<OsString>) -> Result<PathBuf> {
    path.map(|value| std::env::split_paths(&value).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("ant"))
        .find(|candidate| is_executable(candidate))
        .context("ant_profile route needs the `ant` CLI on PATH (install it, then `ant auth login`)")
}

fn config_dir(config_env: Option<OsString>, home: Option<OsString>) -> Result<PathBuf> {
    if let Some(dir) = config_env.filter(|dir| !dir.is_empty()) {
        let dir = PathBuf::from(dir);
        if !dir.is_absolute() {
            bail!("ANTHROPIC_CONFIG_DIR must be absolute for ant_profile routes");
        }
        return Ok(dir);
    }
    let home = home
        .map(PathBuf::from)
        .filter(|home| home.is_absolute())
        .context("ant_profile route needs the operator home (HOME or passwd) to locate ~/.config/anthropic")?;
    Ok(home.join(".config/anthropic"))
}

fn quote(path: &Path) -> Result<String> {
    let text = path.to_str().context("ant path is not valid UTF-8")?;
    if text.contains(['\'', '\n', '\r', '\0']) {
        bail!("ant path {text:?} contains a quote or control character");
    }
    Ok(format!("'{text}'"))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "api_route_ant_tests.rs"]
mod tests;
