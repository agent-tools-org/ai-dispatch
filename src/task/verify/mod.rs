// Verification runner: checks agent output by running a command in the worktree.
// Supports auto-detect for Rust, Node, and Python projects.

use anyhow::{Context, Result};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use crate::runtime::process::guard::ProcessGuard;
use crate::store::Store;
use crate::types::{TaskId, TaskStatus, VerifyStatus};

mod budget;
mod output;
pub(crate) mod infrastructure;
use output::spawn_output_reader;
use crate::runtime::remote_build::LockQueue;
pub(crate) use budget::VerifyBudget;

pub(crate) static VERIFY_LOCK: Mutex<()> = Mutex::new(());
pub(crate) const VERIFY_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
#[cfg_attr(test, derive(Default))]
pub struct VerifyResult {
    pub success: bool,
    /// True when the verify command was killed by the wall-clock cap.
    /// Distinct from `success == false`: a timeout did not finish, so it is not
    /// evidence that the change under test is broken.
    pub timed_out: bool,
    pub output: String,
    pub command: String,
    pub(crate) infrastructure_failure: bool,
    pub(crate) rbox_result: Option<crate::runtime::remote_build::exec_result::ExecResults>,
    pub(crate) exit_code: Option<i32>,
}

/// Run a verification command in the given worktree directory.
/// If `command` is None, auto-detect based on project files.
pub fn run_verify(
    worktree_path: &Path,
    command: Option<&str>,
    cargo_target_dir: Option<&str>,
    container_name: Option<&str>,
) -> Result<VerifyResult> {
    run_verify_with_timeout(
        worktree_path,
        command,
        cargo_target_dir,
        container_name,
        VERIFY_TIMEOUT,
    )
}
pub(crate) fn run_verify_with_timeout(
    worktree_path: &Path,
    command: Option<&str>,
    cargo_target_dir: Option<&str>,
    container_name: Option<&str>,
    timeout: Duration,
) -> Result<VerifyResult> {
    run_verify_with_env(
        worktree_path,
        command,
        cargo_target_dir,
        container_name,
        VerifyBudget::Duration(timeout),
        &[],
    )
}

pub(crate) fn run_verify_with_env(
    worktree_path: &Path, command: Option<&str>, cargo_target_dir: Option<&str>,
    container_name: Option<&str>, budget: VerifyBudget, env: &[(String, String)],
) -> Result<VerifyResult> {
    if command.is_some_and(|command| command.trim() == "skip") {
        return Ok(VerifyResult {
            success: false,
            timed_out: false,
            output: "Configured verify command was 'skip' and did not run".to_string(),
            command: "skip".to_string(),
            infrastructure_failure: false,
            rbox_result: None,
            exit_code: None,
        });
    }
    let Some((cmd_str, mut cmd)) =
        build_verify_command(worktree_path, command, container_name, cargo_target_dir)?
    else {
        return Ok(VerifyResult {
            success: true,
            timed_out: false,
            output: "No project file detected, skipping verification".to_string(),
            command: "skip".to_string(),
            infrastructure_failure: false,
            rbox_result: None,
            exit_code: None,
        });
    };

    if container_name.is_none() {
        crate::agent::apply_cargo_target_env(&mut cmd, cargo_target_dir);
    }

    cmd.envs(env.iter().cloned());
    execute_verify(cmd, cmd_str, worktree_path, budget)
}

