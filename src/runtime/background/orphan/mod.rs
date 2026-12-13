// Orphaned background-task staleness cleanup.
// Exports cleanup_orphaned_idle_tasks for background zombie reconciliation.
// Deps: background specs, idle timeout defaults, store events, and task types.

use anyhow::Result;
use chrono::{DateTime, Local};

use super::kill::terminate_task_processes;
use super::spec::{load_spec_for_reaper, BackgroundRunSpec};
use crate::config::idle_timeout::DEFAULT_IDLE_TIMEOUT_SECS;
use crate::runtime::process::monitor;
use crate::store::Store;
use crate::types::{Task, TaskEvent, TaskId, TaskStatus};

const LIVE_WORKER_IDLE_MARGIN: u64 = 2;

pub(super) fn cleanup_orphaned_idle_tasks<F>(
    store: &Store,
    running_tasks: &[Task],
    already_cleaned: &[String],
    is_process_alive: &F,
) -> Result<Vec<String>>
where
    F: Fn(u32) -> bool,
{
    let now = Local::now();
    let mut cleaned = Vec::new();
    for task in running_tasks {
        let task_id = task.id.as_str();
        if already_cleaned.iter().any(|id| id == task_id) {
            continue;
        }
        let Ok(spec) = load_spec_for_reaper(task_id) else { continue; };
        if spec.is_none()
            && (now - task.created_at).num_hours() > crate::config::timeout_policy::DEFAULT_HARD_CAP_HOURS
        {
            continue;
        }
        if spec.as_ref().and_then(|spec| spec.worker_pid).is_some_and(is_process_alive) {
            continue;
        }
        let idle_secs = spec
            .as_ref()
            .and_then(|spec| spec.idle_timeout_secs)
            .unwrap_or(DEFAULT_IDLE_TIMEOUT_SECS);
        let mut activity = latest_activity(store, task)?;
        include_child_activity(task_id, spec.as_ref(), idle_secs, &mut activity);
        if !is_stale(activity.timestamp, now, idle_secs) {
            continue;
        }
        if record_orphaned_hung(store, task_id, idle_secs, &activity)? {
            if let Some(spec) = spec.as_ref() {
                terminate_task_processes(spec.worker_pid, spec);
            }
            cleaned.push(task_id.to_string());
        }
    }
    Ok(cleaned)
}

pub(super) fn latest_activity(store: &Store, task: &Task) -> Result<TaskActivity> {
    let (event_count, last_event) = store.liveness_summary(task.id.as_str())?;
    let start = store.execution_start(task.id.as_str())?;
    let last_event = last_event.filter(|(at, _)| start.is_none_or(|start| *at >= start));
    let event_count = if last_event.is_some() { event_count } else { 0 };
    let started_at = start.unwrap_or(task.created_at);
    let mut timestamp = last_event
        .as_ref()
        .map(|(timestamp, _)| *timestamp)
        .unwrap_or(started_at);
    let has_agent_bytes = agent_has_produced_bytes(task.id.as_str(), started_at);
    if let Some(bytes_at) = agent_bytes_mtime(task.id.as_str())
        && bytes_at > timestamp
    {
        timestamp = bytes_at;
    }
    Ok(TaskActivity {
        timestamp,
        event_count,
        has_agent_bytes,
        detail: last_event.map(|(_, detail)| detail),
    })
}

pub(super) fn is_stale(last_activity: DateTime<Local>, now: DateTime<Local>, idle_secs: u64) -> bool {
    (now - last_activity).num_seconds() >= idle_secs as i64
}

/// Buffered agents (grok/agy) emit no progress events until exit; watch_buffered
/// appends stdout to the transcript as bytes arrive so the reaper can see them.
/// Bytes this run produced — not merely bytes that are lying there.
///
/// Presence alone was enough before, which let an `agent.log` left by an earlier attempt
/// on the same task id count as progress and silently move a dead spawn off the
/// first-token budget onto 2x idle. The file has to have been written after the task
/// started to say anything about this run.
fn agent_has_produced_bytes(task_id: &str, started_at: DateTime<Local>) -> bool {
    crate::support::paths::agent_has_produced_bytes(task_id, started_at.into())
}

fn agent_bytes_mtime(task_id: &str) -> Option<DateTime<Local>> {
    let mut best: Option<DateTime<Local>> = None;
    for path in crate::support::paths::agent_byte_paths(task_id) {
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.len() == 0 {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            continue;
        };
        let at = DateTime::<Local>::from(modified);
        best = Some(match best {
            Some(prev) if prev >= at => prev,
            _ => at,
        });
    }
    best
}

fn has_agent_progress(activity: &TaskActivity) -> bool {
    activity.event_count > 0 || activity.has_agent_bytes
}

