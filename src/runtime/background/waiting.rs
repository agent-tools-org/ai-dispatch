// Stale WAIT cleanup for orphaned batch placeholders.
// Exports cleanup_stale_waiting_tasks used by background reconciliation.
// Deps: Store, config-derived timeout, notification.

use anyhow::Result;
use chrono::Local;
use std::collections::HashMap;

use crate::store::Store;
use crate::types::TaskStatus;

pub(crate) fn cleanup_stale_waiting_tasks(
    store: &Store,
    max_wait_mins: i64,
) -> Result<Vec<String>> {
    if max_wait_mins <= 0 {
        return Ok(Vec::new());
    }
    let stale = store.stale_queue_entries(
        TaskStatus::Waiting,
        Local::now(),
        max_wait_mins.saturating_mul(60),
    )?;
    let mut cleaned = Vec::new();
    let mut active_groups = HashMap::new();
    for entry in stale {
        if let Some(group) = entry.workgroup_id
            && has_active_group(store, &mut active_groups, group)?
        {
            continue;
        }
        let detail = format!(
            "wait timeout: no agent slot available after {}s (limit {}m)",
            entry.elapsed_secs, max_wait_mins
        );
        if crate::task::lifecycle::fail_waiting_with_reason(store, &entry.id, &detail)? {
            if let Some(task) = store.get_task(&entry.id)? {
                crate::task::notify::notify_completion(store, &task);
            }
            cleaned.push(entry.id);
        }
    }
    Ok(cleaned)
}

fn has_active_group(store: &Store, cache: &mut HashMap<String, bool>, group: String) -> Result<bool> {
    if let Some(active) = cache.get(&group) {
        return Ok(*active);
    }
    let active = store.group_has_active_worker_or_pending(&group)?;
    cache.insert(group, active);
    Ok(active)
}
