// Verify and retry helpers for `aid run`.
// Exports verification execution and verify-driven retry logic.
use anyhow::Result;
use std::sync::Arc;

use crate::cmd::checklist_scan;
use crate::store::Store;
use crate::types::{EventKind, TaskEvent, TaskId, TaskStatus, VerifyStatus};

use super::RunArgs;

#[path = "verify_outcome.rs"]
mod outcome;
#[path = "verify_evidence.rs"]
mod evidence;

pub(crate) fn maybe_verify(
    store: &Store,
    task_id: &TaskId,
    verify: Option<&str>,
    dir: Option<&str>,
    container_name: Option<&str>,
) {
    let Some(verify_arg) = verify else { return };
    // A task with no working directory has nothing to verify — research runs dispatched without
    // --dir are the common case, and the project's default verify command is injected into every
    // task in the repo including those. That is a legitimate skip, not a verify that failed to run.
    // A dir that was expected and is now missing is handled below and does count as a failure.
    let Some(dir_path) = dir else {
        let _ = store.update_verify_status(task_id.as_str(), VerifyStatus::Skipped);
        aid_info!("[aid] Verify skipped: task has no working directory");
        return;
    };
    let command = if verify_arg == "auto" { None } else { Some(verify_arg) };
    let path = std::path::Path::new(dir_path);
    let task = store.get_task(task_id.as_str()).ok().flatten();
    let worktree_branch = task.as_ref().and_then(|task| task.worktree_branch.clone());
    if let Some(reason) = outcome::nothing_to_verify_reason(task.as_ref()) {
        aid_info!("[aid] Verify skipped: {reason}");
        record_verify_skipped(store, task_id, reason);
        return;
    }
    if !path.is_dir() {
        let detail = stale_worktree_dir_error(dir_path, worktree_branch.as_deref());
        record_verify_not_run(store, task_id, detail.clone());
        aid_error!("Verify error: {detail}");
        return;
    }
    let _ = store.update_verify_status(task_id.as_str(), VerifyStatus::Pending);
    let cargo_target_dir = crate::agent::env::target_dir_for_project(
        Some(dir_path), worktree_branch.as_deref(),
    );
    match evidence::run(
        store, task_id, path, verify_arg, command, cargo_target_dir.as_deref(), container_name,
    ) {
        Ok(result) => outcome::record_result(store, task_id, &result, cargo_target_dir.as_deref()),
        Err(e) => {
            record_verify_infrastructure_failure(store, task_id, &e);
            aid_error!("Verify error: {e}");
        }
    }
}

fn record_verify_skipped(store: &Store, task_id: &TaskId, reason: &str) {
    crate::task::verify::record_verify_status(store, task_id, &crate::task::verify::VerifyResult {
        success: true,
        timed_out: false,
        output: reason.to_string(),
        command: "skip".to_string(),
        infrastructure_failure: false,
        rbox_result: None,
        exit_code: None,
    });
}

fn record_verify_infrastructure_failure(
    store: &Store,
    task_id: &TaskId,
    error: &anyhow::Error,
) {
    record_verify_infrastructure_detail(store, task_id, error.to_string());
}

fn record_verify_infrastructure_detail(store: &Store, task_id: &TaskId, detail: String) {
    let _ = store.update_verify_status(task_id.as_str(), VerifyStatus::InfrastructureFailure);
    let _ = store.insert_event(&TaskEvent::new(
        task_id.clone(),
        EventKind::Milestone,
        format!("Verification could not run: {detail}"),
    ).with_metadata(Some(serde_json::json!({ "verify_execution_error": true }))));
}

fn verify_infrastructure_detail(result: &crate::task::verify::VerifyResult) -> String {
    let diagnostic = result.rbox_result.as_ref().and_then(|result| result.detail())
        .or_else(|| crate::task::verify::infrastructure::diagnostic(&result.output));
    match (diagnostic, verify_output_excerpt(&result.output)) {
        (Some(line), _) => format!("{}\nOutput: {line}", result.command),
        (_, Some(output)) => format!("{}\nOutput: {output}", result.command),
        _ => result.command.clone(),
    }
}

pub(in crate::cmd) fn record_verify_not_run(store: &Store, task_id: &TaskId, reason: String) {
    record_verify_failed(
        store,
        task_id,
        format!("Configured verification did not run: {reason}"),
    );
}

fn record_verify_failed(store: &Store, task_id: &TaskId, detail: String) {
    let _ = store.update_verify_status(task_id.as_str(), VerifyStatus::Failed);
    let _ = store.insert_agent_event(&TaskEvent::new(task_id.clone(), EventKind::Error, detail));
    crate::task::verify::enforce_verify_status(store, task_id);
}

