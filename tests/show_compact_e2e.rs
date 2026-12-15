// Exercise opt-in task inspection against a persisted task and its owned report.
// Compare the live CLI paths so changes to the full views remain visible.

mod common;

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::fs;
use std::process::Output;
use tempfile::TempDir;

const PROMPT: &str = "Original request\nAudit: do not take this as the verdict";
const REPORT: &str = "lead\nunrelated\nbefore\n12 passed, 0 failed\n2 ignored\nafter\nother\n\
                      src/model.rs:47:8\nsource context\nother\nP0: broken data\nlast\n";

struct Fixture {
    home: TempDir,
    db: Connection,
}

impl Fixture {
    fn new() -> Self {
        let home = TempDir::new().unwrap();
        common::seed_codex_leaderboard(home.path());
        fs::write(home.path().join("config.toml"), "[updates]\ncheck = false\n").unwrap();
        let init = common::aid_cmd_in(home.path())
            .args(["board", "--json"])
            .output()
            .unwrap();
        assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
        let db = Connection::open(home.path().join("aid.db")).unwrap();
        let dir = home.path().join("tasks/t-query");
        fs::create_dir_all(&dir).unwrap();
        let report = dir.join("output.md");
        fs::write(&report, REPORT).unwrap();
        let summary = json!({
            "task_id": "t-query", "agent": "codex", "status": "done",
            "files_changed": [], "summary_text": "short", "conclusion": "actual conclusion"
        });
        db.execute(
            "INSERT INTO tasks (id, agent, prompt, status, created_at, verify_status, output_path,
             audit_verdict, completion_summary, final_head_sha)
             VALUES ('t-query', 'codex', ?1, 'done', '2026-10-01T00:00:00Z', 'timed_out', ?2,
             'inconclusive', ?3, 'abc1234')",
            params![PROMPT, report.to_str().unwrap(), summary.to_string()],
        )
        .unwrap();
        Self { home, db }
    }

    fn invoke(&self, flags: &[&str]) -> Output {
        common::aid_cmd_in(self.home.path())
            .args(["show", "t-query"])
            .args(flags)
            .output()
            .unwrap()
    }

    fn show(&self, flags: &[&str]) -> String {
        let out = self.invoke(flags);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }
}

#[test]
fn brief_summary_removes_only_the_request() {
    let f = Fixture::new();
    let normal = f.show(&["--summary"]);
    assert!(normal.contains(PROMPT));
    let brief = f.show(&["--summary", "--brief"]);
    assert!(!brief.contains("Original request"));
    assert!(brief.contains("VTIMEOUT"));
    assert!(brief.contains("Audit: inconclusive"));
    assert!(brief.contains("actual conclusion"));
    assert_eq!(
        brief,
        normal.replace(&format!("Prompt: {PROMPT}"), "Brief: aid show t-query --context")
    );
    assert!(f.show(&["--context"]).contains(PROMPT));
}

#[test]
fn brief_json_matches_the_seven_status_fields() {
    let f = Fixture::new();
    let full: Value = serde_json::from_str(&f.show(&["--json"])).unwrap();
    assert_eq!(full["prompt"], PROMPT);
    assert_eq!(full["output"], REPORT);
    let brief: Value = serde_json::from_str(&f.show(&["--json", "--brief"])).unwrap();
    assert_eq!(brief.as_object().unwrap().len(), 7);
    for key in [
        "id",
        "status",
        "outcome",
        "verify_status",
        "delivery_assessment",
        "final_head_sha",
        "audit_verdict",
    ] {
        assert_eq!(brief.get(key), Some(&full[key]), "{key}");
    }
    assert_eq!(brief["outcome"], "unverified");
    assert_eq!(brief["verify_status"], "timed_out");
    assert_eq!(brief["delivery_assessment"], Value::Null);
}

#[test]
fn brief_json_keeps_delivery_failure_distinct_from_checks() {
    let f = Fixture::new();
    f.db.execute(
        "UPDATE tasks SET verify_status='passed', delivery_assessment='missing_final_delivery'",
        [],
    )
    .unwrap();
    let brief: Value = serde_json::from_str(&f.show(&["--brief", "--json"])).unwrap();
    assert_eq!(brief["outcome"], "failed");
    assert_eq!(brief["verify_status"], "passed");
    assert_eq!(brief["delivery_assessment"], "missing_final_delivery");
}

