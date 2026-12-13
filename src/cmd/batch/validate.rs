// Batch validation/helpers used by cmd::batch dispatch.
// Exports: validate_batch_config, rate_limit_precheck, resolve_dependencies, task helpers
// Deps: crate::batch, crate::routing::rate_limit, crate::store::Store, crate::types
use super::batch_types::BatchTaskOutcome;
pub(super) use super::batch_analyze::analyze_file_overlap;
use crate::agent::classifier;
use crate::batch;
use crate::routing::rate_limit;
use crate::store::Store;
use crate::types::TaskOutcome;
use anyhow::Result;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
pub(super) fn validate_batch_config(
    tasks: &[batch::BatchTask],
    parallel: bool,
    force: bool,
) -> Result<()> {
    validate_task_agents(tasks)?;
    validate_read_only_worktree(tasks)?;
    if parallel {
        validate_parallel_dir_isolation(tasks, force)?;
    }
    rate_limit_precheck(tasks);
    Ok(())
}
pub(super) fn resolve_dependencies(tasks: &[batch::BatchTask]) -> Result<Vec<Vec<usize>>> {
    batch::dependency_indices(tasks)
}
pub(super) fn task_has_dependencies(task: &batch::BatchTask) -> bool {
    task.depends_on
        .as_ref()
        .is_some_and(|depends_on| !depends_on.is_empty())
}
pub(super) fn task_label(task: &batch::BatchTask, task_idx: usize) -> String {
    task.name.clone().unwrap_or_else(|| format!("#{task_idx}"))
}
pub(super) fn rate_limit_precheck(tasks: &[batch::BatchTask]) {
    let mut unique_agents = HashSet::new();
    for task in tasks {
        unique_agents.insert(task.agent.clone());
    }
    let mut rate_limited = HashSet::new();
    for agent_name in &unique_agents {
        let (agent_kind, custom_name) = rate_limit::resolve_agent(agent_name);
        if !rate_limit::is_rate_limited(&agent_kind, custom_name) {
            continue;
        }
        let recovery_info = rate_limit::get_rate_limit_info(&agent_kind, custom_name)
            .and_then(|info| info.recovery_at)
            .map(|time| format!(" (try again at {time})"))
            .unwrap_or_default();
        aid_warn!(
            "[aid] Warning: agent '{agent_name}' is rate-limited{recovery_info}"
        );
        rate_limited.insert(agent_name.clone());
    }
    if rate_limited.is_empty() {
        return;
    }
    let mut rate_limited_tasks = 0;
    for (task_idx, task) in tasks.iter().enumerate() {
        if rate_limited.contains(&task.agent) {
            rate_limited_tasks += 1;
            if let Some(ref fallback) = task.fallback {
                aid_info!(
                    "[aid] Task {} will use fallback agent: {}",
                    task_label(task, task_idx),
                    fallback
                );
            }
        }
    }
    aid_info!(
        "[aid] {}/{} task(s) use rate-limited agents",
        rate_limited_tasks,
        tasks.len()
    );
}
pub(super) fn find_ready_tasks(
    tasks: &[batch::BatchTask],
    dependencies: &[Vec<usize>],
    started: &[bool],
    outcomes: &mut [Option<BatchTaskOutcome>],
    triggered: &[bool],
) -> Vec<usize> {
    let mut ready = Vec::new();
    for task_idx in 0..tasks.len() {
        if started[task_idx] || outcomes[task_idx].is_some() {
            continue;
        }
        if !triggered[task_idx] {
            continue;
        }
        if failed_dependency(task_idx, dependencies, outcomes).is_some() {
            outcomes[task_idx] = Some(BatchTaskOutcome::Skipped);
            continue;
        }
        if pending_dependency(task_idx, dependencies, outcomes).is_none() {
            ready.push(task_idx);
        }
    }
    ready
}
pub(super) fn failed_dependency(
    task_idx: usize,
    dependencies: &[Vec<usize>],
    outcomes: &[Option<BatchTaskOutcome>],
) -> Option<usize> {
    dependencies[task_idx].iter().copied().find(|&dep_idx| {
        matches!(
            outcomes[dep_idx],
            Some(BatchTaskOutcome::Failed) | Some(BatchTaskOutcome::Skipped)
        )
    })
}
pub(super) fn pending_dependency(
    task_idx: usize,
    dependencies: &[Vec<usize>],
    outcomes: &[Option<BatchTaskOutcome>],
) -> Option<usize> {
    dependencies[task_idx]
        .iter()
        .copied()
        .find(|&dep_idx| outcomes[dep_idx].is_none())
}
pub(super) fn record_skipped_task(
    store: &Store,
    tasks: &[batch::BatchTask],
    task_idx: usize,
    dep_idx: usize,
    id: &str,
) -> Result<()> {
    let task = &tasks[task_idx];
    let category = task.kind.unwrap_or_else(|| classifier::classify(
        &task.prompt,
        classifier::count_file_mentions(&task.prompt.trim().to_lowercase()),
        task.prompt.chars().count(),
    ).category);
    if store.skip_batch_waiter(id, category.label())? {
        store.update_task_profile(id, crate::types::TaskProfileDeclaration {
            difficulty: task.difficulty, budget: task.budget, urgency: task.urgency, rigor: task.rigor,
        })?;
        aid_info!(
            "[batch] Skipping task {} ({id}) because dependency {} failed",
            task_label(task, task_idx),
            task_label(&tasks[dep_idx], dep_idx)
        );
    }
    Ok(())
}
pub(super) fn load_task_outcome(store: &Arc<Store>, task_id: &str) -> Result<BatchTaskOutcome> {
    let Some(task) = store.get_task(task_id)? else {
        anyhow::bail!("batch task not found after dispatch: {task_id}");
    };
    Ok(batch_outcome(task.outcome()))
}

