// Dependency scheduling phases and final result assembly.
// Deps: parent DependencyRun and batch dispatch helpers.
use super::*;
use crate::types::TaskStatus;
use super::super::super::{
    batch_types::CompletedTask,
    batch_validate::{failed_dependency, record_skipped_task},
};

impl DependencyRun<'_> {
    pub(super) async fn schedule(&mut self) -> Result<()> {
        while self.outcomes.iter().any(Option::is_none) {
            let progressed = self.dispatch_ready().await?;
            if !self.active.is_empty() {
                self.poll_completed().await?;
            } else if !progressed {
                break;
            }
        }
        Ok(())
    }

    fn record_dependency_skips(&mut self) -> Result<bool> {
        let mut progressed = false;
        for (i, outcome) in self.outcomes.iter().enumerate() {
            if !self.started[i] && *outcome == Some(BatchTaskOutcome::Skipped) {
                let dep = failed_dependency(i, self.dependencies, &self.outcomes)
                    .ok_or_else(|| anyhow::anyhow!("missing failed dependency for task {i}"))?;
                record_skipped_task(&self.store, self.tasks, i, dep, &self.waiting_ids[i])?;
                self.started[i] = true;
                progressed = true;
            }
        }
        Ok(progressed)
    }

    async fn dispatch_ready(&mut self) -> Result<bool> {
        let ready = find_ready_tasks(
            self.tasks, self.dependencies, &self.started, &mut self.outcomes, &self.triggered,
        );
        let mut progressed = self.record_dependency_skips()?;
        self.wait_tracker.observe_ready(&ready, chrono::Local::now());
        progressed |= self.expire_waiting()?;
        let limit = effective_max_active(
            &self.store, self.tasks, &ready, &self.active, self.max_concurrent,
        )?;
        while self.active.len() < limit {
            let Some(index) = self.fallback_queue.pop_front() else { break };
            self.complete(CompletedTask {
                index, task_id: self.waiting_ids[index].clone(), outcome: BatchTaskOutcome::Failed,
            }).await?;
            progressed = true;
        }
        let mut group = Vec::new();
        for index in ready {
            if group.len() + self.active.len() >= limit {
                break;
            }
            if self.started[index] {
                continue;
            }
            let waiter = self.store.get_task(&self.waiting_ids[index])?;
            if waiter.is_some_and(|t| t.status == TaskStatus::Stopped) {
                self.started[index] = true;
                self.outcomes[index] = Some(BatchTaskOutcome::Skipped);
                progressed = true;
            } else {
                group.push(index);
            }
        }
        if !group.is_empty() {
            self.dispatch_group(&group).await?;
            progressed = true;
        }
        Ok(progressed)
    }

    async fn dispatch_group(&mut self, dispatch_group: &[usize]) -> Result<()> {
        for dispatch in dispatch_level_with_ids(
            self.store.clone(),
            self.tasks,
            dispatch_group,
            &self.waiting_ids,
            self.shared_dir_path,
            self.repo_root,
        )
        .await?
        {
            self.started[dispatch.index] = true;
            self.wait_tracker.clear(dispatch.index);
            match dispatch.task_id {
                Some(task_id) => {
                    self.task_ids.push(task_id.clone());
                    self.active.push((dispatch.index, task_id));
                }
                None => {
                    let id = &self.waiting_ids[dispatch.index];
                    let stopped = self.store.get_task(id)?.is_some_and(|t| t.status == TaskStatus::Stopped);
                    if stopped {
                        self.outcomes[dispatch.index] = Some(BatchTaskOutcome::Skipped);
                    } else {
                        crate::task::lifecycle::mark_skipped(&self.store, id)?;
                        self.set_outcome(dispatch.index, BatchTaskOutcome::Failed);
                    }
                }
            }
        }
        Ok(())
    }
    fn expire_waiting(&mut self) -> Result<bool> {
        let expired = self.wait_tracker.fail_expired(
            &self.store,
            &self.waiting_ids,
            &self.started,
            chrono::Local::now(),
            |index| super::super::super::batch_args::timeout_snapshot(
                &self.store, self.tasks, index, &self.waiting_ids[index], self.repo_root, self.auto_fallback,
            ),
        )?;
        for &task_idx in &expired {
            let timeout_task_id = &self.waiting_ids[task_idx];
            aid_progress!("[batch] {} TIMEOUT", timeout_task_id);
            self.started[task_idx] = true;
            if self.auto_fallback || self.tasks[task_idx].fallback.is_some() {
                // An expired waiter did not occupy a slot. Its fallback must acquire one.
                self.fallback_queue.push_back(task_idx);
            } else {
                self.set_outcome(task_idx, BatchTaskOutcome::Failed);
            }
        }
        Ok(!expired.is_empty())
    }
    async fn poll_completed(&mut self) -> Result<()> {
        let completed_tasks = reconcile_and_poll_completed_tasks(&self.store, &mut self.active)?;
        if completed_tasks.is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            return Ok(());
        }
        for completed in completed_tasks {
            self.complete(completed).await?;
        }
        Ok(())
    }
    async fn complete(
        &mut self,
        completed: CompletedTask,
    ) -> Result<()> {
        aid_progress!(
            "[batch] {} {}",
            completed.task_id,
            completion_progress_label(self.store.as_ref(), &completed.task_id, completed.outcome)?
        );
        if let Some(retry_task_id) = maybe_dispatch_auto_fallback(
            self.store.clone(),
            self.tasks,
            completed.index,
            &completed.task_id,
            completed.outcome,
            self.auto_fallback,
            &mut self.retried,
            self.shared_dir_path,
            self.repo_root,
        )
        .await?
        {
            self.task_ids.push(retry_task_id.clone());
            self.active.push((completed.index, retry_task_id));
            return Ok(());
        }
        self.set_outcome(completed.index, completed.outcome);
        Ok(())
    }

    fn set_outcome(&mut self, index: usize, outcome: BatchTaskOutcome) {
        self.outcomes[index] = Some(outcome);
        trigger_conditional(
            outcome,
            index,
            &mut self.triggered,
            &self.success_targets,
            &self.failure_targets,
        );
    }
    pub(super) fn finish(self) -> Result<BatchDispatchResult> {
        // Mark any remaining waiting tasks as skipped (deps never resolved)
        for (i, outcome) in self.outcomes.iter().enumerate() {
            if outcome.is_none() {
                let _ =
                    crate::task::lifecycle::mark_skipped(self.store.as_ref(), &self.waiting_ids[i]);
            }
        }
        // Only add retry/fallback IDs that aren't already in waiting_ids.
        // Dispatch reuses waiting_ids via existing_task_id, so task_ids often
        // contains duplicates — including them caused 2× cost reporting (#97).
        let waiting_set: std::collections::HashSet<String> =
            self.waiting_ids.iter().cloned().collect();
        let mut all_ids = self.waiting_ids;
        all_ids.extend(
            self.task_ids
                .into_iter()
                .filter(|id| !waiting_set.contains(id)),
        );
        Ok(BatchDispatchResult {
            task_ids: all_ids,
            outcomes: self
                .outcomes
                .into_iter()
                .map(|outcome| outcome.unwrap_or(BatchTaskOutcome::Skipped))
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_round_expired_waiter_respects_the_full_concurrency_limit() {
        let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
        let tasks = [
            batch::BatchTask { agent: "codex".into(), ..Default::default() },
            batch::BatchTask {
                agent: "codex".into(),
                fallback: Some("lifecycle-unavailable".into()),
                max_wait_mins: Some(1),
                ..Default::default()
            },
        ];
        let deps = [vec![], vec![]];
        let mut run = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
        run.started[0] = true;
        run.active.push((0, run.waiting_ids[0].clone()));
        run.wait_tracker.observe_ready(&[1], chrono::Local::now() - chrono::Duration::minutes(2));
        run.expire_waiting().unwrap();
        assert_eq!(run.active.len(), 1);
        assert_eq!(run.outcomes[1], None);
        assert_eq!(store.get_task(&run.waiting_ids[1]).unwrap().unwrap().status, TaskStatus::Failed);
        assert_eq!(run.fallback_queue.front(), Some(&1));
    }

    #[tokio::test]
    async fn lifecycle_round_released_slot_drains_fallback_queue_once() {
        let (_home, store) = crate::support::test_env::TestHome::with_dirs().shared_store();
        let tasks = [batch::BatchTask {
            agent: "codex".into(),
            // An exhausted cascade makes the original timeout the final outcome.
            fallback: Some("codex".into()),
            max_wait_mins: Some(1),
            ..Default::default()
        }];
        let deps = [vec![]];
        let mut run = DependencyRun::new(store.clone(), &tasks, &deps, Some(1), false, None, None).unwrap();
        run.wait_tracker.observe_ready(&[0], chrono::Local::now() - chrono::Duration::minutes(2));
        run.schedule().await.unwrap();
        assert!(run.fallback_queue.is_empty());
        assert_eq!(run.outcomes, [Some(BatchTaskOutcome::Failed)]);
        assert_eq!(store.list_tasks(crate::types::TaskFilter::All).unwrap().len(), 1);
    }

    #[test]
    fn recovery_round_interrupted_waiter_restores_fallback_after_reopening_database() {
        let home = crate::support::test_env::TestHome::with_dirs();
        let db = home.path().join("aid.db");
        let tasks = [batch::BatchTask {
            agent: "codex".into(),
            prompt: "Inspect the checkout".into(),
            group: Some("wg-recover".into()),
            dir: Some(home.path().display().to_string()),
            fallback: Some("grok,claude".into()),
            max_wait_mins: Some(1),
            env: Some([("FIXTURE_ENV".into(), "inline-value".into())].into()),
            env_forward: Some(vec!["PATH".into()]),
            ..Default::default()
        }];
        let deps = [vec![]];
        let store = Arc::new(Store::open(&db).unwrap());
        let mut run = DependencyRun::new(store, &tasks, &deps, Some(1), false, None, None).unwrap();
        run.wait_tracker.observe_ready(&[0], chrono::Local::now() - chrono::Duration::minutes(2));
        run.expire_waiting().unwrap();
        let id = run.waiting_ids[0].clone();
        drop(run);
        let store = Store::open(&db).unwrap();
        let task = store.get_task(&id).unwrap().unwrap();
        let retry = crate::cmd::batch::batch_retry::retry_task_to_run_args;
        let args = retry(&store, &task, "wg-recover", None).unwrap();
        assert_eq!(args.agent_name, "grok");
        assert_eq!(args.cascade, ["claude"]);
        assert_eq!(args.env_forward, tasks[0].env_forward);
        assert!(!store.get_task_dispatch_args(&id).unwrap().unwrap().contains("inline-value"));
        assert_eq!(retry(&store, &task, "wg-recover", Some("agy")).unwrap().agent_name, "agy");
    }
}
