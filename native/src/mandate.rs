use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::campaign::{CampaignState, CareerRank};
use crate::economy::{NationEconomy, SocialGroupId};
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
                "Rinegozia le scadenze sovrane con i creditori: debito ridotto drasticamente ma mercati gelati e frenata PIL."
            }
            Self::EmergencyWealthLevy => {
                "Alza la patrimoniale straordinaria sui grandi patrimoni per salvare la cassa senza tagliare i servizi pubblici."
            }
        }
    }

    pub fn preview(self) -> &'static str {
        match self {
            Self::TroikaAusterity => {
                "Cassa +$14B • Debito -14% • Spread 195 bps | Welfare -2.5%, Sanità -1%, Consenso -10%, Tensioni +14%"
            }
            Self::DebtRestructuring => {
                "Debito -24% • Cassa $4B | Spread 290 bps, PIL -1.8%, Imprenditori -14%, Ceto Medio -8%, CP 10"
            }
            Self::EmergencyWealthLevy => {
                "Cassa $12B • Debito -10% • Spread 225 bps | Patrimoniale +4%, Imprenditori -18%, Consenso -11%"
            }
        }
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
    day: u32,
    month_end: bool,
) {
    if mandate.outcome.is_some() {
        return;
    }
    if mandate.objectives.is_empty() {
        open(mandate, nation, campaign, day);
    }
    if mandate.promises.is_empty() {
        open_promises(mandate, nation, campaign, day);
    }
    if mandate.quarterly_baseline.is_none() {
        mandate.quarterly_baseline = Some(snapshot_baseline(nation, day));
    }
    let laws = law_count(nation);
    let new_laws = laws.saturating_sub(mandate.baseline_laws);
    let energy_action = nation.plant_count() > mandate.baseline_plants
        || nation.has_law("green_grid_act")
        || nation.has_law("nuclear_revival")
        || nation.has_law("energy_price_cap");
    let support = player_party_support(nation).unwrap_or(mandate.baseline_support);
    let mut newly_done = false;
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
    update_promises(mandate, nation, campaign, day, new_laws, support);

    // Only the evaluation that closes the last objective is a victory: once the
    // player acknowledges it the game goes on and defeats stay possible.
    if newly_done
        && mandate.objectives.len() == 3
        && mandate.objectives.iter().all(|objective| objective.done)
    {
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
    if default {
        mandate.outcome = Some("Default sovrano".into());
    } else if collapse {
        mandate.outcome = Some("Collasso istituzionale".into());
    } else if mandate.streak >= 2 || acute {
        mandate.outcome = Some("Caduta del governo".into());
    }
}

/// Evaluate mandate + apply legislature promise credibility/poll consequences
/// and generate the optional quarterly briefing every 90 days (Issue #38).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_live(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    news: &NewsLog,
    day: u32,
    month_end: bool,
    show_quarterly_briefing: bool,
) -> Vec<NewsDraft> {
    evaluate(mandate, nation, campaign, day, month_end);
    let mut drafts = Vec::new();
    for promise in &mut mandate.promises {
        if promise.settled {
            continue;
        }
        match promise.status {
            PromiseStatus::Kept => {
                promise.settled = true;
                campaign.credibility = clamp(campaign.credibility + 6.0, 10.0, 100.0).round();
                nation.shift_all_groups(1.8, &[]);
                drafts.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "info",
                    title: format!("Promessa mantenuta: {}", promise.title),
                    body: "Il contratto di legislatura segna un punto chiave (+6 Credibilità, +1.8% Consenso).".to_string(),
                    nation_iso: nation.iso_num.clone(),
                });
            }
            PromiseStatus::Broken => {
                promise.settled = true;
                campaign.credibility = clamp(campaign.credibility - 10.0, 10.0, 100.0).round();
                nation.shift_polls_against_coalition(1.8);
                nation.shift_all_groups(-2.0, &[]);
                drafts.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!("Promessa disattesa: {}", promise.title),
                    body: "Scadenza superata senza raggiungere l’obiettivo (-10 Credibilità, calo nei sondaggi di coalizione).".to_string(),
                    nation_iso: nation.iso_num.clone(),
                });
            }
            PromiseStatus::Active => {}
        }
    }
    if day >= 90 && day.is_multiple_of(90) && day > mandate.last_quarterly_day {
        mandate.last_quarterly_day = day;
        let report = build_quarterly_report(mandate, nation, campaign, news, day);
        mandate.quarterly_baseline = Some(snapshot_baseline(nation, day));
        if show_quarterly_briefing && mandate.outcome.is_none() {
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
    let mut highlights: Vec<String> = news
        .structured_items()
        .iter()
        .rev()
        .filter(|item| item.day > start_day && item.day <= day)
        .filter(|item| {
            item.severity != "info"
                || item.nation_iso == nation.iso_num
                || item.nation_iso.is_empty()
        })
        .take(5)
        .map(|item| item.title.clone())
        .collect();
    if highlights.is_empty() {
        highlights.push("Trimestre senza emergenze gravi registrate in agenda.".into());
    }
    QuarterlyReport {
        quarter_number: (day / 90).max(1),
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
) {
    let services = services_avg(nation);
    for promise in &mut mandate.promises {
        if promise.status != PromiseStatus::Active {
            continue;
        }
        let kept = match promise.metric.as_str() {
            "promise_energy" => {
                let pct = js_round(nation.energy_reserve_ratio * 100.0);
                promise.current = pct;
                let ratio = clamp((pct - 90.0) / (promise.target - 90.0).max(4.0), 0.0, 1.0);
                let bill_ok = nation.electricity_price_idx <= 114.0;
                promise.progress = js_round(ratio * 75.0 + if bill_ok { 25.0 } else { 0.0 }) as u32;
                pct >= promise.target && bill_ok
            }
            "promise_fiscal" => {
                promise.current = round1(nation.spread_bps);
                let spread_ok = nation.spread_bps <= promise.target;
                let balance_ok = nation.monthly_balance_b >= 0.0;
                let spread_ratio = clamp(
                    (mandate.baseline_spread + 20.0 - nation.spread_bps)
                        / ((mandate.baseline_spread + 20.0 - promise.target).max(15.0)),
                    0.0,
                    1.0,
                );
                let bal_ratio = clamp((nation.monthly_balance_b + 6.0) / 6.0, 0.0, 1.0);
                promise.progress =
                    js_round((spread_ratio * 60.0 + bal_ratio * 40.0).clamp(0.0, 100.0)) as u32;
                spread_ok || balance_ok
            }
            "promise_growth" => {
                promise.current = round1(nation.gdp_growth_pct);
                let growth_ratio = clamp(nation.gdp_growth_pct / promise.target.max(0.5), 0.0, 1.0);
                let unemp_ok =
                    nation.unemployment_pct <= (mandate.baseline_unemployment - 0.4).max(3.5);
                promise.progress =
                    js_round(growth_ratio * 70.0 + if unemp_ok { 30.0 } else { 0.0 }) as u32;
                nation.gdp_growth_pct >= promise.target && unemp_ok
            }
            "promise_reforms" => {
                promise.current = f64::from(new_laws);
                let law_ratio = clamp(f64::from(new_laws) / promise.target.max(1.0), 0.0, 1.0);
                let srv_ok = services >= mandate.baseline_services + 0.5;
                promise.progress =
                    js_round(law_ratio * 75.0 + if srv_ok { 25.0 } else { 0.0 }) as u32;
                f64::from(new_laws) >= promise.target && srv_ok
            }
            "promise_opp_polls" => {
                promise.current = round1(support);
                let gained = support - mandate.baseline_support;
                let needed = (promise.target - mandate.baseline_support).max(1.0);
                promise.progress = js_round(gained / needed * 100.0).clamp(0.0, 100.0) as u32;
                support >= promise.target
            }
            "promise_opp_pressure" => {
                promise.current = round1(nation.approval_pct);
                promise.progress =
                    js_round((56.0 - nation.approval_pct) / 12.0 * 100.0).clamp(0.0, 100.0) as u32;
                nation.approval_pct <= promise.target || campaign.player_government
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
                campaign.player_government
            }
            _ => false,
        };
        if kept {
            promise.status = PromiseStatus::Kept;
            promise.progress = 100;
        } else {
            promise.progress = promise.progress.min(99);
            if day > promise.deadline_day {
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

fn open_promises(
    mandate: &mut MandateState,
    nation: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
) {
    mandate.baseline_spread = nation.spread_bps;
    mandate.baseline_unemployment = nation.unemployment_pct;
    mandate.baseline_services = services_avg(nation);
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
            },
            LegislaturePromise {
                id: "promise_opp_pressure".into(),
                title: "Pressione sull'Esecutivo".into(),
                summary: "Fai scendere il consenso del governo in carica sotto il 44%.".into(),
                metric: "promise_opp_pressure".into(),
                target: 44.0,
                current: round1(nation.approval_pct),
                progress: 0,
                deadline_day: deadline,
                status: PromiseStatus::Active,
                settled: false,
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
            },
        ];
    }
    let deadline_gov = (day + 360).max(nation.next_election_day.min(day + 720));
    let start_energy = js_round(nation.energy_reserve_ratio * 100.0);
    let target_energy = if start_energy < 102.0 {
        104.0
    } else {
        (start_energy + 3.0).min(114.0)
    };
    let second = if nation.debt_to_gdp_pct >= 95.0 || nation.monthly_balance_b < -0.5 {
        let target_spread = (baseline_spread - 15.0).clamp(45.0, 145.0).round();
        LegislaturePromise {
            id: "promise_fiscal".into(),
            title: "Conti in Sicurezza & Spread".into(),
            summary: format!(
                "Porta il saldo mensile in attivo oppure riduci lo spread sotto {target_spread:.0} bps."
            ),
            metric: "promise_fiscal".into(),
            target: target_spread,
            current: round1(nation.spread_bps),
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
        }
    } else {
        LegislaturePromise {
            id: "promise_growth".into(),
            title: "Crescita & Occupazione".into(),
            summary: "Raggiungi crescita PIL >= +1.8% riducendo la disoccupazione.".into(),
            metric: "promise_growth".into(),
            target: 1.8,
            current: round1(nation.gdp_growth_pct),
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
        }
    };
    vec![
        LegislaturePromise {
            id: "promise_energy".into(),
            title: "Scudo Rete & Bollette".into(),
            summary: format!(
                "Rete elettrica almeno al {target_energy:.0}% con indice bollette <= 114."
            ),
            metric: "promise_energy".into(),
            target: target_energy,
            current: start_energy,
            progress: 0,
            deadline_day: deadline_gov,
            status: PromiseStatus::Active,
            settled: false,
        },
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
/// schedules elections in 180 days.
pub fn acknowledge_with_transition(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    day: u32,
) -> Vec<NewsDraft> {
    let Some(outcome) = mandate.outcome.take() else {
        return Vec::new();
    };
    let mut news = Vec::new();
    match outcome.as_str() {
        "Caduta del governo" => {
            nation.apply_regime_stabilize();
            nation.coalition_cohesion = 65.0;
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
            nation.next_election_day = day + 180;
            campaign.announced_election_day = Some(nation.next_election_day);
            mandate.streak = 0;
            mandate.objectives.clear();
            mandate.promises.clear();
            open(mandate, nation, campaign, day);
            open_promises(mandate, nation, campaign, day);
            news.push(NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: format!("{}: cade l'esecutivo, passi all'Opposizione", nation.name),
                body: "Sfiduciato in Parlamento: si insedia una nuova maggioranza e si apriranno le urne tra 180 giorni. Usa la scheda Politica per riorganizzare la campagna.".into(),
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
        "Default sovrano" => {
            nation.apply_default_bailout();
            mandate.streak = 0;
        }
        _ => {}
    }
    news
}

/// Resolve a Sovereign Debt / Commissariamento crisis with one of 3 hard choices (Issue #38).
pub fn resolve_debt_crisis(
    mandate: &mut MandateState,
    nation: &mut NationEconomy,
    choice: DebtCrisisChoice,
    day: u32,
) -> Vec<NewsDraft> {
    mandate.outcome = None;
    mandate.streak = 0;
    let (title, body) = match choice {
        DebtCrisisChoice::TroikaAusterity => {
            nation.treasury_b = round2(nation.treasury_b.max(0.0) + 14.0);
            nation.debt_to_gdp_pct = round2((nation.debt_to_gdp_pct - 14.0).max(45.0));
            nation.spread_bps = round2(nation.spread_bps.min(195.0));
            nation.apply_troika_austerity_cuts();
            nation.stability_pct = round2(clamp(nation.stability_pct - 8.0, 20.0, 95.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 14.0, 0.0, 95.0));
            nation.political_capital = 12.0;
            nation.shift_all_groups(-10.0, &[]);
            (
                format!("{}: commissariamento Troika e piano di austerità", nation.name),
                "Linea di credito sbloccata (+$14B, spread calato a 195 bps) a fronte di tagli draconiani a welfare, sanità e infrastrutture.".into(),
            )
        }
        DebtCrisisChoice::DebtRestructuring => {
            nation.treasury_b = 4.0;
            nation.debt_to_gdp_pct = round2((nation.debt_to_gdp_pct - 24.0).max(40.0));
            nation.spread_bps = round2(nation.spread_bps.clamp(260.0, 290.0));
            nation.gdp_growth_pct = round2(clamp(nation.gdp_growth_pct - 1.8, -9.5, 11.0));
            nation.stability_pct = round2(clamp(nation.stability_pct - 6.0, 20.0, 95.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 9.0, 0.0, 95.0));
            nation.political_capital = 10.0;
            nation.shift_groups(&[
                (SocialGroupId::Business, -14.0),
                (SocialGroupId::MiddleClass, -8.0),
                (SocialGroupId::Retirees, -7.0),
                (SocialGroupId::Workers, -5.0),
            ]);
            (
                format!("{}: ristrutturazione ordinata del debito sovrano", nation.name),
                "Taglio del 24% al rapporto debito/PIL ma forte stretta sui mercati (spread 290 bps) e frenata del PIL.".into(),
            )
        }
        DebtCrisisChoice::EmergencyWealthLevy => {
            nation.treasury_b = 12.0;
            nation.debt_to_gdp_pct = round2((nation.debt_to_gdp_pct - 10.0).max(45.0));
            nation.spread_bps = round2(nation.spread_bps.min(225.0));
            nation.apply_emergency_wealth_levy(4.0);
            nation.stability_pct = round2(clamp(nation.stability_pct - 7.0, 20.0, 95.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 12.0, 0.0, 95.0));
            nation.political_capital = 14.0;
            nation.shift_groups(&[
                (SocialGroupId::Business, -18.0),
                (SocialGroupId::MiddleClass, -12.0),
                (SocialGroupId::Farmers, -8.0),
                (SocialGroupId::Retirees, -7.0),
                (SocialGroupId::Workers, -4.0),
            ]);
            (
                format!("{}: patrimoniale straordinaria per evitare il default", nation.name),
                "Prelievo forzoso straordinario (+4 pp patrimoniale) salva la tesoreria (+$12B) ma scatena la rivolta di imprese e ceto medio.".into(),
            )
        }
    };
    vec![NewsDraft {
        day,
        category: "economy",
        severity: "critical",
        title,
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
        evaluate(&mut mandate, &nation, &campaign, 0, false);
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
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        mandate.objectives[0].done = true;
        mandate.objectives[1].done = true;
        nation.monthly_balance_b = 1.0;
        nation.spread_bps = 100.0;
        evaluate(&mut mandate, &nation, &campaign, 1, false);
        assert_eq!(mandate.outcome.as_deref(), Some("Mandato compiuto"));
        acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, 1);
        evaluate(&mut mandate, &nation, &campaign, 2, false);
        assert!(mandate.outcome.is_none(), "victory modal must not loop");
        // The game goes on, defeats included.
        nation.treasury_b = -130.0;
        evaluate(&mut mandate, &nation, &campaign, 30, true);
        assert_eq!(mandate.outcome.as_deref(), Some("Default sovrano"));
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

    #[test]
    fn issue38_government_fall_transitions_player_to_playable_opposition() {
        let mut nation = italy();
        let mut campaign = CampaignState::default();
        let mut mandate = MandateState::default();
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        nation.approval_pct = 14.0;
        evaluate(&mut mandate, &nation, &campaign, 60, true);
        assert_eq!(mandate.outcome.as_deref(), Some("Caduta del governo"));

        let drafts = acknowledge_with_transition(&mut mandate, &mut nation, &mut campaign, 60);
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
        evaluate(&mut mandate, &nation, &campaign, 0, false);
        let cred_before = campaign.credibility;
        nation.monthly_balance_b = 2.0;
        let drafts = evaluate_live(
            &mut mandate,
            &mut nation,
            &mut campaign,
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
            &news,
            90,
            true,
            true,
        );
        let report = mandate
            .pending_quarterly_report
            .clone()
            .expect("quarterly report at day 90");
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
        assert_eq!(restructuring_nation.debt_to_gdp_pct, 146.0);
        assert_eq!(restructuring_nation.treasury_b, 4.0);
        assert_eq!(restructuring_nation.spread_bps, 290.0);
    }
}
