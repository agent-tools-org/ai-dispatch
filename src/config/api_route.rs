// Named Claude API accounts and validation for [[api_route]] configuration.
// Secrets stay in the keychain or an `ant` profile; this module holds identifiers only.
use crate::types::AgentKind;
use anyhow::{Context, Result, bail};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiRoute {
    pub id: String,
    pub agent: String,
    pub keychain_service: Option<String>,
    pub keychain_account: Option<String>,
    pub ant_profile: Option<String>,
    pub monthly_budget_usd: f64,
    #[serde(default)]
    pub over_budget: OverBudget,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OverBudget {
    #[default]
    Stop,
    Bill,
}

impl ApiRoute {
    pub(crate) fn account(&self) -> &str {
        self.keychain_account.as_deref().unwrap_or(&self.id)
    }

    pub(crate) fn helper_command(&self) -> Result<String> {
        self.validate()?;
        match (&self.keychain_service, &self.ant_profile) {
            (Some(service), None) => Ok(format!(
                "/usr/bin/security find-generic-password -s {service} -a {} -w",
                self.account(),
            )),
            (None, Some(profile)) => ant::helper_command(profile),
            _ => bail!("API route {}: set exactly one of keychain_service or ant_profile", self.id),
        }
    }

    fn validate(&self) -> Result<()> {
        if self.agent != "claude" {
            bail!("API route {}: only agent = \"claude\" is supported", self.id);
        }
        if self.id.is_empty()
            || !self.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || AgentKind::parse_str(&self.id).is_some()
        {
            bail!("API route id must be a unique non-builtin name using letters, digits and hyphens");
        }
        if !self.monthly_budget_usd.is_finite() || self.monthly_budget_usd <= 0.0 {
            bail!(
                "API route {}: monthly_budget_usd must be positive and finite",
                self.id
            );
        }
        match (&self.keychain_service, &self.ant_profile) {
            (Some(service), None) => {
                for (field, value) in [("keychain_service", service.as_str()), ("keychain_account", self.account())] {
                    check_word(&self.id, field, value)?;
                }
            }
            (None, Some(profile)) => {
                if self.keychain_account.is_some() {
                    bail!("API route {}: keychain_account requires keychain_service", self.id);
                }
                check_word(&self.id, "ant_profile", profile)?;
                if profile.starts_with(['-', '.']) {
                    bail!("API route {}: ant_profile must not start with '-' or '.'", self.id);
                }
            }
            _ => bail!("API route {}: set exactly one of keychain_service or ant_profile", self.id),
        }
        Ok(())
    }
}

fn check_word(id: &str, field: &str, value: &str) -> Result<()> {
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        bail!("API route {id}: {field} must match [A-Za-z0-9._-]+");
    }
    Ok(())
}

pub(crate) fn validate_routes(routes: &[ApiRoute]) -> Result<()> {
    let mut ids = std::collections::HashSet::new();
    for route in routes {
        route.validate()?;
        if !ids.insert(&route.id) {
            bail!("duplicate API route {}", route.id);
        }
    }
    Ok(())
}

pub(crate) fn find(id: &str) -> Result<Option<ApiRoute>> {
    Ok(super::load_config()?
        .api_route
        .into_iter()
        .find(|route| route.id == id))
}

pub(crate) fn find_for_dispatch(id: &str) -> Result<Option<ApiRoute>> {
    if AgentKind::parse_str(id).is_some() {
        return Ok(None);
    }
    let path = crate::support::paths::config_path();
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&path)?;
    let value: toml::Value = toml::from_str(&content)?;
    let Some(routes) = value.get("api_route").and_then(toml::Value::as_array) else {
        return Ok(None);
    };
    let mut matching = routes
        .iter()
        .filter(|route| route.get("id").and_then(toml::Value::as_str) == Some(id));
    let Some(route) = matching.next() else {
        return Ok(None);
    };
    if matching.next().is_some() {
        bail!("duplicate API route {id}");
    }
    let route: ApiRoute = route
        .clone()
        .try_into()
        .with_context(|| format!("Invalid API route {id}"))?;
    route.validate()?;
    Ok(Some(route))
}

#[path = "api_route_ant.rs"]
mod ant;

#[cfg(test)]
#[path = "api_route_tests.rs"]
mod tests;
