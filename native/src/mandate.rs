use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::campaign::{CampaignState, CareerRank, FallCause, GovernmentFall};
use crate::choices::{self, Area, Choice};
use crate::economy::{
    format_billions, weighted_approval, NationEconomy, SocialGroup, SocialGroupId,
    DEFAULT_MEMORY_DAYS, DEFAULT_SPREAD_FADE_BPS_PER_MONTH,
};
use crate::game::GameClock;
use crate::news::{NewsDraft, NewsLog};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PromiseStatus {
    #[default]
    Active,
    Kept,
    Broken,
}

impl PromiseStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "In corso",
            Self::Kept => "Mantenuta",
            Self::Broken => "Disattesa",
        }
    }
}

/// Tracked legislature promise (Issue #38) active in both Governo Subito and Opposition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegislaturePromise {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub metric: String,
    pub target: f64,
    pub current: f64,
    pub progress: u32,
    pub deadline_day: u32,
    #[serde(default)]
    pub status: PromiseStatus,
    #[serde(default)]
    pub settled: bool,
    /// Consecutive days the promise condition has been satisfied (Issue #87).
    #[serde(default)]
    pub hold_days: u32,
    /// Last simulation day on which `hold_days` was updated.
    #[serde(default)]
    pub last_eval_day: u32,
    /// Causal explanation recorded when the promise is fulfilled (Issue #87).
    #[serde(default)]
    pub completion_reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebtCrisisChoice {
    TroikaAusterity,
    DebtRestructuring,
    EmergencyWealthLevy,
}

impl DebtCrisisChoice {
    pub const ALL: [Self; 3] = [
        Self::TroikaAusterity,
        Self::DebtRestructuring,
        Self::EmergencyWealthLevy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TroikaAusterity => "Commissariamento Troika & Austerità",
            Self::DebtRestructuring => "Ristrutturazione Ordinata del Debito",
            Self::EmergencyWealthLevy => "Patrimoniale Straordinaria & Prelievo Forzoso",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::TroikaAusterity => {
                "Accetta la linea di credito d'emergenza in cambio di tagli severi a welfare, sanità e infrastrutture."
            }
            Self::DebtRestructuring => {
                "Rinegozia le scadenze sovrane con i creditori: una parte del buco di cassa viene tagliata, il resto diventa debito. Mercati gelati e PIL in frenata."
            }
            Self::EmergencyWealthLevy => {
                "Alza la patrimoniale straordinaria sui grandi patrimoni per salvare la cassa senza tagliare i servizi pubblici."
            }
        }
    }

    /// Built from the plan the engine applies, so text and effects cannot diverge.
    pub fn preview(self, nation: &NationEconomy) -> String {
        let plan = debt_crisis_plan(nation, self);
        let extra = match self {
            Self::TroikaAusterity => {
                let [welfare, healthcare, infrastructure] = plan.social_budgets;
                format!(
                    "Prestito {} • % PIL: welfare {:.1} → {welfare:.1}, sanità {:.1} → {healthcare:.1}, infrastrutture {:.1} → {infrastructure:.1}",
                    format_billions(plan.loan_b),
                    nation.budget_welfare(),
                    nation.budget_healthcare(),
                    nation.budget_infrastructure(),
                )
            }
            Self::DebtRestructuring => format!(
                "Taglio dei creditori {} • Crescita {:.1} → {:.1}%",
                format_billions(plan.haircut_b),
                nation.gdp_growth_pct,
                plan.gdp_growth_pct
            ),
            Self::EmergencyWealthLevy => format!(
                "Prelievo {} • Aliquota patrimoniale {:.1} → {:.1}%",
                format_billions(plan.levy_b),
                nation.wealth_tax(),
                plan.wealth_tax
            ),
        };
        let fall = if plan.government_falls {
            "\nIl governo cade"
        } else {
            ""
        };
        format!(
            "Cassa {} → {} • Debito/PIL {:.1} → {:.1}%\n\
             Spread {:.0} → {:.0} pb solo nell'immediato • Penalità mercati +{:.0} pb, -{:.0} al mese per {} mesi\n\
             Consenso {:.1} → {:.1}% • Stabilità {:.1} → {:.1}% • Proteste {:.1} → {:.1}%\n\
             {extra}{fall}",
            format_billions(nation.treasury_b),
            format_billions(plan.treasury_b),
            nation.debt_to_gdp_pct,
            plan.debt_to_gdp_pct,
            nation.spread_bps,
            plan.spread_bps,
            plan.market_penalty_bps,
            DEFAULT_SPREAD_FADE_BPS_PER_MONTH,
            plan.penalty_months(),
            nation.approval_pct,
            plan.approval_pct,
            nation.stability_pct,
            plan.stability_pct,
            nation.unrest_pct,
            plan.unrest_pct,
        )
    }

    /// Approval change of every social group for a first default.
    fn group_delta(self, group: SocialGroupId) -> f64 {
        use SocialGroupId::*;
        match (self, group) {
            (Self::TroikaAusterity, _) => -8.0,
            (Self::DebtRestructuring, Business) => -14.0,
            (Self::DebtRestructuring, MiddleClass) => -8.0,
            (Self::DebtRestructuring, Retirees) => -7.0,
            (Self::DebtRestructuring, Workers) => -5.0,
            (Self::EmergencyWealthLevy, Business) => -18.0,
            (Self::EmergencyWealthLevy, MiddleClass) => -12.0,
            (Self::EmergencyWealthLevy, Farmers) => -8.0,
            (Self::EmergencyWealthLevy, Retirees) => -7.0,
            (Self::EmergencyWealthLevy, Workers) => -4.0,
            _ => 0.0,
        }
    }
}

/// Defaults within `DEFAULT_MEMORY_DAYS` that bring the government down.
pub const DEFAULTS_BEFORE_FALL: u32 = 3;

/// How many past defaults still count, until when, and what this one adds (#210).
pub fn default_memory_notice(nation: &NationEconomy, day: u32) -> String {
    let date = crate::diplomacy::format_italian_date;
    let past = nation.remembered_defaults(day);
    let memory = match past.as_slice() {
        [] => "Nessun default precedente pesa ancora.".to_string(),
        [until] => format!(
            "Pesa ancora 1 default precedente, fino al {}.",
            date(*until)
        ),
        many => format!(
            "Pesano ancora {} default precedenti, fino al {}.",
            many.len(),
            many.iter()
                .map(|until| date(*until))
                .collect::<Vec<_>>()
                .join(" e al ")
        ),
    };
    let count = past.len() as u32 + 1;
    let consequence = if count >= DEFAULTS_BEFORE_FALL {
        format!("Con questo sono {count} in dieci anni: il governo cade.")
    } else {
        format!(
            "Questo peserà fino al {}. Al terzo in dieci anni il governo cade.",
            date(day + DEFAULT_MEMORY_DAYS)
        )
    };
    format!("{memory} {consequence}")
}

/// Why the government fell, who governs now, when the vote is and what it costs (#209).
pub fn government_fall_notice(nation: &NationEconomy, cause: FallCause, day: u32) -> String {
    let date = crate::diplomacy::format_italian_date;
    let vote = date(crate::politics::election_day_after_fall(nation, day));
    let successor = if crate::politics::rivals_have_majority(nation) {
        format!("Si insedia un governo rivale con la maggioranza dei seggi: si vota il {vote}.")
    } else {
        format!(
            "Senza il tuo partito non c’è una maggioranza: un governo provvisorio porta il Paese al voto anticipato il {vote}."
        )
    };
    format!(
        "Il tuo governo cade per {}. {successor} Fino al {} non puoi presentare una mozione di sfiducia. Al voto il tuo partito parte con {:.0} punti in meno; se torni al governo entro un anno, non ricevi il bonus di inizio mandato.",
        cause.label(),
        date(day + crate::politics::NO_CONFIDENCE_LOCK_DAYS),
        cause.vote_penalty()
    )
}

/// Everything one way out of a sovereign default leaves behind: the preview prints
/// it and `resolve_debt_crisis` copies it on the nation. Nothing vanishes: what the
/// treasury gains is new debt, except the declared `haircut_b` and `levy_b`.
#[derive(Debug, Clone, PartialEq)]
pub struct DebtCrisisPlan {
    pub loan_b: f64,
    pub levy_b: f64,
    pub haircut_b: f64,
    pub treasury_b: f64,
    pub debt_to_gdp_pct: f64,
    pub spread_bps: f64,
    pub market_penalty_bps: f64,
    pub gdp_growth_pct: f64,
    pub approval_pct: f64,
    pub stability_pct: f64,
    pub unrest_pct: f64,
    pub wealth_tax: f64,
    /// Welfare, healthcare and infrastructure, % of GDP.
    pub social_budgets: [f64; 3],
    social_groups: Vec<SocialGroup>,
    /// Defaults of the last ten years, this one included.
    pub defaults: u32,
    pub government_falls: bool,
}

impl DebtCrisisPlan {
    fn penalty_months(&self) -> u32 {
        (self.market_penalty_bps / DEFAULT_SPREAD_FADE_BPS_PER_MONTH).ceil() as u32
    }
}

