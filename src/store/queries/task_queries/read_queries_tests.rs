// Regression tests for SQL task filtering, ordering, payload projection, and limits.
// Compares narrow reads against the original list-and-retain behavior on tied timestamps.

use super::*;

fn seed(store: &Store) {
    let conn = store.db();
    for i in 0..160 {
        conn.execute(
            "INSERT INTO tasks (id, agent, prompt, resolved_prompt, status, created_at,
             workgroup_id, project_id, caller_kind, caller_session_id)
             VALUES (?1, 'codex', ?2, ?2, ?3, ?4, ?5, ?6, 'codex', ?7)",
            params![
                format!("t-{i}"),
                "prompt".repeat(1000),
                ["done", "running", "awaiting_input", "stalled"][i % 4],
                if i < 80 {
                    Local::now().to_rfc3339()
                } else {
                    "2020-01-01T00:00:00Z".into()
                },
                if i % 3 == 0 { "group" } else { "other" },
                if i % 2 == 0 { Some("project") } else { None },
                if i % 2 == 0 { "session" } else { "other" },
            ],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE tasks SET created_at = ?1 WHERE id IN ('t-0', 't-1', 't-2', 't-3')",
        params![Local::now().to_rfc3339()],
    )
    .unwrap();
}

fn ids(tasks: &[Task]) -> Vec<&str> {
    tasks.iter().map(|task| task.id.as_str()).collect()
}

#[test]
fn board_sql_matches_filters_limits_and_timestamp_ties() {
    let store = Store::open_memory().unwrap();
    seed(&store);
    let caller = crate::runtime::session::CallerSession {
        kind: "codex".into(),
        session_id: "session".into(),
    };
    for filter in [
        TaskFilter::All,
        TaskFilter::Today,
        TaskFilter::Running,
        TaskFilter::Active,
    ] {
        for project in [None, Some(None), Some(Some("project"))] {
            for group in [None, Some("group")] {
                for mine in [None, Some(None), Some(Some(&caller))] {
                    let scope = TaskReadFilter {
                        group,
                        project,
                        caller: mine,
                    };
                    let mut expected = store.list_tasks(filter).unwrap();
                    expected.retain(|task| {
                        group.is_none_or(|group| task.workgroup_id.as_deref() == Some(group))
                            && project.is_none_or(|project| task.project_id.as_deref() == project)
                            && mine.is_none_or(|caller| {
                                caller.is_some_and(|caller| {
                                    task.caller_kind.as_deref() == Some(&caller.kind)
                                        && task.caller_session_id.as_deref() == Some(&caller.session_id)
                                })
                            })
                    });
                    for limit in [None, Some(0), Some(2), Some(500)] {
                        let (actual, total) = store.read_board_tasks(filter, &scope, limit).unwrap();
                        assert_eq!(total, expected.len());
                        assert_eq!(ids(&actual), ids(&expected[..limit.unwrap_or(total).min(total)]));
                        assert!(actual.iter().all(|task| task.resolved_prompt.is_none()));
                    }
                }
            }
        }
    }
}

#[test]
fn board_sql_does_not_decode_rows_past_limit() {
    let store = Store::open_memory().unwrap();
    seed(&store);
    store
        .db()
        .execute("UPDATE tasks SET prompt = X'ff' WHERE id = 't-159'", [])
        .unwrap();
    assert!(store.list_tasks(TaskFilter::All).is_err());
    let (tasks, count) = store
        .read_board_tasks(TaskFilter::All, &TaskReadFilter::default(), Some(2))
        .unwrap();
    assert_eq!((tasks.len(), count), (2, 160));
}

