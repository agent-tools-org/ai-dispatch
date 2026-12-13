// Narrow event reads for completion pricing, board diagnostics, waiting prompts, and liveness.
// Exports Store event selectors; depends on existing event indexes and serde metadata parsing.

use super::*;
use crate::store::schema::parse_dt;
use crate::types::EventKind;
use serde_json::Value;

struct HistoryRow<'a> {
    timestamp: &'a str,
    kind: EventKind,
    detail: &'a str,
    metadata: Option<&'a str>,
}

const COMPLETION_SQL: &str = "SELECT metadata FROM events INDEXED BY idx_events_task_kind
    WHERE task_id = ?1 AND event_type = 'completion' ORDER BY timestamp DESC, id DESC";

impl Store {
    pub(crate) fn latest_usage_metadata(&self, task_id: &str) -> Result<Option<Value>> {
        let conn = self.db();
        let mut stmt = conn.prepare(COMPLETION_SQL)?;
        let mut rows = stmt.query(params![task_id])?;
        while let Some(row) = rows.next()? {
            let raw: Option<String> = row.get(0)?;
            let metadata = raw.and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
            if let Some(metadata) = metadata
                && (metadata.get("tokens").is_some() || metadata.get("cost_usd").is_some())
            {
                return Ok(Some(metadata));
            }
        }
        Ok(None)
    }

    pub(crate) fn latest_waiting_prompt(&self, task_id: &str) -> Result<Option<String>> {
        let mut prompt = None;
        self.visit_history(task_id, |event| {
            if prompt.is_some() {
                return;
            }
            let Some(raw) = event.metadata else { return };
            if raw.contains("awaiting_prompt") || raw.contains(r"\u") {
                prompt = serde_json::from_str::<Value>(raw).ok()
                    .and_then(|data| data.get("awaiting_prompt")?.as_str().map(str::to_owned));
            }
        })?;
        Ok(prompt)
    }

    // Validate even older, unrelated rows just like get_events, but borrow their text
    // from SQLite and only retain the selected result.
    fn visit_history(&self, task_id: &str, mut visit: impl FnMut(HistoryRow<'_>)) -> Result<()> {
        let conn = self.db();
        let mut statement = conn.prepare_cached(
            "SELECT timestamp, event_type, detail, metadata FROM events
             WHERE task_id = ?1 ORDER BY timestamp DESC, id DESC",
        )?;
        let mut rows = statement.query([task_id])?;
        while let Some(row) = rows.next()? {
            visit(HistoryRow {
                timestamp: row.get_ref(0)?.as_str()?,
                kind: EventKind::parse_or_warn(row.get_ref(1)?.as_str()?),
                detail: row.get_ref(2)?.as_str()?,
                metadata: row.get_ref(3)?.as_str_or_null()?,
            });
        }
        Ok(())
    }

    pub(crate) fn latest_infrastructure_error(&self, task_id: &str) -> Result<Option<String>> {
        let conn = self.db();
        // The ASCII key can only be escaped with \u sequences in valid JSON.
        let mut stmt = conn.prepare(
            "SELECT detail, metadata FROM events WHERE task_id = ?1
             AND metadata IS NOT NULL AND (instr(metadata, 'verify_execution_error') > 0
                                          OR instr(metadata, char(92) || 'u') > 0)
             ORDER BY timestamp DESC, id DESC",
        )?;
        let mut rows = stmt.query(params![task_id])?;
        while let Some(row) = rows.next()? {
            let raw: String = row.get(1)?;
            let Some(metadata) = serde_json::from_str::<Value>(&raw).ok() else {
                continue;
            };
            if metadata.get("verify_execution_error").and_then(Value::as_bool) == Some(true) {
                return Ok(Some(row.get(0)?));
            }
        }
        Ok(None)
    }

    pub(crate) fn liveness_summary(
        &self,
        task_id: &str,
    ) -> Result<(u32, Option<(chrono::DateTime<chrono::Local>, String)>)> {
        let nudge = crate::task::unstick::default_nudge_message();
        let mut count = 0_u32;
        let mut latest = None;
        self.visit_history(task_id, |event| {
            if is_progress_event(&event, &nudge) {
                count = count.wrapping_add(1);
                latest.get_or_insert_with(|| (parse_dt(event.timestamp), event.detail.to_owned()));
            }
        })?;
        Ok((count, latest))
    }
}

fn is_progress_event(event: &HistoryRow<'_>, nudge: &str) -> bool {
    if !event.kind.is_liveness() || event.kind == EventKind::Setup {
        return false;
    }
    if event.kind == EventKind::Reasoning && event.detail.trim() == nudge {
        return false;
    }
    let Some(raw) = event.metadata else { return true };
    // A key is either quoted literally or escaped. Only serde decides the meaning
    // of possible matches, including duplicate keys and invalid metadata.
    const FLAGS: [&str; 4] = ["idle_warn", "auto_escalated", "acked_reply", "steered"];
    const PRESENT: [&str; 2] = ["input_delivery", "message_id"];
    let candidate = raw.contains('\\') || raw.split('"').any(|name| {
        name == "source" || FLAGS.contains(&name) || PRESENT.contains(&name)
    });
    if !candidate {
        return true;
    }
    let Ok(metadata) = serde_json::from_str::<Value>(raw) else { return true };
    !FLAGS.iter().any(|key| metadata.get(key).and_then(Value::as_bool) == Some(true))
        && metadata.get("source").and_then(Value::as_str) != Some("unstick-auto")
        && !PRESENT.iter().any(|key| metadata.get(key).is_some())
}

#[cfg(test)]
#[path = "event_reads_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "event_order_tests.rs"]
mod order_tests;
