// Batch scheduling regressions with real waiting rows and isolated agent fixtures.
// Exercises the scheduler's ready queue, terminal outcomes and dependency propagation.
use super::*;
use crate::types::TaskStatus;

fn task(name: &str) -> batch::BatchTask {
    batch::BatchTask {
        name: Some(name.into()),
        prompt: format!("Inspect task {name}"),
        agent: "missing-lifecycle-agent".into(),
        group: Some("wg-lifecycle".into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn lifecycle_round_failed_dependency_settles_its_original_waiter_once() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
    let tasks = [task("first"), task("dependent")];
    let deps = [vec![], vec![0]];
    let mut run = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
    run.started[0] = true;
    run.outcomes[0] = Some(BatchTaskOutcome::Failed);
    store.update_task_status(&run.waiting_ids[0], TaskStatus::Failed).unwrap();
    run.schedule().await.unwrap();
    let result = run.finish().unwrap();
    assert_eq!(result.outcomes[1], BatchTaskOutcome::Skipped);
    let dependent = store.get_task(&result.task_ids[1]).unwrap().unwrap();
    assert_eq!(dependent.status, TaskStatus::Skipped);
    assert_eq!(store.list_tasks_by_group("wg-lifecycle").unwrap().len(), 2);
}

#[tokio::test]
async fn lifecycle_round_launch_error_does_not_skip_next_slot_or_failure_hook() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
    let mut tasks = [task("first"), task("independent"), task("handler")];
    tasks[0].on_fail = Some("handler".into());
    tasks[2].conditional = true;
    let result = dispatch_sequential(store, &tasks, false, None, None).await.unwrap();
    assert_eq!(result.outcomes, vec![BatchTaskOutcome::Failed; 3]);
}

#[tokio::test]
async fn lifecycle_round_stopped_waiter_stays_skipped() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
    let tasks = [task("stopped")];
    let deps = [vec![]];
    let mut run = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
    store.update_task_status(&run.waiting_ids[0], TaskStatus::Stopped).unwrap();
    run.schedule().await.unwrap();
    let result = run.finish().unwrap();
    assert_eq!(result.outcomes, vec![BatchTaskOutcome::Skipped]);
    assert_eq!(store.get_task(&result.task_ids[0]).unwrap().unwrap().status, TaskStatus::Stopped);
}

#[test]
fn lifecycle_round_reused_batch_id_cannot_claim_another_waiter() {
    let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
    let mut tasks = [task("first")];
    tasks[0].id = Some("t-existing".into());
    let deps = [vec![]];
    let first = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
    let second = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
    assert_ne!(first.waiting_ids, second.waiting_ids);
    assert_eq!(store.list_tasks_by_group("wg-lifecycle").unwrap().len(), 2);
}

#[tokio::test]
async fn recovery_round_live_coordinator_excludes_same_group_retry_only() {
    let home = crate::support::test_env::TestHome::with_dirs();
    let store = Arc::new(Store::open(&home.path().join("aid.db")).unwrap());
    let tasks = [task("reserved")];
    let deps = [vec![]];
    let run = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
    let retry = crate::cmd::batch::retry_failed;
    retry(store.clone(), "wg-other", None, false).await.unwrap();
    let result = retry(store.clone(), "wg-lifecycle", None, false).await;
    assert!(result.is_err(), "active coordinator must exclude a competing retry");
    drop(run);
    retry(store, "wg-lifecycle", None, false).await.unwrap();
}

#[tokio::test]
async fn recovery_round_busy_retry_cannot_start_a_second_child() {
    let home = crate::support::test_env::TestHome::with_dirs();
    let store = Arc::new(Store::open(&home.path().join("aid.db")).unwrap());
    let dir = home.path().join("batch-locks");
    std::fs::create_dir_all(&dir).unwrap();
    let lease = std::fs::File::create(dir.join("wg-lifecycle.lock")).unwrap();
    lease.try_lock().unwrap();
    let retry = crate::cmd::batch::retry_failed;
    let result = retry(store.clone(), "wg-lifecycle", None, false).await;
    assert!(result.is_err(), "a second retry passed selection while a retry was in progress");
    drop(lease);
    retry(store, "wg-lifecycle", None, false).await.unwrap();
}
