// Narrow queue reads for stale-task cleanup and worker admission.
// Uses the same status sets and RFC3339 parser as the full task listing.

use super::{Store, TaskStatus};
use crate::store::schema::parse_dt;
use anyhow::Result;
use chrono::{DateTime, Local};
use rusqlite::params;

pub(super) const WORKER_STATUSES: [TaskStatus; 3] = [
    TaskStatus::Running,
    TaskStatus::AwaitingInput,
    TaskStatus::Stalled,
];

pub(crate) struct QueueEntry {
    pub(crate) id: String,
    pub(crate) workgroup_id: Option<String>,
    pub(crate) elapsed_secs: i64,
}

impl Store {
    pub(crate) fn running_task_count(&self) -> Result<usize> {
        let conn = self.db();
        let mut statement = conn.prepare_cached(
            "SELECT COUNT(*) FROM tasks WHERE status IN (?1, ?2, ?3)",
        )?;
        let statuses = WORKER_STATUSES.map(|status| status.as_str());
        Ok(statement.query_row(statuses, |row| row.get(0))?)
    }

    pub(crate) fn group_has_active_worker_or_pending(&self, group_id: &str) -> Result<bool> {
        let conn = self.db();
        let mut statement = conn.prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM tasks WHERE workgroup_id = ?1 AND status IN (?2, ?3, ?4, ?5))",
        )?;
        let [running, awaiting, stalled] = WORKER_STATUSES.map(|status| status.as_str());
        Ok(statement.query_row(
            params![group_id, TaskStatus::Pending.as_str(), running, awaiting, stalled],
            |row| row.get(0),
        )?)
    }

    pub(crate) fn stale_queue_entries(
        &self,
        status: TaskStatus,
        now: DateTime<Local>,
        min_age_secs: i64,
    ) -> Result<Vec<QueueEntry>> {
        let conn = self.db();
        let mut statement = conn.prepare_cached(
            "SELECT id, created_at, workgroup_id FROM tasks WHERE status = ?1 ORDER BY created_at DESC",
        )?;
        let mut rows = statement.query([status.as_str()])?;
        let mut stale = Vec::new();
        while let Some(row) = rows.next()? {
            // Mixed RFC3339 offsets make a lexical timestamp cutoff unsafe.
            let created_at = parse_dt(row.get_ref(1)?.as_str()?);
            let elapsed_secs = (now - created_at).num_seconds();
            if elapsed_secs >= min_age_secs {
                stale.push(QueueEntry {
                    id: row.get(0)?,
                    workgroup_id: row.get(2)?,
                    elapsed_secs,
                });
            }
        }
        Ok(stale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Task, TaskFilter, TaskId};

    #[test]
    fn queue_poll_worker_counts_and_group_blockers_cover_every_status() {
        let store = Store::open_memory().unwrap();
        for status in TaskStatus::ALL {
            let group = status.as_str();
            let mut task = Task::test_fixture(TaskId(format!("t-{group}")), status);
            task.workgroup_id = Some(group.into());
            store.insert_task(&task).unwrap();
            let blocks = matches!(
                status,
                TaskStatus::Pending | TaskStatus::Running | TaskStatus::AwaitingInput | TaskStatus::Stalled
            );
            assert_eq!(store.group_has_active_worker_or_pending(group).unwrap(), blocks);
            let listed = store.list_tasks(TaskFilter::Running).unwrap();
            assert_eq!(store.running_task_count().unwrap(), listed.len());
        }
        assert_eq!(store.running_task_count().unwrap(), 3);
        assert!(!store.group_has_active_worker_or_pending("missing").unwrap());
    }

    #[test]
    fn queue_poll_uses_elapsed_seconds_across_time_zones() {
        let store = Store::open_memory().unwrap();
        let now = DateTime::parse_from_rfc3339("2026-04-02T00:10:00Z").unwrap().with_timezone(&Local);
        for (id, timestamp) in [
            ("boundary", "2026-04-02T07:00:00+07:00"),
            ("older", "2026-04-01T23:59:59Z"),
            ("fresh", "2026-04-01T17:00:00.001-07:00"),
        ] {
            store.db().execute(
                "INSERT INTO tasks (id, agent, prompt, status, created_at)
                 VALUES (?1,'codex','','waiting',?2)",
                params![id, timestamp],
            ).unwrap();
        }
        let stale = store.stale_queue_entries(TaskStatus::Waiting, now, 600).unwrap();
        assert_eq!(stale.len(), 2);
        assert_eq!((stale[0].id.as_str(), stale[0].elapsed_secs), ("boundary", 600));
        assert_eq!((stale[1].id.as_str(), stale[1].elapsed_secs), ("older", 601));
        let older = store.stale_queue_entries(TaskStatus::Waiting, now, 601).unwrap();
        assert_eq!(older.len(), 1);
        assert_eq!(older[0].id, "older");
    }
}
