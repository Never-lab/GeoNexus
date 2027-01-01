//! Monthly council of ministers, "why it changed" report and closing balance of
//! scenarios and legislatures (issue #90). Everything is stored inside
//! `MandateState`, so saves carry it without a field of their own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cabinet::Ministry;
use crate::campaign::CampaignState;
use crate::choices::{Area, Choice};
use crate::diplomacy::DiplomacyState;
use crate::economy::{compute_nation_breakdowns, format_billions, KpiFactor, NationEconomy};
use crate::events::scale_treasury_b;
use crate::mandate::{MandateState, PromiseStatus};
use crate::news::NewsDraft;
use crate::nexus::{evaluate_scenario_progress, NexusState, ScenarioId};
use crate::war::ActiveWars;

/// Most decisions one council can put on the table.
pub const MAX_PROPOSALS: usize = 3;
/// Days a scenario goal has to hold, like the promises of a legislature.
const GOAL_HOLD_DAYS: u32 = crate::mandate::PROMISE_HOLD_DAYS;
/// Monthly councils with at least one approved decision that a goal asks for.
pub const GOAL_SESSIONS: usize = 6;
/// Days before the same decision can come back to the table.
pub const REPEAT_DAYS: u32 = 90;
const MAX_RECORDS: usize = 60;

// ---------------------------------------------------------------------------
// Decisions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Approval(f64),
    Party(f64),
    Stability(f64),
    Unrest(f64),
    Cohesion(f64),
    /// Billions for an economy the size of Italy, scaled by GDP.
    Treasury(f64),
    Infrastructure(f64),
    Healthcare(f64),
    Education(f64),
    Military(f64),
    /// Points of electricity reserve, for `ENERGY_CONTRACT_DAYS`.
    Reserve(f64),
    Credibility(f64),
    Momentum(f64),
}

/// How long the extra supply of an energy contract lasts.
const ENERGY_CONTRACT_DAYS: u32 = 180;

impl Effect {
    /// `(label, expected value, unit)`.
    fn describe(self, gdp_b: f64) -> (&'static str, f64, &'static str) {
        match self {
            Self::Approval(v) => ("Consenso", v, " punti"),
            Self::Party(v) => ("Voti al tuo partito", v, " punti"),
            Self::Stability(v) => ("Stabilità", v, " punti"),
            Self::Unrest(v) => ("Tensioni", v, " punti"),
            Self::Cohesion(v) => ("Coesione di maggioranza", v, " punti"),
            Self::Treasury(v) => ("Cassa", scale_treasury_b(v, gdp_b), ""),
            Self::Infrastructure(v) => ("Infrastrutture", v, " punti"),
            Self::Healthcare(v) => ("Sanità", v, " punti"),
            Self::Education(v) => ("Istruzione", v, " punti"),
            Self::Military(v) => ("Difesa", v, " punti"),
            Self::Reserve(v) => ("Riserva elettrica", v, " punti"),
            Self::Credibility(v) => ("Credibilità", v, " punti"),
            Self::Momentum(v) => ("Slancio", v, " punti"),
        }
    }

    fn kpi(self) -> Option<Kpi> {
        match self {
            Self::Approval(_) | Self::Unrest(_) => Some(Kpi::Approval),
            Self::Treasury(_) => Some(Kpi::Treasury),
            Self::Reserve(_) => Some(Kpi::Energy),
            Self::Infrastructure(_) | Self::Education(_) => Some(Kpi::Gdp),
            Self::Stability(_) => Some(Kpi::Spread),
            _ => None,
        }
    }

