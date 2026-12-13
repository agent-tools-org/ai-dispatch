// Adopt new app-server state only while the mirror has no readers.
// Preflight the entire set before changing either home. Hard links never replace a destination.
use super::Home;
use anyhow::{Context, Result, ensure};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;

impl Home {
    // Return true if the caller must downgrade after restoring all links.
    pub(super) fn reconcile(&self, real: &Path) -> Result<bool> {
        let local = self.local_files()?;
        if local.is_empty() {
            self.lease.lock_shared()?;
            return Ok(false);
        }
        match self.lease.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return self.refuse(real, &local),
            Err(fs::TryLockError::Error(error)) => return Err(error.into()),
        }

        self.validate_links(real)?;
        self.preflight(real, &local)?;
        for name in local {
            let source = self.path.join(&name);
            let destination = real.join(&name);
            fs::hard_link(&source, &destination)
                .with_context(|| format!("Cannot adopt Codex state {}", source.display()))?;
            fs::remove_file(&source)
                .with_context(|| format!("Cannot detach Codex mirror file {}", source.display()))?;
        }
        Ok(true)
    }

    fn local_files(&self) -> Result<Vec<OsString>> {
        let mut local = Vec::new();
        for entry in fs::read_dir(&self.path)? {
            let entry = entry?;
            let name = entry.file_name();
            if !name.to_string_lossy().starts_with("config.toml") && !entry.file_type()?.is_symlink() {
                local.push(name);
            }
        }
        local.sort();
        Ok(local)
    }

    fn validate_links(&self, real: &Path) -> Result<()> {
        for entry in fs::read_dir(&self.path)? {
            let entry = entry?;
            let name = entry.file_name();
            let kind = entry.file_type()?;
            if name.to_string_lossy().starts_with("config.toml") {
                ensure!(kind.is_file(), "Codex mirror contains non-regular user configuration");
            } else if kind.is_symlink() {
                ensure!(
                    fs::read_link(entry.path())? == real.join(name),
                    "Codex mirror entry points at a different home"
                );
            }
        }
        Ok(())
    }

    fn preflight(&self, real: &Path, local: &[OsString]) -> Result<()> {
        for name in local {
            let file = self.path.join(name);
            ensure!(fs::symlink_metadata(&file)?.is_file(), "Unsupported Codex state {}", file.display());
            ensure!(
                !matches!(
                    name.to_str(),
                    Some("auth.json" | "AGENTS.md" | "AGENTS.override.md" | "hooks.json")
                ),
                "Cannot adopt Codex credentials or instructions from {}", file.display()
            );
            check_destination(real, name)?;
        }
        Ok(())
    }

    fn refuse(&self, real: &Path, local: &[OsString]) -> Result<bool> {
        anyhow::bail!(
            "Codex mirror contains local state invisible to the real home: {}. \
             With no aid Codex run active, move these entries from {} into {}, \
             or run Codex once directly with that CODEX_HOME before using aid.",
            local.iter().map(|name| name.to_string_lossy()).collect::<Vec<_>>().join(", "),
            self.path.display(),
            real.display()
        )
    }
}

fn check_destination(real: &Path, name: &OsStr) -> Result<()> {
    require_absent(&real.join(name))?;
    let Some(name) = name.to_str() else { return Ok(()) };
    // Mixing a journal from one database with a different database can corrupt it.
    for suffix in ["-wal", "-shm", "-journal"] {
        if let Some(base) = name.strip_suffix(suffix) {
            require_absent(&real.join(base))?;
        } else if name.ends_with(".sqlite") {
            require_absent(&real.join(format!("{name}{suffix}")))?;
        }
    }
    Ok(())
}

fn require_absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => anyhow::bail!(
            "Codex mirror state conflicts with {}. Both copies preserved.", path.display()
        ),
    }
}
