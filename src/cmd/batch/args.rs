// Batch task -> run args conversion helpers.
// Exports: task_to_run_args
// Deps: crate::cmd::run::RunArgs, crate::batch, crate::store::Store
use crate::agent::model_validation::ModelSource;
use crate::batch;
use crate::cmd::run::{NO_SKILL_SENTINEL, RunArgs};
use crate::store::Store;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) fn task_to_run_args(
    task: &batch::BatchTask,
    siblings: &[&batch::BatchTask],
    background: bool,
    store: &Arc<Store>, // retained for call-site stability; selection no longer reads it
    shared_dir_path: Option<&str>,
) -> RunArgs {
    let _ = store;
    // Empty/`auto` agents are rejected in batch validation; require an explicit name.
    let agent_name = task.agent.clone();
    let batch_siblings = batch_siblings(siblings);
    let cascade = task_cascade(task);
    let env = merged_env(task.env.as_ref(), shared_dir_path);
    let skills = if task.no_skill {
        vec![NO_SKILL_SENTINEL.to_string()]
    } else {
        task.skills.clone().unwrap_or_default()
    };
    let model_source = if task.model.is_some() {
        ModelSource::UserSupplied
    } else {
        ModelSource::AidResolved
    };
    RunArgs {
        agent_name,
        prompt: task.prompt.clone(),
        dir: task.dir.clone(),
        output: task.output.clone(),
        result_file: auto_scope_result_file(task, siblings),
        model: task.model.clone(),
        model_source,
        declared_difficulty: task.difficulty,
        declared_budget: task.budget,
        declared_urgency: task.urgency,
        declared_rigor: task.rigor,
        declared_egress: task.egress.unwrap_or_default(),
        kind: task.kind,
        worktree: task.worktree.clone(),
        group: task.group.clone(),
        container: task.container.clone(),
        remote_build: task.remote_build.clone(),
        verify: task.verify.clone(),
        setup: task.setup.clone(),
        iterate: task.iterate,
        eval: task.eval.clone(),
        eval_feedback_template: task.eval_feedback_template.clone(),
        judge: task.judge.clone(),
        peer_review: task.peer_review.clone(),
        max_duration_mins: task.max_duration_mins.map(|value| value as i64),
        retry: task.retry.unwrap_or(0),
        context: task.context.clone().unwrap_or_default(),
        checklist: task.checklist.clone().unwrap_or_default(),
        skills,
        hooks: task.hooks.clone().unwrap_or_default(),
        background,
        dry_run: false,
        announce: true,
        on_done: task.on_done.clone(),
        cascade,
        read_only: task.read_only,
        sandbox: task.sandbox,
        budget: task
            .budget
            .is_some_and(crate::types::TaskBudget::uses_budget_mode),
        best_of: task.best_of,
        metric: task.metric.clone(),
        team: task.team.clone(),
        context_from: task.context_from.clone().unwrap_or_default(),
        batch_siblings,
        scope: task.scope.clone().unwrap_or_default(),
        parent_task_id: task.parent.clone(),
        existing_task_id: task.id.as_ref().map(|id| crate::types::TaskId(id.clone())),
        env,
        env_forward: task.env_forward.clone(),
        idle_timeout_secs: task.idle_timeout,
        audit: task.audit.unwrap_or(false),
        audit_explicit: task.audit.is_some(),
        link_deps: task.worktree_link_deps.unwrap_or(true),
        ..Default::default()
    }
}

/// Persist the same route and output choices as a normal launch. Environment
/// values are deliberately stripped by dispatch_args_json.
pub(super) fn timeout_snapshot(
    store: &Arc<Store>,
    tasks: &[batch::BatchTask],
    index: usize,
    task_id: &str,
    repo_root: Option<&str>,
    auto_fallback: bool,
) -> anyhow::Result<String> {
    let siblings: Vec<_> = tasks.iter().enumerate()
        .filter_map(|(i, task)| (i != index).then_some(task))
        .collect();
    let mut args = task_to_run_args(&tasks[index], &siblings, true, store, None);
    args.repo_root = repo_root.map(str::to_owned);
    if auto_fallback || !args.cascade.is_empty() {
        args.coordinated_fallback = Some(crate::types::TaskId(task_id.into()));
    }
    let dir = std::path::Path::new(args.dir.as_deref().unwrap_or("."));
    args.dir = Some(std::path::absolute(dir)?.to_string_lossy().into_owned());
    args.dispatch_args_json()
}

/// Auto-scope result_file when sibling tasks share the same filename.
/// Appends `-{task_name}` before the extension to prevent parallel overwrites.
fn auto_scope_result_file(
    task: &batch::BatchTask,
    siblings: &[&batch::BatchTask],
) -> Option<String> {
    let result_file = task.result_file.as_deref()?;
    let has_collision = siblings
        .iter()
        .any(|s| s.result_file.as_deref() == Some(result_file));
    if !has_collision {
        return Some(result_file.to_string());
    }
    let task_name = task
        .name
        .as_deref()
        .or(task.id.as_deref())
        .unwrap_or("task");
    let scoped = scope_filename(result_file, task_name);
    aid_info!("[aid] Auto-scoped result_file: {result_file} → {scoped} (collision with sibling)");
    Some(scoped)
}