    /// Apply `factor` times the expected value and return the change that the
    /// limits of each indicator really allowed.
    fn apply(
        self,
        nation: &mut NationEconomy,
        campaign: &mut CampaignState,
        title: &str,
        factor: f64,
    ) -> f64 {
        let value = self.describe(nation.gdp_b).1 * factor;
        let points = |slot: &mut f64, floor: f64| {
            let before = *slot;
            *slot = round2((before + value).clamp(floor, 100.0));
            *slot - before
        };
        match self {
            Self::Approval(_) => {
                let before = nation.approval_pct;
                nation.shift_approval(value);
                nation.approval_pct - before
            }
            Self::Party(_) => {
                let before = player_support(nation);
                crate::politics::boost_party_support(nation, value, 0.0);
                player_support(nation) - before
            }
            Self::Stability(_) => points(&mut nation.stability_pct, 0.0),
            Self::Unrest(_) => points(&mut nation.unrest_pct, 0.0),
            Self::Cohesion(_) => points(&mut nation.coalition_cohesion, 0.0),
            Self::Infrastructure(_) => points(&mut nation.infrastructure_quality, 0.0),
            Self::Healthcare(_) => points(&mut nation.healthcare_quality, 0.0),
            Self::Education(_) => points(&mut nation.education_quality, 0.0),
            Self::Military(_) => points(&mut nation.military_strength, 0.0),
            Self::Credibility(_) => points(&mut campaign.credibility, 10.0),
            Self::Momentum(_) => {
                let before = campaign.momentum;
                campaign.momentum = round2((before + value).clamp(-20.0, 20.0));
                campaign.momentum - before
            }
            Self::Treasury(_) => {
                let before = nation.treasury_b;
                nation.move_treasury(value);
                nation.treasury_b - before
            }
            Self::Reserve(_) => {
                let before = nation.energy_reserve_ratio;
                nation.add_energy_effect(title, value / 100.0, 0.0, ENERGY_CONTRACT_DAYS);
                (nation.energy_reserve_ratio - before) * 100.0
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uncertainty {
    Low,
    Medium,
    High,
}

impl Uncertainty {
    fn spread(self) -> f64 {
        match self {
            Self::Low => 0.10,
            Self::Medium => 0.30,
            Self::High => 0.60,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "bassa (±10%)",
            Self::Medium => "media (±30%)",
            Self::High => "alta (±60%)",
        }
    }
}

pub struct Decision {
    pub id: &'static str,
    pub title: &'static str,
    /// `{rete}` stands for the coverage of the grid: see `pitch_text`.
    pitch: &'static str,
    /// `None` for the shadow cabinet of an opposition party.
    pub ministry: Option<Ministry>,
    #[allow(dead_code)] // Legacy CP cost metadata retained for table alignment (#266).
    cost_cp: f64,
    /// Billions for an economy the size of Italy, scaled by GDP.
    cost_cash: f64,
    pub delay_days: u32,
    pub uncertainty: Uncertainty,
    effects: &'static [Effect],
    /// How much the country needs it now. Zero keeps it off the table; from
    /// 1.0 it can join another decision in the same month.
    need: fn(&NationEconomy) -> f64,
}

impl Decision {
    pub fn cost_cash_b(&self, nation: &NationEconomy) -> f64 {
        scale_treasury_b(self.cost_cash, nation.gdp_b)
    }

    pub fn pitch_text(&self, nation: &NationEconomy) -> String {
        let coverage = format!("{:.0}%", (nation.energy_reserve_ratio * 100.0).round());
        self.pitch.replace("{rete}", &coverage)
    }

    pub fn cost_text(&self, nation: &NationEconomy) -> String {
        let mut parts = Vec::new();
        if self.cost_cash > 0.0 {
            let cash = self.cost_cash_b(nation);
            let funding = crate::events::funding_for(nation, cash);
            if funding.borrowed_b > 0.01 {
                parts.push(format!(
                    "{} ({} cassa, {} aggiunto al debito)",
                    format_billions(cash),
                    format_billions(funding.cash_b),
                    format_billions(funding.borrowed_b)
                ));
            } else {
                parts.push(format!("{} dalla cassa", format_billions(cash)));
            }
        }
        if parts.is_empty() {
            "Nessun costo immediato".to_string()
        } else {
            parts.join(" e ")
        }
    }

    /// Range every effect can land in, once the delay is over.
    pub fn forecast_text(&self, nation: &NationEconomy) -> String {
        let spread = self.uncertainty.spread();
        self.effects
            .iter()
            .map(|effect| {
                let (label, value, unit) = effect.describe(nation.gdp_b);
                let low = value * (1.0 - spread);
                let high = value * (1.0 + spread);
                if matches!(effect, Effect::Treasury(_)) {
                    format!(
                        "{label} da {} a {}",
                        signed_billions(low),
                        signed_billions(high)
                    )
                } else {
                    format!("{label} da {low:+.1} a {high:+.1}{unit}")
                }
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// Why the player cannot approve it now. Cash shortfalls use the same debt
    /// financing rule as crisis choices (`events::funding_for`, #197).
    pub fn refusal(&self, nation: &NationEconomy) -> Option<String> {
        let cash = self.cost_cash_b(nation);
        if cash > 0.0 && nation.treasury_b < cash {
            let funding = crate::events::funding_for(nation, cash);
            if funding.borrowed_b <= 0.0 && nation.debt_to_gdp_pct >= 320.0 {
                return Some(format!(
                    "Cassa insufficiente e tetto debito raggiunto (servono {}, disponibili: {})",
                    format_billions(cash),
                    format_billions(nation.treasury_b)
                ));
            }
        }
        None
    }
}

const GOVERNMENT: &[Decision] = &[
    Decision {
        id: "energy_contract",
        title: "Contratto pluriennale per gas ed elettricità",
        pitch: "La rete copre il {rete} della domanda: il margine è stretto. Un contratto lungo ci copre per sei mesi, ma si paga subito.",
        ministry: Some(Ministry::Energy),
        cost_cp: 4.0,
        cost_cash: 1.2,
        delay_days: 45,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Reserve(5.0)],
        need: |n| (1.06 - n.energy_reserve_ratio) * 25.0,
    },
    Decision {
        id: "grid_works",
        title: "Cantieri su reti e trasporti",
        pitch: "Strade, ferrovie e linee elettriche frenano le imprese. I cantieri partono ora e rendono tra tre mesi.",
        ministry: Some(Ministry::Energy),
        cost_cp: 0.0,
        cost_cash: 2.0,
        delay_days: 90,
        uncertainty: Uncertainty::Low,
        effects: &[Effect::Infrastructure(2.5)],
        need: |n| (75.0 - n.infrastructure_quality) / 10.0,
    },
    Decision {
        id: "spending_review",
        title: "Revisione della spesa",
        pitch: "Il bilancio mensile è in rosso. Tagliamo gli sprechi: entrano soldi, ma qualcuno protesterà.",
        ministry: Some(Ministry::Economy),
        cost_cp: 10.0,
        cost_cash: 0.0,
        delay_days: 60,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Treasury(4.0), Effect::Approval(-1.2)],
        need: |n| {
            if n.monthly_balance_b < 0.0 {
                1.0 + (-n.monthly_balance_b / n.gdp_b.max(1.0) * 400.0).min(2.0)
            } else {
                0.0
            }
        },
    },
    Decision {
        id: "tax_evasion",
        title: "Piano contro l’evasione fiscale",
        pitch: "Incrociamo le banche dati. Il gettito può sorprenderci, in meglio o in peggio.",
        ministry: Some(Ministry::Economy),
        cost_cp: 8.0,
        cost_cash: 0.0,
        delay_days: 75,
        uncertainty: Uncertainty::High,
        effects: &[Effect::Treasury(3.0), Effect::Unrest(1.0)],
        need: |n| if n.treasury_b < 0.0 { 2.0 } else { 0.8 },
    },
    Decision {
        id: "waiting_lists",
        title: "Taglio delle liste d’attesa",
        pitch: "I cittadini aspettano mesi per una visita. Con turni aggiuntivi il miglioramento si vede in due mesi.",
        ministry: Some(Ministry::Health),
        cost_cp: 0.0,
        cost_cash: 1.5,
        delay_days: 60,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Healthcare(3.0), Effect::Approval(1.5)],
        need: |n| (78.0 - n.healthcare_quality) / 9.0,
    },
    Decision {
        id: "school_plan",
        title: "Piano per scuole e formazione",
        pitch: "Servono competenze per la prossima industria. È una spesa lenta, ma resta.",
        ministry: Some(Ministry::HeadOfGovernment),
        cost_cp: 0.0,
        cost_cash: 1.6,
        delay_days: 90,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Education(3.0), Effect::Approval(0.8)],
        need: |n| (78.0 - n.education_quality) / 10.0,
    },
    Decision {
        id: "social_table",
        title: "Tavolo con sindacati e piazze",
        pitch: "La tensione sale. Un accordo ora costa consenso e cassa, uno sciopero generale costa di più.",
        ministry: Some(Ministry::Interior),
        cost_cp: 8.0,
        cost_cash: 0.0,
        delay_days: 30,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Unrest(-6.0), Effect::Stability(2.0)],
        need: |n| (n.unrest_pct - 20.0) / 10.0,
    },
    Decision {
        id: "local_security",
        title: "Presidio delle periferie",
        pitch: "Più agenti e più servizi nei quartieri difficili: effetto modesto, ma sicuro.",
        ministry: Some(Ministry::Interior),
        cost_cp: 4.0,
        cost_cash: 0.8,
        delay_days: 45,
        uncertainty: Uncertainty::Low,
        effects: &[Effect::Stability(3.5)],
        need: |n| (68.0 - n.stability_pct) / 8.0,
    },
    Decision {
        id: "coalition_summit",
        title: "Vertice di maggioranza",
        pitch: "Gli alleati si smarcano. Un nuovo patto può ricompattarli, se tengono la parola.",
        ministry: Some(Ministry::HeadOfGovernment),
        cost_cp: 9.0,
        cost_cash: 0.0,
        delay_days: 30,
        uncertainty: Uncertainty::High,
        effects: &[Effect::Cohesion(8.0)],
        need: |n| (68.0 - n.coalition_cohesion) / 7.0,
    },
    Decision {
        id: "household_bonus",
        title: "Sostegno a famiglie e bollette",
        pitch: "Il consenso cala perché i conti di casa non tornano. Un aiuto mirato si sente in fretta.",
        ministry: Some(Ministry::Economy),
        cost_cp: 0.0,
        cost_cash: 2.5,
        delay_days: 45,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Approval(3.0)],
        need: |n| (52.0 - n.approval_pct) / 3.0,
    },
    Decision {
        id: "readiness",
        title: "Prontezza delle forze armate",
        pitch: "Scorte e addestramento sono sotto il livello di guardia. Meglio rimediare prima che serva.",
        ministry: Some(Ministry::Defense),
        cost_cp: 0.0,
        cost_cash: 2.0,
        delay_days: 60,
        uncertainty: Uncertainty::Low,
        effects: &[Effect::Military(4.0)],
        need: |n| n.war_count * 2.0 + (62.0 - n.military_strength).max(0.0) / 8.0,
    },
    Decision {
        id: "justice_reform",
        title: "Processi più rapidi",
        pitch: "Tribunali lenti allontanano investimenti e fiducia. La riforma divide, ma può pagare.",
        ministry: Some(Ministry::Justice),
        cost_cp: 12.0,
        cost_cash: 0.0,
        delay_days: 120,
        uncertainty: Uncertainty::High,
        effects: &[Effect::Stability(3.0), Effect::Approval(1.2)],
        need: |_| 0.9,
    },
    Decision {
        id: "trade_mission",
        title: "Missione commerciale all’estero",
        pitch: "Porto le nostre imprese dai partner principali: qualche contratto tornerà in cassa.",
        ministry: Some(Ministry::Foreign),
        cost_cp: 5.0,
        cost_cash: 0.4,
        delay_days: 60,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Treasury(1.8)],
        need: |_| 0.75,
    },
    Decision {
        id: "cyber_shield",
        title: "Scudo informatico per lo Stato",
        pitch: "Ospedali e ministeri sono esposti. Una difesa comune costa poco e riduce i rischi.",
        ministry: Some(Ministry::Intelligence),
        cost_cp: 0.0,
        cost_cash: 0.6,
        delay_days: 60,
        uncertainty: Uncertainty::Low,
        effects: &[Effect::Stability(1.5)],
        need: |_| 0.7,
    },
];

