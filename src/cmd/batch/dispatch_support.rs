// Batch dispatch helpers for spawning, completion polling, and fallback selection.
// Exports: dispatch_level_with_ids, poll_completed_tasks, pre_dispatch_fallback_choice, should_auto_fallback, auto_fallback_args, dispatch_task_ref
// Deps: crate::batch, crate::cmd::run, crate::routing::rate_limit, crate::store::Store, super::batch_args, super::batch_types, super::batch_validate
use crate::batch;
use crate::cmd::run;
use crate::routing::rate_limit;
use crate::store::Store;
use crate::types::{AgentKind, TaskStatus};
use anyhow::{Context, Result};
use std::sync::Arc;

use super::batch_args::task_to_run_args;
use super::batch_types::{BatchTaskOutcome, CompletedTask, DispatchedTask};
use super::batch_validate::load_task_outcome;

pub(super) async fn dispatch_level_with_ids(
    store: Arc<Store>,
    tasks: &[batch::BatchTask],
    task_indices: &[usize],
    waiting_ids: &[String],
    shared_dir_path: Option<&str>,
    repo_root: Option<&str>,
) -> Result<Vec<DispatchedTask>> {
    let shared_dir_path = shared_dir_path.map(str::to_string);
    let repo_root = repo_root.map(str::to_string);
    let mut prepared = Vec::with_capacity(task_indices.len());
    for &task_idx in task_indices {
        let (progress_ref, run_args) = prepare_dispatch_task(
            &store,
            tasks,
            task_idx,
            waiting_ids,
            shared_dir_path.as_deref(),
            repo_root.as_deref(),
        )?;
        prepared.push((task_idx, progress_ref, run_args));
    }
    let handles: Vec<_> = prepared
        .into_iter()
        .map(|(task_idx, progress_ref, run_args)| {
            let store = store.clone();
            tokio::spawn(async move { (task_idx, progress_ref, run::run(store, run_args).await) })
        })
        .collect();
    let mut dispatches = Vec::with_capacity(task_indices.len());
    for handle in handles {
        let (task_idx, progress_ref, result) = handle.await.context("Batch task join failure")?;
        dispatches.push(record_dispatch_result(
            tasks,
            task_idx,
            progress_ref,
            result,
        ));
    }
    Ok(dispatches)
}

pub(super) async fn maybe_dispatch_auto_fallback(
    store: Arc<Store>,
    tasks: &[batch::BatchTask],
    task_idx: usize,
    task_id: &str,
    outcome: BatchTaskOutcome,
    auto_fallback: bool,
    retried: &mut [bool],
    shared_dir_path: Option<&str>,
    repo_root: Option<&str>,
) -> Result<Option<String>> {
    let spec = &tasks[task_idx];
    if !should_auto_fallback(auto_fallback || spec.fallback.is_some(), retried[task_idx], outcome)
        && !can_continue_cascade(&store, spec, task_id, outcome, retried[task_idx])?
    {
        return Ok(None);
    }
    let Some((original_agent, mut run_args)) =
        auto_fallback_args(&store, task_id, tasks, task_idx)?
    else {
        return Ok(None);
    };
    run_args.env = super::batch_args::merged_env(spec.env.as_ref(), shared_dir_path);
    run_args.env_forward = spec.env_forward.clone();
    let fallback_agent = run_args.agent_name.clone();
    run_args.repo_root = repo_root.map(str::to_string);
    run_args.suppress_nested_repo_warning = true;
    run_args.parent_task_id = Some(task_id.to_string());
    run_args.origin = crate::types::DispatchOrigin::BatchFallback;
    retried[task_idx] = true;
    aid_progress!(
        "[batch] {} fallback {} → {}",
        task_id,
        original_agent,
        fallback_agent,
    );
    aid_info!(
        "[batch] Auto-fallback: {} -> {} for task {}",
        original_agent,
        fallback_agent,
        dispatch_task_ref(&tasks[task_idx], task_idx),
    );
    let retry_id = run::run(store, run_args).await?;
    Ok(Some(retry_id.to_string()))
}

pub(super) fn poll_completed_tasks(
    store: &Arc<Store>,
    active: &mut Vec<(usize, String)>,
) -> Result<Vec<CompletedTask>> {
    let mut completed = Vec::new();
    for (i, (_, task_id)) in active.iter().enumerate() {
        if let Some(task) = store.get_task(task_id)?
            && task.status.is_terminal()
        {
            // Done is provisional until the worker finishes verification and delivery.
            // load_task_outcome reads the row again after the worker removes its spec.
            if task.status == TaskStatus::Done && crate::cmd::wait::worker_is_settling(task_id)? {
                continue;
            }
            completed.push(i);
        }
    }
    let mut completed_tasks = Vec::with_capacity(completed.len());
    for &i in completed.iter().rev() {
        let (task_idx, task_id) = active.remove(i);
        completed_tasks.push(CompletedTask {
            index: task_idx,
            outcome: load_task_outcome(store, &task_id)?,
            task_id,
        });
    }
    Ok(completed_tasks)
}

