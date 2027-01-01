//! Decisions taken by the player, read back from the state they leave behind.
//! A legislature promise counts as kept only when one of them made it possible.

use crate::campaign::{CampaignAction, CampaignState};
use crate::diplomacy::{treaty_kind_label, DiplomacyState, TreatyKind};
use crate::economy::{
    budget_rate_of, tax_field_label, tax_rate_of, NationEconomy, BUDGET_FIELDS, TAX_FIELDS,
};
use crate::nexus::{doctrine_node, DoctrinePath, NexusState, ScenarioId};

/// What a promise is about, and so which decisions can explain it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Energy,
    Economy,
    Campaign,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// Stable identity: a key missing from the opening snapshot is a new decision.
    pub key: String,
    pub label: String,
    energy: bool,
    campaign: bool,
    /// Major turning point (war, annexation, default, crisis, red phone) (#203).
    pub major: bool,
    /// Day the major event occurred, if any.
    pub day: Option<u32>,
    /// Absolute impact magnitude for ordering causes by weight.
    pub weight: f64,
}

impl Choice {
    fn new(key: String, label: String, energy: bool) -> Self {
        Self {
            key,
            label,
            energy,
            campaign: false,
            major: false,
            day: None,
            weight: 0.0,
        }
    }

    pub fn concerns(&self, area: Area) -> bool {
        match area {
            Area::Energy => self.energy,
            Area::Economy => !self.campaign,
            Area::Campaign => self.campaign,
        }
    }
}

/// Decisions visible on the nation and on the electoral campaign.
pub fn domestic(nation: &NationEconomy, campaign: &CampaignState) -> Vec<Choice> {
    let mut choices = Vec::new();
    // Exclude power plants acquired through annexation so they never read as built (#203).
    let built_plants = nation.plant_count().saturating_sub(nation.annexed_plants);
    for number in 1..=built_plants {
        choices.push(Choice::new(
            format!("plant:{number}"),
            "una nuova centrale elettrica".into(),
            true,
        ));
    }
    for (idx, event) in nation.major_events.iter().enumerate() {
        let weight = event.approval_delta.abs() * 2.0
            + event.cash_delta_b.abs()
            + event.gdp_delta_b.abs() * 0.5
            + event.spread_delta_bps.abs() * 0.25;
        let energy = matches!(event.kind.as_str(), "annexation")
            || event.label.to_lowercase().contains("energia")
            || event.label.to_lowercase().contains("gas")
            || event.label.to_lowercase().contains("scorte");
        choices.push(Choice {
            key: format!("major:{}:{}:{idx}", event.kind, event.day),
            label: event.display_text(),
            energy,
            campaign: matches!(event.kind.as_str(), "crisis" | "red_phone" | "default"),
            major: true,
            day: Some(event.day),
            weight,
        });
    }
    for law in crate::laws::catalog() {
        if nation.has_law(law.id) {
            choices.push(Choice::new(
                format!("law:{}", law.id),
                format!("la legge «{}»", law.title),
                law.category() == crate::laws::Category::Energy,
            ));
        }
    }
    for field in TAX_FIELDS {
        if let Some(rate) = tax_rate_of(nation, field) {
            choices.push(Choice::new(
                format!("tax:{field}:{rate:.2}"),
                format!("la manovra su {}", tax_field_label(field)),
                field == "excise",
            ));
        }
    }
    for field in BUDGET_FIELDS {
        if let Some(rate) = budget_rate_of(nation, field) {
            choices.push(Choice::new(
                format!("budget:{field}:{rate:.2}"),
                format!("la spesa per {}", tax_field_label(field)),
                field == "infrastructure",
            ));
        }
    }
    let mut orders: Vec<(&String, &u32)> = nation
        .last_cabinet_action_day
        .iter()
        .filter(|(key, _)| *key != crate::cabinet::INTEL_REPORT_KEY)
        .collect();
    orders.sort();
    for (key, day) in orders {
        choices.push(Choice::new(
            format!("cabinet:{key}:{day}"),
            "una direttiva o missione di governo".into(),
            key.contains("energy"),
        ));
    }
    for action in CampaignAction::ALL {
        if let Some(day) = campaign.cooldowns.get(action.id()) {
            choices.push(Choice {
                key: format!("campaign:{}:{day}", action.id()),
                label: format!("l’azione di campagna «{}»", action.title()),
                energy: false,
                campaign: true,
                major: false,
                day: None,
                weight: 0.0,
            });
        }
    }
    let mut opp_entries: Vec<(&String, &u32)> = campaign.opposition_cooldowns.iter().collect();
    opp_entries.sort();
    for (id, day) in opp_entries {
        choices.push(Choice {
            key: format!("opposition:{id}:{day}"),
            label: "un’iniziativa parlamentare d’opposizione".into(),
            energy: false,
            campaign: true,
            major: false,
            day: None,
            weight: 0.0,
        });
    }
    choices
}

