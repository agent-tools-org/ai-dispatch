// Family-sized advice inventory and observed-model history attribution.
// Reuses dispatch quota membership and the served-model cache; never probes.
use super::*;
use crate::agent::model_group::{groups_for_agent, model_group};
use crate::types::{MeteringShape, provider_for_cli};

fn grouped(kind: AgentKind) -> bool {
    provider_for_cli(kind).1 == MeteringShape::PerModelFamily
}

pub(super) fn models(kind: AgentKind, category: TaskCategory) -> Vec<Option<String>> {
    if !grouped(kind) {
        return vec![None];
    }
    let served = crate::agent::model_validation::load_from_disk_cache(kind).unwrap_or_else(|| {
        crate::routing::model_catalog::static_models_for_agent(&kind)
            .into_iter()
            .map(|row| row.model.to_string())
            .collect()
    });
    let mut families = std::collections::BTreeMap::<String, String>::new();
    for model in served {
        let Some(group) = model_group(kind, Some(&model)) else {
            continue;
        };
        let replace = families.get(group).is_none_or(|current| {
            strength(kind, &model, category) > strength(kind, current, category)
        });
        if replace {
            families.insert(group.to_string(), model);
        }
    }
    families.into_values().map(Some).collect()
}

fn strength(kind: AgentKind, model: &str, category: TaskCategory) -> (i64, i64, i32, String) {
    let score = model_capability_score(kind, model, category)
        .map(|value| (value * 1_000.0) as i64)
        .unwrap_or(-1);
    let preference = groups_for_agent(kind)
        .iter()
        .flat_map(|(_, models)| models.iter())
        .position(|id| *id == model)
        .map(|index| -(index as i64))
        .unwrap_or(i64::MIN);
    let effort = if model.ends_with("-high") {
        2
    } else if model.ends_with("-medium") {
        1
    } else {
        0
    };
    (score, preference, effort, model.to_string())
}

pub(super) fn attribute_history(
    ranked: &mut [RankedCandidate],
    store: Option<&Store>,
    kind: TaskCategory,
    costs: &HashMap<AgentKind, f64>,
) {
    let mut history: HashMap<_, FamilyHistory> = ranked.iter()
        .filter(|item| grouped(item.order.kind))
        .map(|item| {
            let key = family_key(item.order.kind, item.report.model.as_deref());
            (key, FamilyHistory::default())
        })
        .collect();
    if history.is_empty() {
        return;
    }
    if let Some(store) = store {
        let result = store.visit_model_outcomes(|agent, model, category, outcome| {
            if grouped(agent) && !outcome.is_unverified()
                && let Some(entry) = history.get_mut(&family_key(agent, Some(model)))
            {
                entry.record(outcome.is_success(), category == Some(kind.label()));
            }
        });
        if result.is_err() {
            // A partial history must not affect ranking.
            history.clear();
        }
    }
    for item in ranked.iter_mut().filter(|item| grouped(item.order.kind)) {
        let agent = item.order.kind;
        let key = family_key(agent, item.report.model.as_deref());
        let bonus = history.get(&key).map_or(0.0, FamilyHistory::bonus);
        let delta = bonus - item.report.breakdown.history_bonus;
        item.report.breakdown.history_bonus = bonus;
        item.report.breakdown.total += delta;
        item.report.score += delta;
        item.order.score += delta;
        let cost = costs.get(&agent).copied().unwrap_or(0.0);
        item.order.efficiency = cost_efficiency(item.order.score, cost);
    }
}

fn family_key(agent: AgentKind, model: Option<&str>) -> (AgentKind, Option<String>) {
    (agent, model_group(agent, model).map(str::to_owned))
}

#[derive(Default)]
struct FamilyHistory {
    total: usize,
    successes: usize,
    category_total: usize,
    category_successes: usize,
}

impl FamilyHistory {
    fn record(&mut self, success: bool, same_category: bool) {
        self.total += 1;
        self.successes += usize::from(success);
        if same_category {
            self.category_total += 1;
            self.category_successes += usize::from(success);
        }
    }

    fn bonus(&self) -> f64 {
        let (successes, total) = if self.category_total >= 5 {
            (self.category_successes, self.category_total)
        } else {
            (self.successes, self.total)
        };
        if total < 5 {
            return 0.0;
        }
        ((successes as f64 / total as f64 - 0.75) * 16.0).round().clamp(-5.0, 4.0)
    }
}
