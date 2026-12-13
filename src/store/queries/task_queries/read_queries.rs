// Filtered task reads for board, usage reports, worker recovery and model advice.
// Exports TaskReadFilter and Store read/count methods; depends on existing task SQL and row mapping.

use super::*;
use chrono::DateTime;
use crate::types::{DeliveryAssessment, TaskOutcome, VerifyStatus, verify_required_for};

#[derive(Default)]
pub(crate) struct TaskReadFilter<'a> {
    pub(crate) group: Option<&'a str>,
    pub(crate) project: Option<Option<&'a str>>,
    pub(crate) caller: Option<Option<&'a crate::runtime::session::CallerSession>>,
}

impl Store {
    /// Stream only observed, completed runs. Keep verification and delivery semantics
    /// in TaskOutcome so model history uses the same verdict as the task view.
    pub(crate) fn visit_model_outcomes(
        &self,
        mut visit: impl FnMut(AgentKind, &str, Option<&str>, TaskOutcome),
    ) -> Result<()> {
        let conn = self.db();
        let mut statement = conn.prepare_cached(
            "SELECT agent, observed_model, category, status, verify_status, verify, read_only,
                    delivery_assessment
             FROM tasks WHERE observed_model IS NOT NULL AND status IN ('done', 'merged', 'failed')",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let agent = AgentKind::parse_str(row.get_ref(0)?.as_str()?).unwrap_or(AgentKind::Custom);
            let Some(model) = row.get_ref(1)?.as_str().ok() else { continue };
            let category = row.get_ref(2)?.as_str().ok();
            let Some(status) = TaskStatus::parse_str(row.get_ref(3)?.as_str()?) else { continue };
            let verify_status = row.get_ref(4)?.as_str_or_null()?
                .and_then(VerifyStatus::parse_str)
                .unwrap_or(VerifyStatus::Skipped);
            let required = verify_required_for(row.get_ref(5)?.as_str_or_null()?, row.get(6)?);
            let delivery = row.get_ref(7)?.as_str().ok().and_then(DeliveryAssessment::parse_str);
            let outcome = TaskOutcome::derive(status, verify_status, required)
                .with_delivery_assessment(delivery);
            visit(agent, model, category, outcome);
        }
        Ok(())
    }

    /// Recovery may need the original prompt for a rescue commit, never the expanded context.
    pub(crate) fn reaper_workers(&self) -> Result<Vec<Task>> {
        let (base, values) = query_sql::list_tasks_query(TaskFilter::Running);
        let conn = self.db();
        let mut statement = conn.prepare_cached(&without_resolved_prompt(base))?;
        let rows = statement.query_map(rusqlite::params_from_iter(&values), row_to_task)?;
        rows.map(|row| row?).collect()
    }

    pub(crate) fn read_board_tasks(
        &self,
        filter: TaskFilter,
        scope: &TaskReadFilter<'_>,
        limit: Option<usize>,
    ) -> Result<(Vec<Task>, usize)> {
        let (base, mut values) = board_query(filter, scope);
        let conn = self.db();
        let snapshot = conn.unchecked_transaction()?;
        let total = snapshot.query_row(
            &format!("SELECT COUNT(*) FROM ({base})"),
            rusqlite::params_from_iter(&values),
            |row| row.get(0),
        )?;
        let sql = limited_board_query(base, filter, &mut values, limit)?;
        let mut stmt = snapshot.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(&values), row_to_task)?;
        Ok((rows.map(|row| row?).collect::<Result<Vec<_>>>()?, total))
    }

    pub(crate) fn read_report_tasks(
        &self,
        group: Option<&str>,
        agent: Option<&str>,
        range: Option<(DateTime<Local>, DateTime<Local>)>,
    ) -> Result<Vec<Task>> {
        let (sql, values) = report_query(group, agent, range);
        let conn = self.db();
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(&values), row_to_task)?;
        let tasks = rows.map(|row| row?).collect::<Result<Vec<_>>>()?;
        Ok(tasks
            .into_iter()
            .filter(|task| {
                agent.is_none_or(|name| task.agent_display_name().eq_ignore_ascii_case(name))
                    && range.is_none_or(|(start, end)| task.created_at >= start && task.created_at <= end)
            })
            .collect())
    }
}