pub fn debt_crisis_plan(nation: &NationEconomy, choice: DebtCrisisChoice) -> DebtCrisisPlan {
    let gdp_b = nation.gdp_b.max(0.01);
    let hole_b = (-nation.treasury_b).max(0.0);
    let (loan_b, levy_b, haircut_b, base_penalty) = match choice {
        DebtCrisisChoice::TroikaAusterity => (round2(gdp_b * 0.018), 0.0, 0.0, 200.0),
        DebtCrisisChoice::DebtRestructuring => (0.0, 0.0, round2(hole_b * 0.4), 300.0),
        DebtCrisisChoice::EmergencyWealthLevy => (0.0, round2(gdp_b * 0.012), 0.0, 240.0),
    };
    // The levy pays the hole first; what is left of the hole becomes debt.
    let converted_b = (hole_b - levy_b - haircut_b).max(0.0);
    let debt_b = gdp_b * nation.debt_to_gdp_pct / 100.0 + converted_b + loan_b;
    let defaults = nation.recent_defaults + 1;
    let severity = f64::from(defaults);
    let market_penalty_bps = base_penalty + 120.0 * f64::from(defaults - 1);
    let (stability, unrest) = match choice {
        DebtCrisisChoice::TroikaAusterity => (6.0, 10.0),
        DebtCrisisChoice::DebtRestructuring => (6.0, 9.0),
        DebtCrisisChoice::EmergencyWealthLevy => (7.0, 10.0),
    };
    let mut social_groups = nation.social_groups.clone();
    for group in &mut social_groups {
        let delta = choice.group_delta(group.id) * severity;
        group.approval = round2(clamp(group.approval + delta, 0.0, 100.0));
    }
    DebtCrisisPlan {
        loan_b,
        levy_b,
        haircut_b,
        treasury_b: round2(nation.treasury_b.max(0.0) + loan_b + (levy_b - hole_b).max(0.0)),
        debt_to_gdp_pct: round2((debt_b / gdp_b * 100.0).min(320.0)),
        spread_bps: round2(clamp(
            nation.spread_bps - nation.overdraft_spread_bps() - nation.default_spread_bps
                + market_penalty_bps,
            15.0,
            1200.0,
        )),
        market_penalty_bps,
        gdp_growth_pct: if choice == DebtCrisisChoice::DebtRestructuring {
            round2(clamp(nation.gdp_growth_pct - 1.8, -9.5, 11.0))
        } else {
            nation.gdp_growth_pct
        },
        approval_pct: weighted_approval(&social_groups),
        stability_pct: round2(clamp(
            nation.stability_pct - stability * severity,
            nation.stability_pct.min(20.0),
            95.0,
        )),
        unrest_pct: round2(clamp(nation.unrest_pct + unrest * severity, 0.0, 95.0)),
        wealth_tax: if choice == DebtCrisisChoice::EmergencyWealthLevy {
            round2((nation.wealth_tax() + 4.0).min(15.0))
        } else {
            nation.wealth_tax()
        },
        social_budgets: if choice == DebtCrisisChoice::TroikaAusterity {
            nation.troika_budgets()
        } else {
            [
                nation.budget_welfare(),
                nation.budget_healthcare(),
                nation.budget_infrastructure(),
            ]
        },
        social_groups,
        defaults,
        government_falls: defaults >= DEFAULTS_BEFORE_FALL,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuarterlyBaseline {
    pub day: u32,
    pub gdp_b: f64,
    pub debt_to_gdp_pct: f64,
    pub spread_bps: f64,
    pub approval_pct: f64,
    pub energy_ratio_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuarterlyReport {
    pub quarter_number: u32,
    pub start_day: u32,
    pub end_day: u32,
    pub nation_name: String,
    pub gdp_b: f64,
    pub gdp_delta_pct: f64,
    pub debt_to_gdp_pct: f64,
    pub debt_delta_pt: f64,
    pub spread_bps: f64,
    pub spread_delta_bps: f64,
    pub approval_pct: f64,
    pub approval_delta_pt: f64,
    pub energy_ratio_pct: f64,
    pub promises_kept: usize,
    pub promises_broken: usize,
    pub promises_active: usize,
    pub credibility: f64,
    pub highlights: Vec<String>,
}

/// Legislature objectives, tracked promises, quarterly briefings and institutional defeat.
#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MandateState {
    pub objectives: Vec<Objective>,
    pub baseline_debt: f64,
    pub baseline_plants: u32,
    pub baseline_laws: u32,
    pub baseline_support: f64,
    pub streak: u32,
    pub outcome: Option<String>,
    /// Why the government fell, while `outcome` is the fall (#209).
    #[serde(default)]
    pub fall_cause: FallCause,
    #[serde(default)]
    pub promises: Vec<LegislaturePromise>,
    #[serde(default)]
    pub baseline_spread: f64,
    #[serde(default)]
    pub baseline_unemployment: f64,
    #[serde(default)]
    pub baseline_services: f64,
    #[serde(default)]
    pub pending_quarterly_report: Option<QuarterlyReport>,
    #[serde(default)]
    pub quarterly_baseline: Option<QuarterlyBaseline>,
    #[serde(default)]
    pub last_quarterly_day: u32,
    #[serde(default)]
    pub last_default_warning_day: u32,
    /// Simulation day of the last resolved defeat/mandate outcome (90-day grace guard).
    #[serde(default)]
    pub last_outcome_day: u32,
    /// Opening monthly fiscal balance captured when the mandate opens.
    #[serde(default)]
    pub baseline_balance: f64,
    /// Keys of the decisions already in force when the mandate opened.
    #[serde(default)]
    pub opening_choices: Option<Vec<String>>,
    /// Role (`true` = government, `false` = opposition) for which the open mandate was created (#119).
    #[serde(default)]
    pub mandate_role_government: Option<bool>,
    /// Election day already handled by the mandate lifecycle (#119).
    #[serde(default)]
    pub last_mandate_election_day: u32,
    /// Number of government falls endured in this run (#225).
    #[serde(default)]
    pub falls_count: u32,
    /// Readable outcome of the previous mandate closed on election or role change (#119).
    #[serde(default)]
    pub last_closed_mandate: Option<String>,
    /// Day the foreign occupation of the player's nation was announced.
    #[serde(default)]
    pub occupied_since: Option<u32>,
    /// Resistance gathered against the occupier, up to `LIBERATION_POINTS`.
    #[serde(default)]
    pub liberation_points: u32,
    /// Monthly council, monthly figures and closing balances (#90).
    #[serde(default)]
    pub council: crate::council::CouncilState,
}

/// Outcome of a lost war: the game goes on as a government in exile.
pub const OUTCOME_OCCUPIED: &str = "Nazione occupata";
/// Outcome of a full annexation: the nation is gone and the game is over.
pub const OUTCOME_ANNEXED: &str = "Nazione annessa";
/// One point a day, two while the occupier is weak or at war.
pub const LIBERATION_POINTS: u32 = 360;

/// Daily state of the player's nation under foreign control: announces it once,
/// builds up the resistance and frees the country when it is strong enough.
pub fn advance_occupation(
    mandate: &mut MandateState,
    nations: &mut [NationEconomy],
    player: &str,
    day: u32,
) -> Option<NewsDraft> {
    let index = nations.iter().position(|n| n.iso_num == player)?;
    if nations[index].is_annexed() {
        mandate.outcome = Some(OUTCOME_ANNEXED.into());
        return None;
    }
    if nations[index].under_foreign_control() {
        if mandate.occupied_since.is_none() {
            if mandate.outcome.is_none() {
                mandate.occupied_since = Some(day);
                mandate.liberation_points = 0;
                mandate.outcome = Some(OUTCOME_OCCUPIED.into());
            }
            return None;
        }
        let holder = nations
            .iter()
            .find(|n| n.iso_num == nations[index].controller_iso);
        let weak = holder.is_none_or(|n| {
            n.war_count >= 1.0 || n.war_exhaustion >= 50.0 || n.stability_pct < 35.0
        });
        mandate.liberation_points += if weak { 2 } else { 1 };
        if mandate.liberation_points < LIBERATION_POINTS {
            return None;
        }
        nations[index].liberate();
    } else {
        mandate.occupied_since?;
    }
    mandate.occupied_since = None;
    mandate.liberation_points = 0;
    Some(NewsDraft {
        day,
        category: "war",
        severity: "critical",
        title: format!("{} è libera", nations[index].name),
        body: "La resistenza e la pressione internazionale mettono fine all’occupazione: guerra, leggi e dottrine tornano in mano alle istituzioni nazionali.".into(),
        nation_iso: player.to_string(),
    })
}

/// Days in a row a condition must hold before the promise counts as kept.
pub const PROMISE_HOLD_DAYS: u32 = 30;
/// Credibility and approval moved by a promise when it is settled.
const KEPT_CREDIBILITY: f64 = 6.0;
const KEPT_APPROVAL: f64 = 1.8;
const BROKEN_CREDIBILITY: f64 = -10.0;
const BROKEN_APPROVAL: f64 = -2.0;
/// Points the governing coalition loses in the polls for a broken promise.
const BROKEN_COALITION_POLLS: f64 = 1.8;

/// How promises are judged and what they move, for the panels (#60).
pub fn promise_rules() -> String {
    format!(
        "Una promessa è mantenuta se l'obiettivo regge {PROMISE_HOLD_DAYS} giorni di fila grazie a una tua decisione presa dopo l'inizio del mandato: finché non c'è, l'avanzamento si ferma al 99%. Il voto alle urne vale subito.\n\nMantenuta: {KEPT_CREDIBILITY:+} credibilità, {KEPT_APPROVAL:+}% consenso nazionale.\nDisattesa: {BROKEN_CREDIBILITY:+} credibilità, {BROKEN_APPROVAL:+}% consenso nazionale, -{BROKEN_COALITION_POLLS} punti alla maggioranza nei sondaggi."
    )
}

/// Poll standing of the two sides and of the player's party.
#[derive(Debug, Clone, PartialEq)]
pub struct PollSummary {
    pub coalition: f64,
    pub opposition: f64,
    /// Name and support of the player's party.
    pub player: Option<(String, f64)>,
    /// Strongest party outside the coalition.
    pub opposition_leader: Option<(String, f64)>,
}

pub fn poll_summary(nation: &NationEconomy) -> PollSummary {
    let side = |coalition: bool| {
        nation
            .parties
            .iter()
            .filter(move |party| party.in_coalition == coalition)
    };
    let entry =
        |party: &crate::cabinet::Party| (party.short_name.clone(), round1(party.support_pct));
    PollSummary {
        coalition: round1(side(true).map(|party| party.support_pct).sum()),
        opposition: round1(side(false).map(|party| party.support_pct).sum()),
        player: nation
            .parties
            .iter()
            .find(|party| party.is_player_party)
            .map(entry),
        opposition_leader: side(false)
            .max_by(|a, b| a.support_pct.total_cmp(&b.support_pct))
            .map(entry),
    }
}

/// Days until the next quarterly report.
pub fn days_to_quarterly_report(day: u32) -> u32 {
    let mut end = day + GameClock { day }.days_to_month_end();
    while !(GameClock { day: end }).is_quarter_end() {
        end += GameClock { day: end }.days_to_month_end();
    }
    end - day
}

/// Why a quarterly report is waiting, what it is for and what it changes:
/// shown before the player opens it (#60).
pub fn quarterly_report_intro(report: &QuarterlyReport) -> [(&'static str, String); 3] {
    [
        (
            "Perché ora",
            format!(
                "Si è chiuso il trimestre {}: il rapporto arriva l'ultimo giorno di marzo, giugno, settembre e dicembre e copre i giorni {}–{}.",
                report.quarter_number, report.start_day, report.end_day
            ),
        ),
        (
            "A cosa serve",
            "Confronta PIL, debito, spread e consenso con l'inizio del trimestre, riassume gli eventi principali e dice a che punto sono le promesse di legislatura.".into(),
        ),
        (
            "Che effetto ha",
            format!(
                "È solo un riepilogo: aprirlo o saltarlo non cambia nessun valore. Il tempo resta fermo finché non scegli. Le conseguenze delle promesse sono già state applicate: {} mantenute, {} disattese, {} in corso.",
                report.promises_kept, report.promises_broken, report.promises_active
            ),
        ),
    ]
}

/// Decisions taken since the mandate opened that concern `area`, as text.
fn decisive(mandate_opening: &[String], current: &[Choice], area: Area) -> Option<String> {
    let mut labels: Vec<&str> = Vec::new();
    for choice in current {
        if choice.concerns(area)
            && !mandate_opening.contains(&choice.key)
            && !labels.contains(&choice.label.as_str())
        {
            labels.push(&choice.label);
        }
    }
    labels.truncate(2);
    (!labels.is_empty()).then(|| labels.join(" e "))
}

/// Infer whether the currently stored mandate belongs to government (`Some(true)`),
/// opposition (`Some(false)`), or has not been opened yet (`None`). Falls back to
/// objective/promise metrics so older saves without `mandate_role_government` are
/// still reconciled accurately (#119).
pub fn inferred_mandate_government(mandate: &MandateState) -> Option<bool> {
    if let Some(gov) = mandate.mandate_role_government {
        return Some(gov);
    }
    if mandate.objectives.is_empty() && mandate.promises.is_empty() {
        return None;
    }
    let has_opp = mandate
        .objectives
        .iter()
        .any(|o| o.metric.starts_with("opp_"))
        || mandate
            .promises
            .iter()
            .any(|p| p.metric.starts_with("promise_opp"));
    Some(!has_opp)
}

/// Returns `true` when the open mandate matches `player_government` (or is still empty).
pub fn mandate_matches_role(mandate: &MandateState, player_government: bool) -> bool {
    inferred_mandate_government(mandate).is_none_or(|is_gov| is_gov == player_government)
}

/// Clear and reopen a fresh mandate matching `campaign.player_government`, capturing
/// both domestic and strategic choices already in force on `day` (#119, #120).
pub fn reopen_mandate(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
    day: u32,
) {
    mandate.streak = 0;
    mandate.last_default_warning_day = 0;
    mandate.objectives.clear();
    mandate.promises.clear();
    mandate.opening_choices = None;
    mandate.mandate_role_government = Some(campaign.player_government);
    open_mandate(mandate, nation, campaign, strategic, day);
}

/// Open objectives and promises on day 0, before the player can act, so that
/// every later decision is recognised as one.
pub fn open_mandate(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
    day: u32,
) {
    if mandate.objectives.is_empty() {
        open(mandate, nation, campaign, day);
    }
    if mandate.promises.is_empty() {
        open_promises(mandate, nation, campaign, day);
    }
    if mandate.mandate_role_government.is_none()
        && (!mandate.objectives.is_empty() || !mandate.promises.is_empty())
    {
        mandate.mandate_role_government = Some(campaign.player_government);
    }
    if mandate.opening_choices.is_none() {
        mandate.opening_choices = Some(
            choices::domestic(nation, campaign)
                .iter()
                .chain(strategic)
                .map(|choice| choice.key.clone())
                .collect(),
        );
    }
}

/// Close the previous mandate without penalizing promises made impossible by a
/// role change or new legislature, and open a fresh mandate for the player's
/// current role (#119). Handles:
/// - Government -> Opposition (lost election)
/// - Opposition -> Government (won election or successful no-confidence)
/// - Government -> Government (re-election: closes ended term, opens fresh legislature)
/// - Opposition -> Opposition (lost election while in opposition: opens next cycle)
pub fn sync_for_role_or_election(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    strategic: &[Choice],
    day: u32,
) -> Vec<NewsDraft> {
    let role_mismatch = !mandate_matches_role(mandate, campaign.player_government);
    let new_election = campaign
        .last_election_day
        .is_some_and(|ed| ed > mandate.last_mandate_election_day && ed <= day);
    if !role_mismatch && !new_election {
        return Vec::new();
    }
    let was_gov = inferred_mandate_government(mandate).unwrap_or(!campaign.player_government);
    let had_mandate = !mandate.objectives.is_empty() || !mandate.promises.is_empty();
    let mut drafts = Vec::new();

    if had_mandate {
        // When an opposition player wins government, count the core victory
        // objective/promise as fulfilled before closing out the opposition term.
        if !was_gov && campaign.player_government {
            for obj in &mut mandate.objectives {
                if obj.metric == "opp_win_election" {
                    obj.done = true;
                    obj.failed = false;
                    obj.progress = 100;
                    obj.current = 1.0;
                }
            }
            for prom in &mut mandate.promises {
                if prom.metric == "promise_opp_win" && prom.status == PromiseStatus::Active {
                    prom.status = PromiseStatus::Kept;
                    prom.progress = 100;
                    prom.current = 1.0;
                    if !prom.settled {
                        prom.settled = true;
                        campaign.credibility =
                            clamp(campaign.credibility + KEPT_CREDIBILITY, 10.0, 100.0).round();
                    }
                }
            }
        }
        let done_obj = mandate.objectives.iter().filter(|o| o.done).count();
        let total_obj = mandate.objectives.len();
        let kept_prom = mandate
            .promises
            .iter()
            .filter(|p| p.status == PromiseStatus::Kept)
            .count();
        let closed_active_prom = mandate
            .promises
            .iter()
            .filter(|p| p.status == PromiseStatus::Active)
            .count();
        // Remaining active promises are closed cleanly without broken-promise penalties.
        let (title, body, summary) = match (was_gov, campaign.player_government) {
            (true, false) => (
                format!("{}: mandato di governo concluso alle urne", nation.name),
                format!(
                    "Cambio di maggioranza: chiusi {done_obj}/{total_obj} obiettivi e {kept_prom} promesse mantenute ({closed_active_prom} promesse di governo chiuse senza penalità). Aperto il nuovo mandato di opposizione."
                ),
                format!(
                    "Mandato di governo concluso alle urne ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute; {closed_active_prom} chiuse senza penalità)."
                ),
            ),
            (false, true) => (
                format!(
                    "{}: mandato d'opposizione compiuto, si apre il mandato di governo",
                    nation.name
                ),
                format!(
                    "Hai conquistato il Governo ({done_obj}/{total_obj} obiettivi d'opposizione, {kept_prom} promesse mantenute; {closed_active_prom} non più applicabili chiuse senza penalità). Attivati i nuovi obiettivi e le promesse di governo."
                ),
                format!(
                    "Mandato d'opposizione concluso con la conquista del Governo ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute)."
                ),
            ),
            (true, true) => (
                format!("{}: rielezione confermata, nuova legislatura", nation.name),
                format!(
                    "Conclusa la legislatura precedente ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute; {closed_active_prom} archiviate senza penalità). Aperto un nuovo mandato di governo."
                ),
                format!(
                    "Legislatura precedente conclusa con rielezione ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute)."
                ),
            ),
            (false, false) => (
                format!(
                    "{}: urne chiuse, nuovo ciclo d'opposizione",
                    nation.name
                ),
                format!(
                    "Chiuso il ciclo elettorale ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute; {closed_active_prom} archiviate senza penalità). Aperto un nuovo mandato d'opposizione."
                ),
                format!(
                    "Ciclo d'opposizione concluso alle urne ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute)."
                ),
            ),
        };
        mandate.last_closed_mandate = Some(summary);
        drafts.push(NewsDraft {
            day,
            category: "politics",
            severity: "info",
            title,
            body,
            nation_iso: nation.iso_num.clone(),
        });
    }

    if role_mismatch || mandate.outcome.as_deref() == Some("Mandato compiuto") {
        mandate.outcome = None;
    }
    if let Some(ed) = campaign.last_election_day {
        mandate.last_mandate_election_day = mandate.last_mandate_election_day.max(ed);
    }
    reopen_mandate(mandate, nation, campaign, strategic, day);
    drafts
}

/// Reconcile a loaded save whose mandate does not match `campaign.player_government`
/// (#119), without mutating nation/campaign stats or triggering false penalties.
pub fn reconcile_loaded_mandate(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
    day: u32,
) -> bool {
    if mandate_matches_role(mandate, campaign.player_government) {
        if mandate.mandate_role_government.is_none()
            && (!mandate.objectives.is_empty() || !mandate.promises.is_empty())
        {
            mandate.mandate_role_government = Some(campaign.player_government);
        }
        return false;
    }
    let done_obj = mandate.objectives.iter().filter(|o| o.done).count();
    let total_obj = mandate.objectives.len();
    let kept_prom = mandate
        .promises
        .iter()
        .filter(|p| p.status == PromiseStatus::Kept)
        .count();
    mandate.last_closed_mandate = Some(format!(
        "Mandato precedente riallineato al caricamento ({done_obj}/{total_obj} obiettivi, {kept_prom} promesse mantenute)."
    ));
    mandate.outcome = None;
    if let Some(ed) = campaign.last_election_day {
        mandate.last_mandate_election_day = mandate.last_mandate_election_day.max(ed);
    }
    reopen_mandate(mandate, nation, campaign, strategic, day);
    true
}

/// GDP-proportional sovereign default thresholds `(hard_floor, spread_floor, debt_floor)`
/// in billions of USD (Issue #84). Calibrated so a medium economy (~$2.3T like Italy)
/// matches classic levels (-$120B / -$80B / -$45B), small economies fail when truly
/// insolvent instead of needing -$120B, and large economies (~$29T like USA) do not
/// default on two months of ordinary deficit.
pub fn default_thresholds(gdp_b: f64) -> (f64, f64, f64) {
    let gdp = gdp_b.max(20.0);
    let hard_floor = -(gdp * 0.052).max(10.0);
    let spread_floor = -(gdp * 0.035).max(6.5);
    let debt_floor = -(gdp * 0.020).max(4.0);
    (hard_floor, spread_floor, debt_floor)
}

/// Treasury level of the sovereign default the nation is heading to, and why that
/// level applies. `None` while the State is safe (#84, #195).
pub fn default_risk(nation: &NationEconomy) -> Option<(f64, &'static str)> {
    let (hard_floor, spread_floor, debt_floor) = default_thresholds(nation.gdp_b);
    let near = |floor: f64| nation.treasury_b <= floor * 0.65;
    if nation.debt_to_gdp_pct >= 170.0 && near(debt_floor) {
        Some((debt_floor, " con il debito sopra il 180% del PIL"))
    } else if nation.spread_bps >= 320.0 && near(spread_floor) {
        Some((spread_floor, " con lo spread sopra 360 pb"))
    } else {
        near(hard_floor).then_some((hard_floor, ""))
    }
}

/// Current treasury, default level, remedy and consequences.
pub fn default_risk_text(nation: &NationEconomy, day: u32) -> Option<String> {
    let (floor, why) = default_risk(nation)?;
    Some(format!(
        "Cassa a {} (spread {:.0} pb, debito {:.0}% del PIL). Dopo l’avviso di fine mese, lo Stato va in default se chiude un altro mese sotto {}{why}. Cosa puoi fare: riporta il saldo in attivo con una manovra dalla scheda Economia. Cosa comporta il default: i mercati chiudono e devi scegliere tra austerità della Troika, ristrutturazione del debito e patrimoniale. {}",
        format_billions(nation.treasury_b),
        nation.spread_bps.round(),
        nation.debt_to_gdp_pct,
        format_billions(floor),
        default_memory_notice(nation, day)
    ))
}

/// The alarm is on from the warning, or from the numbers that cause it, until the
/// treasury is positive again (#220).
pub fn default_alarm(mandate: &MandateState, nation: &NationEconomy) -> bool {
    default_risk(nation).is_some()
        || (mandate.last_default_warning_day > 0 && nation.treasury_b < 0.0)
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

pub fn preview_opening_promises(
    nation: &NationEconomy,
    government: bool,
) -> Vec<LegislaturePromise> {
    build_promises(
        nation,
        government,
        0,
        nation.spread_bps,
        nation.unemployment_pct,
        services_avg(nation),
        player_party_support(nation).unwrap_or(20.0),
    )
}

pub fn evaluate(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    strategic: &[Choice],
    day: u32,
    month_end: bool,
) {
    if mandate.outcome.is_some() {
        return;
    }
    let role_mismatch = !mandate_matches_role(mandate, campaign.player_government);
    let new_election = campaign
        .last_election_day
        .is_some_and(|ed| ed > mandate.last_mandate_election_day && ed <= day);
    if role_mismatch || new_election {
        if let Some(ed) = campaign.last_election_day {
            mandate.last_mandate_election_day = mandate.last_mandate_election_day.max(ed);
        }
        reopen_mandate(mandate, nation, campaign, strategic, day);
    } else {
        open_mandate(mandate, nation, campaign, strategic, day);
    }
    if mandate.quarterly_baseline.is_none() {
        mandate.quarterly_baseline = Some(snapshot_baseline(nation, day));
    }
    let laws = law_count(nation);
    let new_laws = laws.saturating_sub(mandate.baseline_laws);
    let mut current = choices::domestic(nation, campaign);
    current.extend_from_slice(strategic);
    let opening = mandate.opening_choices.clone().unwrap_or_default();
    let chosen = |area| decisive(&opening, &current, area);
    let energy_action = chosen(Area::Energy).is_some();
    let governed = chosen(Area::Economy).is_some();
    let campaigned = chosen(Area::Campaign).is_some();
    let support = player_party_support(nation).unwrap_or(mandate.baseline_support);
    let mut newly_done = false;
    for objective in &mut mandate.objectives {
        if objective.done {
            continue;
        }
        let fulfilled = match objective.metric.as_str() {
            "energy_security" => {
                let pct = js_round(nation.energy_reserve_ratio * 100.0);
                let new_plants = nation
                    .operational_plant_count()
                    .saturating_sub(mandate.baseline_plants);
                objective.current = pct;
                if objective.target >= 116.0 && pct >= 114.0 {
                    // Surplus nations (e.g. France 125%, USA 114%) must expand real
                    // capacity instead of auto-completing on Day 1 (Issue #87).
                    objective.progress = if new_plants >= 1 { 100 } else { 40 };
                    new_plants >= 1 && pct >= 106.0
                } else {
                    let span = (objective.target - 90.0).max(4.0);
                    let ratio = clamp((pct - 90.0) / span, 0.0, 1.0);
                    objective.progress =
                        js_round(ratio * 70.0 + if energy_action { 30.0 } else { 0.0 }) as u32;
                    pct >= objective.target && energy_action
                }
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
                let needs_balance_fix = mandate.baseline_balance < -0.05;
                let balanced = needs_balance_fix
                    && nation.monthly_balance_b >= 0.0
                    && nation.spread_bps <= 145.0;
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
                (balanced || debt_cut) && governed
            }
            "consensus_stability" => {
                objective.current = round1(nation.approval_pct);
                let approval_target = objective.target.max(58.0);
                let approval = clamp(
                    (nation.approval_pct - 40.0) / (approval_target - 40.0).max(6.0),
                    0.0,
                    1.0,
                );
                let stability = clamp((nation.stability_pct - 55.0) / 21.0, 0.0, 1.0);
                objective.progress = js_round(approval * 55.0 + stability * 45.0) as u32;
                nation.approval_pct >= approval_target
                    && nation.stability_pct >= 76.0
                    && nation.treasury_b >= 0.0
                    && governed
            }
            "opp_poll_surge" => {
                objective.current = round1(support);
                let gained = support - mandate.baseline_support;
                let needed = (objective.target - mandate.baseline_support).max(1.0);
                objective.progress = js_round(gained / needed * 100.0).clamp(0.0, 100.0) as u32;
                support >= objective.target && campaigned
            }
            "opp_weaken_incumbent" => {
                objective.current = round1(nation.approval_pct);
                let start_ref = (objective.target + 14.0).max(56.0);
                objective.progress = js_round(
                    (start_ref - nation.approval_pct) / (start_ref - objective.target).max(6.0)
                        * 100.0,
                )
                .clamp(0.0, 100.0) as u32;
                (nation.approval_pct <= objective.target && campaigned)
                    || campaign.player_government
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
            "consolidation" => {
                objective.current = round1(nation.approval_pct);
                objective.progress = js_round(
                    (nation.approval_pct / objective.target.max(1.0) * 100.0).clamp(0.0, 100.0),
                ) as u32;
                nation.approval_pct >= objective.target && day >= objective.deadline
            }
            _ => false,
        };
        if fulfilled {
            objective.done = true;
            newly_done = true;
            objective.failed = false;
            objective.progress = 100;
        } else {
            objective.progress = objective.progress.min(99);
            if day > objective.deadline {
                objective.failed = true;
            }
        }
    }
    update_promises(mandate, nation, campaign, day, new_laws, support, &chosen);

    // Only the evaluation that closes the last objective is a victory: once the
    // player acknowledges it the game goes on with a consolidation goal until elections (#196).
    if newly_done
        && mandate.objectives.len() == 3
        && mandate.objectives.iter().all(|objective| objective.done)
    {
        mandate.outcome = Some("Mandato compiuto".into());
        mandate.objectives.push(Objective {
            metric: "consolidation".into(),
            title: "Consolidamento fino alle elezioni".into(),
            target: 52.0,
            current: round1(nation.approval_pct),
            progress: ((nation.approval_pct / 52.0) * 100.0)
                .round()
                .clamp(0.0, 99.0) as u32,
            deadline: nation.next_election_day.max(day + 90),
            done: false,
            failed: false,
        });
        return;
    }
    if !campaign.player_government || !month_end {
        return;
    }
    let (hard_floor, spread_floor, debt_floor) = default_thresholds(nation.gdp_b);
    // A default always follows a warning given at an earlier month end.
    if nation.treasury_b >= 0.0 {
        mandate.last_default_warning_day = 0;
    }
    let warned = (1..day).contains(&mandate.last_default_warning_day);
    let insolvent = (nation.treasury_b <= spread_floor && nation.spread_bps >= 360.0)
        || (nation.debt_to_gdp_pct >= 180.0 && nation.treasury_b <= debt_floor)
        || nation.treasury_b <= hard_floor;
    let default = insolvent && warned;
    let collapse = nation.unrest_pct >= 88.0 && nation.stability_pct <= 20.0;
    let red = nation.approval_pct <= 26.0
        || nation.stability_pct <= 24.0
        || nation.coalition_cohesion <= 20.0;
    let acute = nation.stability_pct <= 14.0
        || nation.approval_pct <= 16.0
        || nation.coalition_cohesion <= 10.0;
    if red {
        mandate.streak += 1;
    } else if nation.approval_pct > 28.0
        && nation.stability_pct > 26.0
        && nation.coalition_cohesion > 25.0
    {
        mandate.streak = 0;
    }
    let grace_over = mandate.last_outcome_day == 0 || day >= mandate.last_outcome_day + 90;
    if default {
        mandate.outcome = Some("Default sovrano".into());
    } else if grace_over && collapse {
        mandate.outcome = Some("Collasso istituzionale".into());
    } else if grace_over && (mandate.streak >= 2 || acute) {
        mandate.outcome = Some("Caduta del governo".into());
        mandate.fall_cause = if nation.war_count >= 1.0 && nation.war_exhaustion >= 50.0 {
            FallCause::War
        } else if nation.approval_pct <= 26.0 {
            FallCause::Unpopularity
        } else if nation.stability_pct <= 24.0 {
            FallCause::Unrest
        } else {
            FallCause::Coalition
        };
    }
}

/// Evaluate mandate + apply legislature promise credibility/poll consequences
/// and generate the optional briefing at the end of each quarter (Issue #38).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_live(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    strategic: &[Choice],
    news: &NewsLog,
    day: u32,
    month_end: bool,
    show_quarterly_briefing: bool,
) -> Vec<NewsDraft> {
    let mut drafts = sync_for_role_or_election(mandate, nation, campaign, strategic, day);
    evaluate(mandate, nation, campaign, strategic, day, month_end);
    // Issue #84: warn the player before sovereign default triggers so they can react!
    if campaign.player_government && month_end && mandate.outcome.is_none() {
        // Every other month end: the shortest pair of months has 59 days.
        let cooldown_ok =
            mandate.last_default_warning_day == 0 || day >= mandate.last_default_warning_day + 59;
        if let Some(body) = default_risk_text(nation, day).filter(|_| cooldown_ok) {
            mandate.last_default_warning_day = day;
            drafts.push(NewsDraft {
                day,
                category: "economy",
                severity: "critical",
                title: "Allarme tesoreria: rischio default sovrano".to_string(),
                body,
                nation_iso: nation.iso_num.clone(),
            });
        }
    }
    for promise in &mut mandate.promises {
        if promise.settled {
            continue;
        }
        match promise.status {
            PromiseStatus::Kept => {
                promise.settled = true;
                campaign.credibility =
                    clamp(campaign.credibility + KEPT_CREDIBILITY, 10.0, 100.0).round();
                let detail = if promise.completion_reason.is_empty() {
                    "Il contratto di legislatura segna un punto chiave.".to_string()
                } else {
                    promise.completion_reason.clone()
                };
                // Opposition promises reward the player's party polls, never the rival government (#215).
                let body = if campaign.player_government {
                    nation.shift_all_groups(KEPT_APPROVAL, &[]);
                    format!(
                        "{detail} ({KEPT_CREDIBILITY:+} Credibilità, {KEPT_APPROVAL:+}% Consenso del governo)."
                    )
                } else {
                    crate::politics::boost_party_support(nation, KEPT_APPROVAL, 0.0);
                    format!(
                        "{detail} ({KEPT_CREDIBILITY:+} Credibilità, {KEPT_APPROVAL:+} punti ai sondaggi del tuo partito)."
                    )
                };
                drafts.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "info",
                    title: format!("Promessa mantenuta: {}", promise.title),
                    body,
                    nation_iso: nation.iso_num.clone(),
                });
            }
            PromiseStatus::Broken => {
                promise.settled = true;
                campaign.credibility =
                    clamp(campaign.credibility + BROKEN_CREDIBILITY, 10.0, 100.0).round();
                let body = if campaign.player_government {
                    nation.shift_polls_against_coalition(BROKEN_COALITION_POLLS);
                    nation.shift_all_groups(BROKEN_APPROVAL, &[]);
                    format!(
                        "Scadenza superata senza raggiungere l’obiettivo ({BROKEN_CREDIBILITY:+} Credibilità, {BROKEN_APPROVAL:+}% Consenso del governo, calo nei sondaggi di coalizione)."
                    )
                } else {
                    crate::politics::boost_party_support(nation, BROKEN_APPROVAL, 0.0);
                    format!(
                        "Scadenza superata senza raggiungere l’obiettivo ({BROKEN_CREDIBILITY:+} Credibilità, {BROKEN_APPROVAL:+} punti ai sondaggi del tuo partito)."
                    )
                };
                drafts.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!("Promessa disattesa: {}", promise.title),
                    body,
                    nation_iso: nation.iso_num.clone(),
                });
            }
            PromiseStatus::Active => {}
        }
    }
    if (GameClock { day }).is_quarter_end() && day > mandate.last_quarterly_day {
        mandate.last_quarterly_day = day;
        let report = build_quarterly_report(mandate, nation, campaign, news, day);
        mandate.quarterly_baseline = Some(snapshot_baseline(nation, day));
        // It waits behind the outcome of the mandate, if there is one (#192).
        if show_quarterly_briefing {
            mandate.pending_quarterly_report = Some(report);
        }
    }
    drafts
}

