// Prompt template loading plus shared prompt injections.
// Exports: list_templates(), load_template(), apply_template(), inject_* helpers.
// Deps: crate::support::paths, anyhow, std::fs.

use anyhow::{Context, Result};

use crate::support::sanitize;

fn templates_dir() -> std::path::PathBuf { crate::support::paths::aid_dir().join("templates") }

pub fn list_templates() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(templates_dir()) else { return vec![] };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("md")
            && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    names
}

pub fn load_template(name: &str) -> Result<String> {
    sanitize::validate_name(name, "template")?;
    let path = templates_dir().join(format!("{name}.md"));
    match std::fs::read_to_string(&path) {
        Ok(content) => Ok(content),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            anyhow::bail!("Template '{name}' not found in ~/.aid/templates/")
        }
        Err(err) => Err(err).with_context(|| format!("Failed to read template {}", path.display())),
    }
}

/// A template without `{{prompt}}` gets the caller brief appended, so it is never dropped.
pub fn apply_template(template_content: &str, user_prompt: &str) -> String {
    if template_content.contains("{{prompt}}") {
        template_content.replace("{{prompt}}", user_prompt)
    } else {
        format!("{template_content}\n\n{user_prompt}")
    }
}

pub fn estimate_tokens(text: &str) -> usize {
    text.len() / 4
}

pub fn milestone_instruction() -> &'static str {
    "\nFor major steps, send a separate chat line [MILESTONE] <progress>. Finish with the deliverable."
}

pub fn codex_guard() -> &'static str {
    "\nIf no edits are needed, reply NO_CHANGES_NEEDED: <reason>. Never make an empty commit."
}

pub fn git_staging_guard() -> &'static str {
    "\n[Git Staging Rule] Check `git status --porcelain` (`??`, `M`/`MM`).\n\
     If committing, include only this task's changes. Stage new files with `git add <newfile>`. \
     Avoid `git add -u` and preserve unrelated edits, including staged ones.\n"
}

pub fn text_edit_guard(prompt: &str) -> Option<&'static str> {
    let text_extensions = [".md", ".txt", ".toml", ".yaml", ".yml", ".json", ".cfg", ".ini", ".csv"];
    let lower = prompt.to_lowercase();
    if text_extensions.iter().any(|ext| lower.contains(ext)) {
        Some("\nEdit text and config files in place. Preserve unrelated content and structure.\n")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_template_replaces_placeholder() {
        assert_eq!(apply_template("Task:\n{{prompt}}", "fix the failing test"), "Task:\nfix the failing test");
    }

    #[test]
    fn apply_template_appends_brief_without_placeholder() {
        assert_eq!(apply_template("Be terse.", "fix the failing test"), "Be terse.\n\nfix the failing test");
    }

    #[test]
    fn text_edit_guard_triggers_for_md_files() {
        assert!(text_edit_guard("Edit README.md to add a section").is_some());
    }

    #[test]
    fn text_edit_guard_does_not_trigger_for_code() {
        assert!(text_edit_guard("Refactor the login function in auth.rs").is_none());
    }

    #[test]
    fn text_edit_guard_triggers_for_toml() {
        assert!(text_edit_guard("Update Cargo.toml version").is_some());
    }

    #[test]
    fn git_staging_guard_mentions_untracked_files() {
        let guard = git_staging_guard();
        assert!(guard.contains("git add <newfile>"));
        assert!(guard.contains("git add -u"));
        assert!(guard.contains("git status --porcelain"));
        assert!(guard.contains("M`/`MM"));
    }

    #[test]
    fn load_template_rejects_invalid_name() {
        let err = load_template("../escape").unwrap_err();
        assert!(err.to_string().contains("Invalid template name"));
    }
}