fn execute_verify(
    mut cmd: Command, cmd_str: String, worktree_path: &Path, budget: VerifyBudget,
) -> Result<VerifyResult> {
    let _lock = VERIFY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    cmd.current_dir(worktree_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if budget.expired() {
        return Ok(VerifyBudget::no_launch(cmd_str));
    }
    let mut guard = ProcessGuard::spawn(&mut cmd)
        .with_context(|| format!("Failed to run verify command: {cmd_str}"))?;
    let queue = std::sync::Arc::new(LockQueue::default());
    let reader = spawn_output_reader(guard.child_mut(), queue.clone())?;
    let (status, timeout) = budget.wait(&mut guard, &queue)?;
    let timed_out = status.is_none();
    let combined = match reader.join() {
        Ok(result) => result?,
        Err(_) => return Err(anyhow::anyhow!("verify output reader thread panicked")),
    };
    let exit_code = status.as_ref().and_then(|status| status.code());
    let combined = if timed_out {
        format!(
            "{combined}\nVerification timed out after {} seconds",
            timeout.as_secs().max(1)
        )
    } else {
        combined
    };
    let success = status.as_ref().is_some_and(|status| status.success());
    Ok(VerifyResult {
        success,
        timed_out,
        output: combined,
        command: cmd_str,
        infrastructure_failure: false,
        rbox_result: None,
        exit_code,
    })
}

/// Format a concise pass/fail report from verification result.
pub fn format_verify_report(result: &VerifyResult) -> String {
    let status = if result.infrastructure_failure {
        "INFRASTRUCTURE"
    } else if result.timed_out {
        "TIMEOUT"
    } else if result.success {
        "PASS"
    } else {
        "FAIL"
    };
    let mut report = format!("Verify {status} ({}):", result.command);
    if !result.success || result.timed_out {
        // Show last 20 lines of output on failure / timeout
        let lines: Vec<&str> = result.output.lines().collect();
        let start = lines.len().saturating_sub(20);
        if start > 0 {
            report.push_str(&format!("\n  ... ({start} lines omitted)"));
        }
        for line in &lines[start..] {
            report.push_str(&format!("\n  {line}"));
        }
    }
    report
}

/// Update the task's verify_status based on the latest verify result.
pub fn record_verify_status(store: &Store, task_id: &TaskId, result: &VerifyResult) {
    // `auto` can resolve to `skip`, and the caller cannot know that in advance.
    // Record it, so a task that asked for verification and then legitimately
    // needed none reads as Skipped rather than sitting on the Pending marker.
    if result.command == "skip" && result.success {
        let _ = store.update_verify_status(task_id.as_str(), VerifyStatus::Skipped);
        return;
    }
    let status = if result.infrastructure_failure {
        VerifyStatus::InfrastructureFailure
    } else if result.timed_out {
        VerifyStatus::TimedOut
    } else if result.success {
        VerifyStatus::Passed
    } else {
        VerifyStatus::Failed
    };
    let _ = store.update_verify_status(task_id.as_str(), status);
}
/// Publish the agent result after verification, preserving any concurrent stop or failure.
pub fn enforce_verify_status(store: &Store, task_id: &TaskId) {
    if let Err(err) = settle_verification(store, task_id) {
        aid_error!("[aid] Failed to enforce verify result for {task_id}: {err}");
    }
}

pub(crate) fn settle_verification(store: &Store, task_id: &TaskId) -> Result<()> {
    let Some(task) = store.get_task(task_id.as_str())? else { return Ok(()) };
    if task.is_verifying() {
        anyhow::ensure!(task.verify_status != VerifyStatus::Pending,
            "Task {task_id} has no recorded verification result");
        let changed = store.finish_agent_verification(task_id.as_str(), task.verify_status)?;
        if !changed || !task.has_verify_failure() {
            return Ok(());
        }
        crate::task::lifecycle::salvage_failed_task(store, task_id);
    } else if task.status == TaskStatus::Done && task.has_verify_failure() {
        if !crate::task::lifecycle::fail_completed_verify_gate(store, task_id)? {
            return Ok(());
        }
    } else {
        return Ok(());
    }
    eprintln!("[aid] Task {task_id} failed because verification failed");
    Ok(())
}
fn auto_detect_command(path: &Path) -> String {
    if path.join("Cargo.toml").exists() {
        "cargo check".to_string()
    } else if path.join("package.json").exists() {
        "npm run build".to_string()
    } else if path.join("pyproject.toml").exists()
        || path.join("setup.py").exists()
        || path.join("setup.cfg").exists()
        || has_python_files(path) {
        "python3 -m compileall -q .".to_string()
    } else {
        "skip".to_string()
    }
}

fn has_python_files(path: &Path) -> bool {
    std::fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let entry_path = entry.path();
            is_python_file(&entry_path)
                || entry.file_type().ok().is_some_and(|file_type| {
                    file_type.is_dir()
                        && std::fs::read_dir(entry_path)
                            .ok()
                            .into_iter()
                            .flatten()
                            .flatten()
                            .any(|nested| is_python_file(&nested.path()))
                })
        })
}

fn is_python_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "py")
}

fn build_verify_command(
    worktree_path: &Path,
    command: Option<&str>,
    container_name: Option<&str>,
    cargo_target_dir: Option<&str>,
) -> Result<Option<(String, Command)>> {
    let cmd_str = match command {
        Some(c) => c.trim().to_string(),
        None => auto_detect_command(worktree_path),
    };
    if cmd_str == "skip" {
        return Ok(None);
    }
    anyhow::ensure!(!cmd_str.is_empty(), "verify command is empty");
    let cmd = if let Some(container_name) = container_name {
        crate::runtime::container::verify_in_container(
            container_name,
            worktree_path,
            &cmd_str,
            cargo_target_dir,
        )
    } else {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &cmd_str]);
        cmd
    };
    Ok(Some((cmd_str, cmd)))
}
#[cfg(test)]
#[path = "verify_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "verify_lock_tests.rs"]
mod lock_tests;
pub(crate) mod cargo;