fn period_date_bounds(range: (DateTime<Local>, DateTime<Local>)) -> Option<(String, String)> {
    let (start, end) = range;
    // A one-day margin covers RFC3339 offsets; chrono applies the exact bounds after the read.
    let lower = start
        .with_timezone(&chrono::Utc)
        .checked_sub_signed(chrono::Duration::days(1))?;
    let upper = end
        .with_timezone(&chrono::Utc)
        .checked_add_signed(chrono::Duration::days(2))?;
    Some((
        lower.format("%Y-%m-%d").to_string(),
        upper.format("%Y-%m-%d").to_string(),
    ))
}

fn report_query(
    group: Option<&str>,
    agent: Option<&str>,
    range: Option<(DateTime<Local>, DateTime<Local>)>,
) -> (String, Vec<String>) {
    let scope = TaskReadFilter {
        group,
        ..Default::default()
    };
    let (mut sql, mut values) = board_query(TaskFilter::All, &scope);
    sql = sql.replacen("agent, prompt,", "agent, '' AS prompt,", 1);
    if let Some(agent) = agent {
        values.push(agent.to_string());
        let n = values.len();
        sql.push_str(&format!(
            " AND (agent = ?{n} COLLATE NOCASE OR custom_agent_name = ?{n} COLLATE NOCASE \
                 OR agent GLOB '*[^ -~]*' OR (lower(agent) = 'antigravity' AND ?{n} = 'agy' COLLATE NOCASE))"
        ));
    }
    if let Some((lower, upper)) = range.and_then(period_date_bounds) {
        values.extend([lower, upper]);
        let n = values.len();
        sql.push_str(&format!(" AND created_at >= ?{} AND created_at < ?{n}", n - 1));
    }
    sql.push_str(" ORDER BY created_at DESC, rowid DESC");
    (sql, values)
}

fn without_resolved_prompt(base: &str) -> String {
    base.replace("prompt, resolved_prompt,", "prompt, NULL AS resolved_prompt,")
}

fn board_query(filter: TaskFilter, scope: &TaskReadFilter<'_>) -> (String, Vec<String>) {
    let (base, mut values) = query_sql::list_tasks_query(filter);
    let mut sql = without_resolved_prompt(base.trim_end_matches(" ORDER BY created_at DESC"));
    if !sql.contains(" WHERE ") {
        sql.push_str(" WHERE 1 = 1");
    }
    for (column, value) in [
        ("workgroup_id", scope.group),
        ("project_id", scope.project.flatten()),
    ] {
        if let Some(value) = value {
            values.push(value.to_string());
            sql.push_str(&format!(" AND {column} = ?{}", values.len()));
        }
    }
    if scope.project == Some(None) {
        sql.push_str(" AND project_id IS NULL");
    }
    match scope.caller {
        Some(Some(caller)) => {
            values.extend([caller.kind.clone(), caller.session_id.clone()]);
            sql.push_str(&format!(
                " AND caller_kind = ?{} AND caller_session_id = ?{}",
                values.len() - 1,
                values.len()
            ));
        }
        Some(None) => sql.push_str(" AND 0 = 1"),
        None => {}
    }
    (sql, values)
}

fn limited_board_query(
    base: String,
    filter: TaskFilter,
    values: &mut Vec<String>,
    limit: Option<usize>,
) -> Result<String> {
    let order = task_order(filter);
    let Some(limit) = limit else {
        return Ok(format!("{base} ORDER BY {order}"));
    };
    values.push(i64::try_from(limit).unwrap_or(i64::MAX).to_string());
    let (projection, condition) = base
        .split_once("FROM tasks")
        .ok_or_else(|| anyhow::anyhow!("Task query has no FROM clause"))?;
    Ok(format!(
        "{projection}FROM tasks WHERE rowid IN (
             SELECT rowid FROM tasks{condition} ORDER BY {order} LIMIT ?{}
         ) ORDER BY {order}",
        values.len()
    ))
}

fn task_order(filter: TaskFilter) -> &'static str {
    match filter {
        TaskFilter::Running | TaskFilter::Active => "created_at DESC, status ASC, rowid ASC",
        TaskFilter::All | TaskFilter::Today => "created_at DESC, rowid DESC",
    }
}

#[cfg(test)]
#[path = "read_queries_tests.rs"]
mod tests;