const OPPOSITION: &[Decision] = &[
    Decision {
        id: "opp_programme",
        title: "Programma di governo alternativo",
        pitch: "Presentiamo numeri e coperture: gli elettori devono poterci immaginare al governo.",
        ministry: None,
        cost_cp: 6.0,
        cost_cash: 0.0,
        delay_days: 45,
        uncertainty: Uncertainty::Low,
        effects: &[Effect::Credibility(5.0)],
        need: |_| 0.9,
    },
    Decision {
        id: "opp_branches",
        title: "Riapertura delle sezioni locali",
        pitch: "Torniamo nei quartieri. È lavoro lento, ma sposta voti veri.",
        ministry: None,
        cost_cp: 8.0,
        cost_cash: 0.0,
        delay_days: 60,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Party(0.9)],
        need: |_| 0.85,
    },
    Decision {
        id: "opp_energy",
        title: "Campagna sul caro bollette",
        pitch: "La rete copre appena il {rete} della domanda e il governo tace. Portiamo il tema in ogni piazza.",
        ministry: None,
        cost_cp: 7.0,
        cost_cash: 0.0,
        delay_days: 30,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Approval(-1.0), Effect::Party(0.5)],
        need: |n| (1.02 - n.energy_reserve_ratio) * 30.0,
    },
    Decision {
        id: "opp_accounts",
        title: "Inchiesta sui conti pubblici",
        pitch: "Se troviamo sprechi il governo paga. Se non li troviamo, paghiamo noi.",
        ministry: None,
        cost_cp: 7.0,
        cost_cash: 0.0,
        delay_days: 30,
        uncertainty: Uncertainty::High,
        effects: &[Effect::Approval(-1.5), Effect::Credibility(2.0)],
        need: |n| if n.monthly_balance_b < 0.0 { 1.1 } else { 0.6 },
    },
    Decision {
        id: "opp_pact",
        title: "Patto programmatico tra le opposizioni",
        pitch: "Divisi non vinciamo. Un’intesa sui temi ci dà slancio verso il voto.",
        ministry: None,
        cost_cp: 6.0,
        cost_cash: 0.0,
        delay_days: 30,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Momentum(3.0)],
        need: |_| 0.8,
    },
    Decision {
        id: "opp_listening",
        title: "Giro d’ascolto nel Paese",
        pitch: "Prima di proporre, ascoltiamo: imprese, ospedali, scuole.",
        ministry: None,
        cost_cp: 5.0,
        cost_cash: 0.0,
        delay_days: 45,
        uncertainty: Uncertainty::Medium,
        effects: &[Effect::Party(0.5), Effect::Credibility(2.0)],
        need: |_| 0.75,
    },
];

pub fn decision(id: &str) -> Option<&'static Decision> {
    GOVERNMENT
        .iter()
        .chain(OPPOSITION)
        .find(|decision| decision.id == id)
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

/// A decision approved by the player; `outcome` arrives after the delay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub day: u32,
    pub due_day: u32,
    #[serde(default)]
    pub outcome: Option<String>,
    /// Council that had the decision on the table.
    #[serde(default)]
    session: u32,
}

impl Record {
    pub fn title(&self) -> &str {
        decision(&self.id).map_or(self.id.as_str(), |decision| decision.title)
    }
}

/// The indicators of one month and the factors that explained them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub day: u32,
    /// In the order of `Kpi::ALL`.
    values: [f64; 5],
    #[serde(default)]
    factors: Vec<Vec<Factor>>,
    /// Keys of the player's decisions in force that day.
    #[serde(default)]
    choices: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Factor {
    label: String,
    delta: f64,
    text: String,
}

impl From<KpiFactor> for Factor {
    fn from(factor: KpiFactor) -> Self {
        // Some labels carry a live figure in brackets, and grid demand changes name
        // out of season: keep one name so the factor can be found again next month.
        let label = match factor.label.split(" (").next().unwrap_or_default() {
            "Domanda elettrica nazionale" => "Domanda rete",
            label => label,
        };
        Self {
            label: label.to_string(),
            delta: factor.delta,
            text: factor.formatted,
        }
    }
}

/// Final balance of a scenario or of a legislature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finale {
    pub title: String,
    pub won: bool,
    pub day: u32,
    pub verdict: String,
    /// `(indicator, at the start, at the end)`.
    pub figures: Vec<(String, String, String)>,
    /// The choices of the player, one sentence each.
    pub story: Vec<String>,
}

/// Figures a goal is measured against, taken the day it is set.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoalStart {
    day: u32,
    pub gdp_b: f64,
    pub military_strength: f64,
}

