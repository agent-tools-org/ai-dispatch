// Agent trait and registry for AI CLI adapters.
// Each agent knows how to build its CLI command and parse its output.

pub mod antigravity;
pub mod claude;
pub(crate) mod claude_events;
pub mod commandcode;
pub mod codex;
pub mod copilot;
pub mod cursor;
pub mod devin;
pub mod droid;
pub(crate) mod antigravity_response;
mod stream_text;
mod event_metadata;
pub(crate) mod completion_event;
pub(crate) mod removed;
pub mod grok;
pub mod kilo;
pub(crate) mod model_group;
pub(crate) mod family_route;
pub(crate) mod antigravity_observation;
pub(crate) mod model_validation;
pub mod mimocode;
pub mod opencode;
pub(crate) mod opencode_models;
pub(crate) mod opencode_overlay;
pub mod oz;
pub mod qwen;
mod qwen_support;
pub(crate) mod read_only;
pub(crate) mod custom;
pub(crate) mod cargo_target;
pub(crate) mod egress;
pub(crate) mod registry;
pub(crate) mod api_route;
pub mod classifier;
pub(crate) mod selection;
pub(crate) mod run_model;
pub(crate) mod stream_completion;
pub(crate) mod truncate;
pub(crate) mod response;
use anyhow::Result;
use std::collections::HashMap;
use std::process::Command;

use crate::prompt::scan::scan_for_injection;
use crate::types::*;
pub mod home_isolation;
pub(crate) mod env;
pub(crate) mod scratch;
pub(crate) mod env_identity;
pub(crate) mod env_redirects;
#[path = "binary.rs"]
mod binary;
pub(crate) use binary::{
    builtin_binary_owner, ensure_agent_binary_available, ensure_agent_binary_available_with,
    ensure_resolved_binary_available, ensure_resolved_binary_available_with,
};
pub(crate) use response::extract_response;
pub use binary::detect_agents;
pub(crate) use binary::{RouteBlocker, custom_route_blocker, route_inventory, routable_builtins};
#[cfg(test)]
pub(crate) use binary::DetectAgentsGuard;
#[allow(unused_imports)]
pub use env::{
    agent_has_fs_access, apply_cargo_target_env, apply_codex_home_env, apply_run_env,
    cargo_target_env_arg, is_rust_project, rust_build_cache_target_dir, set_git_ceiling,
    target_dir_for_worktree,
};
#[cfg(test)]
pub use env::shared_target_dir;
pub(crate) use env::{should_use_durable_codex_home, CliCommandOutput, CliCommandRunner};
/// Adapter trait for AI CLI tools
pub trait Agent: Send + Sync {
    fn kind(&self) -> AgentKind;
    /// Model passed when RunOpts.model is absent; None leaves it to the CLI/delegate.
    fn default_model(&self) -> Option<String> { None }
    /// Custom-agent id used as the rate-limit marker slug. Built-ins return
    /// `None` so markers stay `rate-limit-{as_str()}`.
    fn rate_limit_name(&self) -> Option<&str> {
        None
    }
    /// Whether this agent streams JSONL (true) or outputs a single JSON blob (false)
    fn streaming(&self) -> bool;
    /// Whether the running CLI consumes interactive input from its PTY.
    fn accepts_interactive_input(&self) -> bool;

    /// Interactive agents that read stdin mid-run can be nudged to unstick.
    /// An adapter may narrow this for agents that must not receive automatic nudges,
    /// but it can never widen the interactive-input capability.
    fn accepts_idle_nudge(&self) -> bool {
        self.accepts_interactive_input()
    }

    /// Build the OS command to execute this agent
    fn build_command(&self, prompt: &str, opts: &RunOpts) -> Result<Command>;
    /// Apply adapter environment constraints after shared launch environment setup.
    fn finalize_launch_env(&self, _cmd: &mut Command) {}
    /// Validated, immutable API-account identity captured when resolving this adapter.
    fn api_route(&self) -> Option<&crate::config::api_route::ApiRoute> { None }
    /// Validate the installed host CLI contract before a task row is claimed.
    fn validate_cli(&self, _model: Option<&str>, _run: &CliCommandRunner<'_>) -> Result<()> {
        Ok(())
    }
    /// Build a command with dispatch facts that affect agent-specific behavior.
    fn build_command_with_context(
        &self,
        prompt: &str,
        opts: &RunOpts,
        context: CommandContext,
    ) -> Result<Command> {
        Ok(scratch::grant_launch_dirs(self.build_command(prompt, opts)?, self.kind(), &context.writable_roots))
    }

    /// Parse a single line of output into an event (streaming agents only)
    fn parse_event(&self, task_id: &TaskId, line: &str) -> Option<TaskEvent>;

    /// Parse full agent output into completion info.
    /// Called by buffered finalize always, and by streaming finalize when exit code is 0.
    fn parse_completion(&self, _output: &str) -> CompletionInfo {
        CompletionInfo::new(TaskStatus::Done)
    }