fn scope_filename(path: &str, suffix: &str) -> String {
    match path.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-{suffix}.{ext}"),
        None => format!("{path}-{suffix}"),
    }
}

/// Inline task env plus the shared dir. `env_forward` names travel separately
/// and are resolved at agent launch, so their values never enter a saved spec.
pub(super) fn merged_env(
    env: Option<&HashMap<String, String>>,
    shared_dir_path: Option<&str>,
) -> Option<HashMap<String, String>> {
    let mut merged = env.cloned().unwrap_or_default();
    if let Some(shared_dir_path) = shared_dir_path {
        merged.insert("AID_SHARED_DIR".to_string(), shared_dir_path.to_string());
    }
    (!merged.is_empty()).then_some(merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch_task(
        toml: &str,
    ) -> (
        tempfile::TempDir,
        crate::support::paths::AidHomeGuard,
        batch::BatchTask,
    ) {
        let home = tempfile::tempdir().expect("temporary aid home");
        let guard = crate::support::paths::AidHomeGuard::set(home.path());
        let task: batch::BatchTask = toml::from_str(toml).expect("valid batch task");
        (home, guard, task)
    }

    #[test]
    fn batch_env_forward_keeps_names_without_resolving_values() {
        let (_home, _guard, task) = batch_task(
            r#"
            agent = "grok"
            prompt = "say hi"
            env_forward = ["PATH"]
            "#,
        );
        let store = Arc::new(Store::open_memory().expect("in-memory store"));
        let args = task_to_run_args(&task, &[], false, &store, None);
        assert!(
            args.env
                .as_ref()
                .is_none_or(|env| !env.contains_key("PATH"))
        );
        assert_eq!(args.env_forward, Some(vec!["PATH".to_string()]));
    }

    #[test]
    fn batch_leaves_model_resolution_to_dispatch() {
        let (_home, _guard, task) = batch_task(
            r#"
            agent = "grok"
            prompt = "say hi"
            budget = "cheap"
            "#,
        );
        crate::config::agent::save_agent_default_model("grok", Some("pro")).expect("save config");
        let store = Arc::new(Store::open_memory().expect("in-memory store"));

        let args = task_to_run_args(&task, &[], false, &store, None);

        // Dispatch resolves sticky > catalog with the same resolver `aid run` uses.
        assert_eq!(args.model, None);
        assert_eq!(args.declared_budget, Some(crate::types::TaskBudget::Cheap));
        assert!(args.budget);
        assert_eq!(args.model_source, ModelSource::AidResolved);
    }

    #[test]
    fn batch_task_model_beats_configured_default() {
        let (_home, _guard, task) = batch_task(
            r#"
            agent = "grok"
            prompt = "say hi"
            budget = "cheap"
            model = "flash"
            "#,
        );
        crate::config::agent::save_agent_default_model("grok", Some("pro")).expect("save config");
        let store = Arc::new(Store::open_memory().expect("in-memory store"));

        let args = task_to_run_args(&task, &[], false, &store, None);

        assert_eq!(args.model.as_deref(), Some("flash"));
        assert_eq!(args.model_source, ModelSource::UserSupplied);
    }

    #[test]
    fn standard_and_premium_batch_leave_model_unset_without_config() {
        let _home = crate::support::test_env::TestHome::new();
        let store = Arc::new(Store::open_memory().expect("store"));
        for agent in ["codex", "agy"] {
            for budget in ["standard", "premium"] {
                let task = toml::from_str(&format!(
                    "agent = '{agent}'\nprompt = 'Refactor validation'\ndifficulty = 'moderate'\nbudget = '{budget}'",
                )).expect("batch task");
                let args = task_to_run_args(&task, &[], false, &store, None);
                assert_eq!(args.model, None);
                assert!(!args.budget);
            }
        }
    }
}

fn batch_siblings(siblings: &[&batch::BatchTask]) -> Vec<(String, String, String)> {
    siblings
        .iter()
        .map(|sibling| {
            (
                sibling
                    .name
                    .clone()
                    .or_else(|| sibling.id.clone())
                    .unwrap_or_else(|| "<unnamed>".to_string()),
                sibling.agent.clone(),
                sibling.prompt.clone(),
            )
        })
        .collect()
}

fn task_cascade(task: &batch::BatchTask) -> Vec<String> {
    task
        .fallback
        .as_deref()
        .map(|fallback| {
            fallback
                .split(',')
                .map(str::trim)
                .filter(|agent| !agent.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}
