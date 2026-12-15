// Report excerpts for explicit evidence queries. No log or event fallback.
// Match whole lines, coalesce adjacent windows and preserve original line numbers.

use crate::cli::inspect_args::OutputFocus;
use crate::store::Store;
use crate::types::{DeliveryAssessment, Task};
use std::fmt::Write;

pub(super) fn render(store: &Store, task: &Task, focus: OutputFocus) -> String {
    if let Some(banner) = super::audit_result_missing_banner(store, task) {
        return banner;
    }
    if matches!(
        task.delivery_assessment(),
        Some(DeliveryAssessment::MissingFinalDelivery | DeliveryAssessment::HollowOutput)
    ) {
        return "Artifact not delivered by this run\n".to_string();
    }
    if let Some(absence) = super::missing_owned_output_absence(task) {
        return format!("{absence}\n");
    }
    match super::read_task_output(task) {
        Ok(report) => excerpt(report, focus),
        Err(_) => "No task-owned output available for this task.\n".to_string(),
    }
}

fn excerpt(report: String, focus: OutputFocus) -> String {
    let lines: Vec<_> = report.lines().collect();
    let mut keep = vec![false; lines.len()];
    for (index, line) in lines.iter().enumerate() {
        if matches_line(line, focus) {
            keep[index.saturating_sub(1)..(index + 2).min(lines.len())].fill(true);
        }
    }
    let omitted = keep.iter().filter(|&&selected| !selected).count();
    if omitted == lines.len() || omitted == 0 {
        return report;
    }
    let mut text = format!("[Report excerpt, omitted {omitted} of {} lines]\n", lines.len());
    for (index, line) in lines.into_iter().enumerate() {
        if keep[index] {
            let _ = writeln!(text, "{}|{line}", index + 1);
            if text.len() >= report.len() {
                return report;
            }
        }
    }
    text
}

fn matches_line(line: &str, focus: OutputFocus) -> bool {
    match focus {
        OutputFocus::Tests => words(line).zip(words(line).skip(1)).any(|(count, label)| {
            is_number(count)
                && matches!(
                    label.to_ascii_lowercase().as_str(),
                    "passed" | "failed" | "ignored" | "skipped"
                )
        }),
        OutputFocus::Locations => line
            .split(':')
            .zip(line.split(':').skip(1))
            .any(|(path, location)| {
                let Some((name, extension)) = path.rsplit_once('.') else {
                    return false;
                };
                name.ends_with(|c: char| c.is_alphanumeric() || c == '_')
                    && !extension.is_empty()
                    && extension.chars().all(|c| c.is_ascii_alphanumeric())
                    && location.as_bytes().first().is_some_and(u8::is_ascii_digit)
            }),
        OutputFocus::Failures => failure_line(line),
    }
}

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit())
}

fn failure_line(line: &str) -> bool {
    let mut previous = "";
    for word in words(line) {
        match word.to_ascii_lowercase().as_str() {
            "fail" | "failed" | "failure" | "failures" | "error" | "errors" if previous != "0" => {
                return true;
            }
            "p0" | "p1" | "blocker" | "broken" | "critical" | "regression" | "unverified" | "panic"
            | "panicked" | "timeout" | "timed_out" => return true,
            "out" if previous.eq_ignore_ascii_case("timed") => return true,
            _ => previous = word,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{OutputFocus::*, excerpt, matches_line};

    #[test]
    fn count_requires_a_number_and_result_label() {
        for line in [
            "12 passed",
            "3 FAILED",
            "2 ignored",
            "1 skipped",
            "12 passed; 0 failed",
        ] {
            assert!(matches_line(line, Tests), "{line}");
        }
        for line in ["passed", "1 passing", "A5 failed", "test 34"] {
            assert!(!matches_line(line, Tests), "{line}");
        }
    }

    #[test]
    fn locations_include_columns_and_multiple_languages() {
        for line in ["(src/a.rs:3:5)", "file.test.ts:14", "dir/ß.py:40", "x:y/lib.rs:2"] {
            assert!(matches_line(line, Locations), "{line}");
        }
        for line in ["src/main.rs", "12:00", "foo.rs:unknown", "https://example.com"] {
            assert!(!matches_line(line, Locations), "{line}");
        }
    }

    #[test]
    fn failures_skip_zero_counts_and_keep_problem_lines() {
        for line in ["0 failed", "test result: ok. 114 passed; 0 failed", "0 errors"] {
            assert!(!matches_line(line, Failures), "{line}");
        }
        for line in [
            "1 failed",
            "error[E001]",
            "timed out",
            "P1",
            "unverified",
            "0 failed; panic",
        ] {
            assert!(matches_line(line, Failures), "{line}");
        }
    }

    #[test]
    fn tiny_excerpt_falls_back_to_the_original() {
        let text = "error\r\nnext\r\n.";
        assert_eq!(excerpt(text.into(), Failures), text);
    }

    #[test]
    fn first_and_last_windows_keep_only_available_neighbors() {
        let report = format!("1 failed\nfirst\n{}\nlast\n2 passed", "middle".repeat(50));
        let shown = excerpt(report, Tests);
        assert!(shown.ends_with("1|1 failed\n2|first\n4|last\n5|2 passed\n"));
        assert!(!shown.contains("middle"));
    }
}
