// Event read equivalence for nonmonotonic timestamps, ties, and corrupt unselected rows.
// Verifies the conservative full-history behavior retained for wait and liveness.

use super::*;

fn store() -> Store {
    let store = Store::open_memory().expect("store");
    store
        .db()
        .execute(
            "INSERT INTO tasks (id, agent, prompt, status, created_at)
         VALUES ('t-order', 'codex', 'prompt', 'running', '2026-10-23T10:00:00Z')",
            [],
        )
        .expect("task");
    store
}

#[test]
fn event_selectors_match_history_when_timestamp_order_differs_from_id_order() {
    let store = store();
    for (timestamp, detail) in [
        ("2026-10-23T12:00:00Z", "later"),
        ("2026-10-23T11:00:00Z", "earlier"),
        ("2026-10-23T12:00:00Z", "tie"),
    ] {
        store
            .db()
            .execute(
                "INSERT INTO events (task_id, timestamp, event_type, detail, metadata)
             VALUES ('t-order', ?1, 'error', ?2, ?3)",
                params![
                    timestamp,
                    detail,
                    serde_json::json!({"awaiting_prompt": detail, "verify_execution_error": true})
                        .to_string()
                ],
            )
            .expect("event");
        let expected = store
            .get_events("t-order")
            .expect("history")
            .last()
            .cloned()
            .expect("last");
        assert_eq!(
            store.latest_waiting_prompt("t-order").expect("prompt"),
            Some(expected.detail.clone())
        );
        assert_eq!(
            store.latest_infrastructure_error("t-order").expect("infra"),
            Some(expected.detail.clone())
        );
        assert_eq!(
            store.liveness_summary("t-order").expect("activity").1,
            Some((expected.timestamp, expected.detail))
        );
    }
}

#[test]
fn wait_and_liveness_keep_main_errors_for_corrupt_setup_events() {
    let store = store();
    store
        .db()
        .execute(
            "INSERT INTO events (task_id, timestamp, event_type, detail)
         VALUES ('t-order', '2026-10-23T12:00:00Z', 'setup', X'ff')",
            [],
        )
        .expect("corrupt setup");
    assert!(store.get_events("t-order").is_err());
    assert!(store.latest_waiting_prompt("t-order").is_err());
    assert!(store.liveness_summary("t-order").is_err());
}

#[test]
fn history_scan_event_reads() {
    use crate::support::test_env::median_micros;

    let store = store();
    store.db().execute(
        "WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i < 1024)
         INSERT INTO events (task_id, timestamp, event_type, detail, metadata)
         SELECT 't-order', '2026-10-23T12:00:00Z', 'reasoning', 'step-' || i,
                CASE WHEN i = 1023 THEN json_object('awaiting_prompt', 'ready?')
                     WHEN i = 1024 THEN json_object('steered', json('true')) ELSE ?1 END
         FROM seq",
        [serde_json::json!({"payload": "x".repeat(8192)}).to_string()],
    ).unwrap();
    let prompt = median_micros(|| {
        assert_eq!(store.latest_waiting_prompt("t-order").unwrap().as_deref(), Some("ready?"));
    });
    let activity = median_micros(|| {
        let (count, last) = store.liveness_summary("t-order").unwrap();
        assert_eq!(count, 1023);
        assert_eq!(last.unwrap().1, "step-1023");
    });
    eprintln!("history_scan median_us prompt={prompt} liveness={activity}");
}

#[test]
fn history_scan_validates_rows_older_than_the_selected_result() {
    let store = store();
    store.db().execute_batch(
        "INSERT INTO events (task_id, timestamp, event_type, detail, metadata) VALUES
         ('t-order', '2026-10-23T09:00:00Z', 'setup', 'old', x'80'),
         ('t-order', '2026-10-23T10:00:00Z', 'reasoning', 'new', json_object('awaiting_prompt', 'yes'))",
    ).unwrap();
    assert!(store.latest_waiting_prompt("t-order").is_err());
    assert!(store.liveness_summary("t-order").is_err());
}

#[test]
fn history_scan_recognizes_escaped_control_metadata() {
    let store = store();
    for raw in [
        r#"{"idle\u005fwarn":true}"#,
        r#"{"ste\u0065red":true}"#,
        r#"{"source":"unstick\u002dauto"}"#,
        r#"{"mess\u0061ge_id":null}"#,
    ] {
        store.db().execute(
            "INSERT INTO events (task_id, timestamp, event_type, detail, metadata)
             VALUES ('t-order', '2026-10-23T10:00:00Z', 'reasoning', 'control', ?1)",
            [raw],
        ).unwrap();
    }
    assert_eq!(store.liveness_summary("t-order").unwrap(), (0, None));
}