    /// Whether the agent's private diagnostic log proves terminal failure.
    fn diagnostics_report_terminal_failure(&self, _output: &str) -> bool { false }

    fn served_models_fingerprint(&self) -> Option<String> { None }

    /// Query served models from CLI or local config.
    /// Returns Ok(Some(list)) if positively known, or Ok(None) if unqueryable.
    fn served_models(&self) -> Result<Option<Vec<String>>> {
        Ok(None)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CommandContext {
    pub durable_codex_home: bool,
    pub writable_roots: Vec<std::path::PathBuf>,
}
/// Env key naming the log aid will watch for proof the agent is alive.
pub const AGENT_LOG_ENV: &str = "AID_AGENT_LOG";

/// Hand an agent the log path aid will watch — but only when aid can read it back.
///
/// Sandbox remaps `AID_HOME`; containers do not mount `~/.aid`. A host path would be
/// unwritable inside and empty outside, so aid skips seeding. Buffered liveness does
/// not cover sandbox and container runs. Decision stays here so adapters stay dumb.
pub fn env_with_agent_log(
    env: Option<HashMap<String, String>>,
    task_id: &str,
    watchable: bool,
) -> Option<HashMap<String, String>> {
    if !watchable {
        return env;
    }
    let mut env = env.unwrap_or_default();
    env.insert(
        AGENT_LOG_ENV.to_string(),
        crate::support::paths::agent_log_path(task_id).to_string_lossy().into_owned(),
    );
    Some(env)
}

/// The log path aid promised to watch, if it gave one.
pub fn agent_log_from_opts(opts: &RunOpts) -> Option<&str> {
    opts.env.as_ref()?.get(AGENT_LOG_ENV).map(String::as_str).filter(|p| !p.is_empty())
}

#[derive(Debug, Clone)]
#[cfg_attr(test, derive(Default))]
pub struct RunOpts {
    pub dir: Option<String>,
    pub output: Option<String>,
    pub result_file: Option<String>,
    pub model: Option<String>,
    pub budget: bool,
    pub read_only: bool,
    /// The saved prompt already includes all applicable implementation instructions.
    pub prompt_composed: bool,
    /// Grants network access to agents whose launch has an OS network sandbox.
    pub network: bool,
    pub sandbox: bool,
    pub context_files: Vec<String>,
    pub session_id: Option<String>,
    pub env: Option<HashMap<String, String>>,
    pub env_forward: Option<Vec<String>>,
}

/// Get an agent adapter by kind
pub fn get_agent(kind: AgentKind) -> Box<dyn Agent> {
    match kind {
        AgentKind::Antigravity => Box::new(antigravity::AntigravityAgent),
        AgentKind::Codex => Box::new(codex::CodexAgent),
        AgentKind::CommandCode => Box::new(commandcode::CommandCodeAgent),
        AgentKind::Copilot => Box::new(copilot::CopilotAgent),
        AgentKind::Cursor => Box::new(cursor::CursorAgent),
        AgentKind::Qwen => Box::new(qwen::QwenAgent),
        AgentKind::OpenCode => Box::new(opencode_overlay::OpenCodeOverlayAgent::from_spec(opencode::spec())),
        AgentKind::Kilo => Box::new(kilo::agent()),
        AgentKind::MiMoCode => Box::new(mimocode::agent()),
        AgentKind::Droid => Box::new(droid::DroidAgent),
        AgentKind::Oz => Box::new(oz::OzAgent),
        AgentKind::Claude => Box::new(claude::ClaudeAgent),
        AgentKind::Grok => Box::new(grok::GrokAgent),
        AgentKind::Devin => Box::new(devin::DevinAgent),
        AgentKind::Custom => panic!("Custom agents must be resolved via resolve_agent()"),
    }
}

/// Embed context file contents into the prompt text for agents without native context file flags.
pub fn embed_context_in_prompt(prompt: &str, context_files: &[String]) -> anyhow::Result<String> {
    if context_files.is_empty() {
        return Ok(prompt.to_string());
    }
    let mut combined = prompt.to_string();
    for file in context_files {
        let contents = std::fs::read_to_string(file)?;
        let scan = scan_for_injection(&contents);
        for warning in &scan.warnings {
            aid_warn!(
                "[aid] ⚠ Context file {file}: {} (line {})",
                warning.pattern,
                warning.line_num
            );
        }
        if scan.has_critical {
            aid_warn!("[aid] ⚠ Critical injection pattern detected in {file} — content may be adversarial");
        }
        combined.push_str("\n\n[Context File: ");
        combined.push_str(file);
        combined.push_str("]\n");
        combined.push_str(&contents);
    }
    Ok(combined)
}

#[cfg(test)]
mod cursor_binary_tests;
#[cfg(test)]
mod binary_preflight_tests;
#[cfg(test)]
mod tests;