pub fn build_quarterly_report(
    mandate: &MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    news: &NewsLog,
    day: u32,
) -> QuarterlyReport {
    let baseline = mandate
        .quarterly_baseline
        .clone()
        .unwrap_or_else(|| snapshot_baseline(nation, day.saturating_sub(90)));
    let start_day = baseline.day;
    let gdp_delta_pct = if baseline.gdp_b > 0.0 {
        round2(((nation.gdp_b - baseline.gdp_b) / baseline.gdp_b) * 100.0)
    } else {
        0.0
    };
    let debt_delta_pt = round1(nation.debt_to_gdp_pct - baseline.debt_to_gdp_pct);
    let spread_delta_bps = round1(nation.spread_bps - baseline.spread_bps);
    let approval_delta_pt = round1(nation.approval_pct - baseline.approval_pct);
    let promises_kept = mandate
        .promises
        .iter()
        .filter(|p| p.status == PromiseStatus::Kept)
        .count();
    let promises_broken = mandate
        .promises
        .iter()
        .filter(|p| p.status == PromiseStatus::Broken)
        .count();
    let promises_active = mandate
        .promises
        .iter()
        .filter(|p| p.status == PromiseStatus::Active)
        .count();
    let mut highlights: Vec<String> = Vec::new();
    // Put the player's own war, annexation and default first (#203).
    let mut major_quarter: Vec<_> = nation
        .major_events
        .iter()
        .filter(|ev| ev.day > start_day && ev.day <= day)
        .filter(|ev| matches!(ev.kind.as_str(), "war" | "annexation" | "default"))
        .collect();
    major_quarter.sort_by_key(|ev| match ev.kind.as_str() {
        "war" => 0u8,
        "annexation" => 1,
        "default" => 2,
        _ => 3,
    });
    for ev in major_quarter {
        let text = ev.display_text();
        if !highlights.contains(&text) {
            highlights.push(text);
        }
    }
    let mut ranked_news: Vec<(u8, u32, String)> = news
        .structured_items()
        .iter()
        .filter(|item| item.day > start_day && item.day <= day)
        .filter(|item| {
            item.severity != "info"
                || item.nation_iso == nation.iso_num
                || item.nation_iso.is_empty()
        })
        .map(|item| {
            let is_player_war = item.category == "war"
                && (item.nation_iso == nation.iso_num
                    || item.title.contains(&nation.name)
                    || item.body.contains(&nation.name));
            let rank = if is_player_war {
                0u8
            } else if item.severity == "critical" && item.nation_iso == nation.iso_num {
                1
            } else if item.severity == "critical" {
                2
            } else if item.category == "war" {
                3
            } else if item.severity == "warning" {
                4
            } else {
                5
            };
            (rank, item.day, item.title.clone())
        })
        .collect();
    ranked_news.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
    for (_, _, title) in ranked_news {
        if highlights.len() >= 5 {
            break;
        }
        if !highlights.contains(&title) {
            highlights.push(title);
        }
    }
    highlights.truncate(5);
    if highlights.is_empty() {
        highlights.push("Trimestre senza emergenze gravi registrate in agenda.".into());
    }
    let (year, month, _) = GameClock { day }.date_parts();
    QuarterlyReport {
        // Counted from the first quarter of 2026.
        quarter_number: (year - 2026) * 4 + u32::from(month).div_ceil(3),
        start_day,
        end_day: day,
        nation_name: nation.name.clone(),
        gdp_b: nation.gdp_b,
        gdp_delta_pct,
        debt_to_gdp_pct: nation.debt_to_gdp_pct,
        debt_delta_pt,
        spread_bps: nation.spread_bps,
        spread_delta_bps,
        approval_pct: nation.approval_pct,
        approval_delta_pt,
        energy_ratio_pct: js_round(nation.energy_reserve_ratio * 100.0),
        promises_kept,
        promises_broken,
        promises_active,
        credibility: campaign.credibility,
        highlights,
    }
}