/// Decisions that live outside the nation: doctrine, straits and treaties.
pub fn strategic(player: &str, nexus: &NexusState, diplomacy: &DiplomacyState) -> Vec<Choice> {
    let mut choices = Vec::new();
    for node in nexus
        .unlocked_doctrines
        .iter()
        .filter_map(|id| doctrine_node(id))
    {
        choices.push(Choice::new(
            format!("doctrine:{}", node.id),
            format!("la dottrina «{}»", node.title),
            matches!(
                node.path,
                DoctrinePath::NuclearRenaissance | DoctrinePath::MaritimeHub
            ),
        ));
    }
    // Only the player can unfreeze the straits a scenario opens with.
    if matches!(
        nexus.scenario,
        ScenarioId::EnergyCrisis2026 | ScenarioId::GlobalStorm
    ) && !nexus.chokepoints.iter().any(|cp| cp.persistent)
    {
        choices.push(Choice::new(
            "straits".into(),
            "l’intervento sugli stretti".into(),
            true,
        ));
    }
    for treaty in &diplomacy.treaties {
        if treaty.active && (treaty.a == player || treaty.b == player) {
            choices.push(Choice::new(
                format!(
                    "treaty:{}:{}:{:?}:{}:{}",
                    treaty.a, treaty.b, treaty.kind, treaty.level, treaty.expires_day
                ),
                format!("il trattato di {}", treaty_kind_label(treaty.kind)),
                treaty.kind == TreatyKind::EnergyCorridor,
            ));
        }
    }
    choices
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::economy_for;
    use crate::mandate::{build_quarterly_report, MandateState};
    use crate::news::{NewsDraft, NewsLog};

    #[test]
    fn annexed_plants_are_not_counted_as_built() {
        let mut nation = economy_for("380").expect("Italy");
        let base_plants = nation.plant_count();
        let campaign = CampaignState::default();
        let before_count = domestic(&nation, &campaign)
            .iter()
            .filter(|c| c.key.starts_with("plant:"))
            .count();
        assert_eq!(before_count, base_plants as usize);

        let mut loser = economy_for("788").expect("Tunisia");
        let gained = loser.plant_count();
        nation.absorb_share(&mut loser, 1.0);
        assert_eq!(nation.plant_count(), base_plants + gained);
        assert_eq!(nation.annexed_plants, gained);

        let after_count = domestic(&nation, &campaign)
            .iter()
            .filter(|c| c.key.starts_with("plant:"))
            .count();
        assert_eq!(after_count, base_plants as usize);
    }

    #[test]
    fn major_events_surface_in_choices_and_quarterly_report_puts_war_first() {
        let mut nation = economy_for("380").expect("Italy");
        let campaign = CampaignState::default();
        nation.record_major_event(
            20,
            "crisis",
            "Crisi «Scudo gas» — Varo scudo",
            12.0,
            -6.5,
            0.0,
            0.0,
        );
        nation.record_major_event(35, "war", "Guerra dichiarata a Tunisia", 0.0, 0.0, 0.0, 0.0);
        nation.record_major_event(
            50,
            "annexation",
            "Annessione di Tunisia",
            0.0,
            0.0,
            52.0,
            0.0,
        );
        nation.record_major_event(
            60,
            "default",
            "Default sovrano: commissariamento Troika",
            -10.0,
            20.0,
            0.0,
            180.0,
        );

        let list = domestic(&nation, &campaign);
        assert!(list.iter().any(|c| c.major && c.key.contains(":crisis:")));
        assert!(list.iter().any(|c| c.major && c.key.contains(":war:")));
        assert!(list
            .iter()
            .any(|c| c.major && c.key.contains(":annexation:")));
        assert!(list.iter().any(|c| c.major && c.key.contains(":default:")));

        let mut news = NewsLog::default();
        for i in 0..6 {
            news.push_draft(&NewsDraft {
                day: 70 + i,
                category: "economy",
                severity: "warning",
                title: format!("Notizia minore {i}"),
                body: "Dettaglio".into(),
                nation_iso: "380".into(),
            });
        }
        let mandate = MandateState::default();
        let report = build_quarterly_report(&mandate, &nation, &campaign, &news, 90);
        assert!(
            report.highlights[0].contains("Guerra dichiarata a Tunisia"),
            "war must lead quarterly highlights: {:?}",
            report.highlights
        );
        assert!(report
            .highlights
            .iter()
            .any(|h| h.contains("Annessione di Tunisia")));
        assert!(report
            .highlights
            .iter()
            .any(|h| h.contains("Default sovrano")));
    }
}
