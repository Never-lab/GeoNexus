//! The old single "welfare" budget split into four items (#241).
//!
//! `budget_welfare` stays the total every formula and save already uses; the
//! four items are shares of it, so a proportional cut (troika, AI, mandate)
//! keeps working and an older save only needs the default mix.

use super::{NationEconomy, SocialGroupId};

pub const WELFARE_FIELDS: [&str; 4] = [
    "pensions",
    "family_welfare",
    "business_aid",
    "worker_welfare",
];

/// Opening split of every nation: pensions, families, firms, employees.
pub(crate) const WELFARE_SHARES: [f64; 4] = [0.60, 0.15, 0.10, 0.15];

pub(crate) fn default_welfare_mix() -> [f64; 4] {
    WELFARE_SHARES
}

/// How much each item counts for a group (`None`: the whole country).
fn weights(group: Option<SocialGroupId>) -> [f64; 4] {
    match group {
        Some(SocialGroupId::Workers) => [0.5, 0.8, 0.1, 2.0],
        Some(SocialGroupId::Retirees) => [1.0, 0.1, 0.0, 0.05],
        _ => [0.6, 1.2, 0.0, 1.0],
    }
}

/// Weights of social unrest: what calms the streets.
const UNREST_WEIGHTS: [f64; 4] = [0.8, 1.2, 0.3, 1.2];

impl NationEconomy {
    pub(crate) fn welfare_item(&self, field: &str) -> Option<f64> {
        WELFARE_FIELDS
            .iter()
            .position(|key| *key == field)
            .map(|index| self.budget_welfare * self.welfare_mix[index])
    }

    pub(crate) fn set_welfare_item(&mut self, field: &str, rate: f64) -> bool {
        let Some(index) = WELFARE_FIELDS.iter().position(|key| *key == field) else {
            return false;
        };
        let mut items = self.welfare_mix.map(|share| share * self.budget_welfare);
        items[index] = rate;
        let total: f64 = items.iter().sum();
        if total > 0.0 {
            self.budget_welfare = total;
            self.welfare_mix = items.map(|item| item / total);
        }
        true
    }

    fn perceived(&self, weights: [f64; 4]) -> f64 {
        let weigh = |mix: [f64; 4]| -> f64 { mix.iter().zip(weights).map(|(a, b)| a * b).sum() };
        // Exactly the total while the mix is the opening one.
        self.budget_welfare * (weigh(self.welfare_mix) / weigh(WELFARE_SHARES))
    }

    /// Welfare as a group feels it, in the same % of GDP as the total.
    pub(crate) fn welfare_felt(&self, group: Option<SocialGroupId>) -> f64 {
        self.perceived(weights(group))
    }

    pub(crate) fn welfare_calm(&self) -> f64 {
        self.perceived(UNREST_WEIGHTS)
    }

    /// Points of GDP of one item above its opening share: zero at the start.
    pub(crate) fn welfare_tilt(&self, index: usize) -> f64 {
        (self.welfare_mix[index] - WELFARE_SHARES[index]) * self.budget_welfare
    }
}