pub fn dismiss_quarterly_report(mandate: &mut MandateState) {
    mandate.pending_quarterly_report = None;
}

fn update_promises(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
    new_laws: u32,
    support: f64,
    chosen: &dyn Fn(Area) -> Option<String>,
) {
    let services = services_avg(nation);
    let new_plants = nation
        .operational_plant_count()
        .saturating_sub(mandate.baseline_plants);
    for promise in &mut mandate.promises {
        if promise.status != PromiseStatus::Active {
            continue;
        }
        let (condition_met, reason) = match promise.metric.as_str() {
            "promise_energy" => {
                let pct = js_round(nation.energy_reserve_ratio * 100.0);
                promise.current = pct;
                let ratio = clamp((pct - 90.0) / (promise.target - 90.0).max(4.0), 0.0, 1.0);
                let bill_ok = nation.electricity_price_idx <= 114.0;
                promise.progress = js_round(ratio * 75.0 + if bill_ok { 25.0 } else { 0.0 }) as u32;
                (
                    pct >= promise.target && bill_ok,
                    format!(
                        "Riserva elettrica mantenuta a {pct:.0}% (target {:.0}%) con indice bollette {:.0}.",
                        promise.target, nation.electricity_price_idx
                    ),
                )
            }
            "promise_energy_invest" => {
                let pct = js_round(nation.energy_reserve_ratio * 100.0);
                promise.current = f64::from(new_plants);
                let bill_ok = nation.electricity_price_idx <= 114.0;
                let grid_ok = pct >= 106.0;
                let plant_ratio = clamp(f64::from(new_plants) / promise.target.max(1.0), 0.0, 1.0);
                promise.progress = js_round(
                    plant_ratio * 70.0
                        + if grid_ok { 15.0 } else { 0.0 }
                        + if bill_ok { 15.0 } else { 0.0 },
                ) as u32;
                (
                    f64::from(new_plants) >= promise.target && grid_ok && bill_ok,
                    format!(
                        "Completate {new_plants} nuove centrali con rete a {pct:.0}% e bollette a {:.0}.",
                        nation.electricity_price_idx
                    ),
                )
            }
            "promise_fiscal" => {
                promise.current = round1(nation.spread_bps);
                let spread_ok = promise.target > 0.0
                    && nation.spread_bps <= promise.target
                    && nation.spread_bps <= mandate.baseline_spread - 5.0;
                let balance_ok = mandate.baseline_balance < -0.2 && nation.monthly_balance_b >= 0.0;
                let spread_ratio = if promise.target > 0.0 {
                    clamp(
                        (mandate.baseline_spread + 20.0 - nation.spread_bps)
                            / ((mandate.baseline_spread + 20.0 - promise.target).max(15.0)),
                        0.0,
                        1.0,
                    )
                } else {
                    0.0
                };
                let bal_ratio = clamp((nation.monthly_balance_b + 6.0) / 6.0, 0.0, 1.0);
                promise.progress =
                    js_round((spread_ratio * 60.0 + bal_ratio * 40.0).clamp(0.0, 100.0)) as u32;
                let reason = if balance_ok {
                    format!(
                        "Saldo mensile portato stabilmente in attivo ({:+.1}B) per 30 giorni.",
                        nation.monthly_balance_b
                    )
                } else {
                    format!(
                        "Spread sovrano ridotto stabilmente a {:.0} pb (target {:.0} pb) per 30 giorni.",
                        nation.spread_bps, promise.target
                    )
                };
                (spread_ok || balance_ok, reason)
            }
            "promise_growth" => {
                promise.current = round1(nation.gdp_growth_pct);
                let growth_ratio = clamp(nation.gdp_growth_pct / promise.target.max(0.5), 0.0, 1.0);
                let unemp_target = (mandate.baseline_unemployment - 0.4).max(1.5);
                let unemp_ok = nation.unemployment_pct <= unemp_target;
                promise.progress =
                    js_round(growth_ratio * 70.0 + if unemp_ok { 30.0 } else { 0.0 }) as u32;
                (
                    nation.gdp_growth_pct >= promise.target && unemp_ok,
                    format!(
                        "Crescita PIL a {:+.1}% (target {:+.1}%) e disoccupazione scesa a {:.1}% per 30 giorni.",
                        nation.gdp_growth_pct, promise.target, nation.unemployment_pct
                    ),
                )
            }
            "promise_reforms" => {
                promise.current = f64::from(new_laws);
                let law_ratio = clamp(f64::from(new_laws) / promise.target.max(1.0), 0.0, 1.0);
                let srv_ok = services >= mandate.baseline_services + 0.5;
                promise.progress =
                    js_round(law_ratio * 75.0 + if srv_ok { 25.0 } else { 0.0 }) as u32;
                (
                    f64::from(new_laws) >= promise.target && srv_ok,
                    format!(
                        "Approvate {new_laws} riforme parlamentari migliorando sanità e istruzione ({services:.1}%)."
                    ),
                )
            }
            "promise_opp_polls" => {
                promise.current = round1(support);
                let gained = support - mandate.baseline_support;
                let needed = (promise.target - mandate.baseline_support).max(1.0);
                promise.progress = js_round(gained / needed * 100.0).clamp(0.0, 100.0) as u32;
                (
                    support >= promise.target,
                    format!(
                        "Partito stabilmente al {support:.1}% nei sondaggi (target {:.1}%).",
                        promise.target
                    ),
                )
            }
            "promise_opp_pressure" => {
                promise.current = round1(nation.approval_pct);
                let start_ref = (promise.target + 12.0).max(56.0);
                promise.progress = js_round(
                    (start_ref - nation.approval_pct) / (start_ref - promise.target).max(6.0)
                        * 100.0,
                )
                .clamp(0.0, 100.0) as u32;
                (
                    nation.approval_pct <= promise.target || campaign.player_government,
                    format!(
                        "Consenso dell'esecutivo sceso sotto {:.0}% ({:.1}%).",
                        promise.target, nation.approval_pct
                    ),
                )
            }
            "promise_opp_win" => {
                promise.current = if campaign.player_government { 1.0 } else { 0.0 };
                promise.progress = if campaign.player_government {
                    100
                } else {
                    js_round(
                        clamp((support - mandate.baseline_support + 2.0) / 10.0, 0.0, 0.85) * 100.0,
                    ) as u32
                };
                (
                    campaign.player_government,
                    "Maggioranza parlamentare conquistata alle urne.".to_string(),
                )
            }
            _ => (false, String::new()),
        };
        let choice = match promise.metric.as_str() {
            // Winning the election is itself the decisive act.
            metric if metric.starts_with("promise_opp") && campaign.player_government => {
                Some("la vittoria elettorale".into())
            }
            "promise_opp_polls" | "promise_opp_pressure" | "promise_opp_win" => {
                chosen(Area::Campaign)
            }
            "promise_energy" | "promise_energy_invest" => chosen(Area::Energy),
            _ => chosen(Area::Economy),
        };
        // Reaching the goal is not enough: it takes a decision, and time. Extra
        // evaluations on the same day, after UI actions, add nothing.
        promise.hold_days = if condition_met && choice.is_some() {
            promise.hold_days + day.saturating_sub(promise.last_eval_day).min(30)
        } else {
            0
        };
        promise.last_eval_day = day;
        let kept = choice.is_some()
            && condition_met
            && (promise.metric == "promise_opp_win" || promise.hold_days >= PROMISE_HOLD_DAYS);
        if kept {
            promise.status = PromiseStatus::Kept;
            promise.progress = 100;
            promise.completion_reason =
                format!("{reason} Scelta decisiva: {}", choice.unwrap_or_default());
        } else {
            promise.progress = promise.progress.min(99);
            // A condition already holding may run its month past the deadline.
            if day > promise.deadline_day && promise.hold_days == 0 {
                promise.status = PromiseStatus::Broken;
            }
        }
    }
}

fn open(mandate: &mut MandateState, nation: &NationEconomy, campaign: &CampaignState, day: u32) {
    mandate.baseline_debt = nation.debt_to_gdp_pct;
    mandate.baseline_plants = nation.plant_count();
    mandate.baseline_laws = law_count(nation);
    mandate.baseline_support = player_party_support(nation).unwrap_or(20.0);
    mandate.baseline_spread = nation.spread_bps;
    mandate.baseline_unemployment = nation.unemployment_pct;
    mandate.baseline_services = services_avg(nation);
    mandate.baseline_balance = nation.monthly_balance_b;
    let deadline_gov = (day + 360).max(nation.next_election_day.min(day + 720));
    if !campaign.player_government {
        let start = round1(mandate.baseline_support);
        let target = round1((start + 6.0).min(54.0));
        let weaken_target = round1((nation.approval_pct - 6.0).clamp(6.0, 42.0));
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
                weaken_target,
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
        let target_approval = round1((nation.approval_pct + 4.0).clamp(58.0, 82.0));
        objectives.push(objective(
            "consensus_stability",
            "Crescita & Consenso Nazionale",
            target_approval,
            round1(nation.approval_pct),
            deadline_gov,
        ));
    }
    mandate.objectives = objectives;
}

fn open_promises(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
) {
    mandate.baseline_spread = nation.spread_bps;
    mandate.baseline_unemployment = nation.unemployment_pct;
    mandate.baseline_services = services_avg(nation);
    mandate.baseline_balance = nation.monthly_balance_b;
    mandate.promises = build_promises(
        nation,
        campaign.player_government,
        day,
        mandate.baseline_spread,
        mandate.baseline_unemployment,
        mandate.baseline_services,
        mandate.baseline_support,
    );
}

