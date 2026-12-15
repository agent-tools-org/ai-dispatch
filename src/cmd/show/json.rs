// JSON serialization for `aid show --json` and webhook payloads (`task_hook_json`).
// Exports: `task_json`, `task_hook_json` (pub(crate)).
// Deps: `serde_json`, `crate::cmd`, `crate::store`, `crate::types`; uses `show_helpers::load_task`
// and `show_output` re-exports (`diff_stat`, `parse_diff_stat`, `output_text_for_task`).

use anyhow::Result;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

use crate::cmd;
use crate::store::Store;
use crate::types::Task;

use super::show_helpers::load_task;
use super::{diff_stat, output_text_for_task, parse_diff_stat};

#[derive(serde::Serialize)]
struct TaskJson {
    #[serde(flatten)]
    payload: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    remote_build: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    backup_url: Option<String>,
}

/// Return stored status without collecting events, report content or a live diff.
pub(super) fn brief_task_json(task: &Task) -> Result<String> {
    Ok(serde_json::to_string(&json!({
        "id": task.id.as_str(),
        "status": task.status.as_str(),
        "outcome": task.outcome().as_str(),
        "verify_status": task.verify_status.as_str(),
        "delivery_assessment": task.delivery_assessment().map(|value| value.as_str()),
        "final_head_sha": task.final_head_sha,
        "audit_verdict": task.audit_verdict,
    }))?)
}

/// Serialize task as JSON with events and metrics.
pub(super) fn task_json(store: &Arc<Store>, task_id: &str) -> Result<String> {
    let task = load_task(store, task_id)?;
    let declared = store.get_task_profile(task_id)?;
    let events = store.get_events(task_id)?;
    let event_list = event_json(&events);
    let (diff_entries, files_changed, insertions, deletions) = task_diff_json(&task);
    let output = output_text_for_task(store.as_ref(), task_id, true).ok();
    let checklist_status = cmd::show_checklist::render_checklist_status(store.as_ref(), &task);
    let mut payload = task_metadata_json(&task, &declared);
    payload["execution"] = crate::cmd::execution_receipt::read_only_receipt(store, task_id)?;
    payload["output"] = json!(output);
    payload["checklist_status"] = json!(checklist_status);
    payload["events"] = json!(event_list);
    payload["diff_stat"] = json!(diff_entries);
    payload["diff_summary"] = json!({
        "files_changed": files_changed,
        "insertions": insertions,
        "deletions": deletions,
    });
    // Set after the `json!` payload: folding another field into that macro
    // hits the default recursion limit.
    payload["outcome"] = serde_json::Value::String(task.outcome().as_str().to_string());
    serde_json::to_string(&TaskJson {
        payload,
        remote_build: crate::runtime::remote_build::saved_box(store, task_id)?,
        backup_url: store.backup_url(task_id)?,
    })
    .map_err(Into::into)
}

pub(crate) fn task_hook_json(task: &Task, agent: &str, dir: Option<&str>) -> serde_json::Value {
    json!({
        "task_id": task.id.as_str(),
        "agent": agent,
        "status": task.status.as_str(),
        "outcome": task.outcome().as_str(),
        "verify_status": task.verify_status.as_str(),
        "prompt": task.prompt,
        "worktree": task.worktree_path,
        "dir": dir,
        "exit_code": task.exit_code,
    })
}

#[cfg(test)]
mod remote_build_tests {
    use super::*;

    #[test]
    fn show_json_omits_remote_build_when_never_set() {
        let store = Arc::new(Store::open_memory().expect("store"));
        store.db().execute(
            "INSERT INTO tasks (id, agent, prompt, status, created_at) VALUES ('t-json-remote', \
            'codex', 'task', 'pending', '2026-09-12T00:00:00Z')", [],
        ).expect("task");
        let payload: serde_json::Value =
            serde_json::from_str(&task_json(&store, "t-json-remote").expect("show")).expect("JSON");
        assert!(payload.get("remote_build").is_none(), "{payload}");
        assert!(payload.get("backup_url").is_none(), "{payload}");
    }

    #[test]
    fn show_json_includes_backup_url_when_recorded() {
        let store = Arc::new(Store::open_memory().expect("store"));
        store.db().execute(
            "INSERT INTO tasks (id, agent, prompt, status, created_at) VALUES ('t-json-backup', \
            'codex', 'task', 'done', '2026-09-13T00:00:00Z')", [],
        ).expect("task");
        store
            .set_backup_url("t-json-backup", "https://drive.google.com/file/d/abc/view")
            .expect("url");
        let payload: serde_json::Value =
            serde_json::from_str(&task_json(&store, "t-json-backup").expect("show")).expect("JSON");
        assert_eq!(
            payload["backup_url"],
            "https://drive.google.com/file/d/abc/view"
        );
    }
}

