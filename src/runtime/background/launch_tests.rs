// Worker launch preservation tests.
// Uses saved run arguments and isolated homes from the launch module.

use super::*;

#[test]
fn worker_launch_preservation_uses_resolved_prompt_with_raw_lifecycle_args() {
    let (home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
    let id = "t-launch-preservation";
    let resolved = "Resolved launch context\nCaller brief";
    store
        .insert_waiting_task(
            id,
            "codex",
            "Caller brief",
            Some(resolved),
            None,
            None,
            None,
            None,
            None,
            false,
            false,
        )
        .unwrap();
    store
        .update_task_dispatch_args(id, &RunArgs::default().dispatch_args_json().unwrap())
        .unwrap();
    let spec = serde_json::from_value(serde_json::json!({
        "task_id": id, "worker_pid": null, "agent_name": "codex", "prompt": "Stale spec",
        "dir": home.path().to_str(), "output": null, "model": null, "verify": null,
        "retry": 0, "group": null, "interactive": false,
    }))
    .unwrap();
    let args = RunArgs::for_worker(&store, &spec).unwrap();
    let agent = capture_agent();
    let isolated =
        agent::home_isolation::IsolatedHomeGuard::create_from_home(Some(home.path()), Some(id))
            .unwrap();
    let (command, _) = prepare_launch(&store, &spec, &args, &agent, &isolated).unwrap();
    assert_eq!(args.prompt, "Caller brief");
    assert_eq!(command.get_args().last().unwrap(), resolved);
}
fn capture_agent() -> agent::custom::CustomAgent {
    agent::custom::CustomAgent {
        config: agent::custom::parse_config(concat!(
            "[agent]\nid = \"capture\"\ndisplay_name = \"Capture\"\n",
            "command = \"/bin/echo\"\nprompt_mode = \"arg\"\n"
        ))
        .unwrap(),
    }
}

#[test]
fn fix_round_one_read_only_launch_stages_explicit_report_and_output_separately() {
    let temp = crate::support::test_env::TestHome::new();
    let spec: BackgroundRunSpec = serde_json::from_value(serde_json::json!({
        "task_id": "t-routing", "agent_name": "codex", "prompt": "audit",
        "dir": null, "output": null, "verify": null, "retry": 0, "group": null
    }))
    .unwrap();
    let staging = agent::scratch::create_temp_dir(temp.path()).unwrap();
    let args = RunArgs {
        agent_name: "codex".into(),
        read_only: true,
        artifact_staging: Some(staging.display().to_string()),
        output: Some("/outside/final.txt".into()),
        result_file: Some("reports/explicit.md".into()),
        ..Default::default()
    };
    let opts = run_opts(&spec, &args, crate::types::AgentKind::Codex, true);
    let task = std::path::Path::new(args.artifact_staging.as_ref().unwrap());
    assert_eq!(
        opts.result_file.as_deref(),
        task.join("agent-result.md").to_str()
    );
    assert_eq!(
        opts.output.as_deref(),
        task.join("agent-output.txt").to_str()
    );
    assert_eq!(args.result_file.as_deref(), Some("reports/explicit.md"));
    assert_eq!(args.output.as_deref(), Some("/outside/final.txt"));
}

#[test]
fn agy_post_wait_resolution_refreshes_saved_launch_pin() {
    use crate::types::AgentKind;
    let home = crate::support::test_env::TestHome::new();
    let _cache = crate::routing::quota::live::CacheDirGuard::set(home.path());
    let _models = agent::model_validation::MockServedModelsGuard::set(
        AgentKind::Antigravity,
        Some(vec![
            "gemini-4-argon-medium".into(),
            "claude-opus-5-5-medium".into(),
        ]),
    );
    let store = Store::open_memory().expect("store");
    let mut task = crate::cost::test_support::task(AgentKind::Antigravity, 0, None);
    task.requested_model = Some("gemini-4-argon-medium".into());
    store.insert_task(&task).expect("task");
    let mut args = RunArgs {
        agent_name: "agy".into(),
        model: task.requested_model.clone(),
        model_source: agent::model_validation::ModelSource::AidResolved,
        ..Default::default()
    };
    crate::routing::rate_limit::mark_untrusted_for_model(
        &task.agent,
        None,
        args.model.as_deref(),
        "Individual quota reached. Resets in 36h.",
    );
    refresh_family_route(
        &store,
        task.id.as_str(),
        &mut args,
        agent::get_agent(task.agent).as_ref(),
    )
    .expect("post wait route");
    assert_eq!(args.model.as_deref(), Some("claude-opus-5-5-medium"));
    let saved = store
        .get_task(task.id.as_str())
        .expect("get")
        .expect("task");
    assert_eq!(saved.requested_model, args.model);
    let saved_args = RunArgs::from_dispatch_args_json(
        &store
            .get_task_dispatch_args(task.id.as_str())
            .expect("get args")
            .expect("args"),
    )
    .expect("decode");
    assert_eq!(saved_args.model, args.model);
}

#[test]
fn agy_budget_worker_keeps_continuation_pin_and_excludes_refused_pool() {
    use crate::types::AgentKind;
    let home = crate::support::test_env::TestHome::new();
    let _cache = crate::routing::quota::live::CacheDirGuard::set(home.path());
    let _models = agent::model_validation::MockServedModelsGuard::set(
        AgentKind::Antigravity,
        Some(vec![
            "gemini-4-argon-medium".into(),
            "claude-opus-5-5-medium".into(),
            "gemini-3.8-flash-medium".into(),
        ]),
    );
    let store = Store::open_memory().expect("store");
    let mut parent = crate::cost::test_support::task(AgentKind::Antigravity, 0, None);
    parent.requested_model = Some("gemini-4-argon-medium".into());
    store.insert_task(&parent).expect("parent");
    let mut args = RunArgs {
        agent_name: "agy".into(),
        budget: true,
        quota_continuation_of: parent.requested_model.clone(),
        model: Some("claude-opus-5-5-medium".into()),
        model_source: agent::model_validation::ModelSource::AidResolved,
        parent_task_id: Some(parent.id.to_string()),
        ..Default::default()
    };
    let agent = agent::get_agent(AgentKind::Antigravity);
    refresh_family_route(&store, "unused", &mut args, agent.as_ref()).expect("retained pin");
    assert_eq!(args.model.as_deref(), Some("claude-opus-5-5-medium"));
    args.quota_continuation_of = None;
    args.model = parent.requested_model.clone();
    args.budget = false;
    refresh_family_route(&store, "unused", &mut args, agent.as_ref()).expect("ordinary retry");
    assert_eq!(args.model, parent.requested_model);
    args.quota_continuation_of = parent.requested_model.clone();
    args.model = Some("gemini-4-argon-high".into());
    assert!(refresh_family_route(&store, "unused", &mut args, agent.as_ref()).is_err());
}

#[test]
fn agy_worker_selfheal_launches_same_pool_replacement() {
    same_pool_worker_replacement(true);
}

#[test]
fn agy_worker_replaced_retry_launches_same_pool_replacement() {
    same_pool_worker_replacement(false);
}

fn same_pool_worker_replacement(selfheal: bool) {
    use crate::types::AgentKind;
    let home = crate::support::test_env::TestHome::new();
    let _cache = crate::routing::quota::live::CacheDirGuard::set(home.path());
    let _models = agent::model_validation::MockServedModelsGuard::set(
        AgentKind::Antigravity,
        Some(vec!["gpt-oss-120b-medium".into()]),
    );
    let store = Store::open_memory().expect("store");
    let mut parent = crate::cost::test_support::task(AgentKind::Antigravity, 0, None);
    parent.requested_model = Some("claude-opus-5-5-medium".into());
    store.insert_task(&parent).expect("parent");
    let args = RunArgs {
        agent_name: "agy".into(),
        model: Some("gpt-oss-120b-medium".into()),
        model_source: agent::model_validation::ModelSource::AidResolved,
        parent_task_id: Some(parent.id.to_string()),
        force_default_model: selfheal,
        ..Default::default()
    };
    let mut saved = RunArgs::from_dispatch_args_json(&args.dispatch_args_json().expect("encode"))
        .expect("decode");
    refresh_family_route(
        &store,
        "unused",
        &mut saved,
        agent::get_agent(parent.agent).as_ref(),
    )
    .expect("same pool replacement launches");
    assert_eq!(saved.model, args.model);
}

#[test]
fn agy_worker_continuation_reselects_after_wait_until_no_pool_remains() {
    use crate::types::AgentKind;
    let home = crate::support::test_env::TestHome::new();
    let _cache = crate::routing::quota::live::CacheDirGuard::set(home.path());
    let _models = agent::model_validation::MockServedModelsGuard::set(
        AgentKind::Antigravity,
        Some(vec![
            "gemini-4-argon-medium".into(),
            "claude-opus-5-5-medium".into(),
            "gemini-3.8-flash-medium".into(),
        ]),
    );
    let store = Store::open_memory().expect("store");
    let task = crate::cost::test_support::task(AgentKind::Antigravity, 0, None);
    store.insert_task(&task).expect("task");
    let args = RunArgs {
        agent_name: "agy".into(),
        model: Some("claude-opus-5-5-medium".into()),
        quota_continuation_of: Some("gemini-4-argon-medium".into()),
        model_source: agent::model_validation::ModelSource::AidResolved,
        budget: true,
        ..Default::default()
    };
    let mut args = args;
    for model in ["claude-opus-5-5-medium", "gemini-3.8-flash-medium"] {
        crate::routing::rate_limit::mark_untrusted_for_model(
            &task.agent,
            None,
            Some(model),
            "Individual quota reached. Resets in 36h.",
        );
        let result = refresh_family_route(
            &store,
            task.id.as_str(),
            &mut args,
            agent::get_agent(task.agent).as_ref(),
        );
        if model.contains("opus") {
            result.expect("third pool remains");
            assert_eq!(args.model.as_deref(), Some("gemini-3.8-flash-medium"));
        } else {
            assert!(
                result
                    .expect_err("all pools excluded")
                    .to_string()
                    .contains("no unspent model family")
            );
        }
    }
}

#[test]
fn audit_launch_keeps_the_composed_codex_instructions_without_adding_a_noop_reply() {
    let _home = crate::support::test_env::TestHome::new();
    let spec = BackgroundRunSpec { task_id: "t-audit-launch".into(), ..Default::default() };
    let brief = "Read-only audit of README.md. Report findings. Do not edit files.";
    let args = RunArgs { prompt: brief.into(), result_file: Some("result.md".into()), ..Default::default() };
    let opts = run_opts(&spec, &args, crate::types::AgentKind::Codex, true);
    let report = format!("{brief}\nStart the Markdown report with `## Findings`.");
    let command = build_launch_command(&agent::codex::CodexAgent, &report, &opts, false, vec![]).unwrap();
    let argv = crate::support::test_command::args(&command);
    let text = argv.iter().find(|arg| arg.contains(brief)).unwrap();
    assert_eq!(text, &report);
    assert!(!opts.read_only, "prompt intent must not change sandbox policy");
}
