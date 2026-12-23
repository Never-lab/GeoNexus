use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::campaign::CampaignState;
use crate::economy::NationEconomy;

/// Legislature objectives and institutional defeat.
/// shortcut: outcome news stays out until the news panel exists
#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MandateState {
    pub objectives: Vec<Objective>,
    pub baseline_debt: f64,
    pub baseline_plants: u32,
    pub baseline_laws: u32,
    pub baseline_support: f64,
    pub streak: u32,
    pub outcome: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub metric: String,
    pub title: String,
    pub target: f64,
    pub current: f64,
    pub progress: u32,
    pub deadline: u32,
    pub done: bool,
    pub failed: bool,
}

pub fn evaluate(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
    month_end: bool,
) {
    if mandate.outcome.is_some() {
        return;
    }
    if mandate.objectives.is_empty() {
        open(mandate, nation, campaign, day);
    }
    let laws = law_count(nation);
    let new_laws = laws.saturating_sub(mandate.baseline_laws);
    let energy_action = nation.plant_count() > mandate.baseline_plants
        || nation.has_law("green_grid_act")
        || nation.has_law("nuclear_revival")
        || nation.has_law("energy_price_cap");
    let support = nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map(|party| party.support_pct)
        .unwrap_or(mandate.baseline_support);
    for objective in &mut mandate.objectives {
        if objective.done {
            continue;
        }
        let fulfilled = match objective.metric.as_str() {
            "energy_security" => {
                let pct = js_round(nation.energy_reserve_ratio * 100.0);
                objective.current = pct;
                let span = (objective.target - 90.0).max(4.0);
                let ratio = clamp((pct - 90.0) / span, 0.0, 1.0);
                objective.progress =
                    js_round(ratio * 70.0 + if energy_action { 30.0 } else { 0.0 }) as u32;
                pct >= objective.target && energy_action
            }
            "key_reform" => {
                objective.current = f64::from(new_laws);
                objective.progress =
                    js_round(f64::from(new_laws) / objective.target.max(1.0) * 100.0)
                        .clamp(0.0, 100.0) as u32;
                f64::from(new_laws) >= objective.target
            }
            "fiscal_sustainability" => {
                objective.current = round1(nation.monthly_balance_b);
                let balanced = nation.monthly_balance_b >= 0.0 && nation.spread_bps <= 145.0;
                let debt_cut = nation.debt_to_gdp_pct <= mandate.baseline_debt - 3.0
                    && nation.treasury_b >= 0.0;
                let bal = clamp((nation.monthly_balance_b + 8.0) / 8.0, 0.0, 1.0);
                let spread = clamp((220.0 - nation.spread_bps) / 75.0, 0.0, 1.0);
                let debt = clamp(
                    (mandate.baseline_debt - nation.debt_to_gdp_pct) / 3.0,
                    0.0,
                    1.0,
                );
                objective.progress =
                    js_round((bal * 65.0 + spread * 35.0).max(debt * 100.0)) as u32;
                balanced || debt_cut
            }
            "consensus_stability" => {
                objective.current = round1(nation.approval_pct);
                let approval = clamp((nation.approval_pct - 40.0) / 18.0, 0.0, 1.0);
                let stability = clamp((nation.stability_pct - 55.0) / 21.0, 0.0, 1.0);
                objective.progress = js_round(approval * 55.0 + stability * 45.0) as u32;
                nation.approval_pct >= 58.0
                    && nation.stability_pct >= 76.0
                    && nation.treasury_b >= 0.0
            }
            "opp_poll_surge" => {
                objective.current = round1(support);
                let gained = support - mandate.baseline_support;
                let needed = (objective.target - mandate.baseline_support).max(1.0);
                objective.progress = js_round(gained / needed * 100.0).clamp(0.0, 100.0) as u32;
                support >= objective.target
            }
            "opp_weaken_incumbent" => {
                objective.current = round1(nation.approval_pct);
                objective.progress =
                    js_round((56.0 - nation.approval_pct) / 14.0 * 100.0).clamp(0.0, 100.0) as u32;
                nation.approval_pct <= 42.0 || campaign.player_government
            }
            "opp_win_election" => {
                objective.current = if campaign.player_government { 1.0 } else { 0.0 };
                let span = clamp((support - mandate.baseline_support + 3.0) / 12.0, 0.0, 0.85);
                objective.progress = if campaign.player_government {
                    100
                } else {
                    js_round(span * 100.0) as u32
                };
                campaign.player_government
            }
            _ => false,
        };
        if fulfilled {
            objective.done = true;
            objective.failed = false;
            objective.progress = 100;
        } else {
            objective.progress = objective.progress.min(99);
            if day > objective.deadline {
                objective.failed = true;
            }
        }
    }
    if mandate.objectives.len() == 3 && mandate.objectives.iter().all(|objective| objective.done) {
        mandate.outcome = Some("Mandato compiuto".into());
        return;
    }
    if !campaign.player_government || !month_end {
        return;
    }
    let default = (nation.treasury_b <= -80.0 && nation.spread_bps >= 360.0)
        || (nation.debt_to_gdp_pct >= 180.0 && nation.treasury_b <= -45.0)
        || nation.treasury_b <= -120.0;
    let collapse = nation.unrest_pct >= 88.0 && nation.stability_pct <= 20.0;
    let red = nation.approval_pct <= 26.0 || nation.stability_pct <= 24.0;
    let acute = nation.stability_pct <= 14.0 || nation.approval_pct <= 16.0;
    if red {
        mandate.streak += 1;
    } else if nation.approval_pct > 28.0 && nation.stability_pct > 26.0 {
        mandate.streak = 0;
    }
    if default {
        mandate.outcome = Some("Default sovrano".into());
    } else if collapse {
        mandate.outcome = Some("Collasso istituzionale".into());
    } else if mandate.streak >= 2 || acute {
        mandate.outcome = Some("Caduta del governo".into());
    }
}

