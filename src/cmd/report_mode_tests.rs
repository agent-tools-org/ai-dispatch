// Tests for audit report-mode detection and defaults.
// Exports: none.
// Deps: super report_mode helpers and TaskCategory.

use super::*;

#[test]
fn report_mode_matches_prompt_and_dispatch_context() {
    for (prompt, read_only, category, result_file, expected) in [
        ("Cross-audit the split routing fix and produce findings.", true, TaskCategory::Research, None, true),
        ("Check PASS/FAIL with evidence and list findings.", true, TaskCategory::Documentation, None, true),
        ("Explain how routing tiers work.", true, TaskCategory::Research, None, false),
        ("cross-audit the audit log feature", true, TaskCategory::Research, None, true),
        ("Implement an audit log feature", true, TaskCategory::Research, None, false),
        ("Audit the API surface", false, TaskCategory::ComplexImpl, Some("result.md"), true),
        (
            "Cross-audit the split routing fix and produce findings.",
            false,
            TaskCategory::Research,
            None,
            true,
        ),
        ("Redesign the audit subsystem", false, TaskCategory::Research, None, false),
        (
            "Audit the routing feature against main and report findings.",
            false,
            TaskCategory::Research,
            None,
            true,
        ),
    ] {
        assert_eq!(is_audit_report_task(prompt, read_only, category, result_file), expected, "case: {:?}",
            (prompt, read_only, category, result_file));
    }
}

#[test]
fn write_prompts_do_not_enable_report_mode_without_result_file() {
    for prompt in [
        "Add an audit log feature",
        "Implement the requested fix",
        "Redesign the audit subsystem",
        "Investigate and fix the crash",
    ] {
        assert!(!is_audit_report_task(
            prompt,
            false,
            TaskCategory::ComplexImpl,
            None,
        ));
    }
}

#[test]
fn read_only_audit_prompts_enable_report_mode() {
    assert!(is_audit_report_task(
        "Cross-audit the calldata encoding",
        true,
        TaskCategory::Research,
        None,
    ));
    assert!(is_audit_report_task(
        "Code review of changes",
        true,
        TaskCategory::Research,
        None,
    ));
}

#[test]
fn read_only_audit_prompts_handle_case_spacing_and_punctuation() {
    for prompt in [
        "AUDIT THE API SURFACE",
        "  cross-audit the calldata",
        "cross-audit, the calldata",
    ] {
        assert!(is_audit_report_task(
            prompt,
            true,
            TaskCategory::Research,
            None,
        ));
    }
}

#[test]
fn prompt_only_read_only_audits_enable_report_mode() {
    for prompt in [
        "READ-ONLY audit.",
        "Read-only re-audit, round 3.",
        "Read-only audit of branch X",
        "Read only re-audit the current branch.",
        "Read-only comparative audit of the arbitrage module",
        "Read-only cross-audit. Work ONLY in the assigned branch.",
    ] {
        assert!(is_audit_report_task(
            prompt,
            false,
            TaskCategory::ComplexImpl,
            None,
        ));
    }
}

#[test]
fn prompt_only_report_mode_does_not_imply_dirty_enforcement_bypass() {
    assert!(!skips_dirty_enforcement(
        "Read-only comparative audit of parser.rs",
        false,
        TaskCategory::ComplexImpl,
    ));
}

#[test]
fn adversarial_auditor_prompt_enables_report_instruction_only() {
    let prompt = "You are an ADVERSARIAL, read-only code auditor. Do NOT modify any code. Audit the report mode feature on the CURRENT git branch against base main.";

    assert!(is_audit_report_task(
        prompt,
        false,
        TaskCategory::Research,
        None,
    ));
    assert!(instruction(prompt, false, TaskCategory::Research, None, None, None).is_some());
    assert!(!skips_dirty_enforcement(prompt, false, TaskCategory::Research));
}

#[test]
fn audit_instruction_gates_verdict_on_impact() {
    let prompt = "Read-only audit of commit abc123. Do not edit files.";
    let text = instruction(prompt, true, TaskCategory::Research, None, None, None).expect("report mode");
    for line in ["- high: ", "- medium: ", "- low: "] {
        assert!(text.contains(line), "missing impact level {line}");
    }
    assert!(text.contains("the trigger (the concrete input or sequence of states), the actor"));
    assert!(text.contains("any finding without a concrete trigger"));
    assert!(text.contains("only a high-impact finding justifies FIX or BLOCK"));
    assert!(text.contains("it must show this version is worse than the one before it"));
    assert!(text.contains("including one this change reduces but does not remove"));
    assert!(!text.contains("ordered by severity"));
    assert!(text.len() < 1000);
}