fn include_child_activity(
    task_id: &str, spec: Option<&BackgroundRunSpec>, idle_secs: u64, activity: &mut TaskActivity,
) {
    if !has_agent_progress(activity) { return; }
    let pid = spec.and_then(|spec| spec.agent_pid);
    if let Some(at) = monitor::activity::latest_owned(
        task_id, pid, spec.and_then(|spec| spec.agent_started.as_deref()),
        std::time::Duration::from_secs(idle_secs),
    ) {
        activity.timestamp = activity.timestamp.max(DateTime::<Local>::from(at));
    }
}

fn record_orphaned_hung(
    store: &Store,
    task_id: &str,
    idle_secs: u64,
    activity: &TaskActivity,
) -> Result<bool> {
    let detail = format!("hung detected (orphaned supervisor): no output or descendant progress for {idle_secs}s");
    record_hung_detected_failure(store, task_id, idle_secs, activity, &detail)
}

pub(super) fn record_hung_detected_failure(
    store: &Store,
    task_id: &str,
    idle_secs: u64,
    activity: &TaskActivity,
    detail: &str,
) -> Result<bool> {
    if !super::record_failure(store, task_id, detail, detail)? {
        return Ok(false);
    }
    monitor::insert_hung_detected_events(
        store,
        &TaskId(task_id.to_string()),
        idle_secs,
        activity.event_count,
        activity.detail.as_deref(),
        false,
    )?;
    Ok(true)
}

/// Live worker with a wedged monitor: no agent progress for too long.
/// Zero agent output since spawn uses the first-token budget; silence after
/// progress uses 2× idle. Buffered agents signal progress via stdout bytes
/// (watch_buffered), not events — do not key first-token on event_count alone.
pub(super) fn cleanup_wedged_live_worker(
    store: &Store,
    task: &Task,
    spec: &BackgroundRunSpec,
    worker_pid: u32,
) -> Result<bool> {
    if task.status != TaskStatus::Running {
        return Ok(false);
    }
    let idle_secs = spec.idle_timeout_secs.unwrap_or(DEFAULT_IDLE_TIMEOUT_SECS);
    let mut activity = latest_activity(store, task)?;
    let saw_progress = has_agent_progress(&activity);
    let stale_after_secs = wedged_stale_after_secs(saw_progress, idle_secs, spec);
    include_child_activity(task.id.as_str(), Some(spec), idle_secs, &mut activity);
    if !is_stale(activity.timestamp, Local::now(), stale_after_secs) {
        return Ok(false);
    }
    if is_settling_hang_verdict(&store.get_events(task.id.as_str())?, Local::now()) {
        // The monitor just ruled the agent hung: the worker is terminating the agent and
        // settling, possibly dispatching a hang retry, with the row still running. A kill
        // here loses that settlement and retry. Past the grace the verdict is no longer
        // evidence of settling (e.g. a Codex app-server verdict followed by exec fallback
        // on the same row), so the normal wedge reap applies again.
        return Ok(false);
    }
    let detail = wedged_failure_detail(saw_progress, stale_after_secs, idle_secs);
    terminate_task_processes(Some(worker_pid), spec);
    record_hung_detected_failure(store, task.id.as_str(), stale_after_secs, &activity, &detail)
}

/// Settle window after a hung verdict: 6x the largest agent-kill grace
/// (5s Codex interrupt; PTY and process-group kill grace is 3s).
const HUNG_SETTLE_GRACE_SECS: i64 = 30;

fn is_settling_hang_verdict(events: &[TaskEvent], now: DateTime<Local>) -> bool {
    events
        .iter()
        .rev()
        .find(|event| {
            event
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.get("hung_recovery_eligible"))
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
        })
        .is_some_and(|event| (now - event.timestamp).num_seconds() < HUNG_SETTLE_GRACE_SECS)
}

fn wedged_stale_after_secs(saw_progress: bool, idle_secs: u64, spec: &BackgroundRunSpec) -> u64 {
    if saw_progress {
        idle_secs.saturating_mul(LIVE_WORKER_IDLE_MARGIN)
    } else {
        crate::config::timeout_policy::TimeoutPolicy::from_env(spec.env.as_ref())
            .first_token
            .as_secs()
    }
}

fn wedged_failure_detail(saw_progress: bool, stale_after_secs: u64, idle_secs: u64) -> String {
    if saw_progress {
        format!(
            "hung detected (monitor wedged): no output or descendant progress for {stale_after_secs}s \
             (idle timeout {idle_secs}s, margin {LIVE_WORKER_IDLE_MARGIN}x)"
        )
    } else {
        format!(
            "hung detected (monitor wedged): no agent output since spawn for {stale_after_secs}s \
             (first-token timeout)"
        )
    }
}

pub(super) struct TaskActivity {
    pub(super) timestamp: DateTime<Local>,
    pub(super) event_count: u32,
    pub(super) has_agent_bytes: bool,
    pub(super) detail: Option<String>,
}

#[cfg(test)]
#[path = "orphan_tests.rs"]
mod tests;
#[cfg(test)]
mod child_tests;