impl GoalStart {
    fn new(nation: &NationEconomy, day: u32) -> Self {
        Self {
            day,
            gdp_b: nation.gdp_b,
            military_strength: nation.military_strength,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CouncilState {
    pub agenda_day: u32,
    pub proposals: Vec<String>,
    /// The council window is on screen and the clock waits.
    pub open: bool,
    proposed_on: BTreeMap<String, u32>,
    pub records: Vec<Record>,
    /// Last two month ends, oldest first.
    snapshots: Vec<Snapshot>,
    scenario_opening: Option<Snapshot>,
    legislature_opening: Option<Snapshot>,
    /// Zero until the first simulated day fixes it.
    pub scenario_deadline: u32,
    pub scenario_won: Option<bool>,
    /// Day since which the goal of the scenario holds without a break.
    goal_since: Option<u32>,
    /// `None` in games older than v1.11: they keep the goal they were given.
    /// After a victory it is the starting point of the next goal.
    pub goal_start: Option<GoalStart>,
    /// Balances still to be read, oldest first.
    pub finales: Vec<Finale>,
}

impl CouncilState {
    /// Days left to hold a goal that has been reached.
    pub fn hold_days_left(&self, scenario: ScenarioId, day: u32) -> Option<u32> {
        self.goal_since
            .map(|since| (since + self.hold_days(scenario)).saturating_sub(day))
    }

    fn hold_days(&self, scenario: ScenarioId) -> u32 {
        if self.goal_start.is_none() {
            GOAL_HOLD_DAYS
        } else if self.scenario_won == Some(true) {
            NEXT_GOAL_HOLD_DAYS
        } else {
            goal_hold_days(scenario)
        }
    }

    /// Councils since the goal was set in which the player approved something.
    pub fn sessions_with_decisions(&self) -> usize {
        let since = self.goal_start.map_or(0, |start| start.day);
        self.records
            .iter()
            .filter(|record| record.day >= since && record.session > 0)
            .map(|record| record.session)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    }

    pub fn approved(&self, id: &str) -> bool {
        self.records
            .iter()
            .any(|record| record.id == id && record.day >= self.agenda_day)
    }

    pub fn proposals(&self) -> impl Iterator<Item = &'static Decision> + '_ {
        self.proposals.iter().filter_map(|id| decision(id))
    }

    /// Proposals that still make sense with the figures of today: those already
    /// approved, and those the country still needs (#183).
    pub fn live_proposals<'a>(
        &'a self,
        nation: &'a NationEconomy,
        government: bool,
    ) -> impl Iterator<Item = &'static Decision> + 'a {
        self.proposals().filter(move |decision| {
            decision.ministry.is_some() == government
                && (self.approved(decision.id) || (decision.need)(nation) > 0.0)
        })
    }

    pub fn still_open(&self, nation: &NationEconomy, government: bool) -> usize {
        self.live_proposals(nation, government)
            .filter(|decision| !self.approved(decision.id))
            .count()
    }
}

// ---------------------------------------------------------------------------
// Monthly council
// ---------------------------------------------------------------------------

fn pick_proposals(
    council: &CouncilState,
    nation: &NationEconomy,
    government: bool,
    day: u32,
) -> Vec<String> {
    let pool = if government { GOVERNMENT } else { OPPOSITION };
    let mut ranked: Vec<(f64, &Decision)> = pool
        .iter()
        .filter(|decision| {
            council
                .proposed_on
                .get(decision.id)
                .is_none_or(|last| day >= last + REPEAT_DAYS)
        })
        .map(|decision| ((decision.need)(nation), decision))
        .filter(|(need, _)| *need > 0.0)
        .collect();
    ranked.sort_by(|left, right| right.0.total_cmp(&left.0));
    let mut chosen: Vec<String> = ranked
        .iter()
        .enumerate()
        .take(MAX_PROPOSALS)
        .filter(|(index, (need, _))| *index == 0 || *need >= 1.0)
        .map(|(_, (_, decision))| decision.id.to_string())
        .collect();
    // Ensure at least one affordable proposal is on the table when available (#197).
    let has_affordable = chosen
        .iter()
        .filter_map(|id| decision(id))
        .any(|d| d.refusal(nation).is_none());
    if !has_affordable {
        if let Some((_, best)) = ranked.iter().find(|(_, d)| d.refusal(nation).is_none()) {
            if chosen.len() >= MAX_PROPOSALS {
                chosen.pop();
            }
            chosen.insert(0, best.id.to_string());
        }
    }
    chosen
}

/// Approve one of the proposals on the table: the cost is paid now, the effect
/// comes after `delay_days`.
pub fn approve(
    council: &mut CouncilState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    day: u32,
    id: &str,
) -> Result<String, String> {
    let decision = decision(id)
        .filter(|_| council.proposals.iter().any(|proposal| proposal == id))
        .ok_or("Questa decisione non è all’ordine del giorno.")?;
    if decision.ministry.is_some() != campaign.player_government {
        return Err("Il tuo ruolo è cambiato: attendi la prossima seduta.".into());
    }
    if council.approved(id) {
        return Err("Decisione già approvata.".into());
    }
    if let Some(refusal) = decision.refusal(nation) {
        return Err(refusal);
    }
    let cost_cash = decision.cost_cash_b(nation);
    if cost_cash > 0.0 {
        let funding = crate::events::funding_for(nation, cost_cash);
        nation.treasury_b = round3(nation.treasury_b - funding.cash_b);
        if funding.borrowed_b > 0.0 && nation.gdp_b > 0.0 {
            nation.debt_to_gdp_pct = (nation.debt_to_gdp_pct
                + (funding.borrowed_b / nation.gdp_b) * 100.0)
                .clamp(0.0, 320.0);
        }
    }
    if !campaign.player_government {
        campaign.actions_taken_since_election += 1;
    }
    if council.records.len() >= MAX_RECORDS {
        // Never forget a decision whose effect is still to come.
        if let Some(index) = council.records.iter().position(|r| r.outcome.is_some()) {
            council.records.remove(index);
        }
    }
    council.records.push(Record {
        id: id.to_string(),
        day,
        due_day: day + decision.delay_days,
        outcome: None,
        session: council.agenda_day,
    });
    Ok(format!(
        "Approvato «{}»: effetti attesi tra {} giorni.",
        decision.title, decision.delay_days
    ))
}

fn settle_due(
    council: &mut CouncilState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) -> Vec<NewsDraft> {
    let mut news = Vec::new();
    for record in &mut council.records {
        if record.outcome.is_some() || day < record.due_day {
            continue;
        }
        let Some(decision) = decision(&record.id) else {
            record.outcome = Some("senza effetti".into());
            continue;
        };
        let factor = 1.0 + (rng().clamp(0.0, 1.0) * 2.0 - 1.0) * decision.uncertainty.spread();
        let outcome = decision
            .effects
            .iter()
            .map(|effect| {
                let (label, _, unit) = effect.describe(nation.gdp_b);
                let done = effect.apply(nation, campaign, decision.title, factor);
                if matches!(effect, Effect::Treasury(_)) {
                    format!("{label} {}", signed_billions(done))
                } else {
                    format!("{label} {done:+.1}{unit}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let tone = if factor < 0.9 {
            " Meno del previsto."
        } else if factor > 1.1 {
            " Più del previsto."
        } else {
            ""
        };
        news.push(NewsDraft {
            day,
            category: "politics",
            severity: "info",
            title: format!("Effetto di «{}»", decision.title),
            body: format!(
                "La decisione che hai preso il giorno {} dà i suoi frutti: {outcome}.{tone}",
                record.day
            ),
            nation_iso: nation.iso_num.clone(),
        });
        record.outcome = Some(outcome);
    }
    news
}

// ---------------------------------------------------------------------------
// Why it changed
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kpi {
    Gdp,
    Treasury,
    Spread,
    Energy,
    Approval,
}

impl Kpi {
    pub const ALL: [Self; 5] = [
        Self::Gdp,
        Self::Treasury,
        Self::Spread,
        Self::Energy,
        Self::Approval,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gdp => "PIL",
            Self::Treasury => "Cassa",
            Self::Spread => "Spread",
            Self::Energy => "Energia",
            Self::Approval => "Consenso",
        }
    }

    fn format(self, value: f64) -> String {
        match self {
            Self::Gdp | Self::Treasury => format_billions(value),
            Self::Spread => format!("{value:.0} pb"),
            Self::Energy => format!("{value:.0}%"),
            Self::Approval => format!("{value:.1}%"),
        }
    }

    /// GDP and treasury move by the size of their factors; the others move when
    /// a factor changes.
    fn is_stock(self) -> bool {
        matches!(self, Self::Gdp | Self::Treasury)
    }

    /// Which decisions already recorded in the state speak about this figure.
    fn concerned_by(self, choice: &Choice) -> bool {
        if choice.major {
            return match self {
                Self::Gdp => {
                    choice.key.contains(":annexation:")
                        || choice.key.contains(":war:")
                        || choice.key.contains(":default:")
                        || choice.label.contains("PIL")
                }
                Self::Treasury => {
                    choice.label.contains("cassa") || choice.key.contains(":default:")
                }
                Self::Spread => choice.label.contains("spread") || choice.key.contains(":default:"),
                Self::Energy => choice.concerns(Area::Energy),
                Self::Approval => {
                    choice.label.contains("consenso") || choice.concerns(Area::Campaign)
                }
            };
        }
        match self {
            Self::Energy => choice.concerns(Area::Energy),
            Self::Treasury => choice.concerns(Area::Economy) && !choice.concerns(Area::Energy),
            Self::Approval => choice.concerns(Area::Campaign),
            Self::Gdp | Self::Spread => false,
        }
    }
}

pub struct Change {
    pub kpi: Kpi,
    pub from: String,
    pub to: String,
    /// Rise (+1), fall (-1) or no visible change (0).
    pub direction: i8,
    pub causes: Vec<String>,
    pub decisions: Vec<String>,
}

fn figures(nation: &NationEconomy) -> [f64; 5] {
    [
        nation.gdp_b,
        nation.treasury_b,
        nation.spread_bps,
        nation.energy_reserve_ratio * 100.0,
        nation.approval_pct,
    ]
}

pub fn all_choices(
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
) -> Vec<Choice> {
    let mut all = crate::choices::domestic(nation, campaign);
    all.extend_from_slice(strategic);
    all
}

pub fn snapshot(
    nation: &NationEconomy,
    nations: &[NationEconomy],
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    choices: &[Choice],
    day: u32,
) -> Snapshot {
    let breakdowns = compute_nation_breakdowns(nation, nations, wars, diplomacy, day);
    Snapshot {
        day,
        values: figures(nation),
        factors: [
            breakdowns.gdp,
            breakdowns.treasury,
            breakdowns.debt_spread,
            breakdowns.energy,
            breakdowns.approval,
        ]
        .into_iter()
        .map(|breakdown| breakdown.factors.into_iter().map(Factor::from).collect())
        .collect(),
        choices: choices.iter().map(|choice| choice.key.clone()).collect(),
    }
}

fn causes(
    kpi: Kpi,
    before: &[Factor],
    now: &[Factor],
    total_delta: f64,
    direction: i8,
) -> Vec<String> {
    let mut found: Vec<(f64, String)> = Vec::new();
    let mut explained = 0.0f64;
    if !kpi.is_stock() {
        for factor in now {
            match before.iter().find(|old| old.label == factor.label) {
                Some(old) if old.text != factor.text => {
                    let delta = factor.delta - old.delta;
                    explained += delta;
                    found.push((
                        delta.abs(),
                        format!("{}: da {} a {}", factor.label, old.text, factor.text),
                    ));
                }
                Some(_) => {}
                None => {
                    explained += factor.delta;
                    found.push((
                        factor.delta.abs(),
                        format!("{}: {} (nuovo)", factor.label, factor.text),
                    ));
                }
            }
        }
        for old in before {
            if !now.iter().any(|factor| factor.label == old.label) {
                explained -= old.delta;
                found.push((
                    old.delta.abs(),
                    format!("{}: non pesa più (era {})", old.label, old.text),
                ));
            }
        }
    }
    if found.is_empty() {
        found = now
            .iter()
            .map(|factor| {
                (
                    factor.delta.abs(),
                    format!("{}: {}", factor.label, factor.text),
                )
            })
            .collect();
    }
    found.sort_by(|left, right| right.0.total_cmp(&left.0));
    let mut residual_note = None;
    // Surface the unexplained residual explicitly as "Altro" (#203).
    if direction != 0 && !kpi.is_stock() {
        let residual = total_delta - explained;
        if residual.abs() > total_delta.abs() * 0.35 && residual.abs() >= 1.0 {
            let formatted = match kpi {
                Kpi::Spread => format!("{residual:+.0} pb"),
                Kpi::Energy => format!("{residual:+.0} pt"),
                Kpi::Approval => format!("{residual:+.1} pt"),
                Kpi::Gdp | Kpi::Treasury => String::new(),
            };
            if !formatted.is_empty() {
                residual_note = Some(format!("Altro (scarto non dettagliato): {formatted}"));
            }
        }
    }
    found.truncate(if residual_note.is_some() { 2 } else { 3 });
    let mut out: Vec<String> = found.into_iter().map(|(_, text)| text).collect();
    if let Some(note) = residual_note {
        out.push(note);
    }
    out
}

/// Months to compare: the one before last, so that the report always covers at
/// least a whole month. `None` before the first month end.
pub fn reference_snapshot(council: &CouncilState) -> Option<&Snapshot> {
    council.snapshots.first()
}

pub fn explain(
    council: &CouncilState,
    before: &Snapshot,
    now: &Snapshot,
    choices: &[Choice],
) -> Vec<Change> {
    let empty = Vec::new();
    Kpi::ALL
        .into_iter()
        .enumerate()
        .map(|(index, kpi)| {
            let from = kpi.format(before.values[index]);
            let to = kpi.format(now.values[index]);
            let direction = if from == to {
                0
            } else if now.values[index] > before.values[index] {
                1
            } else {
                -1
            };
            let mut decisions: Vec<String> = council
                .records
                .iter()
                .filter_map(|record| {
                    let decision = decision(&record.id)?;
                    let concerns = decision.effects.iter().any(|e| e.kpi() == Some(kpi));
                    let paid = kpi == Kpi::Treasury && decision.cost_cash > 0.0;
                    match &record.outcome {
                        Some(outcome) if concerns && record.due_day > before.day => Some(format!(
                            "«{}», giorno {}: {outcome}",
                            decision.title, record.day
                        )),
                        _ if paid && record.day >= before.day => Some(format!(
                            "«{}», giorno {}: spesa già pagata",
                            decision.title, record.day
                        )),
                        _ => None,
                    }
                })
                .collect();
            let mut major_hits: Vec<(f64, String)> = Vec::new();
            let mut other_hits: Vec<String> = Vec::new();
            for choice in choices {
                if kpi.concerned_by(choice)
                    && !before.choices.contains(&choice.key)
                    && !decisions.contains(&choice.label)
                {
                    if choice.major {
                        major_hits.push((choice.weight, choice.label.clone()));
                    } else {
                        other_hits.push(choice.label.clone());
                    }
                }
            }
            major_hits.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, label) in major_hits {
                if !decisions.contains(&label) {
                    decisions.push(label);
                }
            }
            for label in other_hits {
                if !decisions.contains(&label) {
                    decisions.push(label);
                }
            }
            decisions.truncate(4);
            let total_delta = now.values[index] - before.values[index];
            Change {
                kpi,
                from,
                to,
                direction,
                causes: causes(
                    kpi,
                    before.factors.get(index).unwrap_or(&empty),
                    now.factors.get(index).unwrap_or(&empty),
                    total_delta,
                    direction,
                ),
                decisions,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Closing balance
// ---------------------------------------------------------------------------

/// Days the player has to reach the goal of a scenario.
pub fn scenario_days(scenario: ScenarioId) -> u32 {
    match scenario {
        ScenarioId::Sandbox2026 => 1460,
        ScenarioId::AiSovereigntyRace => 900,
        ScenarioId::EnergyCrisis2026 | ScenarioId::GlobalStorm => 540,
        ScenarioId::DebtRescue => 720,
    }
}

/// Days the goal of a scenario has to hold.
pub fn goal_hold_days(scenario: ScenarioId) -> u32 {
    match scenario {
        ScenarioId::DebtRescue => 180,
        ScenarioId::Sandbox2026 | ScenarioId::GlobalStorm => 90,
        ScenarioId::EnergyCrisis2026 | ScenarioId::AiSovereigntyRace => GOAL_HOLD_DAYS,
    }
}

/// Days the goals that follow a victory have to hold.
pub const NEXT_GOAL_HOLD_DAYS: u32 = 90;

fn compare_figures(
    opening: Option<&Snapshot>,
    nation: &NationEconomy,
) -> Vec<(String, String, String)> {
    let end = figures(nation);
    let start = opening.map_or(end, |snapshot| snapshot.values);
    Kpi::ALL
        .into_iter()
        .enumerate()
        .map(|(index, kpi)| {
            (
                kpi.label().to_string(),
                kpi.format(start[index]),
                kpi.format(end[index]),
            )
        })
        .collect()
}

fn story(council: &CouncilState, opening: Option<&Snapshot>, choices: &[Choice]) -> Vec<String> {
    let since = opening.map_or(0, |snapshot| snapshot.day);
    let mut lines: Vec<String> = council
        .records
        .iter()
        .filter(|record| record.day >= since)
        .map(|record| match &record.outcome {
            Some(outcome) => format!(
                "Il giorno {} hai scelto «{}»: {outcome}.",
                record.day,
                record.title()
            ),
            None => format!(
                "Il giorno {} hai scelto «{}»: gli effetti devono ancora arrivare.",
                record.day,
                record.title()
            ),
        })
        .collect();
    let skipped = lines.len().saturating_sub(6);
    if skipped > 0 {
        lines.drain(..skipped);
        lines.insert(
            0,
            format!("Prima ancora hai approvato altre {skipped} decisioni in Consiglio."),
        );
    }
    let mut major_labels: Vec<(f64, &str)> = Vec::new();
    let mut labels: Vec<&str> = Vec::new();
    for choice in choices {
        let known = opening.is_some_and(|snapshot| snapshot.choices.contains(&choice.key));
        if !known {
            if choice.major {
                if !major_labels
                    .iter()
                    .any(|(_, l)| *l == choice.label.as_str())
                {
                    major_labels.push((choice.weight, &choice.label));
                }
            } else if !labels.contains(&choice.label.as_str()) {
                labels.push(&choice.label);
            }
        }
    }
    major_labels.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut ordered_labels: Vec<&str> = major_labels.into_iter().map(|(_, l)| l).collect();
    ordered_labels.extend(labels);
    if !ordered_labels.is_empty() {
        let more = ordered_labels.len().saturating_sub(5);
        ordered_labels.truncate(5);
        let tail = if more > 0 {
            format!(" e altre {more} scelte")
        } else {
            String::new()
        };
        lines.push(format!(
            "Hanno lasciato il segno: {}{tail}.",
            ordered_labels.join(", ")
        ));
    }
    if lines.is_empty() {
        lines
            .push("Nessuna decisione porta la tua firma: il Paese è andato avanti da solo.".into());
    }
    lines
}

fn scenario_verdict(scenario: ScenarioId, won: bool) -> &'static str {
    match (scenario, won) {
        (ScenarioId::Sandbox2026, true) => {
            "Hai completato una dottrina nazionale e il Paese è con te."
        }
        (ScenarioId::Sandbox2026, false) => {
            "Quattro anni non sono bastati per dare al Paese una dottrina compiuta e un consenso solido."
        }
        (ScenarioId::EnergyCrisis2026, true) => {
            "Gli stretti sono di nuovo aperti e la rete ha margine: l’inverno non fa più paura."
        }
        (ScenarioId::EnergyCrisis2026, false) => {
            "La crisi energetica è diventata la normalità: rotte insicure o rete senza margine."
        }
        (ScenarioId::AiSovereigntyRace, true) => {
            "Il Paese calcola in casa propria, senza spegnere la rete."
        }
        (ScenarioId::AiSovereigntyRace, false) => {
            "La corsa al calcolo l’hanno vinta altri: dipenderai dai loro data center."
        }
        (ScenarioId::DebtRescue, true) => {
            "I mercati hanno riaperto le porte e i conti sono in attivo."
        }
        (ScenarioId::DebtRescue, false) => {
            "Il tempo concesso dai mercati è finito e i conti non sono ancora in ordine."
        }
        (ScenarioId::GlobalStorm, true) => {
            "La tempesta è passata: rotte libere, difesa pronta, istituzioni in piedi."
        }
        (ScenarioId::GlobalStorm, false) => {
            "La tempesta ha lasciato il Paese esposto: rotte, difesa o istituzioni non hanno retto."
        }
    }
}

fn close_scenario(
    council: &mut CouncilState,
    nexus: &NexusState,
    nation: &NationEconomy,
    choices: &[Choice],
    day: u32,
    won: bool,
) {
    let goal = evaluate_scenario_progress(nexus, council, nation, day).goal_text;
    let next = council.scenario_won == Some(true);
    let mut verdict = if next {
        format!("Il Paese è cresciuto e ti segue ancora. {goal}.")
    } else if nation.is_annexed() {
        "La nazione è stata annessa: lo scenario si chiude con la sua scomparsa.".to_string()
    } else {
        format!("{} {goal}.", scenario_verdict(nexus.scenario, won))
    };
    let story = story(council, council.scenario_opening.as_ref(), choices);
    let figures = compare_figures(council.scenario_opening.as_ref(), nation);
    council.scenario_won = Some(won);
    if won {
        set_next_goal(council, nation, choices, day);
        let goal = evaluate_scenario_progress(nexus, council, nation, day).goal_text;
        verdict.push_str(&format!(
            " Nuovo traguardo, da tenere per {NEXT_GOAL_HOLD_DAYS} giorni: {goal}."
        ));
    }
    let finale = Finale {
        title: if next {
            "Traguardo raggiunto".into()
        } else {
            format!(
                "{}: {}",
                nexus.scenario.title(),
                if won { "vittoria" } else { "sconfitta" }
            )
        },
        won,
        day,
        verdict,
        figures,
        story,
    };
    council.finales.push(finale);
}

/// After a victory the next goal starts from today's figures.
fn set_next_goal(council: &mut CouncilState, nation: &NationEconomy, choices: &[Choice], day: u32) {
    council.goal_since = None;
    council.goal_start = Some(GoalStart::new(nation, day));
    council.scenario_opening = Some(light_snapshot(nation, choices, day));
}

/// Balance of the mandate that is about to be closed. Call it before the
/// mandate is reopened, while its objectives are still there.
pub fn close_legislature(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
    day: u32,
    fell: bool,
) {
    let was_government =
        crate::mandate::inferred_mandate_government(mandate).unwrap_or(campaign.player_government);
    let won = campaign.player_government && !fell;
    let verdict = match (was_government, won) {
        (true, true) => "Gli elettori ti confermano alla guida del Paese.",
        (true, false) if fell => "La maggioranza ti ha tolto la fiducia prima della scadenza.",
        (true, false) => "Gli elettori scelgono un’altra maggioranza: passi all’opposizione.",
        (false, true) => "Dall’opposizione al governo: il Paese ti affida la guida.",
        (false, false) => "Le urne non bastano: resti all’opposizione.",
    };
    let titles = |keep: &dyn Fn(&crate::mandate::Objective) -> bool| {
        mandate
            .objectives
            .iter()
            .filter(|objective| keep(objective))
            .map(|objective| format!("«{}»", objective.title))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Flag objectives reached earlier and later lost by election day (#194).
    let lost_later = |objective: &crate::mandate::Objective| -> bool {
        objective.done
            && objective.metric == "fiscal_sustainability"
            && (nation.monthly_balance_b < 0.0 || nation.spread_bps > 145.0)
    };
    let reached = |objective: &crate::mandate::Objective| {
        (objective.done && !lost_later(objective))
            || (won && objective.metric == "opp_win_election")
    };
    let done = titles(&reached);
    let relapsed = titles(&lost_later);
    let missed = titles(&|objective| !reached(objective) && !lost_later(objective));
    let mut lines = Vec::new();
    if !done.is_empty() {
        lines.push(format!("Obiettivi raggiunti: {done}."));
    }
    if !relapsed.is_empty() {
        lines.push(format!(
            "Obiettivi raggiunti e poi persi al voto: {relapsed}."
        ));
    }
    if !missed.is_empty() {
        lines.push(format!("Obiettivi mancati: {missed}."));
    }
    // Election results breakdown by party (#194).
    if !nation.parties.is_empty() {
        let mut ranked: Vec<&crate::cabinet::Party> = nation.parties.iter().collect();
        ranked.sort_by(|a, b| b.support_pct.total_cmp(&a.support_pct));
        let summary = ranked
            .iter()
            .take(5)
            .map(|p| format!("{} {:.1}% ({} seggi)", p.short_name, p.support_pct, p.seats))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("Risultato per partito: {summary}."));
    }
    let promises = |status| {
        mandate
            .promises
            .iter()
            .filter(|promise| promise.status == status)
            .count()
    };
    let tally = [
        (promises(PromiseStatus::Kept), "mantenute"),
        (promises(PromiseStatus::Broken), "disattese"),
        (promises(PromiseStatus::Active), "in sospeso"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, label)| format!("{label}: {count}"))
    .collect::<Vec<_>>()
    .join(", ");
    if !tally.is_empty() {
        lines.push(format!("Promesse {tally}."));
    }
    let choices = all_choices(nation, campaign, strategic);
    let opening = mandate.council.legislature_opening.take();
    lines.extend(story(&mandate.council, opening.as_ref(), &choices));
    mandate.council.finales.push(Finale {
        title: if was_government {
            "Fine della legislatura".into()
        } else {
            "Fine del mandato d’opposizione".into()
        },
        won,
        day,
        verdict: verdict.into(),
        figures: compare_figures(opening.as_ref(), nation),
        story: lines,
    });
    // The next legislature starts from today's figures.
    mandate.council.legislature_opening = Some(light_snapshot(nation, &choices, day));
}

/// Figures and choices only, enough for a closing balance.
fn light_snapshot(nation: &NationEconomy, choices: &[Choice], day: u32) -> Snapshot {
    Snapshot {
        day,
        values: figures(nation),
        factors: Vec::new(),
        choices: choices.iter().map(|choice| choice.key.clone()).collect(),
    }
}

/// Fix the starting point of the balances before the player can act.
pub fn open_books(
    council: &mut CouncilState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    nexus: &NexusState,
    strategic: &[Choice],
    day: u32,
) {
    if council.scenario_deadline != 0 {
        return;
    }
    let opening = light_snapshot(nation, &all_choices(nation, campaign, strategic), day);
    council.scenario_deadline = day + scenario_days(nexus.scenario);
    council.goal_start = Some(GoalStart::new(nation, day));
    council.scenario_opening = Some(opening.clone());
    council.legislature_opening = Some(opening);
}

/// Everything around the player that the daily tick reads but never changes.
pub struct Surroundings<'a> {
    pub nexus: &'a NexusState,
    pub wars: &'a ActiveWars,
    pub diplomacy: &'a DiplomacyState,
    pub strategic: &'a [Choice],
}

/// Daily step, after the mandate evaluation. `show` opens the council window by
/// itself; the proposals are on the table in any case.
#[allow(clippy::too_many_arguments)]
pub fn tick(
    council: &mut CouncilState,
    nations: &mut [NationEconomy],
    player: usize,
    campaign: &mut CampaignState,
    around: &Surroundings,
    day: u32,
    month_end: bool,
    show: bool,
    rng: &mut impl FnMut() -> f64,
) -> Vec<NewsDraft> {
    open_books(
        council,
        &nations[player],
        campaign,
        around.nexus,
        around.strategic,
        day,
    );
    let mut news = settle_due(council, &mut nations[player], campaign, day, rng);
    let nation = &nations[player];
    // A new role makes the old agenda void.
    if council
        .proposals()
        .any(|decision| decision.ministry.is_some() != campaign.player_government)
    {
        council.proposals.clear();
        council.open = false;
    }
    // A game won before v1.11 has no next goal yet.
    if council.scenario_won == Some(true) && council.goal_start.is_none() {
        let choices = all_choices(nation, campaign, around.strategic);
        set_next_goal(council, nation, &choices, day);
    }
    let first = council.scenario_won.is_none();
    if first || (council.scenario_won == Some(true) && !nation.is_annexed()) {
        let reached = !nation.is_annexed()
            && evaluate_scenario_progress(around.nexus, council, nation, day).completed;
        council.goal_since = reached.then(|| council.goal_since.unwrap_or(day));
        let held = council
            .goal_since
            .is_some_and(|since| day >= since + council.hold_days(around.nexus.scenario));
        if held || (first && (nation.is_annexed() || day >= council.scenario_deadline)) {
            let won = reached;
            let choices = all_choices(nation, campaign, around.strategic);
            close_scenario(council, around.nexus, nation, &choices, day, won);
            if let Some(finale) = council.finales.last() {
                news.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: if won { "info" } else { "warning" },
                    title: finale.title.clone(),
                    body: finale.verdict.clone(),
                    nation_iso: nation.iso_num.clone(),
                });
            }
        }
    }
    if month_end && !nation.is_annexed() {
        let choices = all_choices(nation, campaign, around.strategic);
        let shot = snapshot(
            nation,
            nations,
            around.wars,
            around.diplomacy,
            &choices,
            day,
        );
        council.snapshots.push(shot);
        if council.snapshots.len() > 2 {
            council.snapshots.remove(0);
        }
        council.proposals = pick_proposals(council, nation, campaign.player_government, day);
        council.agenda_day = day;
        for id in &council.proposals {
            council.proposed_on.insert(id.clone(), day);
        }
        // Only interrupt the player when at least one proposal is actionable (#197).
        let any_actionable = council
            .proposals
            .iter()
            .filter_map(|id| decision(id))
            .any(|d| d.refusal(nation).is_none());
        council.open = show && any_actionable;
    }
    news
}

fn player_support(nation: &NationEconomy) -> f64 {
    nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map_or(0.0, |party| party.support_pct)
}

fn signed_billions(value: f64) -> String {
    if value > 0.0 {
        format!("+{}", format_billions(value))
    } else {
        format_billions(value)
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Small economies pay a few million dollars.
fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::harness::Run;

    fn act<T>(
        run: &mut Run,
        act: impl FnOnce(&mut CouncilState, &mut NationEconomy, &mut CampaignState, u32) -> T,
    ) -> T {
        let iso = run.iso.clone();
        let day = run.clock.day;
        let nation = run
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == iso)
            .expect("player");
        act(&mut run.mandate.council, nation, &mut run.campaign, day)
    }

    #[test]
    fn every_month_brings_one_to_three_fresh_decisions_in_both_roles() {
        for (iso, government) in [
            ("380", true),
            ("840", true),
            ("646", true),
            ("250", false),
            ("826", false),
        ] {
            let mut run = Run::new_with_role(iso, government, ScenarioId::Sandbox2026, 5);
            let mut seen: BTreeMap<String, u32> = BTreeMap::new();
            for month in 1..=24 {
                run.advance(run.clock.days_to_month_end());
                let council = &run.mandate.council;
                assert_eq!(council.agenda_day, run.clock.day, "{iso}");
                assert!(
                    (1..=MAX_PROPOSALS).contains(&council.proposals.len()),
                    "{iso} month {month}: {:?}",
                    council.proposals
                );
                for decision in council.proposals() {
                    assert_eq!(
                        decision.ministry.is_some(),
                        run.campaign.player_government,
                        "{iso} month {month}: {}",
                        decision.id
                    );
                    let last = seen.insert(decision.id.into(), month);
                    assert!(
                        last.is_none_or(|last| month - last >= 3),
                        "{iso}: {} came back too soon",
                        decision.id
                    );
                }
            }
        }
    }

    #[test]
    fn a_decision_is_paid_at_once_and_its_late_effect_names_it() {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(30);
        run.mandate.council.proposals = vec!["waiting_lists".into()];
        let decision = decision("waiting_lists").unwrap();
        let (cash, cost) = (run.player().treasury_b, decision.cost_cash_b(run.player()));
        assert!(cost > 0.0);
        act(&mut run, |c, n, k, day| approve(c, n, k, day, decision.id)).expect("approved");
        assert!((run.player().treasury_b - (cash - cost)).abs() < 1e-6);
        assert!(act(&mut run, |c, n, k, day| approve(c, n, k, day, decision.id)).is_err());

        let mut idle = Run::new("380", ScenarioId::Sandbox2026, 5);
        idle.clone_world(&run);
        idle.mandate.council.records.clear();
        run.advance(decision.delay_days - 1);
        idle.advance(decision.delay_days - 1);
        assert_eq!(run.mandate.council.records[0].outcome, None);
        run.advance(1);
        idle.advance(1);
        let gain = run.player().healthcare_quality - idle.player().healthcare_quality;
        let spread = decision.uncertainty.spread();
        assert!(
            (3.0 * (1.0 - spread) - 0.1..=3.0 * (1.0 + spread) + 0.1).contains(&gain),
            "healthcare moved by {gain}"
        );
        assert!(run.mandate.council.records[0].outcome.is_some());
        assert!(run
            .news
            .structured_items()
            .iter()
            .any(|item| item.title.contains(decision.title) && item.body.contains("giorno 30")));
    }

    #[test]
    fn every_decision_shows_cost_forecast_and_really_changes_something() {
        for decision in GOVERNMENT.iter().chain(OPPOSITION) {
            let government = decision.ministry.is_some();
            let mut run = Run::new_with_role("380", government, ScenarioId::Sandbox2026, 5);
            run.advance(30);
            act(&mut run, |council, nation, campaign, day| {
                nation.treasury_b = 40.0;
                nation.coalition_cohesion = 60.0;
                council.proposals = vec![decision.id.into()];
                assert!(!decision.cost_text(nation).is_empty(), "{}", decision.id);
                assert!(decision.forecast_text(nation).contains(" da "));
                approve(council, nation, campaign, day, decision.id).expect(decision.id);
                let news = settle_due(council, nation, campaign, day + 120, &mut || 0.5);
                assert_eq!(news.len(), 1, "{}", decision.id);
                let outcome = council.records[0].outcome.clone().unwrap();
                assert!(
                    !outcome.contains("+0.0") && !outcome.contains("-0.0"),
                    "{}: {outcome}",
                    decision.id
                );
            });
        }
    }

    /// The grid was short at month end, then a treaty fixed it (#183).
    #[test]
    fn issue183_the_council_follows_the_figures_of_today() {
        let nation = &mut crate::economy::economy_for("380").expect("italy");
        let mut council = CouncilState {
            proposals: vec!["energy_contract".into(), "justice_reform".into()],
            ..Default::default()
        };
        nation.energy_reserve_ratio = 1.02;
        assert_eq!(council.still_open(nation, true), 2);
        let pitch = decision("energy_contract").unwrap().pitch_text(nation);
        assert!(pitch.contains("102%"), "{pitch}");
        nation.energy_reserve_ratio = 1.10;
        let ids = |council: &CouncilState, nation: &NationEconomy, government| {
            council
                .live_proposals(nation, government)
                .map(|decision| decision.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&council, nation, true), ["justice_reform"]);
        assert!(ids(&council, nation, false).is_empty());
        // What has been approved stays on the page.
        council.records.push(Record {
            id: "energy_contract".into(),
            day: 0,
            due_day: 45,
            outcome: None,
            session: 0,
        });
        assert_eq!(council.live_proposals(nation, true).count(), 2);
        assert_eq!(council.still_open(nation, true), 1);
        for decision in GOVERNMENT.iter().chain(OPPOSITION) {
            assert!(!decision.pitch_text(nation).contains('{'));
        }
    }

    #[test]
    fn a_decision_without_means_is_refused_and_costs_nothing() {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(30);
        act(&mut run, |council, nation, campaign, day| {
            council.proposals = vec!["waiting_lists".into()];
            nation.treasury_b = 0.1;
            // At the debt ceiling, cash-short debt financing must be refused (#197).
            nation.debt_to_gdp_pct = 320.0;
            let before = nation.clone();
            assert!(approve(council, nation, campaign, day, "waiting_lists").is_err());
            assert_eq!(*nation, before);
            assert!(council.records.is_empty());

            // Below the debt ceiling, council uses the same debt-financing rule as crises (#197).
            nation.debt_to_gdp_pct = 130.0;
            let debt_before = nation.debt_to_gdp_pct;
            assert!(approve(council, nation, campaign, day, "waiting_lists").is_ok());
            assert!(nation.treasury_b.abs() < 0.01);
            assert!(nation.debt_to_gdp_pct > debt_before);
        });
    }

    #[test]
    fn the_report_explains_every_figure_and_names_the_decision() {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(30);
        run.mandate.council.proposals = vec!["household_bonus".into()];
        act(&mut run, |c, n, k, day| {
            n.treasury_b = n.treasury_b.max(20.0);
            approve(c, n, k, day, "household_bonus")
        })
        .expect("approved");
        run.advance(45);
        let choices = all_choices(run.player(), &run.campaign, &[]);
        let now = snapshot(
            run.player(),
            &run.nations,
            &run.wars,
            &run.diplomacy,
            &choices,
            run.clock.day,
        );
        let council = &run.mandate.council;
        let before = reference_snapshot(council).expect("month end");
        assert!(now.day - before.day >= 30);
        let changes = explain(council, before, &now, &choices);
        assert_eq!(changes.len(), Kpi::ALL.len());
        for change in &changes {
            assert!(
                (1..=3).contains(&change.causes.len()),
                "{}",
                change.kpi.label()
            );
        }
        for kpi in [Kpi::Approval, Kpi::Treasury] {
            let change = changes.iter().find(|change| change.kpi == kpi).unwrap();
            assert!(
                change
                    .decisions
                    .iter()
                    .any(|line| line.contains("bollette")),
                "{}: {:?}",
                kpi.label(),
                change.decisions
            );
        }
    }

    #[test]
    fn every_scenario_is_lost_by_a_passive_player_and_goes_on_afterwards() {
        for scenario in ScenarioId::ALL {
            let mut run = Run::new("380", scenario, 5);
            run.advance(scenario_days(scenario));
            let council = &run.mandate.council;
            assert_eq!(council.scenario_won, Some(false), "{scenario:?}");
            let finale = council
                .finales
                .iter()
                .find(|finale| finale.title.starts_with(scenario.title()))
                .expect("scenario balance");
            assert!(!finale.won);
            assert_eq!(finale.figures.len(), Kpi::ALL.len());
            assert!(!finale.story.is_empty());
            let balances = council.finales.len();
            run.advance(31);
            assert_eq!(run.mandate.council.finales.len(), balances);
            assert!(run.mandate.council.agenda_day >= scenario_days(scenario));
        }
    }

    /// Approve whatever is on the table for `months`, with means to spare.
    fn govern(run: &mut Run, months: u32) {
        for _ in 0..months * 3 {
            run.advance(10);
            act(run, |council, nation, campaign, day| {
                nation.treasury_b = nation.treasury_b.max(50.0);
                nation.shift_approval(3.0);
                for id in council.proposals.clone() {
                    let _ = approve(council, nation, campaign, day, &id);
                }
            });
        }
    }

    #[test]
    fn issue188_a_victory_opens_a_new_measurable_goal() {
        let mut run = Run::new("578", ScenarioId::Sandbox2026, 5);
        run.nexus.unlocked_doctrines = vec!["nuc_t1".into(), "nuc_t2".into(), "nuc_t3".into()];
        govern(&mut run, 11);
        let council = &run.mandate.council;
        assert_eq!(council.scenario_won, Some(true));
        let finale = council.finales.last().expect("balance");
        assert!(finale.verdict.contains("Nuovo traguardo"), "{finale:?}");
        let goal = evaluate_scenario_progress(&run.nexus, council, run.player(), run.clock.day);
        assert_eq!(goal.title, "Nuovo traguardo");
        assert!(!goal.completed && goal.goal_text.contains("PIL"));

        act(&mut run, |_, nation, _, _| nation.gdp_b *= 1.05);
        govern(&mut run, 11);
        let council = &run.mandate.council;
        let reached = council
            .finales
            .iter()
            .filter(|finale| finale.title == "Traguardo raggiunto")
            .count();
        assert_eq!(reached, 1);
        assert_eq!(council.scenario_won, Some(true));
    }

    #[test]
    fn games_older_than_the_new_goals_keep_theirs() {
        let mut run = Run::new("578", ScenarioId::Sandbox2026, 5);
        let mut value = serde_json::to_value(&run.mandate).unwrap();
        value["council"]
            .as_object_mut()
            .unwrap()
            .remove("goal_start");
        run.mandate = serde_json::from_value(value).unwrap();
        run.nexus.unlocked_doctrines = vec!["nuc_t1".into(), "nuc_t2".into(), "nuc_t3".into()];
        run.advance(30);
        assert_eq!(run.mandate.council.scenario_won, None);
        run.advance(2);
        assert_eq!(run.mandate.council.scenario_won, Some(true));

        // A game already won gets the next goal at the first day played.
        run.mandate.council.goal_start = None;
        run.advance(1);
        assert!(run.mandate.council.goal_start.is_some());
    }

    #[test]
    fn a_legislature_ends_with_a_balance_of_the_choices() {
        let mut run = Run::new_with_role("380", false, ScenarioId::Sandbox2026, 5);
        run.advance(30);
        let id = run.mandate.council.proposals[0].clone();
        act(&mut run, |c, n, k, day| approve(c, n, k, day, &id)).expect("approved");
        run.advance(149);
        let promise = &mut run.mandate.promises[0];
        promise.status = PromiseStatus::Kept;
        promise.settled = true;
        run.advance(2);
        let finale = run.mandate.council.finales.first().expect("balance");
        assert_eq!(finale.won, run.campaign.player_government);
        assert!(finale
            .story
            .iter()
            .any(|line| line.contains("Il giorno 30")));
        assert!(finale
            .story
            .iter()
            .any(|line| line.starts_with("Promesse mantenute: 1, ")));
    }

    #[test]
    fn a_save_without_council_opens_a_full_new_term() {
        let mut run = Run::new("380", ScenarioId::DebtRescue, 5);
        run.advance(800);
        let mut value = serde_json::to_value(&run.mandate).unwrap();
        value.as_object_mut().unwrap().remove("council");
        run.mandate = serde_json::from_value(value).unwrap();
        run.advance(1);
        let council = &run.mandate.council;
        assert_eq!(council.scenario_won, None);
        assert_eq!(
            council.scenario_deadline,
            801 + scenario_days(ScenarioId::DebtRescue)
        );
    }
}