pub(super) fn dispatch_task_ref(task: &batch::BatchTask, task_idx: usize) -> String {
    task.id
        .as_ref()
        .or(task.name.as_ref())
        .cloned()
        .unwrap_or_else(|| format!("#{task_idx}"))
}

pub(crate) fn pre_dispatch_fallback_choice(
    agent_name: &str,
    fallback: Option<&str>,
) -> Result<Option<(String, Vec<String>)>> {
    let (agent_kind, custom_name) = rate_limit::resolve_agent(agent_name);
    if !rate_limit::is_rate_limited(&agent_kind, custom_name) {
        return Ok(None);
    }
    available_fallback_after(agent_name, fallback)
}

pub(crate) fn should_auto_fallback(
    auto_fallback: bool,
    already_retried: bool,
    outcome: BatchTaskOutcome,
) -> bool {
    auto_fallback && !already_retried && outcome == BatchTaskOutcome::Failed
}

pub(crate) fn auto_fallback_args(
    store: &Store,
    task_id: &str,
    tasks: &[batch::BatchTask],
    task_idx: usize,
) -> Result<Option<(String, run::RunArgs)>> {
    let task = store
        .get_task(task_id)?
        .ok_or_else(|| anyhow::anyhow!("batch task not found after dispatch: {task_id}"))?;
    let mut args = run::RunArgs::retry_inputs(store, &task)?;
    args.prompt = task.prompt.clone();
    let fallback = if run::RunArgs::saved_for_task(store, task_id)?.is_some() {
        if args.cascade.is_empty()
            && tasks
                .get(task_idx)
                .is_some_and(|spec| spec.fallback.is_some())
        {
            return Ok(None);
        }
        (!args.cascade.is_empty()).then(|| args.cascade.join(","))
    } else {
        tasks.get(task_idx).and_then(|spec| spec.fallback.clone())
    };
    if !apply_fallback_route(store, &mut args, fallback.as_deref())? {
        return Ok(None);
    }
    args.verify_retry_route(&task)?;
    if task.repo_path.is_some() || task.worktree_path.is_some() || task.worktree_branch.is_some() {
        run::apply_retry_target(&task, &mut args)?;
    }
    args.background = true;
    args.announce = true;
    Ok(Some((task.agent_display_name().to_string(), args)))
}

/// Both live scheduling and interrupted timeout recovery consume one route.
pub(super) fn apply_fallback_route(
    store: &Store,
    args: &mut run::RunArgs,
    fallback: Option<&str>,
) -> Result<bool> {
    if fallback.is_some() {
        let Some((name, remaining)) = available_fallback_after(&args.agent_name, fallback)? else {
            return Ok(false);
        };
        run::switch_agent(args, name);
        args.cascade = remaining;
    } else if let Some(candidate) = run::advice_route::automatic_candidate(Some(store), args) {
        run::advice_route::apply_candidate(args, &candidate);
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// Resolve cascade names the same way `aid run` does: custom agents are valid
/// targets; an unresolvable name is an error, never silently skipped.
fn available_fallback_after(
    current_agent: &str,
    fallback: Option<&str>,
) -> Result<Option<(String, Vec<String>)>> {
    let Some(fallback) = fallback else {
        return Ok(None);
    };
    let names: Vec<&str> = fallback
        .split(',')
        .map(str::trim)
        .filter(|agent_name| !agent_name.is_empty())
        .collect();
    if names.is_empty() {
        return Ok(None);
    }
    let all = resolve_cascade_agents(&names)?;
    let start = all
        .iter()
        .position(|(_, n)| n == current_agent)
        .map_or(0, |i| i + 1);
    let selected_idx = all[start..]
        .iter()
        .position(|(kind, name)| {
            let candidate_custom = (*kind == AgentKind::Custom).then_some(name.as_str());
            !rate_limit::is_rate_limited(kind, candidate_custom)
        })
        .map(|offset| start + offset);
    let Some(selected_idx) = selected_idx else {
        return Ok(None);
    };
    Ok(Some((
        all[selected_idx].1.clone(),
        all[selected_idx + 1..]
            .iter()
            .map(|(_, name)| name.clone())
            .collect(),
    )))
}

#[path = "dispatch_support/cascade.rs"]
mod cascade;
use cascade::{can_continue_cascade, prepare_dispatch_task, resolve_cascade_agents};

fn record_dispatch_result(
    tasks: &[batch::BatchTask],
    task_idx: usize,
    progress_ref: String,
    result: Result<crate::types::TaskId>,
) -> DispatchedTask {
    match result {
        Ok(task_id) => {
            aid_progress!("[batch] {} dispatched ({})", task_id, progress_ref);
            DispatchedTask {
                index: task_idx,
                task_id: Some(task_id.to_string()),
            }
        }
        Err(err) => {
            aid_error!(
                "Batch task failed ({}): {err}",
                dispatch_task_ref(&tasks[task_idx], task_idx)
            );
            DispatchedTask {
                index: task_idx,
                task_id: None,
            }
        }
    }
}