#[test]
fn board_limit_selects_row_ids_before_task_payloads() {
    let store = Store::open_memory().unwrap();
    let (base, mut values) = board_query(TaskFilter::All, &TaskReadFilter::default());
    let conn = store.db();
    let query = limited_board_query(base, TaskFilter::All, &mut values, Some(2)).unwrap();
    let sql = format!("EXPLAIN {query}");
    let mut stmt = conn.prepare(&sql).unwrap();
    let opcodes = stmt
        .query_map(rusqlite::params_from_iter(values), |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert!(opcodes.iter().any(|op| op == "DecrJumpZero"));
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {query}")).unwrap();
    let plan = stmt
        .query_map(rusqlite::params_from_iter(["2"]), |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
        .join("\n");
    assert!(plan.contains("INTEGER PRIMARY KEY"), "{plan}");
    assert!(plan.contains("idx_tasks_created_at"), "{plan}");
}

fn seed_report_boundaries(store: &Store, start: DateTime<Local>, end: DateTime<Local>) {
    for (id, agent, custom) in [
        ("t-0", "antigravity", None),
        ("t-1", "new-agent", None),
        ("t-2", "custom", Some("aGent")),
        ("t-3", "CODEX", Some("ignored")),
    ] {
        store
            .db()
            .execute(
                "UPDATE tasks SET agent = ?1, custom_agent_name = ?2 WHERE id = ?3",
                params![agent, custom, id],
            )
            .unwrap();
    }
    for (id, date) in [
        ("t-4", start),
        ("t-5", end),
        ("t-6", start - chrono::Duration::nanoseconds(1)),
    ] {
        store
            .db()
            .execute(
                "UPDATE tasks SET created_at = ?1 WHERE id = ?2",
                params![date.to_rfc3339(), id],
            )
            .unwrap();
    }
}

#[test]
fn report_sql_preserves_agent_aliases_custom_names_and_exact_time_boundaries() {
    let store = Store::open_memory().unwrap();
    seed(&store);
    let end = Local::now();
    let start = end - chrono::Duration::days(7);
    seed_report_boundaries(&store, start, end);
    for agent in [
        None,
        Some("AGY"),
        Some("new-agent"),
        Some("AGENT"),
        Some("Codex"),
        Some("ignored"),
    ] {
        let expected = store
            .list_tasks(TaskFilter::All)
            .unwrap()
            .into_iter()
            .filter(|task| {
                agent.is_none_or(|name| task.agent_display_name().eq_ignore_ascii_case(name))
                    && task.created_at >= start
                    && task.created_at <= end
            })
            .collect::<Vec<_>>();
        let actual = store.read_report_tasks(None, agent, Some((start, end))).unwrap();
        assert_eq!(ids(&actual), ids(&expected));
        assert!(
            actual
                .iter()
                .all(|task| task.prompt.is_empty() && task.resolved_prompt.is_none())
        );
    }
}

#[test]
fn report_period_searches_the_created_at_index_and_preserves_offset_boundaries() {
    let store = Store::open_memory().unwrap();
    seed(&store);
    let end = Local::now();
    let start = end - chrono::Duration::days(7);
    for (id, date) in [("t-4", start), ("t-5", end)] {
        let offset = chrono::FixedOffset::east_opt(23 * 3600).unwrap();
        store
            .db()
            .execute(
                "UPDATE tasks SET created_at = ?1 WHERE id = ?2",
                params![date.with_timezone(&offset).to_rfc3339(), id],
            )
            .unwrap();
    }
    let (sql, values) = report_query(None, Some("codex"), Some((start, end)));
    let conn = store.db();
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let plan = stmt
        .query_map(rusqlite::params_from_iter(values), |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
        .join("\n");
    assert!(
        plan.contains("SEARCH tasks USING INDEX idx_tasks_created_at"),
        "{plan}"
    );
    drop(stmt);
    drop(conn);
    let actual = store.read_report_tasks(None, None, Some((start, end))).unwrap();
    let expected = store
        .list_tasks(TaskFilter::All)
        .unwrap()
        .into_iter()
        .filter(|task| task.created_at >= start && task.created_at <= end)
        .collect::<Vec<_>>();
    assert_eq!(ids(&actual), ids(&expected));
}

#[test]
fn board_limit_larger_than_sqlite_integer_shows_every_task() {
    let store = Store::open_memory().unwrap();
    seed(&store);
    let expected = store.list_tasks(TaskFilter::All).unwrap();
    let (actual, total) = store
        .read_board_tasks(TaskFilter::All, &TaskReadFilter::default(), Some(usize::MAX))
        .unwrap();
    assert_eq!(total, expected.len());
    assert_eq!(ids(&actual), ids(&expected));
    let (base, mut values) = board_query(TaskFilter::All, &TaskReadFilter::default());
    limited_board_query(base, TaskFilter::All, &mut values, Some(usize::MAX)).unwrap();
    assert_eq!(
        values.last().unwrap(),
        &i64::try_from(usize::MAX).unwrap_or(i64::MAX).to_string()
    );
}

#[test]
fn history_scan_model_outcomes_match_complete_task_rows() {
    use crate::types::{TaskId, VerifyStatus};
    use std::collections::BTreeMap;

    let store = Store::open_memory().unwrap();
    let mut expected = BTreeMap::new();
    for status in TaskStatus::ALL {
        for verify_status in VerifyStatus::ALL {
            let id = format!("t-{}-{}", status.as_str(), verify_status.as_str());
            let mut task = Task::test_fixture(TaskId(id.clone()), status);
            task.requested_model = Some("unobserved".into());
            task.observed_model = Some(id.clone());
            task.category = Some("testing".into());
            task.verify = Some("true".into());
            task.verify_status = verify_status;
            task.read_only = status == TaskStatus::Merged;
            if verify_status == VerifyStatus::Passed && !task.read_only {
                task.delivery_assessment = Some(DeliveryAssessment::HollowOutput);
            }
            store.insert_task(&task).unwrap();
            if matches!(status, TaskStatus::Done | TaskStatus::Merged | TaskStatus::Failed) {
                let full = store.get_task(&id).unwrap().unwrap();
                expected.insert(id, (full.agent, full.category.clone(), full.outcome()));
            }
        }
    }
    let mut unobserved = Task::test_fixture(TaskId("t-unknown".into()), TaskStatus::Done);
    unobserved.requested_model = Some("requested-only".into());
    store.insert_task(&unobserved).unwrap();

    let mut actual = BTreeMap::new();
    store.visit_model_outcomes(|agent, model, category, outcome| {
        actual.insert(model.to_string(), (agent, category.map(str::to_owned), outcome));
    }).unwrap();
    assert_eq!(actual.len(), 21);
    assert_eq!(actual, expected);
}
