// Conditional worker completion writes and atomic completion events.
// Deps: Store, completion payloads and SQLite transactions.

use anyhow::Result;
use chrono::Local;
use rusqlite::params;

use super::Store;
use crate::types::*;

use super::TaskCompletionUpdate;

impl Store {
    pub(crate) fn record_agent_completion(
        &self, payload: TaskCompletionUpdate<'_>, event: Option<&TaskEvent>,
    ) -> Result<bool> {
        if !self.guard_completion_transition(payload.id, payload.status)? {
            return Ok(false);
        }
        let conn = self.db();
        let tx = conn.unchecked_transaction()?;
        let now = Local::now().to_rfc3339();
        let rows = tx.execute(
            // Caller-owned receipts expose agent exit separately from worker settlement.
            "UPDATE tasks SET
             status = CASE WHEN ?1 = 'done' AND execution_policy IS NULL
                           AND verify IS NOT NULL AND read_only = 0 THEN 'running' ELSE ?1 END,
             pending_reason = CASE WHEN ?1 = 'done' AND execution_policy IS NULL
                                   AND verify IS NOT NULL AND read_only = 0
                                   THEN 'verifying' ELSE pending_reason END,
             tokens = COALESCE(?2, tokens), duration_ms = ?3,
             completed_at = CASE WHEN ?1 = 'done' THEN NULL ELSE ?4 END,
             observed_model = COALESCE(?5, observed_model),
             attribution_source = COALESCE(?9, attribution_source),
             cost_usd = COALESCE(?6, cost_usd), exit_code = ?7
             WHERE id = ?8 AND pending_reason IS NOT 'verifying'
             AND NOT (status = 'done' AND ?1 = 'done' AND execution_policy IS NULL
                      AND verify IS NOT NULL AND read_only = 0)
             AND (status NOT IN ('done', 'failed', 'stopped', 'skipped', 'merged')
                  OR (status = 'done' AND completed_at IS NULL))",
            params![
                payload.status.as_str(),
                payload.tokens,
                payload.duration_ms,
                now,
                payload.observed_model,
                payload.cost_usd,
                payload.exit_code,
                payload.id,
                payload.attribution_source.map(|value| value.as_str()),
            ],
        )?;
        if rows == 0 {
            return Ok(false);
        }
        super::usage_checkpoint::reconcile_on(&tx, payload.id, payload.tokens, payload.cost_usd)?;
        if let Some(event) = event {
            super::mutations::insert_event_on(&tx, event)?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// Only the task still holding this gate can publish the verification result.
    pub(crate) fn finish_agent_verification(&self, id: &str, result: VerifyStatus) -> Result<bool> {
        if result == VerifyStatus::Pending {
            return Ok(false);
        }
        let failed = result == VerifyStatus::Failed;
        let rows = self.db().execute(
            "UPDATE tasks SET status = CASE WHEN ?3 THEN 'failed' ELSE 'done' END,
             pending_reason = NULL, completed_at = CASE WHEN ?3 THEN ?4 END,
             exit_code = CASE WHEN ?3 AND COALESCE(exit_code, 0) = 0 THEN 1 ELSE exit_code END
             WHERE id = ?1 AND status = 'running' AND pending_reason = 'verifying'
             AND verify_status = ?2",
            params![id, result.as_str(), failed, Local::now().to_rfc3339()],
        )?;
        Ok(rows == 1)
    }
}
