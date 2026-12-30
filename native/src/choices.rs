//! Decisions taken by the player, read back from the state they leave behind.
//! A legislature promise counts as kept only when one of them made it possible.

use crate::campaign::{CampaignAction, CampaignState};
use crate::diplomacy::{treaty_kind_label, DiplomacyState, TreatyKind};
use crate::economy::{
    budget_rate_of, player_iso, tax_field_label, tax_rate_of, NationEconomy, BUDGET_FIELDS,
    TAX_FIELDS,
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
}

impl Choice {
    fn new(key: String, label: String, energy: bool) -> Self {
        Self {
            key,
            label,
            energy,
            campaign: false,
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
    for number in 1..=nation.plant_count() {
        choices.push(Choice::new(
            format!("plant:{number}"),
            "una nuova centrale elettrica".into(),
            true,
        ));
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
        });
    }
    choices
}

/// Decisions that live outside the nation: doctrine, straits and treaties.
pub fn strategic(nexus: &NexusState, diplomacy: &DiplomacyState) -> Vec<Choice> {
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
    let player = player_iso();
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