fn stale_worktree_dir_error(dir: &str, branch: Option<&str>) -> String {
    match branch {
        Some(branch) => format!(
            "batch file / task dir missing in worktree: {dir} - workgroup state is stale; resolve task {branch} through principal acceptance and custody GC"
        ),
        None => format!("working directory does not exist: {dir}"),
    }
}

fn verify_output_excerpt(output: &str) -> Option<String> {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let start = lines.len().saturating_sub(8);
    let excerpt = lines[start..].join(" | ");
    Some(if excerpt.chars().count() > 400 {
        let mut truncated: String = excerpt.chars().take(400).collect();
        truncated.push_str("...");
        truncated
    } else {
        excerpt
    })
}

fn verify_failure_hint(store: &Store, task_id: &TaskId, output: &str) -> Option<String> {
    if !verify_output_suggests_missing_deps(output) {
        return None;
    }
    let worktree = store
        .get_task(task_id.as_str())
        .ok()
        .flatten()
        .and_then(|task| task.worktree_path)?;
    crate::workspace::worktree::deps::missing_deps_hint(std::path::Path::new(&worktree)).map(str::to_string)
}

fn verify_output_suggests_missing_deps(output: &str) -> bool {
    let lower = output.to_lowercase();
    [
        "cannot find module",
        "module not found",
        "modulenotfounderror",
        "no module named",
        "command not found",
        "executable file not found",
        "not found in path",
        "npm: not found",
        "pnpm: not found",
        "yarn: not found",
        "env: node: no such file",
        "env: npm: no such file",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

pub(crate) async fn maybe_auto_retry_after_verify_failure(
    store: &Arc<Store>,
    task_id: &TaskId,
    args: &RunArgs,
    pre_verify_status: TaskStatus,
) -> Result<Option<TaskId>> {
    if args.policy.is_some() { return Ok(None); }
    if args.verify.is_none() || args.retry == 0 || pre_verify_status != TaskStatus::Done {
        return Ok(None);
    }
    let Some(task) = store.get_task(task_id.as_str())? else { return Ok(None) };
    if !matches!(task.status, TaskStatus::Done | TaskStatus::Failed)
        || task.verify_status != VerifyStatus::Failed
    {
        return Ok(None);
    }

    aid_warn!(
        "[aid] Verify failed, auto-retrying ({} retries left)",
        args.retry - 1
    );

    let mut retry_args = RunArgs::for_retry(store, &task)?;
    retry_args.dir = args.dir.clone();
    retry_args.env = args.env.clone();
    retry_args.foreground = args.foreground;
    retry_args.announce = args.announce;
    retry_args.on_done = None;
    retry_args.prompt = format!(
        "[Previous attempt feedback]\n{}\n\n[Original task]\n{}",
        super::VERIFY_RETRY_FEEDBACK,
        task.prompt
    );
    retry_args.retry = args.retry.saturating_sub(1);
    retry_args.parent_task_id = Some(task_id.as_str().to_string());
    retry_args.background = false;
    super::apply_retry_target(&task, &mut retry_args)?;

    Box::pin(super::super::run(store.clone(), retry_args)).await.map(Some)
}

pub(crate) async fn maybe_auto_retry_after_checklist_miss(
    store: &Arc<Store>,
    task_id: &TaskId,
    args: &super::RunArgs,
    checklist_result: Option<&checklist_scan::ChecklistResult>,
) -> Result<Option<TaskId>> {
    if args.policy.is_some() { return Ok(None); }
    if args.checklist.is_empty() || args.retry == 0 {
        return Ok(None);
    }
    let Some(result) = checklist_result else { return Ok(None) };
    if result.all_addressed() {
        return Ok(None);
    }
    let Some(task) = store.get_task(task_id.as_str())? else { return Ok(None) };
    if task.status != TaskStatus::Done {
        return Ok(None);
    }
    aid_warn!(
        "[aid] Checklist incomplete, auto-retrying ({} retries left)",
        args.retry.saturating_sub(1)
    );
    let missing = result.missing_items().join("\n");
    let mut retry_args = RunArgs::for_retry(store, &task)?;
    retry_args.dir = args.dir.clone();
    retry_args.env = args.env.clone();
    retry_args.foreground = args.foreground;
    retry_args.announce = args.announce;
    retry_args.on_done = None;
    retry_args.prompt = format!(
        "[Checklist items not addressed]\nYou MUST address these items:\n{missing}\n\n[Original task]\n{}",
        task.prompt
    );
    retry_args.retry = args.retry.saturating_sub(1);
    retry_args.parent_task_id = Some(task_id.as_str().to_string());
    retry_args.background = false;
    super::apply_retry_target(&task, &mut retry_args)?;
    Box::pin(super::super::run(store.clone(), retry_args)).await.map(Some)
}
#[cfg(test)]
#[path = "verify_tests.rs"]
mod tests;