fn build_promises(
    nation: &NationEconomy,
    government: bool,
    day: u32,
    baseline_spread: f64,
    _baseline_unemployment: f64,
    _baseline_services: f64,
    baseline_support: f64,
) -> Vec<LegislaturePromise> {
    if !government {
        let start = round1(baseline_support);
        let target = round1((start + 5.0).min(54.0));
        let pressure_target = round1((nation.approval_pct - 5.0).clamp(8.0, 44.0));
        let deadline = (day + 180).max(nation.next_election_day);
        return vec![
            LegislaturePromise {
                id: "promise_opp_polls".into(),
                title: "Sorpasso nei Sondaggi".into(),
                summary: format!("Porta il tuo partito almeno al {target:.1}% nei sondaggi."),
                metric: "promise_opp_polls".into(),
                target,
                current: start,
                progress: 0,
                deadline_day: deadline,
                status: PromiseStatus::Active,
                settled: false,
                hold_days: 0,
                last_eval_day: day,
                completion_reason: String::new(),
            },
            LegislaturePromise {
                id: "promise_opp_pressure".into(),
                title: "Pressione sull'Esecutivo".into(),
                summary: format!(
                    "Fai scendere il consenso del governo in carica sotto il {pressure_target:.0}%."
                ),
                metric: "promise_opp_pressure".into(),
                target: pressure_target,
                current: round1(nation.approval_pct),
                progress: 0,
                deadline_day: deadline,
                status: PromiseStatus::Active,
                settled: false,
                hold_days: 0,
                last_eval_day: day,
                completion_reason: String::new(),
            },
            LegislaturePromise {
                id: "promise_opp_win".into(),
                title: "Vittoria alle Urne".into(),
                summary: "Conquista la maggioranza parlamentare alle prossime elezioni.".into(),
                metric: "promise_opp_win".into(),
                target: 1.0,
                current: 0.0,
                progress: 0,
                deadline_day: deadline + 30,
                status: PromiseStatus::Active,
                settled: false,
                hold_days: 0,
                last_eval_day: day,
                completion_reason: String::new(),
            },
        ];
    }
    let deadline_gov = (day + 360).max(nation.next_election_day.min(day + 720));
    let start_energy = js_round(nation.energy_reserve_ratio * 100.0);
    let first = if start_energy >= 112.0 {
        LegislaturePromise {
            id: "promise_energy_invest".into(),
            title: "Potenziamento Rete Energetica".into(),
            summary: "Costruisci almeno 1 nuova centrale mantenendo la riserva >= 106% e bollette <= 114."
                .into(),
            metric: "promise_energy_invest".into(),
            target: 1.0,
            current: 0.0,
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
            hold_days: 0,
            last_eval_day: day,
            completion_reason: String::new(),
        }
    } else {
        let target_energy = if start_energy < 102.0 {
            104.0
        } else {
            (start_energy + 3.0).min(115.0)
        };
        LegislaturePromise {
            id: "promise_energy".into(),
            title: "Scudo Rete & Bollette".into(),
            summary: format!(
                "Mantieni la rete elettrica almeno al {target_energy:.0}% con indice bollette <= 114 per 30 giorni."
            ),
            metric: "promise_energy".into(),
            target: target_energy,
            current: start_energy,
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
            hold_days: 0,
            last_eval_day: day,
            completion_reason: String::new(),
        }
    };
    let needs_fiscal = nation.monthly_balance_b < -0.2
        || (nation.debt_to_gdp_pct >= 95.0 && baseline_spread >= 55.0);
    let second = if needs_fiscal {
        let target_spread = if baseline_spread > 25.0 {
            (baseline_spread - 15.0).clamp(10.0, 145.0).round()
        } else {
            0.0
        };
        let summary = if target_spread > 0.0 {
            format!(
                "Porta il saldo mensile in attivo oppure riduci lo spread sotto {target_spread:.0} pb per 30 giorni."
            )
        } else {
            "Porta il saldo mensile in attivo per almeno 30 giorni consecutivi.".into()
        };
        LegislaturePromise {
            id: "promise_fiscal".into(),
            title: "Conti in Sicurezza & Spread".into(),
            summary,
            metric: "promise_fiscal".into(),
            target: target_spread,
            current: round1(nation.spread_bps),
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
            hold_days: 0,
            last_eval_day: day,
            completion_reason: String::new(),
        }
    } else {
        let target_growth = round1((nation.gdp_growth_pct + 0.5).clamp(1.8, 7.5));
        LegislaturePromise {
            id: "promise_growth".into(),
            title: "Crescita & Occupazione".into(),
            summary: format!(
                "Raggiungi crescita PIL >= +{target_growth:.1}% riducendo la disoccupazione per 30 giorni."
            ),
            metric: "promise_growth".into(),
            target: target_growth,
            current: round1(nation.gdp_growth_pct),
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
            hold_days: 0,
            last_eval_day: day,
            completion_reason: String::new(),
        }
    };
    vec![
        first,
        second,
        LegislaturePromise {
            id: "promise_reforms".into(),
            title: "Riforme di Legislatura".into(),
            summary: "Approva almeno 2 riforme parlamentari migliorando sanità e istruzione."
                .into(),
            metric: "promise_reforms".into(),
            target: 2.0,
            current: 0.0,
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
            hold_days: 0,
            last_eval_day: day,
            completion_reason: String::new(),
        },
    ]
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

#[cfg(test)]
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

/// Acknowledge outcome with real regime transition on government fall (Issue #38):
/// drops the player into playable Opposition with caretaker rival coalition and
/// schedules elections, sooner when nobody has a majority (#209). Passes `strategic` choices so pre-existing
/// doctrines and treaties are not miscounted as new decisions (#120).
pub fn acknowledge_with_transition(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    strategic: &[Choice],
    day: u32,
) -> Vec<NewsDraft> {
    let Some(outcome) = mandate.outcome.take() else {
        return Vec::new();
    };
    let mut news = Vec::new();
    mandate.last_outcome_day = day;
    match outcome.as_str() {
        "Caduta del governo" => {
            crate::council::close_legislature(mandate, nation, campaign, strategic, day, true);
            mandate.falls_count = mandate.falls_count.saturating_add(1);
            // After 3 falls, declare final political defeat instead of looping forever (#225).
            if mandate.falls_count >= 3 {
                mandate.outcome = Some("Sconfitta politica — tre cadute di governo".into());
                news.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "critical",
                    title: format!("{}: terza caduta del governo, ciclo esaurito", nation.name),
                    body: "Dopo tre cadute di governo, la legislatura si chiude con il bilancio finale.".into(),
                    nation_iso: nation.iso_num.clone(),
                });
                return news;
            }
            nation.apply_regime_stabilize();
            nation.coalition_cohesion = 65.0;
            let cause = mandate.fall_cause;
            let notice = government_fall_notice(nation, cause, day);
            nation.next_election_day = crate::politics::election_day_after_fall(nation, day);
            campaign.last_fall = Some(GovernmentFall { day, cause });
            campaign.opposition_cooldowns.insert(
                crate::politics::OppositionAction::NoConfidence.id().into(),
                day + crate::politics::NO_CONFIDENCE_LOCK_DAYS,
            );
            crate::politics::form_caretaker_opposition_government(nation);
            campaign.player_government = false;
            campaign.active = true;
            campaign.momentum = -4.0;
            campaign.credibility = clamp(campaign.credibility - 8.0, 10.0, 100.0).round();
            if matches!(
                campaign.rank,
                CareerRank::HeadOfGovernment | CareerRank::Statesman
            ) {
                campaign.rank = CareerRank::OppositionChief;
            }
            campaign.announced_election_day = Some(nation.next_election_day);
            reopen_mandate(mandate, nation, campaign, strategic, day);
            news.push(NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: format!("{}: cade l'esecutivo, passi all'Opposizione", nation.name),
                body: format!("{notice} Usa la scheda Politica per riorganizzare la campagna."),
                nation_iso: nation.iso_num.clone(),
            });
        }
        "Collasso istituzionale" => {
            nation.apply_regime_stabilize();
            nation.coalition_cohesion = 50.0;
            mandate.streak = 0;
            news.push(NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: format!("{}: governo di emergenza nazionale", nation.name),
                body: "Le istituzioni evitano il collasso con un patto di emergenza, ma il capitale politico è azzerato.".into(),
                nation_iso: nation.iso_num.clone(),
            });
        }
        OUTCOME_OCCUPIED => {
            news.push(NewsDraft {
                day,
                category: "war",
                severity: "critical",
                title: format!("{}: governo in esilio", nation.name),
                body: "Le istituzioni riparano all’estero e organizzano la resistenza. Guerra, leggi e dottrine restano sospese fino alla liberazione.".into(),
                nation_iso: nation.iso_num.clone(),
            });
        }
        "Default sovrano" => {
            return resolve_debt_crisis(mandate, nation, DebtCrisisChoice::TroikaAusterity, day);
        }
        "Mandato compiuto" => {
            let was_opposition_mandate = mandate
                .objectives
                .iter()
                .any(|o| o.metric.starts_with("opp_"));
            if was_opposition_mandate && campaign.player_government {
                reopen_mandate(mandate, nation, campaign, strategic, day);
            }
        }
        _ => {}
    }
    news
}

/// Resolve a Sovereign Debt / Commissariamento crisis with one of 3 hard choices (Issue #38).
/// Every default remembered by the markets makes the next one worse; the third one
/// brings the government down (Issue #117).
pub fn resolve_debt_crisis(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    choice: DebtCrisisChoice,
    day: u32,
) -> Vec<NewsDraft> {
    let plan = debt_crisis_plan(nation, choice);
    mandate.outcome = plan
        .government_falls
        .then(|| "Caduta del governo".to_string());
    if plan.government_falls {
        mandate.fall_cause = FallCause::SovereignDefault;
    }
    mandate.streak = 0;
    mandate.last_outcome_day = day;
    // The next default needs its own warning.
    mandate.last_default_warning_day = 0;

    let before_cash = nation.treasury_b;
    let before_approval = nation.approval_pct;
    let before_spread = nation.spread_bps;
    nation.treasury_b = plan.treasury_b;
    nation.debt_to_gdp_pct = plan.debt_to_gdp_pct;
    nation.spread_bps = plan.spread_bps;
    nation.default_spread_bps = plan.market_penalty_bps;
    nation.default_memory_until = nation.remembered_defaults(day);
    nation.default_memory_until.push(day + DEFAULT_MEMORY_DAYS);
    nation.recent_defaults = nation.default_memory_until.len() as u32;
    nation.gdp_growth_pct = plan.gdp_growth_pct;
    nation.approval_pct = plan.approval_pct;
    nation.stability_pct = plan.stability_pct;
    nation.unrest_pct = plan.unrest_pct;
    if choice == DebtCrisisChoice::TroikaAusterity {
        nation.set_social_budgets(plan.social_budgets);
    }
    nation.set_wealth_tax(plan.wealth_tax);
    nation.record_major_event(
        day,
        "default",
        format!(
            "Default sovrano: {}",
            match choice {
                DebtCrisisChoice::TroikaAusterity => "commissariamento Troika",
                DebtCrisisChoice::DebtRestructuring => "ristrutturazione del debito",
                DebtCrisisChoice::EmergencyWealthLevy => "patrimoniale straordinaria",
            }
        ),
        nation.approval_pct - before_approval,
        nation.treasury_b - before_cash,
        0.0,
        nation.spread_bps - before_spread,
    );

    let title = match choice {
        DebtCrisisChoice::TroikaAusterity => "commissariamento Troika e piano di austerità",
        DebtCrisisChoice::DebtRestructuring => "ristrutturazione ordinata del debito sovrano",
        DebtCrisisChoice::EmergencyWealthLevy => {
            "patrimoniale straordinaria per ripianare la cassa"
        }
    };
    let financing = match choice {
        DebtCrisisChoice::TroikaAusterity => format!(
            "La linea di credito da {} e il buco di cassa entrano nel debito",
            format_billions(plan.loan_b)
        ),
        DebtCrisisChoice::DebtRestructuring => format!(
            "I creditori rinunciano a {}, il resto del buco di cassa diventa debito",
            format_billions(plan.haircut_b)
        ),
        DebtCrisisChoice::EmergencyWealthLevy => format!(
            "Il prelievo da {} copre parte del buco di cassa, il resto diventa debito",
            format_billions(plan.levy_b)
        ),
    };
    let mut body = format!(
        "{financing}: debito/PIL al {:.1}%. I mercati chiedono {:.0} pb in più, riassorbiti in {} mesi.",
        plan.debt_to_gdp_pct,
        plan.market_penalty_bps,
        plan.penalty_months()
    );
    if plan.government_falls {
        body.push_str(&format!(
            " Sono {} default in dieci anni: la maggioranza si dissolve.",
            plan.defaults
        ));
    } else if plan.defaults > 1 {
        body.push_str(" È il secondo default in dieci anni: al prossimo il governo cade.");
    }
    nation.social_groups = plan.social_groups;
    vec![NewsDraft {
        day,
        category: "economy",
        severity: "critical",
        title: format!("{}: {title}", nation.name),
        body,
        nation_iso: nation.iso_num.clone(),
    }]
}

fn snapshot_baseline(nation: &NationEconomy, day: u32) -> QuarterlyBaseline {
    QuarterlyBaseline {
        day,
        gdp_b: nation.gdp_b,
        debt_to_gdp_pct: nation.debt_to_gdp_pct,
        spread_bps: nation.spread_bps,
        approval_pct: nation.approval_pct,
        energy_ratio_pct: js_round(nation.energy_reserve_ratio * 100.0),
    }
}

fn services_avg(nation: &NationEconomy) -> f64 {
    (nation.healthcare_quality + nation.education_quality) * 0.5
}