fn task_metadata_json(
    task: &Task,
    declared: &crate::types::TaskProfileDeclaration,
) -> serde_json::Value {
    serde_json::json!({
        "id": task.id.as_str(),
        "agent": task.agent_display_name(),
        "custom_agent": task.custom_agent_name,
        "status": task.status.as_str(),
        "prompt": task.prompt,
        "requested_model": task.requested_model,
        "observed_model": task.observed_model,
        "attribution_source": task.attribution_source.map(|value| value.as_str()),
        "tokens": task.tokens,
        "prompt_tokens": task.prompt_tokens,
        "duration_ms": task.duration_ms,
        "cost_usd": task.cost_usd,
        "workgroup_id": task.workgroup_id,
        "parent_task_id": task.parent_task_id,
        "worktree_branch": task.worktree_branch,
        "worktree_path": task.worktree_path,
        "repo_path": task.repo_path,
        "output_path": task.output_path,
        "start_sha": task.start_sha,
        "final_head_sha": task.final_head_sha,
        "final_branch": task.final_branch,
        "verify": task.verify,
        "exit_code": task.exit_code,
        "verify_status": task.verify_status.as_str(),
        "delivery_assessment": task.delivery_assessment().map(|delivery| delivery.as_str()),
        "pending_reason": task.pending_reason,
        "read_only": task.read_only,
        "budget": task.budget,
        "declared": {
            "difficulty": declared.difficulty.map(|value| value.label()),
            "budget": declared.budget.map(|value| value.label()),
            "urgency": declared.urgency.map(|value| value.label()),
            "rigor": declared.rigor.map(|value| value.label()),
        },
        "audit_verdict": task.audit_verdict,
        "audit_report_path": task.audit_report_path,
        "created_at": task.created_at.to_rfc3339(),
        "completed_at": task.completed_at.map(|dt| dt.to_rfc3339()),
    })
}

fn event_json(events: &[crate::types::TaskEvent]) -> Vec<serde_json::Value> {
    events
        .iter()
        .map(|e| {
            serde_json::json!({
                "timestamp": e.timestamp.to_rfc3339(),
                "type": e.event_kind.as_str(),
                "detail": e.detail,
                "metadata": e.metadata,
            })
        })
        .collect()
}

fn task_diff_json(task: &Task) -> (Vec<serde_json::Value>, usize, u64, u64) {
    let diff_entries = task
        .worktree_path
        .as_deref()
        .filter(|path| Path::new(path).exists())
        .map(|path| {
            let base_ref = super::branch_base_ref(path);
            parse_diff_stat(&diff_stat(
                path,
                task.start_sha.as_deref(),
                base_ref.as_deref(),
            ))
        })
        .unwrap_or_default();
    let files_changed = diff_entries.len();
    let (insertions, deletions) = diff_entries.iter().fold((0u64, 0u64), |(ins, del), entry| {
        (
            ins + entry["insertions"].as_u64().unwrap_or(0),
            del + entry["deletions"].as_u64().unwrap_or(0),
        )
    });
    (diff_entries, files_changed, insertions, deletions)
}

#[cfg(test)]
#[test]
fn caller_owned_show_json_embeds_the_persisted_execution_without_probing() {
    let (_home,store)=crate::support::test_env::TestHome::with_dirs().shared_store();
    let task=crate::types::Task::test_fixture(crate::types::TaskId("t-show-no-write".into()),crate::types::TaskStatus::Done);
    store.insert_task(&task).expect("task");
    store.test_caller_owned(task.id.as_str());
    store.mark_worker_spawned(task.id.as_str()).expect("spawn");
    let before=store.execution_snapshot(task.id.as_str()).expect("before");
    let changes=store.db().total_changes();
    let shown:serde_json::Value=serde_json::from_str(&task_json(&store,task.id.as_str()).expect("show")).expect("json");
    assert_eq!(shown["execution"]["settled"],false);
    assert_eq!(shown["execution"]["worker"],before.as_ref().expect("row")["worker"]);
    assert_eq!(store.execution_snapshot(task.id.as_str()).expect("after"),before);
    assert_eq!(store.db().total_changes(),changes);
}
