// File-backed coordinators share a workgroup. A retry must own it exclusively.
// Keep the file in place so processes always lock the same inode, even after a crash.
use crate::{batch::BatchTask, store::Store, support::sanitize::validate_workgroup_id};
use anyhow::{Context, Result};
use std::{collections::BTreeSet, fs::{self, File, TryLockError}, path::PathBuf};

pub(super) fn coordinate(store: &Store, tasks: &[BatchTask]) -> Result<Vec<File>> {
    let groups: BTreeSet<_> = tasks.iter().filter_map(|task| task.group.as_deref()).collect();
    let mut locks = Vec::new();
    for group in groups {
        // Only wg- identifiers are addressable by the batch retry command.
        if validate_workgroup_id(group).is_ok() && let Some(file) = acquire(store, group, false)? {
            locks.push(file);
        }
    }
    Ok(locks)
}

pub(super) fn retry(store: &Store, group: &str) -> Result<Option<File>> {
    validate_workgroup_id(group)?;
    acquire(store, group, true)
}

fn acquire(store: &Store, group: &str, exclusive: bool) -> Result<Option<File>> {
    // In-memory SQLite fixtures are private to their connection.
    let Some(db) = store.db().path().filter(|p| !p.is_empty()).map(PathBuf::from) else {
        return Ok(None);
    };
    let dir = db.with_file_name("batch-locks");
    fs::create_dir_all(&dir)?;
    let file = File::options().read(true).write(true).create(true).truncate(false)
        .open(dir.join(format!("{group}.lock")))
        .with_context(|| format!("Cannot open batch lock for {group}"))?;
    let result = if exclusive { file.try_lock() } else { file.try_lock_shared() };
    match result {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => {
            anyhow::bail!("Workgroup {group} is busy with a batch or retry. Retry after it finishes.")
        }
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}