fn batch_outcome(outcome: TaskOutcome) -> BatchTaskOutcome {
    match outcome {
        TaskOutcome::Verified | TaskOutcome::Delivered => BatchTaskOutcome::Done,
        TaskOutcome::Skipped | TaskOutcome::Stopped => BatchTaskOutcome::Skipped,
        TaskOutcome::Unverified(_)
        | TaskOutcome::Broken
        | TaskOutcome::Failed
        | TaskOutcome::InProgress => BatchTaskOutcome::Failed,
    }
}
fn validate_task_agents(tasks: &[batch::BatchTask]) -> Result<()> {
    for (task_idx, task) in tasks.iter().enumerate() {
        crate::agent::removed::reject(&task.agent)?;
        anyhow::ensure!(
            batch::is_valid_agent(&task.agent),
            "Unknown agent '{}' for task {}",
            task.agent,
            task_label(task, task_idx)
        );
        if let Some(ref fallback) = task.fallback {
            for agent in fallback.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                crate::agent::removed::reject(agent)?;
                anyhow::ensure!(
                    batch::is_valid_agent(agent),
                    "Unknown fallback agent '{}' for task {}",
                    agent,
                    task_label(task, task_idx)
                );
            }
        }
    }
    Ok(())
}
fn validate_read_only_worktree(tasks: &[batch::BatchTask]) -> Result<()> {
    for (task_idx, task) in tasks.iter().enumerate() {
        if task.read_only && task.worktree.is_some() {
            anyhow::bail!(
                "Task {} has both `read_only = true` and `worktree`. \
                 Read-only mode runs in the main repo without a worktree. \
                 Remove the `worktree` field or set `read_only = false`.",
                task_label(task, task_idx)
            );
        }
    }
    Ok(())
}
fn validate_parallel_dir_isolation(tasks: &[batch::BatchTask], force: bool) -> Result<()> {
    for conflict in shared_dir_conflicts(tasks) {
        if force {
            aid_warn!("{}", parallel_dir_conflict_warning(&conflict));
            continue;
        }
        anyhow::bail!("{}", parallel_dir_conflict_error(&conflict));
    }
    Ok(())
}
fn shared_dir_conflicts(tasks: &[batch::BatchTask]) -> Vec<SharedDirConflict<'_>> {
    let mut dir_counts = BTreeMap::new();
    for task in tasks {
        if task.read_only || task.worktree.is_some() {
            continue;
        }
        let Some(dir) = task.dir.as_deref() else {
            continue;
        };
        *dir_counts.entry(dir).or_insert(0) += 1;
    }
    dir_counts
        .into_iter()
        .filter_map(|(dir, count)| (count > 1).then_some(SharedDirConflict { dir, count }))
        .collect()
}
fn parallel_dir_conflict_error(conflict: &SharedDirConflict<'_>) -> String {
    format!(
        "Error: {} tasks target '{}' without worktree isolation. This causes git index.lock contention. Add `worktree = \"branch-name\"` to each task, or use `--force` to override.",
        conflict.count, conflict.dir
    )
}
fn parallel_dir_conflict_warning(conflict: &SharedDirConflict<'_>) -> String {
    format!(
        "[aid] Warning: {} tasks target '{}' without worktree isolation. This causes git index.lock contention. Proceeding because --force is set.",
        conflict.count, conflict.dir
    )
}
struct SharedDirConflict<'a> {
    dir: &'a str,
    count: usize,
}
#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;