#[test]
fn stable_or_unset_stage_keeps_the_full_audit_bar() {
    let prompt = "Read-only audit of commit abc123. Do not edit files.";
    let unset = instruction(prompt, true, TaskCategory::Research, None, None, None).expect("report");
    let stable = instruction(prompt, true, TaskCategory::Research, None, None, Some(ProjectStage::Stable));
    assert_eq!(stable.as_deref(), Some(unset.as_str()));
    assert!(!unset.contains("Project stage:"));
}

#[test]
fn early_stages_narrow_the_high_rating_after_the_full_text() {
    let prompt = "Read-only audit of commit abc123. Do not edit files.";
    let base = instruction(prompt, true, TaskCategory::Research, None, None, None).expect("report");
    for (stage, marker, main_path) in [
        (ProjectStage::Prototype, "Project stage: prototype", "unable to do what it was made for"),
        (ProjectStage::Experimental, "Project stage: experimental", "breaks a main path that worked before"),
    ] {
        let text = instruction(prompt, true, TaskCategory::Research, None, None, Some(stage)).expect("report");
        let calibration = text.strip_prefix(base.as_str()).expect("stage text follows the full bar");
        assert!(calibration.contains(marker));
        assert!(calibration.contains("loses or corrupts data"));
        assert!(calibration.contains("breaks a security boundary"));
        assert!(calibration.contains(main_path));
        assert!(calibration.contains("it is SHIP unless such a high finding exists."));
    }
}

#[test]
fn stage_does_not_turn_a_write_task_into_a_report() {
    let prompt = "Implement the parser.";
    let text = instruction(prompt, false, TaskCategory::ComplexImpl, None, None, Some(ProjectStage::Prototype));
    assert!(text.is_none());
}

#[test]
fn counter_examples_stay_out_of_report_mode() {
    for prompt in [
        "add an audit log",
        "Add a read-only audit log viewer",
        "Add unit tests for the read-only audit module",
        "review and refactor this module",
    ] {
        assert!(!is_audit_report_task(
            prompt,
            false,
            TaskCategory::ComplexImpl,
            None,
        ));
        assert!(!skips_dirty_enforcement(
            prompt,
            false,
            TaskCategory::ComplexImpl,
        ));
    }
}

#[test]
fn common_write_verbs_before_read_only_audit_stay_out_of_report_mode() {
    for prompt in [
        "Make changes to the read-only audit logic",
        "Optimize the read-only audit logic",
        "Generate tests for the read-only audit logic",
        "Setup fixtures for the read-only audit logic",
        "Document the read-only audit logic",
    ] {
        assert!(!is_audit_report_task(
            prompt,
            false,
            TaskCategory::ComplexImpl,
            None,
        ));
    }
}

#[test]
fn scaffolding_suppression_distinguishes_negated_and_active_write_intent() {
    for prompt in [
        "READ-ONLY audit. Do not modify, commit, or amend anything in any checkout.",
        "Read-only re-audit, round 3. Read ONLY <path>. Do not write, commit or push anywhere.",
        "Read-only comparative audit of the arbitrage module in this repo.",
        "Read-only cross-audit. Work ONLY in <path>.",
        "Read-only adversarial audit of commit 3ec12a8, without modifying anything.",
    ] {
        assert!(suppresses_implementation_scaffolding(prompt, false, None), "{prompt}");
    }

    for prompt in [
        "Read-only audit of the codebase, then fix the security bug.",
        "Add tests for the read-only audit module",
        "make changes to the read-only audit logic",
        "Do a code review of the auth module, then fix the security bug",
    ] {
        assert!(!suppresses_implementation_scaffolding(prompt, false, None), "{prompt}");
    }
}

#[test]
fn apply_defaults_sets_result_file_once() {
    let mut args = RunArgs {
        prompt: "Review the implementation and list findings.".to_string(),
        read_only: true,
        ..Default::default()
    };

    assert!(apply_defaults(&mut args, TaskCategory::Research));
    assert_eq!(args.result_file.as_deref(), Some(DEFAULT_AUDIT_RESULT_FILE));
}

#[test]
fn apply_defaults_skips_result_file_when_output_is_set() {
    let mut args = RunArgs {
        prompt: "Review the implementation and list findings.".to_string(),
        read_only: true,
        output: Some("report.md".to_string()),
        ..Default::default()
    };

    assert!(apply_defaults(&mut args, TaskCategory::Research));
    assert_eq!(args.result_file, None);
}

#[test]
fn read_only_host_report_is_inside_task_directory() {
    assert_eq!(task_result_file("t-123"), crate::support::paths::task_dir("t-123").join("result.md")
        .to_string_lossy());
}