#[test]
fn focus_selects_numbered_lines_with_neighbors() {
    let f = Fixture::new();
    let tests = f.show(&["--output", "--focus", "tests"]);
    assert!(tests.contains("3|before\n4|12 passed, 0 failed\n5|2 ignored\n6|after"));
    assert_eq!(tests.matches("2 ignored").count(), 1);
    assert!(!tests.contains("unrelated"));
    assert!(tests.contains("omitted"));
    let locations = f.show(&["--output", "--focus", "locations"]);
    assert!(locations.contains("8|src/model.rs:47:8"));
    assert!(!locations.contains("12 passed"));
    let failures = f.show(&["--output", "--focus", "failures"]);
    assert!(failures.contains("11|P0: broken data"));
    assert!(!failures.contains("12 passed"));
    assert_eq!(f.show(&["--output", "--full"]), REPORT);
}

#[test]
fn no_match_returns_full_report_without_dropping_unicode() {
    let f = Fixture::new();
    let body = "Résumé 🦀\nNo counters here.\n";
    fs::write(f.home.path().join("tasks/t-query/output.md"), body).unwrap();
    assert_eq!(f.show(&["--output", "--focus", "tests"]), body);
}

#[test]
fn missing_report_cannot_turn_log_text_into_evidence() {
    let f = Fixture::new();
    fs::remove_file(f.home.path().join("tasks/t-query/output.md")).unwrap();
    fs::write(
        f.home.path().join("logs/t-query.jsonl"),
        "99 passed in an unrelated log",
    )
    .unwrap();
    let output = f.show(&["--output", "--focus", "tests"]);
    assert!(output.contains("No task-owned output"));
    assert!(!output.contains("99 passed"));
}

#[test]
fn failed_delivery_takes_priority_over_leftover_report() {
    let f = Fixture::new();
    for reason in ["missing_final_delivery", "hollow_output"] {
        f.db.execute("UPDATE tasks SET delivery_assessment=?1", [reason])
            .unwrap();
        let output = f.show(&["--output", "--focus", "tests"]);
        assert!(output.contains("Artifact not delivered"));
        assert!(!output.contains("12 passed"));
    }
}

#[test]
fn persisted_result_can_supply_evidence_without_a_declared_file() {
    let f = Fixture::new();
    f.db.execute("UPDATE tasks SET output_path=NULL", []).unwrap();
    fs::write(f.home.path().join("tasks/t-query/result.md"), REPORT).unwrap();
    let output = f.show(&["--output", "--focus", "locations"]);
    assert!(output.contains("8|src/model.rs:47:8"));
    assert!(!output.contains("12 passed"));
}

#[test]
fn focus_requires_output_and_conflicts_with_size_flags() {
    let f = Fixture::new();
    for flags in [
        vec!["--focus", "tests"],
        vec!["--json", "--focus", "locations"],
        vec!["--output", "--focus", "unknown"],
        vec!["--output", "--focus", "tests", "--full"],
        vec!["--output", "--focus", "tests", "--brief"],
    ] {
        assert_eq!(f.invoke(&flags).status.code(), Some(2), "{flags:?}");
    }
}

#[test]
fn project_review_examples_work_against_a_saved_task() {
    let f = Fixture::new();
    let root = f.home.path();
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(root)
        .status()
        .unwrap();
    assert!(init.success());
    fs::create_dir_all(root.join(".aid")).unwrap();
    fs::write(root.join(".aid/project.toml"), "[project]\nid = \"compact\"\n").unwrap();
    let sync = common::aid_cmd_in(root)
        .args(["project", "sync"])
        .output()
        .unwrap();
    assert!(sync.status.success(), "{}", String::from_utf8_lossy(&sync.stderr));
    let guide = fs::read_to_string(root.join("CLAUDE.md")).unwrap();
    let commands: Vec<_> = guide
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|example| example.strip_prefix("aid show <id> "))
        .collect();
    for (flags, marker) in [
        ("--json --brief", "\"outcome\":\"unverified\""),
        ("--summary --brief", "VTIMEOUT"),
        ("--output --focus tests", "12 passed"),
    ] {
        let command = commands
            .iter()
            .find(|&&cmd| cmd == flags)
            .expect("missing review example");
        let output = f.show(&command.split_whitespace().collect::<Vec<_>>());
        assert!(output.contains(marker), "{command}");
        assert!(!output.contains(PROMPT));
    }
}
