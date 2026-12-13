// Dependency-aware batch scheduling and fallback orchestration.
// Deps: parent batch dispatch helpers and state types.
use super::*;

pub(super) async fn dispatch_with_dependencies(
    store: Arc<Store>,
    tasks: &[batch::BatchTask],
    dependencies: &[Vec<usize>],
    max_concurrent: Option<usize>,
    auto_fallback: bool,
    shared_dir_path: Option<&str>,
    repo_root: Option<&str>,
) -> Result<BatchDispatchResult> {
    if tasks.is_empty() {
        return Ok(BatchDispatchResult {
            task_ids: Vec::new(),
            prior_ids: Vec::new(),
            outcomes: Vec::new(),
        });
    }
    warn_rate_limited_agents(tasks);
    let mut run = DependencyRun::new(
        store,
        tasks,
        dependencies,
        max_concurrent,
        auto_fallback,
        shared_dir_path,
        repo_root,
    )?;
    run.schedule().await?;
    run.finish()
}

struct DependencyRun<'a> {
    store: Arc<Store>,
    tasks: &'a [batch::BatchTask],
    dependencies: &'a [Vec<usize>],
    max_concurrent: Option<usize>,
    auto_fallback: bool,
    shared_dir_path: Option<&'a str>,
    repo_root: Option<&'a str>,
    _group_leases: Vec<std::fs::File>,
    current_ids: Vec<String>,
    success_targets: Vec<Option<usize>>,
    failure_targets: Vec<Option<usize>>,
    started: Vec<bool>,
    outcomes: Vec<Option<BatchTaskOutcome>>,
    retried: Vec<bool>,
    triggered: Vec<bool>,
    active: Vec<(usize, String)>,
    fallback_queue: std::collections::VecDeque<usize>,
    prior_ids: Vec<String>,
    wait_tracker: ReadyWaitTracker,
}

impl<'a> DependencyRun<'a> {
    fn new(
        store: Arc<Store>,
        tasks: &'a [batch::BatchTask],
        dependencies: &'a [Vec<usize>],
        max_concurrent: Option<usize>,
        auto_fallback: bool,
        shared_dir_path: Option<&'a str>,
        repo_root: Option<&'a str>,
    ) -> Result<Self> {
        let name_map = batch::task_name_map(tasks)?;
        let success_targets =
            resolve_hook_targets(tasks, &name_map, |task| task.on_success.as_deref())?;
        let failure_targets =
            resolve_hook_targets(tasks, &name_map, |task| task.on_fail.as_deref())?;
        let leases = super::super::group_lock::coordinate(&store, tasks)?;
        let current_ids = Self::precreate(&store, tasks)?;
        let started = vec![false; tasks.len()];
        let outcomes: Vec<Option<BatchTaskOutcome>> = vec![None; tasks.len()];
        let retried = vec![false; tasks.len()];
        let triggered: Vec<bool> = tasks.iter().map(|task| !task.conditional).collect();
        let active: Vec<(usize, String)> = Vec::new();
        let wait_tracker = ReadyWaitTracker::new(tasks);
        Ok(Self {
            store,
            tasks,
            dependencies,
            max_concurrent,
            auto_fallback,
            shared_dir_path,
            repo_root,
            _group_leases: leases,
            current_ids,
            success_targets,
            failure_targets,
            started,
            outcomes,
            retried,
            triggered,
            active,
            fallback_queue: Default::default(),
            prior_ids: Vec::new(),
            wait_tracker,
        })
    }

    fn precreate(store: &Store, tasks: &[batch::BatchTask]) -> Result<Vec<String>> {
        let mut ids = Vec::<String>::with_capacity(tasks.len());
        for task in tasks {
            match Self::reserve(store, task) {
                Ok(id) => ids.push(id),
                Err(error) => {
                    for id in ids {
                        crate::task::lifecycle::mark_skipped(store, &id)?;
                    }
                    return Err(error);
                }
            }
        }
        Ok(ids)
    }

    fn reserve(store: &Store, task: &batch::BatchTask) -> Result<String> {
        let requested = task.id.as_deref().filter(|id| crate::support::sanitize::is_valid_task_id(id));
        for attempt in 1..=99 {
            let id = match requested {
                Some(id) if attempt == 1 => id.to_owned(),
                Some(id) => {
                    let suffix = format!("-{attempt}");
                    format!("{}{suffix}", &id[..id.len().min(64 - suffix.len())])
                }
                None => crate::types::TaskId::generate().to_string(),
            };
            let result = store.insert_waiting_task(
                &id, &task.agent, &task.prompt, None, task.group.as_deref(), task.dir.as_deref(),
                task.worktree.as_deref(), task.model.as_deref(), task.verify.as_deref(), task.read_only,
                task.budget.is_some_and(crate::types::TaskBudget::uses_budget_mode),
            );
            match result {
                Ok(()) => return Ok(id),
                Err(error) if matches!(
                    error.downcast_ref::<rusqlite::Error>(),
                    Some(rusqlite::Error::SqliteFailure(e, _))
                        if e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY
                ) => continue,
                Err(error) => return Err(error),
            }
        }
        anyhow::bail!("Could not reserve a unique batch task ID after 99 attempts")
    }
}

#[path = "dependencies_phases.rs"]
mod phases;

#[cfg(test)]
#[path = "dependencies_tests.rs"]
mod tests;