fn open(mandate: &mut MandateState, nation: &NationEconomy, campaign: &CampaignState, day: u32) {
    mandate.baseline_debt = nation.debt_to_gdp_pct;
    mandate.baseline_plants = nation.plant_count();
    mandate.baseline_laws = law_count(nation);
    mandate.baseline_support = nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map(|party| party.support_pct)
        .unwrap_or(20.0);
    let deadline_gov = (day + 360).max(nation.next_election_day.min(day + 720));
    if !campaign.player_government {
        let start = round1(mandate.baseline_support);
        let target = round1((start + 6.0).min(54.0));
        let deadline = (day + 180).max(nation.next_election_day);
        mandate.objectives = vec![
            objective(
                "opp_poll_surge",
                "Onda nei Sondaggi",
                target,
                start,
                deadline,
            ),
            objective(
                "opp_weaken_incumbent",
                "Logoramento dell’Esecutivo",
                42.0,
                round1(nation.approval_pct),
                deadline,
            ),
            objective(
                "opp_win_election",
                "Conquista del Governo",
                1.0,
                0.0,
                deadline + 30,
            ),
        ];
        return;
    }
    let start_energy = js_round(nation.energy_reserve_ratio * 100.0);
    let target_energy = if start_energy < 103.0 {
        106.0
    } else {
        (start_energy + 5.0).min(116.0)
    };
    let mut objectives = vec![
        objective(
            "energy_security",
            "Sicurezza della Rete Elettrica",
            target_energy,
            start_energy,
            deadline_gov,
        ),
        objective(
            "key_reform",
            "Riforme Chiave di Legislatura",
            2.0,
            0.0,
            deadline_gov,
        ),
    ];
    if nation.debt_to_gdp_pct >= 95.0 || nation.monthly_balance_b < -0.5 {
        objectives.push(objective(
            "fiscal_sustainability",
            "Sostenibilità Conti & Spread",
            0.0,
            round1(nation.monthly_balance_b),
            deadline_gov,
        ));
    } else {
        objectives.push(objective(
            "consensus_stability",
            "Crescita & Consenso Nazionale",
            58.0,
            round1(nation.approval_pct),
            deadline_gov,
        ));
    }
    mandate.objectives = objectives;
}

fn objective(metric: &str, title: &str, target: f64, current: f64, deadline: u32) -> Objective {
    Objective {
        metric: metric.into(),
        title: title.into(),
        target,
        current,
        progress: 0,
        deadline,
        done: false,
        failed: false,
    }
}

pub fn acknowledge(mandate: &mut MandateState, nation: &mut NationEconomy) {
    let Some(outcome) = mandate.outcome.take() else {
        return;
    };
    match outcome.as_str() {
        "Default sovrano" => nation.apply_default_bailout(),
        "Collasso istituzionale" | "Caduta del governo" => nation.apply_regime_stabilize(),
        _ => {}
    }
    if outcome != "Mandato compiuto" {
        mandate.streak = 0;
    }
}

fn law_count(nation: &NationEconomy) -> u32 {
    nation.law_ids.len() as u32
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round1(value: f64) -> f64 {
    (value * 10.0 + 0.5).floor() / 10.0
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::economy_for;

    fn italy() -> NationEconomy {
        economy_for("380").expect("italy")
    }

    #[test]
    fn italy_government_opens_energy_reforms_and_fiscal_objectives() {
        let nation = italy();
        let campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        assert_eq!(mandate.objectives.len(), 3);
        assert_eq!(mandate.objectives[0].metric, "energy_security");
        assert_eq!(mandate.objectives[0].target, 109.0);
        assert_eq!(mandate.objectives[0].current, 104.0);
        assert_eq!(mandate.objectives[0].deadline, 630);
        assert_eq!(mandate.objectives[0].progress, 52);
        assert_eq!(mandate.objectives[1].metric, "key_reform");
        assert_eq!(mandate.objectives[2].metric, "fiscal_sustainability");
        assert_eq!(mandate.baseline_plants, 6);
        assert_eq!(mandate.baseline_debt, 137.0);
        assert!(mandate.outcome.is_none());
    }

    #[test]
    fn sovereign_default_and_bailout_match_typescript() {
        let mut nation = italy();
        let campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        nation.treasury_b = -85.0;
        nation.spread_bps = 380.0;
        nation.debt_to_gdp_pct = 165.0;
        evaluate(&mut mandate, &nation, &campaign, 90, true);
        assert_eq!(mandate.outcome.as_deref(), Some("Default sovrano"));
        acknowledge(&mut mandate, &mut nation);
        assert!(mandate.outcome.is_none());
        assert!(nation.treasury_b > 0.0);
        assert_eq!(nation.treasury_b, 6.0);
        assert_eq!(nation.debt_to_gdp_pct, 153.0);
        assert_eq!(nation.spread_bps, 210.0);
    }

    #[test]
    fn no_confidence_needs_two_month_ends() {
        let mut nation = italy();
        let campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        nation.approval_pct = 22.0;
        nation.stability_pct = 23.0;
        evaluate(&mut mandate, &nation, &campaign, 60, true);
        assert_eq!(mandate.streak, 1);
        assert!(mandate.outcome.is_none());
        evaluate(&mut mandate, &nation, &campaign, 90, true);
        assert_eq!(mandate.streak, 2);
        assert_eq!(mandate.outcome.as_deref(), Some("Caduta del governo"));
    }
}