fn player_party_support(nation: &NationEconomy) -> Option<f64> {
    nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map(|party| party.support_pct)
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

fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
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
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        assert_eq!(mandate.objectives.len(), 3);
        assert_eq!(mandate.promises.len(), 3);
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
    fn acknowledged_victory_does_not_fire_again() {
        let mut nation = italy();
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        mandate.objectives[0].done = true;
        mandate.objectives[1].done = true;
        nation.monthly_balance_b = 1.0;
        nation.spread_bps = 100.0;
        evaluate(&mut mandate, &nation, &campaign, &[], 1, false);
        assert!(mandate.outcome.is_none(), "luck alone is not a victory");
        nation.nudge_tariffs_by(1.0);
        evaluate(&mut mandate, &nation, &campaign, &[], 1, false);
        assert_eq!(mandate.outcome.as_deref(), Some("Mandato compiuto"));
        acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, &[], 1);
        evaluate(&mut mandate, &nation, &campaign, &[], 2, false);
        assert!(mandate.outcome.is_none(), "victory modal must not loop");
        // The game goes on, defeats included.
        nation.treasury_b = -130.0;
        mandate.last_default_warning_day = 1;
        evaluate(&mut mandate, &nation, &campaign, &[], 30, true);
        assert_eq!(mandate.outcome.as_deref(), Some("Default sovrano"));
    }

    #[test]
    fn sovereign_default_and_bailout_match_typescript() {
        let mut nation = italy();
        let campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        nation.treasury_b = -85.0;
        nation.spread_bps = 380.0;
        nation.debt_to_gdp_pct = 165.0;
        evaluate(&mut mandate, &nation, &campaign, &[], 60, true);
        assert!(mandate.outcome.is_none(), "no default without a warning");
        mandate.last_default_warning_day = 60;
        evaluate(&mut mandate, &nation, &campaign, &[], 90, true);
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
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        nation.approval_pct = 22.0;
        nation.stability_pct = 23.0;
        evaluate(&mut mandate, &nation, &campaign, &[], 60, true);
        assert_eq!(mandate.streak, 1);
        assert!(mandate.outcome.is_none());
        evaluate(&mut mandate, &nation, &campaign, &[], 90, true);
        assert_eq!(mandate.streak, 2);
        assert_eq!(mandate.outcome.as_deref(), Some("Caduta del governo"));
    }

    #[test]
    fn issue38_government_fall_transitions_player_to_playable_opposition() {
        let mut nation = italy();
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        nation.approval_pct = 14.0;
        evaluate(&mut mandate, &nation, &campaign, &[], 60, true);
        assert_eq!(mandate.outcome.as_deref(), Some("Caduta del governo"));

        let drafts = acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, &[], 60);
        assert!(!drafts.is_empty());
        assert!(mandate.outcome.is_none());
        assert!(
            !campaign.player_government,
            "government fall must drop player to Opposition"
        );
        assert!(campaign.active);
        assert_eq!(nation.next_election_day, 240);
        assert!(
            nation
                .parties
                .iter()
                .any(|party| party.is_player_party && !party.in_coalition),
            "player party must leave coalition"
        );
        assert!(
            nation
                .parties
                .iter()
                .any(|party| !party.is_player_party && party.in_coalition),
            "rival caretaker coalition must hold government"
        );
        assert_eq!(mandate.promises[0].id, "promise_opp_polls");
    }

    #[test]
    fn issue38_debt_crisis_choices_and_quarterly_report_work() {
        let mut nation = italy();
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        let mut news = NewsLog::default();
        evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
        let cred_before = campaign.credibility;
        nation.monthly_balance_b = 2.0;
        nation.nudge_tariffs_by(1.0);
        let drafts = evaluate_live(
            &mut mandate,
            &mut nation,
            &mut campaign,
            &[],
            &news,
            30,
            true,
            true,
        );
        assert!(
            mandate
                .promises
                .iter()
                .any(|p| p.id == "promise_fiscal" && p.status == PromiseStatus::Kept),
            "fiscal promise should be fulfilled on positive balance"
        );
        assert!(campaign.credibility > cred_before);
        assert!(!drafts.is_empty());

        news.push(45, "Crisi energetica nel Mediterraneo".to_string());
        nation.gdp_b += 45.0;
        evaluate_live(
            &mut mandate,
            &mut nation,
            &mut campaign,
            &[],
            &news,
            89,
            true,
            true,
        );
        let report = mandate
            .pending_quarterly_report
            .clone()
            .expect("quarterly report on 31 March");
        assert_eq!(report.quarter_number, 1);
        assert!(report.gdp_delta_pct > 0.0);
        assert_eq!(report.promises_kept, 1);
        assert!(report
            .highlights
            .iter()
            .any(|item| item.contains("Crisi energetica")));
        dismiss_quarterly_report(&mut mandate);
        assert!(mandate.pending_quarterly_report.is_none());

        // Debt crisis restructuring choice
        let mut restructuring_nation = italy();
        restructuring_nation.treasury_b = -95.0;
        restructuring_nation.spread_bps = 400.0;
        restructuring_nation.debt_to_gdp_pct = 170.0;
        let mut debt_mandate = MandateState {
            outcome: Some("Default sovrano".into()),
            ..Default::default()
        };
        let crisis_news = resolve_debt_crisis(
            &mut debt_mandate,
            &mut restructuring_nation,
            DebtCrisisChoice::DebtRestructuring,
            120,
        );
        assert!(!crisis_news.is_empty());
        assert!(debt_mandate.outcome.is_none());
        // Issue #117: 40% of the $95B hole is cut, the other $57B becomes debt.
        assert_eq!(restructuring_nation.treasury_b, 0.0);
        assert_eq!(restructuring_nation.debt_to_gdp_pct, 172.41);
        assert!(restructuring_nation.spread_bps > 400.0);
    }

    #[test]
    fn issue60_promise_rules_quote_the_real_consequences() {
        let rules = promise_rules();
        for (status, line) in [
            (PromiseStatus::Kept, "Mantenuta"),
            (PromiseStatus::Broken, "Disattesa"),
        ] {
            let mut nation = italy();
            let mut campaign = CampaignState::default();
            let mut mandate = MandateState::default();
            evaluate(&mut mandate, &nation, &campaign, &[], 1, false);
            mandate.promises[0].status = status;
            let (credibility, group) = (campaign.credibility, nation.social_groups[0].approval);
            let news = NewsLog::default();
            evaluate_live(
                &mut mandate,
                &mut nation,
                &mut campaign,
                &[],
                &news,
                1,
                false,
                true,
            );
            let credibility = campaign.credibility - credibility;
            let approval = round2(nation.social_groups[0].approval - group);
            assert!(
                rules.contains(&format!(
                    "{line}: {credibility:+} credibilità, {approval:+}% consenso"
                )),
                "{credibility} {approval} not in {rules}"
            );
        }
    }

    #[test]
    fn issue60_quarterly_report_is_introduced_and_polls_are_split_by_side() {
        assert_eq!(days_to_quarterly_report(0), 89);
        assert_eq!(days_to_quarterly_report(88), 1);
        assert_eq!(days_to_quarterly_report(89), 91);

        let mut nation = italy();
        let polls = poll_summary(&nation);
        assert!((polls.coalition + polls.opposition - 100.0).abs() < 0.3);
        let (_, own) = polls.player.unwrap();
        assert_eq!(own, round1(player_party_support(&nation).unwrap()));
        assert!(polls.opposition_leader.unwrap().1 <= polls.opposition);

        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        let news = NewsLog::default();
        for day in 1..=days_to_quarterly_report(0) {
            assert!(mandate.pending_quarterly_report.is_none());
            evaluate_live(
                &mut mandate,
                &mut nation,
                &mut campaign,
                &[],
                &news,
                day,
                false,
                true,
            );
        }
        let report = mandate.pending_quarterly_report.unwrap();
        let [(_, why), _, (_, effect)] = quarterly_report_intro(&report);
        assert!(why.contains("trimestre 1") && why.contains("l'ultimo giorno di marzo"));
        assert!(effect.contains(&format!("{} in corso", report.promises_active)));
    }

    #[test]
    fn issue117_every_way_out_of_a_default_keeps_the_books_balanced() {
        for iso in ["380", "840", "392", "233"] {
            for choice in DebtCrisisChoice::ALL {
                let mut nation = economy_for(iso).expect(iso);
                let (hard_floor, _, _) = default_thresholds(nation.gdp_b);
                nation.treasury_b = round2(hard_floor * 1.2);
                nation.spread_bps = 380.0;
                let debt_b = |n: &NationEconomy| n.gdp_b * n.debt_to_gdp_pct / 100.0;
                let net_before = debt_b(&nation) - nation.treasury_b;
                let spread_before = nation.spread_bps;
                let plan = debt_crisis_plan(&nation, choice);
                let preview = choice.preview(&nation);
                resolve_debt_crisis(&mut MandateState::default(), &mut nation, choice, 90);
                let net_after = debt_b(&nation) - nation.treasury_b;
                let declared = plan.haircut_b + plan.levy_b;
                assert!(
                    (net_before - net_after - declared).abs() <= nation.gdp_b * 0.0001 + 0.02,
                    "{iso} {choice:?}: {net_before} -> {net_after}, declared {declared}"
                );
                assert_eq!(nation.treasury_b, plan.treasury_b);
                assert_eq!(nation.debt_to_gdp_pct, plan.debt_to_gdp_pct);
                assert!(nation.treasury_b >= 0.0);
                assert!(nation.spread_bps > spread_before, "{iso} {choice:?}");
                assert!(preview.contains(&format!("→ {:.1}%", plan.debt_to_gdp_pct)));
            }
        }
    }

    #[test]
    fn issue117_repeated_defaults_get_worse_until_the_government_falls() {
        let mut nation = italy();
        let mut mandate = MandateState::default();
        let mut penalties = Vec::new();
        let mut stability_losses = Vec::new();
        for turn in 1..=DEFAULTS_BEFORE_FALL {
            nation.treasury_b = -130.0;
            nation.stability_pct = 70.0;
            resolve_debt_crisis(
                &mut mandate,
                &mut nation,
                DebtCrisisChoice::DebtRestructuring,
                turn * 120,
            );
            penalties.push(nation.default_spread_bps);
            stability_losses.push(70.0 - nation.stability_pct);
            assert_eq!(
                mandate.outcome.is_some(),
                turn == DEFAULTS_BEFORE_FALL,
                "default {turn}"
            );
        }
        assert!(penalties.windows(2).all(|pair| pair[1] > pair[0]));
        assert!(stability_losses.windows(2).all(|pair| pair[1] > pair[0]));
        assert_eq!(mandate.outcome.as_deref(), Some("Caduta del governo"));
        let mut campaign = CampaignState::default();
        acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, &[], 400);
        assert!(!campaign.player_government);
    }

    #[test]
    fn issue84_default_thresholds_scale_with_gdp_and_warn_before_default() {
        let mut small = economy_for("233").expect("estonia");
        let mut medium = economy_for("380").expect("italy");
        let mut large = economy_for("840").expect("usa");
        let (s_hard, _, _) = default_thresholds(small.gdp_b);
        let (m_hard, _, _) = default_thresholds(medium.gdp_b);
        let (l_hard, _, _) = default_thresholds(large.gdp_b);
        assert!(
            s_hard.abs() < m_hard.abs() && m_hard.abs() < l_hard.abs(),
            "thresholds must scale with GDP: small={s_hard}, med={m_hard}, large={l_hard}"
        );

        // Small nation defaults at -$15B (previously impossible until -$120B)
        let campaign = CampaignState::default();
        let mut small_m = MandateState::default();
        evaluate(&mut small_m, &small, &campaign, &[], 0, false);
        small.treasury_b = s_hard - 1.0;
        small_m.last_default_warning_day = 1;
        evaluate(&mut small_m, &small, &campaign, &[], 30, true);
        assert_eq!(small_m.outcome.as_deref(), Some("Default sovrano"));

        // Large nation (USA) does NOT default at -$130B (would have failed in 2 months before)
        let mut large_m = MandateState::default();
        evaluate(&mut large_m, &large, &campaign, &[], 0, false);
        large.treasury_b = -130.0;
        large.spread_bps = 120.0;
        evaluate(&mut large_m, &large, &campaign, &[], 60, true);
        assert!(
            large_m.outcome.is_none(),
            "USA must not default on -$130B: {:?}",
            large_m.outcome
        );

        // Medium nation receives pre-default warning BEFORE hitting default
        let mut med_m = MandateState::default();
        let mut med_camp = CampaignState::default();
        let news = NewsLog::default();
        evaluate(&mut med_m, &medium, &med_camp, &[], 0, false);
        medium.treasury_b = m_hard * 0.72;
        let drafts = evaluate_live(
            &mut med_m,
            &mut medium,
            &mut med_camp,
            &[],
            &news,
            30,
            true,
            false,
        );
        assert!(med_m.outcome.is_none(), "must warn before defaulting");
        assert!(
            drafts
                .iter()
                .any(|d| d.title.contains("rischio default sovrano")),
            "expected pre-default warning news, got {drafts:?}"
        );
    }

    #[test]
    fn issue84_multi_year_simulation_with_economy_nexus_and_mandate_in_clock_order() {
        use crate::diplomacy::DiplomacyState;
        use crate::economy::{advance_world, opening_snapshot, ClimateState, GlobalMarket};
        use crate::events::EventState;
        use crate::game::GameClock;
        use crate::intel::IntelState;
        use crate::nexus::{tick_nexus_daily, NexusState};
        use crate::war::ActiveWars;

        // Run a 2-year (720-day) headless simulation in the exact tick order of `ui/clock.rs`
        // for Italy with forced heavy deficit to verify negative treasury accumulates cleanly
        // through both `advance_world` and `tick_nexus_daily` and triggers warning -> default.
        let snapshot = opening_snapshot("380", true);
        let mut nations = snapshot.nations;
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = CampaignState::default();
        let mut events = EventState::default();
        let mut nexus = NexusState::default();
        let mut mandate = MandateState::default();
        let mut news = NewsLog::default();

        // Push Italy into a realistic chronic deficit so negative treasury accumulates
        if let Some(it) = nations.iter_mut().find(|n| n.iso_num == "380") {
            it.treasury_b = -25.0;
            it.debt_to_gdp_pct = 210.0;
        }
        let mut saw_negative_after_month_end = false;
        let mut saw_warning = false;
        let mut saw_default = false;
        let mut seed: u64 = 0x5EED_0084;
        let mut roll = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((seed >> 11) as f64) / ((1u64 << 53) as f64)
        };

        for _ in 0..720 {
            advance_world(
                "380",
                &mut clock,
                &mut market,
                &mut climate,
                &mut wars,
                &mut nations,
                &mut intel,
                &mut diplomacy,
                &mut campaign,
                &mut events,
                &mut roll,
            );
            events.pending = None;
            let month_end = clock.is_month_end();
            tick_nexus_daily(
                "380",
                &mut nexus,
                &mut nations,
                &mut market,
                &wars,
                clock.day,
                month_end,
                campaign.player_government,
            );
            nexus.pending_call = None;
            if let Some(it) = nations.iter_mut().find(|n| n.iso_num == "380") {
                if month_end && it.treasury_b < 0.0 {
                    saw_negative_after_month_end = true;
                }
                let drafts = evaluate_live(
                    &mut mandate,
                    it,
                    &mut campaign,
                    &[],
                    &news,
                    clock.day,
                    month_end,
                    false,
                );
                if drafts.iter().any(|d| d.title.contains("rischio default")) {
                    saw_warning = true;
                }
                for d in &drafts {
                    news.push(d.day, d.title.clone());
                }
                if mandate.outcome.as_deref() == Some("Default sovrano") {
                    saw_default = true;
                    break;
                }
            }
        }
        assert!(
            saw_negative_after_month_end,
            "negative treasury must remain negative after month-end nexus tick"
        );
        assert!(
            saw_warning || saw_default,
            "chronic deficit over 2 years must trigger warning or default"
        );
    }

    #[test]
    fn issue87_no_major_nation_keeps_promise_or_objective_on_day_1_and_requires_sustained_hold() {
        use crate::economy::opening_snapshot;

        let world = opening_snapshot("380", true).nations;
        let majors: Vec<&NationEconomy> = world.iter().filter(|n| n.is_major).collect();
        assert!(majors.len() >= 50, "expected >=50 major nations");

        for nation in &majors {
            let campaign = CampaignState::default();
            let mut mandate = MandateState::default();
            evaluate(&mut mandate, nation, &campaign, &[], 0, false);
            evaluate(&mut mandate, nation, &campaign, &[], 1, false);
            let kept_day1: Vec<&str> = mandate
                .promises
                .iter()
                .filter(|p| p.status == PromiseStatus::Kept)
                .map(|p| p.id.as_str())
                .collect();
            assert!(
                kept_day1.is_empty(),
                "{} ({}) auto-kept promises on Day 1: {:?}",
                nation.name,
                nation.iso_num,
                kept_day1
            );
            let done_day1: Vec<&str> = mandate
                .objectives
                .iter()
                .filter(|o| o.done)
                .map(|o| o.metric.as_str())
                .collect();
            assert!(
                done_day1.is_empty(),
                "{} ({}) auto-completed objectives on Day 1: {:?}",
                nation.name,
                nation.iso_num,
                done_day1
            );
        }

        // France opens at 125% energy reserve and must get the capacity investment promise
        let france = economy_for("250").expect("france");
        let mut fr_mandate = MandateState::default();
        evaluate(
            &mut fr_mandate,
            &france,
            &CampaignState::default(),
            &[],
            0,
            false,
        );
        assert_eq!(fr_mandate.promises[0].id, "promise_energy_invest");

        // Sustained 30-day hold required for fiscal promise + causal news message
        let mut it = italy();
        let mut camp = CampaignState::default();
        let mut m = MandateState::default();
        let news = NewsLog::default();
        evaluate(&mut m, &it, &camp, &[], 0, false);
        it.monthly_balance_b = 1.5;
        it.nudge_tariffs_by(1.0);
        for d in 1..30 {
            // Extra evaluations after UI actions on the same day add nothing.
            for _ in 0..3 {
                evaluate(&mut m, &it, &camp, &[], d, false);
            }
            let drafts = evaluate_live(&mut m, &mut it, &mut camp, &[], &news, d, false, false);
            assert!(
                m.promises.iter().all(|p| p.status == PromiseStatus::Active),
                "must not keep promise before 30 consecutive days (day {d})"
            );
            assert!(drafts.is_empty());
        }
        let drafts = evaluate_live(&mut m, &mut it, &mut camp, &[], &news, 30, true, false);
        assert!(m
            .promises
            .iter()
            .any(|p| p.id == "promise_fiscal" && p.status == PromiseStatus::Kept));
        assert!(
            drafts.iter().any(|d| d.title.contains("Promessa mantenuta")
                && d.body.contains("Saldo mensile")
                && d.body.contains("Dazi Doganali")),
            "kept promise news must explain what triggered it: {drafts:?}"
        );
    }

    #[test]
    fn audit_fixes_party_sum_treasury_floor_troika_budget_and_scenarios() {
        use crate::economy::opening_snapshot;
        use crate::nexus::{initialize_for_scenario, ScenarioId};

        // Bug #4: Italy's seeded parties must sum to 100.0%
        let it = italy();
        let party_sum: f64 = it.parties.iter().map(|p| p.support_pct).sum();
        assert!(
            (party_sum - 100.0).abs() <= 0.15,
            "Italy parties should sum to 100%, got {party_sum:.2}"
        );

        // Bug #3: Troika austerity cuts must reduce budget_pct as well as spending ratios
        let mut fr = economy_for("250").expect("france");
        let budget_before = fr.budget_pct;
        let mut fr_mandate = MandateState {
            outcome: Some("Default sovrano".into()),
            ..Default::default()
        };
        resolve_debt_crisis(
            &mut fr_mandate,
            &mut fr,
            DebtCrisisChoice::TroikaAusterity,
            120,
        );
        assert!(
            fr.budget_pct < budget_before - 2.0,
            "Troika cuts must reduce budget_pct: before={budget_before}, after={}",
            fr.budget_pct
        );
        assert!(
            fr.treasury_b >= 40.0,
            "Troika bailout for France should scale with GDP, got {}",
            fr.treasury_b
        );

        // Bug #7: EnergyCrisis2026 calibrates for USA, DebtRescue calibrates for Estonia
        let mut world = opening_snapshot("840", true).nations;
        let mut market = crate::economy::GlobalMarket::default();
        initialize_for_scenario(ScenarioId::EnergyCrisis2026, &mut world, &mut market, "840");
        let usa = world.iter().find(|n| n.iso_num == "840").expect("usa");
        assert!(
            usa.energy_reserve_ratio <= 0.92,
            "EnergyCrisis2026 must actually stress USA energy reserve, got {:.2}",
            usa.energy_reserve_ratio
        );

        let mut world2 = opening_snapshot("233", true).nations;
        let mut market2 = crate::economy::GlobalMarket::default();
        initialize_for_scenario(ScenarioId::DebtRescue, &mut world2, &mut market2, "233");
        let est = world2.iter().find(|n| n.iso_num == "233").expect("estonia");
        assert!(
            est.spread_bps >= 230.0,
            "DebtRescue must actually stress Estonia spread, got {:.1}",
            est.spread_bps
        );
    }

    #[test]
    fn full_world_audit_fixes_intel_nexus_decommission_petrostates_and_opposition_cp() {
        use crate::economy::{decommission_player_plant, opening_snapshot};
        use crate::intel::{
            ensure_player_agency, launch_player_op, recruit_agent, set_budget_level, BudgetLevel,
            IntelState, OpKind,
        };
        use crate::nexus::{build_ai_datacenter, unlock_doctrine, NexusState};

        // Bug #2: Minor nations (e.g. Luxembourg 442, Burundi 108) get a live intel agency
        let mut snap = opening_snapshot("442", true);
        let mut intel = IntelState::default();
        let wars = crate::war::ActiveWars::default();
        ensure_player_agency("442", &mut intel, &snap.nations);
        assert!(intel.agency("442").is_some());
        set_budget_level(
            "442",
            &mut intel,
            &snap.nations,
            true,
            BudgetLevel::Standard,
        )
        .expect("minor nation can adjust intel budget");
        recruit_agent("442", &mut intel, &mut snap.nations, 10, true)
            .expect("minor nation can recruit intel agent");
        launch_player_op(
            "442",
            &mut intel,
            &mut snap.nations,
            &wars,
            10,
            true,
            "643",
            OpKind::InfiltrateNetwork,
        )
        .expect("minor nation can launch intel op");

        // Bug #7: Giant economy (USA) at -$50B is NOT blocked by legacy -$30B intel wall
        let mut usa_snap = opening_snapshot("840", true);
        let mut usa_intel = IntelState::default();
        let usa_idx = usa_snap
            .nations
            .iter()
            .position(|n| n.iso_num == "840")
            .unwrap();
        usa_snap.nations[usa_idx].treasury_b = -50.0;
        recruit_agent("840", &mut usa_intel, &mut usa_snap.nations, 10, true)
            .expect("USA at -$50B must not be blocked by hardcoded -$30B intel floor");

        // Bug #3: Nexus GDP-scaled costs and deficit credit floor (CP removed in #266).
        let mut nexus = NexusState::default();
        let mut burundi = economy_for("108").expect("burundi");
        burundi.treasury_b = -2.0;
        unlock_doctrine(&mut nexus, &mut burundi, true, 10, "fis_t1")
            .expect("small nation in mild deficit can unlock tier-1 doctrine");
        assert!(
            burundi.treasury_b < -2.0,
            "unlock_doctrine must deduct from negative treasury, not erase deficit"
        );
        let (bi_lat, bi_lon) = (burundi.lat as f32, burundi.lon as f32);
        build_ai_datacenter(
            &mut nexus,
            &mut burundi,
            true,
            15,
            "Bujumbura".into(),
            bi_lat,
            bi_lon,
            None,
        )
        .expect("small nation can build GDP-scaled AI data center within credit floor");

        // Bug #5: Decommissioning a baseload plant that causes blackout is blocked
        let mut it_snap = opening_snapshot("380", true);
        let market = crate::economy::GlobalMarket::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        let block_err = decommission_player_plant(
            "380",
            &mut it_snap.nations,
            &market,
            &wars,
            &diplomacy,
            10,
            0,
            true,
        );
        assert!(
            block_err.is_err(),
            "decommissioning Italy's primary gas baseload (plunging grid <85%) must be blocked"
        );

        // Bug #4: UAE, Saudi, Qatar, Switzerland, Japan have sustainable recalculated balances
        let mut check_snap = opening_snapshot("784", true);
        let market2 = crate::economy::GlobalMarket::default();
        crate::economy::recalc_nations(
            &mut check_snap.nations,
            &market2,
            &wars,
            &diplomacy,
            1,
            0,
            &["784".to_string(), "392".to_string()],
        );
        let uae = check_snap
            .nations
            .iter()
            .find(|n| n.iso_num == "784")
            .unwrap();
        assert!(
            uae.monthly_balance_b > -4.0,
            "UAE with hydrocarbon royalties should not bleed -$12B/month, got {}",
            uae.monthly_balance_b
        );
        let jpn = check_snap
            .nations
            .iter()
            .find(|n| n.iso_num == "392")
            .unwrap();
        assert!(
            jpn.spread_bps < 220.0,
            "Japan domestic Yen debt should not carry panic spread, got {}",
            jpn.spread_bps
        );

        // Bug #8: Micro-territories have realistic 2026 baselines
        let falk = economy_for("238").expect("falkland");
        assert!(falk.gdp_b <= 2.0 && falk.population_m <= 0.1);
        let grl = economy_for("304").expect("greenland");
        assert!(grl.gdp_b <= 10.0 && grl.population_m <= 0.2);

        // Bug #9: Government fall preserves playable Opposition CP floor (>= 18 CP)
        let mut it = italy();
        let mut camp = CampaignState::default();
        let mut m = MandateState {
            outcome: Some("Caduta del governo".into()),
            ..Default::default()
        };
        acknowledge_with_transition(&mut m, &mut it, &mut camp, &[], 90);
        assert!(!camp.player_government);
    }

    #[test]
    fn issue119_mandate_switches_on_election_no_confidence_and_load_reconcile() {
        use crate::politics::{perform_opposition, run_due_elections, OppositionAction};

        // 1. Government -> Opposition via lost scheduled election.
        let mut nation = italy();
        let mut camp = CampaignState::default();
        let mut m = MandateState::default();
        let news = NewsLog::default();
        evaluate(&mut m, &nation, &camp, &[], 0, false);
        assert!(m.objectives.iter().all(|o| !o.metric.starts_with("opp_")));
        assert_eq!(m.mandate_role_government, Some(true));

        let cred_before = camp.credibility;
        nation.next_election_day = 100;
        nation.approval_pct = 20.0;
        nation.unrest_pct = 75.0;
        nation.gdp_growth_pct = -4.0;
        for p in &mut nation.parties {
            if p.in_coalition {
                p.support_pct = (p.support_pct * 0.45).max(3.0);
            } else {
                p.support_pct = (p.support_pct * 1.45).min(60.0);
            }
        }
        let mut nations = vec![nation];
        let mut fixed_rng = || 0.5;
        run_due_elections(
            "380",
            &mut nations,
            &["380".to_string()],
            100,
            false,
            &mut camp,
            &mut fixed_rng,
        );
        let mut nation = nations.remove(0);
        assert!(
            !camp.player_government,
            "Italy should have lost the election into opposition"
        );
        let drafts = evaluate_live(
            &mut m,
            &mut nation,
            &mut camp,
            &[],
            &news,
            101,
            false,
            false,
        );
        assert!(drafts
            .iter()
            .any(|d| d.title.contains("mandato di governo concluso")));
        assert!(
            m.objectives.iter().all(|o| o.metric.starts_with("opp_")),
            "expected opposition objectives after losing election, got {:?}",
            m.objectives
        );
        assert!(m
            .promises
            .iter()
            .all(|p| p.metric.starts_with("promise_opp")));
        assert_eq!(m.mandate_role_government, Some(false));
        assert!(
            m.last_closed_mandate.is_some(),
            "old mandate summary must be recorded"
        );
        assert_eq!(
            camp.credibility, cred_before,
            "closing impossible gov promises must not penalize credibility"
        );

        // 2. Opposition -> Government via NoConfidence vote (after player campaigns back).
        nation.coalition_cohesion = 15.0;
        nation.stability_pct = 15.0;
        nation.approval_pct = 18.0;
        camp.momentum = 10.0;
        camp.actions_taken_since_election = 5;
        for p in &mut nation.parties {
            if p.is_player_party {
                p.support_pct = 38.0;
            } else if p.in_coalition {
                p.support_pct = (p.support_pct * 0.6).max(3.0);
            }
        }
        let sum: f64 = nation.parties.iter().map(|p| p.support_pct).sum();
        for p in &mut nation.parties {
            p.support_pct = (p.support_pct / sum) * 100.0;
        }
        perform_opposition(&mut nation, &mut camp, 120, OppositionAction::NoConfidence)
            .expect("no-confidence should pass");
        assert!(
            camp.player_government,
            "strong opposition winning NoConfidence should return to government"
        );
        let drafts2 = sync_for_role_or_election(&mut m, &mut nation, &mut camp, &[], 120);
        assert!(drafts2
            .iter()
            .any(|d| d.title.contains("mandato di governo")));
        assert!(
            m.objectives.iter().all(|o| !o.metric.starts_with("opp_")),
            "expected government objectives after returning via NoConfidence, got {:?}",
            m.objectives
        );
        assert!(m
            .promises
            .iter()
            .all(|p| !p.metric.starts_with("promise_opp")));
        assert_eq!(m.mandate_role_government, Some(true));

        // 3. Re-election (Government -> Government) opens fresh legislature mandate cleanly.
        m.objectives[0].done = true;
        nation.next_election_day = 500;
        nation.approval_pct = 75.0;
        nation.unrest_pct = 0.0;
        let mut nations = vec![nation];
        run_due_elections(
            "380",
            &mut nations,
            &["380".to_string()],
            500,
            false,
            &mut camp,
            &mut fixed_rng,
        );
        let mut nation = nations.remove(0);
        assert!(camp.player_government);
        let drafts3 = sync_for_role_or_election(&mut m, &mut nation, &mut camp, &[], 500);
        assert!(drafts3.iter().any(|d| d.title.contains("rielezione")));
        assert!(m.objectives.iter().all(|o| !o.done));
        assert_eq!(m.mandate_role_government, Some(true));

        // 4. Loaded save reconciliation fixes mismatched role/mandate without false penalties.
        let mut mismatch_camp = CampaignState {
            player_government: false,
            ..Default::default()
        };
        let mut mismatch_mandate = MandateState::default();
        evaluate(
            &mut mismatch_mandate,
            &nation,
            &CampaignState::default(),
            &[],
            0,
            false,
        );
        mismatch_mandate.mandate_role_government = None; // simulate old save
        assert!(reconcile_loaded_mandate(
            &mut mismatch_mandate,
            &nation,
            &mismatch_camp,
            &[],
            200,
        ));
        assert!(mismatch_mandate
            .objectives
            .iter()
            .all(|o| o.metric.starts_with("opp_")));
        assert_eq!(mismatch_mandate.mandate_role_government, Some(false));
        assert!(!reconcile_loaded_mandate(
            &mut mismatch_mandate,
            &nation,
            &mismatch_camp,
            &[],
            200,
        ));
        mismatch_camp.active = true;
    }

    #[test]
    fn issue120_transition_preserves_preexisting_strategic_choices() {
        use crate::diplomacy::{DiplomacyState, Treaty, TreatyKind};
        use crate::nexus::NexusState;

        let mut germany = economy_for("276").expect("germany");
        let mut diplomacy = DiplomacyState::default();
        diplomacy.treaties.push(Treaty {
            a: "276".into(),
            b: "578".into(),
            kind: TreatyKind::EnergyCorridor,
            level: 1,
            expires_day: 900,
            active: true,
        });
        let nexus = NexusState::default();
        let strategic = crate::choices::strategic("276", &nexus, &diplomacy);
        assert!(
            strategic
                .iter()
                .any(|c| c.key.starts_with("treaty:276:578")),
            "pre-existing EnergyCorridor treaty must be in strategic snapshot"
        );

        let mut camp = CampaignState::default();
        let mut m = MandateState::default();
        open_mandate(&mut m, &germany, &camp, &strategic, 0);
        // Transition via "Mandato compiuto" at day 60, passing live strategic choices.
        m.outcome = Some("Mandato compiuto".into());
        m.objectives[0].metric = "opp_win_election".into();
        acknowledge_with_transition(&mut m, &mut germany, &mut camp, &strategic, 60);
        let opening = m.opening_choices.clone().unwrap_or_default();
        assert!(
            opening.iter().any(|k| k.starts_with("treaty:276:578")),
            "transition must record pre-existing strategic choices: {opening:?}"
        );

        // Passive Germany for 240 days must NOT keep promise_energy from that pre-existing treaty.
        germany.energy_reserve_ratio = 1.12;
        germany.electricity_price_idx = 95.0;
        let news = NewsLog::default();
        for d in 61..=300 {
            evaluate_live(
                &mut m,
                &mut germany,
                &mut camp,
                &strategic,
                &news,
                d,
                d % 30 == 0,
                false,
            );
        }
        assert!(
            !m.promises
                .iter()
                .any(|p| p.metric == "promise_energy" && p.status == PromiseStatus::Kept),
            "pre-existing treaty must not fulfill energy promise after transition: {:?}",
            m.promises
        );
    }

    /// Issue #118: what the button says is what the nation gets, whatever its size.
    #[test]
    fn issue118_debt_crisis_preview_and_effect_match() {
        for iso in ["840", "380", "084", "548"] {
            for choice in DebtCrisisChoice::ALL {
                let mut nation = economy_for(iso).expect(iso);
                nation.treasury_b = round2(-nation.gdp_b * 0.06);
                nation.spread_bps = 420.0;
                let before = nation.clone();
                let preview = choice.preview(&before);
                resolve_debt_crisis(&mut MandateState::default(), &mut nation, choice, 90);
                let mut expected = vec![
                    format!(
                        "Cassa {} → {}",
                        format_billions(before.treasury_b),
                        format_billions(nation.treasury_b)
                    ),
                    format!(
                        "Debito/PIL {:.1} → {:.1}%",
                        before.debt_to_gdp_pct, nation.debt_to_gdp_pct
                    ),
                    format!(
                        "Spread 420 → {:.0} pb solo nell'immediato",
                        nation.spread_bps
                    ),
                    format!("+{:.0} pb", nation.default_spread_bps),
                    format!(
                        "Consenso {:.1} → {:.1}%",
                        before.approval_pct, nation.approval_pct
                    ),
                    format!(
                        "Stabilità {:.1} → {:.1}%",
                        before.stability_pct, nation.stability_pct
                    ),
                    format!(
                        "Proteste {:.1} → {:.1}%",
                        before.unrest_pct, nation.unrest_pct
                    ),
                ];
                match choice {
                    DebtCrisisChoice::TroikaAusterity => expected.push(format!(
                        "welfare {:.1} → {:.1}, sanità {:.1} → {:.1}, infrastrutture {:.1} → {:.1}",
                        before.budget_welfare(),
                        nation.budget_welfare(),
                        before.budget_healthcare(),
                        nation.budget_healthcare(),
                        before.budget_infrastructure(),
                        nation.budget_infrastructure()
                    )),
                    DebtCrisisChoice::DebtRestructuring => expected.push(format!(
                        "Crescita {:.1} → {:.1}%",
                        before.gdp_growth_pct, nation.gdp_growth_pct
                    )),
                    DebtCrisisChoice::EmergencyWealthLevy => expected.push(format!(
                        "patrimoniale {:.1} → {:.1}%",
                        before.wealth_tax(),
                        nation.wealth_tax()
                    )),
                }
                for text in expected {
                    assert!(
                        preview.contains(&text),
                        "{iso} {choice:?}: «{text}» not in «{preview}»"
                    );
                }
                // The money is the same share of GDP everywhere, cents aside.
                let plan = debt_crisis_plan(&before, choice);
                let share = match choice {
                    DebtCrisisChoice::TroikaAusterity => 0.018,
                    DebtCrisisChoice::DebtRestructuring => 0.06 * 0.4,
                    DebtCrisisChoice::EmergencyWealthLevy => 0.012,
                };
                let amount = plan.loan_b + plan.haircut_b + plan.levy_b;
                assert!(
                    (amount - before.gdp_b * share).abs() <= 0.0101,
                    "{iso} {choice:?}: {amount}"
                );
            }
        }
    }

    /// Issue #118: the declared penalty is in the spread the day after, and fades at
    /// the declared pace.
    #[test]
    fn issue118_market_penalty_lasts_as_announced() {
        use crate::nexus::ScenarioId;
        use crate::sim::harness::Run;
        for iso in ["840", "380", "084"] {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 3);
            run.advance(1);
            let index = run.nations.iter().position(|n| n.iso_num == iso).unwrap();
            run.nations[index].treasury_b = round2(-run.nations[index].gdp_b * 0.06);
            let plan = debt_crisis_plan(&run.nations[index], DebtCrisisChoice::TroikaAusterity);
            resolve_debt_crisis(
                &mut run.mandate,
                &mut run.nations[index],
                DebtCrisisChoice::TroikaAusterity,
                1,
            );
            let gap = |run: &Run| {
                let mut with = Run::new(iso, ScenarioId::Sandbox2026, 3);
                with.clone_world(run);
                let mut without = Run::new(iso, ScenarioId::Sandbox2026, 3);
                without.clone_world(run);
                without.nations[index].default_spread_bps = 0.0;
                with.advance(1);
                without.advance(1);
                with.nations[index].spread_bps - without.nations[index].spread_bps
            };
            let next_day = gap(&run);
            assert!(
                (next_day - plan.market_penalty_bps).abs() < 0.02,
                "{iso}: {next_day}"
            );
            run.advance(31);
            assert_eq!(
                run.nations[index].default_spread_bps,
                plan.market_penalty_bps - DEFAULT_SPREAD_FADE_BPS_PER_MONTH,
                "{iso}"
            );
        }
    }

    #[test]
    fn issue210_a_default_is_remembered_for_ten_years() {
        let mut nation = italy();
        let resolve = |nation: &mut NationEconomy, day| {
            let mut mandate = MandateState::default();
            nation.treasury_b = -130.0;
            resolve_debt_crisis(&mut mandate, nation, DebtCrisisChoice::TroikaAusterity, day);
            mandate.outcome.is_some()
        };
        assert!(default_memory_notice(&nation, 100).contains("Nessun default"));
        assert!(!resolve(&mut nation, 100));
        assert!(!resolve(&mut nation, 1900));
        let date = crate::diplomacy::format_italian_date;
        let notice = default_memory_notice(&nation, 3700);
        assert!(notice.contains("2 default precedenti"), "{notice}");
        assert!(
            notice.contains(&date(100 + DEFAULT_MEMORY_DAYS)),
            "{notice}"
        );
        assert!(
            notice.contains(&date(1900 + DEFAULT_MEMORY_DAYS)),
            "{notice}"
        );
        assert!(notice.contains("il governo cade"), "{notice}");

        // Inside ten years the third one is fatal, after that the first is forgotten.
        let mut late = nation.clone();
        assert!(resolve(&mut nation, 99 + DEFAULT_MEMORY_DAYS));
        late.refresh_default_memory(100 + DEFAULT_MEMORY_DAYS);
        assert_eq!(late.recent_defaults, 1);
        assert!(!resolve(&mut late, 100 + DEFAULT_MEMORY_DAYS));

        // A save older than #210 has the counter without the dates.
        let mut old = italy();
        old.recent_defaults = 2;
        old.refresh_default_memory(500);
        assert_eq!(old.default_memory_until, [500 + DEFAULT_MEMORY_DAYS; 2]);
        old.refresh_default_memory(530);
        assert_eq!(old.default_memory_until, [500 + DEFAULT_MEMORY_DAYS; 2]);
    }

    /// Government fall on day 60 of an Italy where the player's party holds
    /// `share` of the seats and of the votes.
    fn fallen(share: f64, cause: FallCause) -> (NationEconomy, CampaignState, MandateState) {
        let mut nation = italy();
        let total = nation.total_seats;
        let own = (f64::from(total) * share) as u32;
        let others = nation.parties.len() as u32 - 1;
        let mut rest = total - own;
        let mut left = others;
        for party in &mut nation.parties {
            if party.is_player_party {
                party.seats = own;
                party.support_pct = share * 100.0;
            } else {
                party.seats = rest / left;
                rest -= party.seats;
                left -= 1;
                party.support_pct = (1.0 - share) * 100.0 / f64::from(others);
            }
        }
        nation.approval_pct = 29.0;
        nation.stability_pct = 30.0;
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState {
            outcome: Some("Caduta del governo".into()),
            fall_cause: cause,
            ..Default::default()
        };
        acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, &[], 60);
        (nation, campaign, mandate)
    }

    fn coalition_seats(nation: &NationEconomy) -> u32 {
        let coalition = nation.parties.iter().filter(|party| party.in_coalition);
        coalition.map(|party| party.seats).sum()
    }

    #[test]
    fn issue209_the_successor_has_a_majority_or_the_country_votes_soon() {
        let (nation, _, _) = fallen(0.30, FallCause::Coalition);
        assert!(coalition_seats(&nation) > nation.total_seats / 2);
        assert_eq!(nation.next_election_day, 60 + 180);
        let (nation, campaign, _) = fallen(0.60, FallCause::Coalition);
        assert!(coalition_seats(&nation) <= nation.total_seats / 2);
        assert_eq!(nation.next_election_day, 60 + 60);
        assert_eq!(campaign.announced_election_day, Some(120));
    }

    #[test]
    fn issue209_fall_then_no_confidence_then_vote_gives_no_fresh_mandate() {
        use crate::politics::{perform_opposition, run_due_elections, OppositionAction};
        let vote = |mut nation: NationEconomy, campaign: &mut CampaignState, day: u32| {
            nation.next_election_day = day;
            let mut nations = vec![nation];
            let order = ["380".to_string()];
            run_due_elections(
                "380",
                &mut nations,
                &order,
                day,
                true,
                campaign,
                &mut || 0.5,
            );
            nations.remove(0)
        };
        let support = |nation: &NationEconomy| player_party_support(nation).unwrap();

        let (mut nation, mut campaign, _) = fallen(0.60, FallCause::War);
        // The day after, and until the lock ends, the motion is refused for free.
        for day in [61, 239] {
            let refused = perform_opposition(
                &mut nation,
                &mut campaign,
                day,
                OppositionAction::NoConfidence,
            )
            .expect_err("locked");
            let until = crate::diplomacy::format_italian_date(240);
            assert!(refused.contains(&until), "{refused}");
        }
        assert!(!campaign.player_government);

        let mut unlocked = (nation.clone(), campaign.clone());
        let motion = OppositionAction::NoConfidence;
        perform_opposition(&mut unlocked.0, &mut unlocked.1, 240, motion).expect("unlocked");

        // Same vote without the fall: honeymoon and a better result.
        let mut clean_campaign = campaign.clone();
        clean_campaign.last_fall = None;
        let clean = vote(nation.clone(), &mut clean_campaign, 120);
        assert!(clean_campaign.player_government);
        assert!(clean.approval_pct >= 48.0);

        let approval = nation.approval_pct;
        let after_war = vote(nation.clone(), &mut campaign, 120);
        assert!(campaign.player_government, "60% of the votes still wins");
        assert_eq!(after_war.approval_pct, approval);
        assert!(support(&after_war) < support(&clean) - 1.0);
        let report = campaign.last_election_report.expect("report");
        assert!(report
            .drivers
            .iter()
            .any(|driver| driver.label == "Caduta del governo" && driver.delta == -5.0));

        // The reason of the fall matters.
        let (nation, mut campaign, _) = fallen(0.60, FallCause::Coalition);
        let after_quarrel = vote(nation, &mut campaign, 120);
        assert!(support(&after_quarrel) > support(&after_war));
    }

    #[test]
    fn issue215_opposition_promise_moves_party_polls_not_government_approval() {
        let mut nation = economy_for("233").expect("Estonia");
        crate::economy::reseat_player_party_for_role(&mut nation, "233", false);
        let mut campaign = CampaignState::default();
        campaign.initialize_role(&mut nation, false, 0);
        let mut mandate = MandateState {
            mandate_role_government: Some(false),
            opening_choices: Some(Vec::new()),
            promises: vec![LegislaturePromise {
                id: "p_opp".into(),
                title: "Sorpasso nei Sondaggi".into(),
                summary: "Supera il target.".into(),
                metric: "opp_polls".into(),
                target: 20.0,
                current: 25.0,
                deadline_day: 120,
                status: PromiseStatus::Kept,
                progress: 100,
                hold_days: PROMISE_HOLD_DAYS,
                last_eval_day: 0,
                settled: false,
                completion_reason: "Target mantenuto.".into(),
            }],
            ..Default::default()
        };
        let app_before = nation.approval_pct;
        let polls_before = nation
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        let news = evaluate_live(
            &mut mandate,
            &mut nation,
            &mut campaign,
            &[],
            &NewsLog::default(),
            40,
            false,
            false,
        );
        let polls_after = nation
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        assert!(
            (nation.approval_pct - app_before).abs() < 0.01,
            "opposition promise must not raise rival government approval"
        );
        assert!(polls_after > polls_before);
        assert!(news
            .iter()
            .any(|n| n.body.contains("sondaggi del tuo partito")));
    }

    #[test]
    fn issue225_three_government_falls_end_in_political_defeat() {
        let mut nation = economy_for("380").expect("Italy");
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        for fall_num in 1..=3 {
            mandate.outcome = Some("Caduta del governo".into());
            let _ = acknowledge_with_transition(
                &mut mandate,
                &mut nation,
                &mut campaign,
                &[],
                fall_num * 200,
            );
        }
        assert_eq!(mandate.falls_count, 3);
        assert!(mandate
            .outcome
            .as_deref()
            .is_some_and(|s| s.contains("Sconfitta politica")));
    }
}
