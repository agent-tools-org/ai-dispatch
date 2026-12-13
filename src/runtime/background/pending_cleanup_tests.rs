// pending cleanup tests.
// Uses the shared test fixtures and imports from the parent test module.

use super::*;

#[test]
fn marks_stale_pending_tasks_failed() {
    let (_temp, store) = crate::support::test_env::TestHome::with_dirs().store();
    let mut task = make_task("t-aa01", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(601);
    store.insert_task(&task).unwrap();

    let cleaned = check_zombie_tasks_with(&store, |_| true).unwrap();

    assert_eq!(cleaned, vec!["t-aa01".to_string()]);
    assert_eq!(
        store.get_task("t-aa01").unwrap().unwrap().status,
        TaskStatus::Failed
    );
    assert_eq!(
        store
            .get_task("t-aa01")
            .unwrap()
            .unwrap()
            .pending_reason
            .as_deref(),
        Some(PendingReason::Unknown.as_str())
    );
    let events = store.get_events("t-aa01").unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_kind, EventKind::Error);
    assert!(
        events[0]
            .detail
            .contains("Task timed out in pending state after 601s (reason: unknown)")
    );
}

#[test]
fn stale_pending_timeout_uses_rate_limited_reason() {
    let (_temp, store) = crate::support::test_env::TestHome::with_dirs().store();
    let mut task = make_task("t-aa04", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(601);
    store.insert_task(&task).unwrap();
    crate::routing::rate_limit::mark_rate_limited(
        &AgentKind::Codex,
        None,
        &format!(
            "You've hit your usage limit. try again at {}.",
            crate::routing::rate_limit::test_future_recovery_time()
        ),
    );

    let changed = fail_stale_pending_task(&store, &task, Local::now(), 601).unwrap();

    assert!(changed);
    let failed_task = store.get_task("t-aa04").unwrap().unwrap();
    assert_eq!(
        failed_task.pending_reason.as_deref(),
        Some(PendingReason::RateLimited.as_str())
    );
    let events = store.get_events("t-aa04").unwrap();
    assert_eq!(
        events[0].detail,
        "Task timed out in pending state after 601s (reason: rate_limited)"
    );
}

#[test]
fn stale_pending_timeout_uses_worker_capacity_reason() {
    let (_temp, store) = crate::support::test_env::TestHome::with_dirs().store();
    let mut task = make_task("t-aa05", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(601);
    store.insert_task(&task).unwrap();
    for i in 0..super::MAX_WORKERS {
        store
            .insert_task(&make_task(&format!("t-cap{i:03}"), TaskStatus::Running))
            .unwrap();
    }

    let changed = fail_stale_pending_task(&store, &task, Local::now(), 601).unwrap();

    assert!(changed);
    assert_eq!(
        store
            .get_task("t-aa05")
            .unwrap()
            .unwrap()
            .pending_reason
            .as_deref(),
        Some(PendingReason::WorkerCapacity.as_str())
    );
}

#[test]
fn stale_pending_timeout_uses_agent_starting_reason_when_agent_pid_exists() {
    let (_temp, store) = crate::support::test_env::TestHome::with_dirs().store();
    let mut task = make_task("t-a11e", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(601);
    store.insert_task(&task).unwrap();
    save_spec(&BackgroundRunSpec {
        agent_pid: Some(12345),
        agent_started: None,
        ..make_spec("t-a11e")
    })
    .unwrap();

    let changed = fail_stale_pending_task(&store, &task, Local::now(), 601).unwrap();

    assert!(changed);
    assert_eq!(
        store
            .get_task("t-a11e")
            .unwrap()
            .unwrap()
            .pending_reason
            .as_deref(),
        Some(PendingReason::AgentStarting.as_str())
    );
}

#[test]
fn keeps_recent_pending_tasks_pending() {
    let store = Store::open_memory().unwrap();
    let mut task = make_task("t-aa02", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(599);
    store.insert_task(&task).unwrap();

    let cleaned = cleanup_stale_pending_tasks(&store).unwrap();

    assert!(cleaned.is_empty());
    assert_eq!(
        store.get_task("t-aa02").unwrap().unwrap().status,
        TaskStatus::Pending
    );
    assert!(store.get_events("t-aa02").unwrap().is_empty());
}

#[test]
fn stale_pending_timeout_skips_tasks_that_already_moved_out_of_pending() {
    let (_temp, store) = crate::support::test_env::TestHome::new().store();
    let mut task = make_task("t-aa03", TaskStatus::Pending);
    task.created_at = Local::now() - Duration::seconds(601);
    store.insert_task(&task).unwrap();
    store
        .update_task_status("t-aa03", TaskStatus::Running)
        .unwrap();

    let changed = fail_stale_pending_task(&store, &task, Local::now(), 601).unwrap();

    assert!(!changed);
    assert_eq!(
        store.get_task("t-aa03").unwrap().unwrap().status,
        TaskStatus::Running
    );
    assert!(store.get_events("t-aa03").unwrap().is_empty());
}

#[test]
fn queue_poll_ignores_unrelated_prompt_payloads() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().store();
    let mut waiting = make_task("t-old", TaskStatus::Waiting);
    waiting.created_at = Local::now() - Duration::hours(2);
    waiting.workgroup_id = Some("g-busy".into());
    store.insert_task(&waiting).unwrap();
    let mut running = make_task("t-worker", TaskStatus::Running);
    running.workgroup_id = waiting.workgroup_id.clone();
    store.insert_task(&running).unwrap();
    store.insert_task(&make_task("t-new", TaskStatus::Pending)).unwrap();

    // A non-text sentinel detects accidental Task decoding without a timing threshold.
    store.db().execute("UPDATE tasks SET resolved_prompt = x'80'", []).unwrap();
    assert!(cleanup_stale_pending_tasks(&store).unwrap().is_empty());
    assert!(waiting::cleanup_stale_waiting_tasks(&store, 60).unwrap().is_empty());
    check_worker_capacity(&store).unwrap();
    let workers = store.reaper_workers().unwrap();
    assert_eq!(workers.len(), 1);
    assert_eq!(workers[0].prompt, running.prompt);
    assert!(workers[0].resolved_prompt.is_none());
    assert!(check_zombie_tasks_with(&store, |_| true).unwrap().is_empty());
}

#[test]
fn queue_poll_large_group() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().store();
    let now = Local::now();
    let payload = "x".repeat(8192);
    let old = (now - Duration::hours(2)).to_rfc3339();
    store.db().execute(
        "WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i + 1 FROM seq WHERE i < 1024)
         INSERT INTO tasks (id, agent, prompt, resolved_prompt, status, created_at, workgroup_id)
         SELECT 't-q' || i, 'codex', 'test', ?1,
           CASE WHEN i <= 512 THEN 'waiting' WHEN i <= 544 THEN 'pending'
                WHEN i <= 560 THEN 'running' ELSE 'done' END,
           CASE WHEN i <= 256 THEN ?2 ELSE ?3 END, 'g-large' FROM seq",
        rusqlite::params![payload, old, now.to_rfc3339()],
    ).unwrap();

    let pending = median_poll_time(|| {
        assert!(cleanup_stale_pending_tasks(&store).unwrap().is_empty());
    });
    let waiting = median_poll_time(|| {
        assert!(waiting::cleanup_stale_waiting_tasks(&store, 60).unwrap().is_empty());
    });
    let capacity = median_poll_time(|| check_worker_capacity(&store).unwrap());
    eprintln!("queue_poll median_us pending={pending} waiting={waiting} capacity={capacity}");
    assert_eq!(store.get_task("t-q1").unwrap().unwrap().status, TaskStatus::Waiting);
}

fn median_poll_time(mut poll: impl FnMut()) -> u128 {
    poll();
    let mut samples = [0; 11];
    for sample in &mut samples {
        let start = std::time::Instant::now();
        poll();
        *sample = start.elapsed().as_micros();
    }
    samples.sort_unstable();
    samples[samples.len() / 2]
}
