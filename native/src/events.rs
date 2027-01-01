use std::collections::HashMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::campaign::CampaignState;
use crate::diplomacy::DiplomacyState;
use crate::economy::{
    format_billions, format_signed_billions, refresh_nation, NationEconomy, SocialGroupId,
};
use crate::intel::IntelState;
use crate::news::NewsDraft;
use crate::war::ActiveWars;

/// Reference economy (Italy 2026) used to scale event cash and GW amounts (#125).
const EVENT_GDP_REF_B: f64 = 2370.0;
const EVENT_DEMAND_REF_GW: f64 = 48.0;
/// Event pacing constants (`#273`): slowed down so popups stay rare while
/// emergencies remain reachable.
pub const CRISIS_REPEAT_COOLDOWN_DAYS: u32 = 180;
pub const EVENT_MIN_INTERVAL_DAYS: u32 = 75;

/// Scale a reference-economy dollar delta (in $B) proportionally to a nation's GDP (#125).
pub fn scale_treasury_b(base_b: f64, gdp_b: f64) -> f64 {
    if base_b == 0.0 {
        return 0.0;
    }
    let scale = (gdp_b.max(0.5) / EVENT_GDP_REF_B).clamp(0.0004, 15.0);
    let raw = base_b * scale;
    if raw.abs() < 1.0 {
        (raw * 1000.0).round() / 1000.0
    } else {
        (raw * 100.0).round() / 100.0
    }
}

/// Scale a reference-economy emergency GW delta proportionally to national electricity demand (#125).
pub fn scale_energy_gw(base_gw: f64, demand_gw: f64) -> f64 {
    if base_gw <= 0.0 {
        return 0.0;
    }
    let scale = (demand_gw.max(0.2) / EVENT_DEMAND_REF_GW).clamp(0.005, 15.0);
    ((base_gw * scale) * 100.0).round() / 100.0
}

fn format_scaled_cash(value_b: f64) -> String {
    if value_b.abs() < 1e-6 {
        return "$0".into();
    }
    let sign = if value_b > 0.0 { "+" } else { "-" };
    let abs = value_b.abs();
    if abs < 1.0 {
        format!("{sign}${:.0}M", (abs * 1000.0).max(1.0).round())
    } else if abs >= 1000.0 {
        format!("{sign}${:.2}T", abs / 1000.0)
    } else {
        format!("{sign}${abs:.1}B")
    }
}

/// What a choice does to the grid: a supply that ends, or a plant to be built.
fn capacity_preview(choice: &Choice, gw: f64) -> String {
    if choice.energy_days > 0 {
        format!(
            "+{gw:.2} GW per {} giorni, poi finiscono",
            choice.energy_days
        )
    } else {
        format!(
            "Nuova centrale a gas permanente da {gw:.2} GW, cantiere di {} giorni",
            crate::economy::gas_site_days()
        )
    }
}

/// How a cost is paid: the cash there is, then new debt. The two parts always add up
/// to the cost, so what the debt ceiling refuses stays on the treasury (Issue #217).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Funding {
    pub cash_b: f64,
    pub borrowed_b: f64,
}

pub fn funding_for(nation: &NationEconomy, cost_b: f64) -> Funding {
    let room_b = (320.0 - nation.debt_to_gdp_pct).max(0.0) * nation.gdp_b / 100.0;
    let borrowed_b = (cost_b - nation.treasury_b.max(0.0)).clamp(0.0, room_b);
    Funding {
        cash_b: cost_b - borrowed_b,
        borrowed_b,
    }
}

fn format_choice_preview(choice: &Choice, player: &NationEconomy) -> String {
    let scaled_t = scale_treasury_b(choice.treasury, player.gdp_b);
    let scaled_gw = scale_energy_gw(choice.energy_gw, player.energy_demand_gw());
    choice
        .preview
        .split(" | ")
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.starts_with("Capitale Politico") {
                return None;
            }
            if trimmed.starts_with("Cassa ") && choice.treasury != 0.0 {
                let funding = funding_for(player, (-scaled_t).max(0.0));
                if funding.borrowed_b > 0.0 {
                    Some(format!(
                        "Costo {}: cassa {}, debito {} ({:+.1}% PIL)",
                        format_scaled_cash(-scaled_t).trim_start_matches('+'),
                        format_scaled_cash(-funding.cash_b),
                        format_scaled_cash(funding.borrowed_b),
                        funding.borrowed_b / player.gdp_b * 100.0
                    ))
                } else {
                    Some(format!("Cassa {}", format_scaled_cash(scaled_t)))
                }
            } else if trimmed.contains("GW") && choice.energy_gw > 0.0 {
                Some(capacity_preview(choice, scaled_gw))
            } else {
                Some(trimmed.to_string())
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn is_on_cooldown(events: &EventState, template_id: &str, day: u32) -> bool {
    events
        .last_resolved_day
        .get(template_id)
        .is_some_and(|&last| day < last.saturating_add(CRISIS_REPEAT_COOLDOWN_DAYS))
}

/// Monthly crises and the solar storm. The player must answer before the clock moves.
/// shortcut: mandate evaluation stays out until the mandate panel exists
#[derive(Resource, Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventState {
    pub last_event_day: u32,
    pub solar_storm_days: u32,
    pub recent_ids: Vec<String>,
    pub pending: Option<PendingEvent>,
    /// Active "news with teeth" alerts. At most one: a high-severity crisis
    /// condition raises a news alert with a deadline; if the condition is not
    /// addressed by `deadline` the foreshadowed crisis fires. `serde(default)`
    /// keeps old saves loading with no alerts.
    #[serde(default)]
    pub alerts: Vec<CrisisAlert>,
    /// Last day each crisis/dilemma template was resolved, preventing back-to-back repeats (#127).
    #[serde(default)]
    pub last_resolved_day: HashMap<String, u32>,
    /// Persistent «Edizione straordinaria» queue and world-shock scheduler (#247).
    #[serde(default)]
    pub breaking: crate::news::BreakingNewsState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingEvent {
    pub template_id: String,
    pub title: String,
    pub description: String,
    pub opposition: bool,
    pub choices: Vec<PendingChoice>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingChoice {
    pub id: String,
    pub label: String,
    pub description: String,
    pub preview: String,
    /// Political capital required to pick this choice (`0.0` if free or granting CP, #124).
    #[serde(default)]
    pub required_cp: f64,
    /// Scaled treasury delta in $B (`< 0.0` when spending cash, #125).
    #[serde(default)]
    pub treasury_delta_b: f64,
    /// Whether picking this choice exceeds available treasury and adds debt (#124).
    #[serde(default)]
    pub creates_debt: bool,
}

/// A high-severity news alert foreshadowing a crisis: while the underlying
/// condition stays true the player has until `deadline` to address it,
/// otherwise the crisis fires (see `update_crisis_alerts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrisisAlert {
    pub template_id: String,
    pub since_day: u32,
    pub deadline: u32,
}

#[derive(Clone, Copy)]
enum Role {
    Government,
    Opposition,
}

#[derive(Clone, Copy)]
enum Priority {
    Crisis,
    Dilemma,
}

struct Choice {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    preview: &'static str,
    treasury: f64,
    #[allow(dead_code)] // Legacy CP cost metadata retained for table alignment (#266).
    political: f64,
    approval: f64,
    stability: f64,
    inflation: f64,
    unrest: f64,
    energy_gw: f64,
    /// Days an emergency supply lasts; `0` opens the building site of a real plant.
    energy_days: u32,
    storm_days: u32,
    party: f64,
    momentum: f64,
    funds: f64,
    credibility: f64,
    relations: f64,
    debt: f64,
    growth: f64,
    groups: &'static [(SocialGroupId, f64)],
}

struct Template {
    id: &'static str,
    role: Role,
    priority: Priority,
    condition: Option<fn(&NationEconomy) -> bool>,
    title: fn(&NationEconomy) -> String,
    description: fn(&NationEconomy) -> String,
    choices: &'static [Choice],
}

pub fn maybe_trigger(
    player_iso: &str,
    events: &mut EventState,
    nations: &[NationEconomy],
    campaign: &CampaignState,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) {
    if events.pending.is_some() {
        return;
    }
    let Some(player) = nations.iter().find(|nation| nation.iso_num == player_iso) else {
        return;
    };
    let event = solar_storm(events, player, campaign, day, rng)
        .or_else(|| dynamic_crisis(events, player, campaign, day, rng));
    if let Some(event) = event {
        events.pending = Some(event);
        events.last_event_day = day;
    }
}

/// Advance unexpected foreign world shocks (`#247`): schedules a warning rumor
/// in the ticker 5–14 days before a rare foreign head-of-state death or
/// assassination attempt (never killing the player's own head of government).
pub fn advance_world_shocks(
    player_iso: &str,
    events: &mut EventState,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) -> Vec<NewsDraft> {
    use crate::news::{
        BreakingCategory, BreakingNewsItem, PendingWorldShock, MIN_SHOCK_COOLDOWN_DAYS,
    };

    let mut drafts = Vec::new();
    // 1. Resolve a pending shock once its scheduled day arrives.
    if let Some(pending) = events.breaking.pending_shock.clone() {
        if day >= pending.trigger_day {
            events.breaking.pending_shock = None;
            events.breaking.last_shock_day = day;
            let Some(idx) = nations.iter().position(|n| n.iso_num == pending.nation_iso) else {
                return drafts;
            };
            if nations[idx].is_annexed() {
                return drafts;
            }
            let nation_name = nations[idx].name.clone();
            let nation_iso = nations[idx].iso_num.clone();
            let (title, line1, line2, stab_delta, unrest_delta, rel_delta) = match (pending.kind, pending.succeeds) {
                (BreakingCategory::HeadOfStateDeath, _) => (
                    format!("Morte del capo di Stato di {nation_name}"),
                    format!("Il capo di Stato di {nation_name} è deceduto improvvisamente lasciando un vuoto di potere."),
                    "Le istituzioni avviano la transizione tra tensioni interne e incertezza sui mercati.".to_string(),
                    -8.0,
                    6.0,
                    -3.0,
                ),
                (BreakingCategory::Assassination, true) => (
                    format!("Attentato mortale al presidente di {nation_name}"),
                    format!("Un attentato ha colpito il presidente di {nation_name}, provocando una grave crisi istituzionale."),
                    "Scattano misure d’emergenza e si teme un cambio brusco nella linea politica.".to_string(),
                    -12.0,
                    11.0,
                    -6.0,
                ),
                (BreakingCategory::Assassination, false) => (
                    format!("Attentato fallito al presidente di {nation_name}"),
                    format!("Il presidente di {nation_name} è scampato a un attentato durante un evento ufficiale."),
                    "Le autorità rafforzano la sicurezza interna e annunciano indagini straordinarie.".to_string(),
                    -4.5,
                    5.0,
                    -2.0,
                ),
                _ => return drafts,
            };
            nations[idx].stability_pct =
                (nations[idx].stability_pct + stab_delta).clamp(0.0, 100.0);
            nations[idx].unrest_pct = (nations[idx].unrest_pct + unrest_delta).clamp(0.0, 100.0);
            if nation_iso != player_iso {
                intel.shift_relation(player_iso, &nation_iso, rel_delta);
            }
            let body = format!("{line1} {line2}");
            drafts.push(NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: title.clone(),
                body,
                nation_iso: nation_iso.clone(),
            });
            let key = format!("shock:{day}:{nation_iso}:{:?}", pending.kind);
            events.breaking.enqueue(BreakingNewsItem {
                key,
                day,
                category: pending.kind,
                title,
                context_line_1: line1,
                context_line_2: line2,
                player_effect: format!(
                    "{nation_name}: stabilità {stab_delta:+.1} pt, tensioni {unrest_delta:+.1} pt, relazioni {rel_delta:+.0}."
                ),
                nation_iso,
                target_tab: "news".into(),
            });
        }
        return drafts;
    }
    // 2. Schedule a rare new foreign shock with a warning rumor 5-14 days ahead.
    if day < 45
        || (events.breaking.last_shock_day > 0
            && day
                < events
                    .breaking
                    .last_shock_day
                    .saturating_add(MIN_SHOCK_COOLDOWN_DAYS))
    {
        return drafts;
    }
    // ~0.4% daily chance once off cooldown (deterministic from SimRng).
    if rng() >= 0.004 {
        return drafts;
    }
    let candidates: Vec<usize> = nations
        .iter()
        .enumerate()
        .filter(|(_, n)| n.iso_num != player_iso && !n.is_annexed() && n.gdp_b >= 40.0)
        .map(|(i, _)| i)
        .collect();
    if candidates.is_empty() {
        return drafts;
    }
    let picked_idx =
        candidates[((rng() * candidates.len() as f64) as usize).min(candidates.len() - 1)];
    let target = &nations[picked_idx];
    let target_iso = target.iso_num.clone();
    let target_name = target.name.clone();
    let is_assassination = rng() < 0.5;
    let succeeds = if is_assassination { rng() < 0.45 } else { true };
    let delay_days = 5 + ((rng() * 10.0) as u32).min(9);
    let kind = if is_assassination {
        BreakingCategory::Assassination
    } else {
        BreakingCategory::HeadOfStateDeath
    };
    let (warn_title, warn_body) = if is_assassination {
        (
            format!("Minacce alla sicurezza ai vertici di {target_name}"),
            "Fonti diplomatiche segnalano allarmi per l’incolumità del presidente e misure straordinarie.".to_string(),
        )
    } else {
        (
            format!("Forti tensioni istituzionali in {target_name}"),
            "Indiscrezioni parlano di condizioni critiche ai vertici dello Stato e possibile transizione.".to_string(),
        )
    };
    events.breaking.pending_shock = Some(PendingWorldShock {
        trigger_day: day + delay_days,
        nation_iso: target_iso.clone(),
        kind,
        succeeds,
    });
    drafts.push(NewsDraft {
        day,
        category: "politics",
        severity: "warning",
        title: warn_title,
        body: warn_body,
        nation_iso: target_iso,
    });
    drafts
}

#[allow(clippy::too_many_arguments)]
pub fn resolve_choice(
    player: &str,
    events: &mut EventState,
    nations: &mut [NationEconomy],
    campaign: &mut CampaignState,
    intel: &mut IntelState,
    market: &crate::economy::GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    choice_id: &str,
) -> Result<(), String> {
    let Some(pending) = events.pending.clone() else {
        return Err("Nessuna crisi in attesa di scelta.".into());
    };
    let Some(choice) = catalog_choice(&pending.template_id, choice_id) else {
        return Err("Scelta non valida per questa crisi.".into());
    };
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        events.pending = None;
        return Err("Nazione del giocatore non trovata.".into());
    };
    let before_approval = nations[index].approval_pct;
    let before_cash = nations[index].treasury_b;
    let before_spread = nations[index].spread_bps;
    apply_choice(
        &mut nations[index],
        campaign,
        intel,
        choice,
        campaign.player_government,
    );
    if choice.storm_days > 0 {
        events.solar_storm_days = choice.storm_days;
        nations[index].grid_shock = true;
    }
    refresh_nation(nations, player, market, wars, diplomacy, day);
    let d_app = nations[index].approval_pct - before_approval;
    let d_cash = nations[index].treasury_b - before_cash;
    let d_spread = nations[index].spread_bps - before_spread;
    nations[index].record_major_event(
        day,
        "crisis",
        format!("Crisi «{}» — {}", pending.title, choice.label),
        d_app,
        d_cash,
        0.0,
        d_spread,
    );
    if !pending.template_id.is_empty() {
        // Issue #127: clear matching active alert and start per-template cooldown.
        events
            .alerts
            .retain(|alert| alert.template_id != pending.template_id);
        events
            .last_resolved_day
            .insert(pending.template_id.clone(), day);
        push_recent_id(events, &pending.template_id);
    }
    events.pending = None;
    events.last_event_day = day;
    Ok(())
}

/// Days an alert gives the player to address the underlying condition before
/// the foreshadowed crisis fires.
pub const CRISIS_ALERT_WINDOW_DAYS: u32 = 30;

/// Daily "news with teeth" pass. A high-severity crisis condition raises a
/// news alert with a deadline: if the player does not resolve the condition
/// within `CRISIS_ALERT_WINDOW_DAYS`, the foreshadowed crisis fires through
/// the existing `PendingEvent` machinery. Pure over `player` (no global state)
/// so it is unit-testable. Returns the news drafts to publish.
pub fn update_crisis_alerts(
    events: &mut EventState,
    player: &NationEconomy,
    day: u32,
    player_government: bool,
) -> Vec<NewsDraft> {
    let mut drafts = Vec::new();
    // Never alert or escalate on top of an already-open crisis.
    if events.pending.is_some() {
        return drafts;
    }
    let role = if player_government {
        Role::Government
    } else {
        Role::Opposition
    };
    // Resolve or escalate the single active alert, if any.
    if let Some(alert) = events.alerts.first().cloned() {
        match TEMPLATES
            .iter()
            // An alert raised before a change of government belongs to the old role.
            .find(|template| template.id == alert.template_id && same_role(template.role, role))
        {
            Some(template) => {
                let still_true = template
                    .condition
                    .is_some_and(|condition| condition(player));
                if !still_true {
                    // Condition addressed in time: the alert stands down.
                    events.alerts.remove(0);
                    drafts.push(NewsDraft {
                        day,
                        category: alert_category(template.id),
                        severity: "info",
                        title: format!("Allerta rientrata — {}", (template.title)(player)),
                        body: format!(
                            "I valori sono rientrati e la crisi è evitata: {}.",
                            readings_text(crisis_readings(template.id, player).iter())
                        ),
                        nation_iso: player.iso_num.clone(),
                    });
                    return drafts;
                } else if day >= alert.deadline {
                    if is_on_cooldown(events, template.id, day) {
                        events.alerts.remove(0);
                        return drafts;
                    }
                    // Deadline passed unaddressed: the crisis fires now.
                    events.pending = Some(build_event(template, player));
                    push_recent_id(events, template.id);
                    events.alerts.remove(0);
                    drafts.push(NewsDraft {
                        day,
                        category: alert_category(template.id),
                        severity: "critical",
                        title: format!("Crisi — {}", (template.title)(player)),
                        body: format!(
                            "L’allerta è scaduta e la crisi è scattata: {}. Gestiscila dalla finestra di crisi.",
                            breached_text(&crisis_readings(template.id, player))
                        ),
                        nation_iso: player.iso_num.clone(),
                    });
                }
            }
            // Unknown template or other role's alert: drop it.
            None => {
                events.alerts.remove(0);
            }
        }
    }
    // Raise a new alert when none is active and a fresh crisis condition is true.
    if events.alerts.is_empty() && events.pending.is_none() {
        if let Some(template) = TEMPLATES.iter().find(|template| {
            matches!(template.priority, Priority::Crisis)
                && same_role(template.role, role)
                && template
                    .condition
                    .is_some_and(|condition| condition(player))
                && !events.recent_ids.iter().any(|id| id == template.id)
                && !is_on_cooldown(events, template.id, day)
        }) {
            events.alerts.push(CrisisAlert {
                template_id: template.id.into(),
                since_day: day,
                deadline: day + CRISIS_ALERT_WINDOW_DAYS,
            });
            drafts.push(NewsDraft {
                day,
                category: alert_category(template.id),
                severity: "warning",
                title: format!("Allerta — {}", (template.title)(player)),
                body: alert_text(template.id, player, day, day + CRISIS_ALERT_WINDOW_DAYS),
                nation_iso: player.iso_num.clone(),
            });
        }
    }
    drafts
}

fn push_recent_id(events: &mut EventState, template_id: &str) {
    events.recent_ids.retain(|id| id != template_id);
    events.recent_ids.push(template_id.to_string());
    if events.recent_ids.len() > 12 {
        let drop = events.recent_ids.len() - 12;
        events.recent_ids.drain(0..drop);
    }
}

/// One figure behind a crisis alert, with the limit it is checked against (#195).
struct CrisisReading {
    what: &'static str,
    value: String,
    limit: String,
    breached: bool,
}

/// Figures and limits of every crisis that can raise an alert. The condition of
/// the crisis and the text of the alert both read them here.
fn crisis_readings(template_id: &str, player: &NationEconomy) -> Vec<CrisisReading> {
    let percent = |value: f64| format!("{value:.1}%");
    let index = |value: f64| format!("{value:.1}");
    let points = |value: f64| format!("{value:.0} pb");
    let above = |what, value: f64, limit: f64, show: fn(f64) -> String| CrisisReading {
        what,
        value: show(value),
        limit: format!("massimo {}", show(limit)),
        breached: value > limit,
    };
    let below = |what, value: f64, limit: f64, show: fn(f64) -> String| CrisisReading {
        what,
        value: show(value),
        limit: format!("minimo {}", show(limit)),
        breached: value < limit,
    };
    let coverage = |limit: f64| {
        below(
            "copertura elettrica",
            player.energy_reserve_ratio * 100.0,
            limit,
            percent,
        )
    };
    let balance = |gdp_share: f64| {
        below(
            "saldo mensile",
            player.monthly_balance_b,
            -player.gdp_b * gdp_share,
            format_signed_billions,
        )
    };
    let electricity = |limit: f64| {
        above(
            "indice prezzo elettricità",
            player.electricity_price_idx,
            limit,
            index,
        )
    };
    let unrest = |limit: f64| above("proteste", player.unrest_pct, limit, percent);
    let inflation = |limit: f64| above("inflazione", player.inflation_pct, limit, percent);
    match template_id {
        "gov_blackout_risk" => vec![coverage(97.0)],
        "gov_gas_corridor_shock" => vec![electricity(108.0), coverage(102.0)],
        "gov_summer_drought" => vec![above("siccità", player.drought() * 100.0, 24.0, percent)],
        // Reaching the limit is already a breach.
        "gov_spread_storm" => vec![above(
            "spread",
            player.spread_bps,
            165.0_f64.next_down(),
            points,
        )],
        "gov_excessive_deficit" => vec![
            balance(0.0018),
            below(
                "cassa",
                player.treasury_b,
                (player.gdp_b * 0.005).max(0.05),
                format_billions,
            ),
        ],
        "gov_rating_agency_warning" => vec![
            above("debito/PIL", player.debt_to_gdp_pct, 110.0, percent),
            balance(0.0005),
            below("crescita del PIL", player.gdp_growth_pct, 1.2, percent),
        ],
        "gov_inflation_cart" => vec![inflation(2.8)],
        "gov_general_strike" => vec![
            unrest(36.0),
            below("consenso", player.approval_pct, 45.0, percent),
        ],
        "opp_gov_scandal_leak" => vec![above(
            "consenso del governo",
            player.approval_pct,
            35.0,
            percent,
        )],
        "opp_union_piazza" => vec![unrest(24.0), inflation(2.3), coverage(100.0)],
        "opp_shadow_budget" => vec![
            balance(0.0005),
            above("spread", player.spread_bps, 140.0, points),
        ],
        "opp_energy_crisis_attack" => vec![coverage(101.0), electricity(106.0)],
        _ => Vec::new(),
    }
}

fn crisis_condition(template_id: &str, player: &NationEconomy) -> bool {
    let readings = crisis_readings(template_id, player);
    let any = |readings: &[CrisisReading]| readings.iter().any(|reading| reading.breached);
    match template_id {
        // Only importers feel the corridor.
        "gov_gas_corridor_shock" => player.oil_net_export() < 0.0 && any(&readings),
        // High debt alone is not enough.
        "gov_rating_agency_warning" => readings[0].breached && any(&readings[1..]),
        _ => any(&readings),
    }
}

fn readings_text<'a>(readings: impl Iterator<Item = &'a CrisisReading>) -> String {
    readings
        .map(|reading| format!("{} {} ({})", reading.what, reading.value, reading.limit))
        .collect::<Vec<_>>()
        .join(", ")
}

fn breached_text(readings: &[CrisisReading]) -> String {
    readings_text(readings.iter().filter(|reading| reading.breached))
}

/// What the player can do about it, in the tab of `alert_category`.
fn alert_advice(template_id: &str) -> &'static str {
    match template_id {
        "gov_blackout_risk" => "costruisci centrali o importa elettricità dalla scheda Energia",
        "gov_gas_corridor_shock" => {
            "aumenta la produzione elettrica o firma forniture dalla scheda Energia"
        }
        "gov_summer_drought" => {
            "la siccità passa da sola; intanto copri l’idroelettrico con altre centrali dalla scheda Energia"
        }
        "gov_spread_storm" | "gov_rating_agency_warning" => {
            "riduci deficit e debito con una manovra dalla scheda Economia"
        }
        "gov_excessive_deficit" => {
            "alza le entrate o taglia la spesa con una manovra dalla scheda Economia"
        }
        "gov_inflation_cart" => {
            "abbassa IVA, accise o dazi con una manovra dalla scheda Economia"
        }
        "gov_general_strike" => {
            "aumenta welfare e sicurezza o riduci le tasse con una manovra dalla scheda Economia"
        }
        _ => "prepara fondi e credibilità del partito dalla scheda Politica",
    }
}

/// Current figures, limits, days left and remedy of an alert (#195).
fn alert_text(template_id: &str, player: &NationEconomy, day: u32, deadline: u32) -> String {
    let days = match deadline.saturating_sub(day) {
        1 => "1 giorno".to_string(),
        days => format!("{days} giorni"),
    };
    format!(
        "Fuori soglia: {}. Se non rientra entro {days} ({}) scatta la crisi. Cosa puoi fare: {}.",
        breached_text(&crisis_readings(template_id, player)),
        crate::diplomacy::format_italian_date(deadline),
        alert_advice(template_id)
    )
}

impl CrisisAlert {
    /// Title and live text of the alert, for the panels outside the news.
    pub fn brief(&self, player: &NationEconomy, day: u32) -> Option<(String, String)> {
        let template = TEMPLATES
            .iter()
            .find(|template| template.id == self.template_id)?;
        // The daily pass withdraws it: until then there is nothing to warn about.
        crisis_condition(template.id, player).then(|| {
            (
                (template.title)(player),
                alert_text(template.id, player, day, self.deadline),
            )
        })
    }

    /// Category of its news, which is also the tab where the player can act.
    pub fn category(&self) -> &'static str {
        alert_category(&self.template_id)
    }
}

/// News category for a crisis template id (drives the News tab filter and the
/// tab the alert links to).
fn alert_category(template_id: &str) -> &'static str {
    match template_id {
        "gov_blackout_risk" | "gov_gas_corridor_shock" | "gov_summer_drought" => "energy",
        "gov_spread_storm"
        | "gov_excessive_deficit"
        | "gov_rating_agency_warning"
        | "gov_inflation_cart"
        | "gov_general_strike" => "economy",
        _ => "politics",
    }
}

fn solar_storm(
    events: &EventState,
    player: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) -> Option<PendingEvent> {
    if events.solar_storm_days > 0 || day < 50 || !campaign.player_government {
        return None;
    }
    if day.saturating_sub(events.last_event_day) < EVENT_MIN_INTERVAL_DAYS
        || is_on_cooldown(events, "gov_solar_storm", day)
        || rng() >= 0.08
    {
        return None;
    }
    Some(PendingEvent {
        template_id: "gov_solar_storm".into(),
        title: "Tempesta Solare sulla Rete Elettrica".into(),
        description: "Una tempesta solare disturba satelliti e inverter. Solare ed eolico perdono resa finché la magnetosfera non si calma.".into(),
        opposition: false,
        choices: SOLAR_CHOICES
            .iter()
            .map(|choice| pending_choice_for(choice, player))
            .collect(),
    })
}

fn dynamic_crisis(
    events: &EventState,
    player: &NationEconomy,
    campaign: &CampaignState,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) -> Option<PendingEvent> {
    let days_since = day.saturating_sub(events.last_event_day);
    if days_since < EVENT_MIN_INTERVAL_DAYS {
        return None;
    }
    let role = if campaign.player_government {
        Role::Government
    } else {
        Role::Opposition
    };
    let blocked = |id: &str| {
        is_on_cooldown(events, id, day) || events.alerts.iter().any(|alert| alert.template_id == id)
    };
    let role_templates: Vec<&Template> = TEMPLATES
        .iter()
        .filter(|template| same_role(template.role, role) && !blocked(template.id))
        .collect();
    if role_templates.is_empty() {
        return None;
    }
    let fresh_crises: Vec<&Template> = role_templates
        .iter()
        .copied()
        .filter(|template| {
            matches!(template.priority, Priority::Crisis)
                && !events.recent_ids.iter().any(|id| id == template.id)
                && template.condition.is_none_or(|condition| condition(player))
        })
        .collect();
    if !fresh_crises.is_empty() {
        let crisis_prob = if days_since >= 65 { 0.94 } else { 0.66 };
        if rng() < crisis_prob {
            return Some(build_event(pick(&fresh_crises, rng), player));
        }
    }
    let eligible: Vec<&Template> = role_templates
        .iter()
        .copied()
        .filter(|template| {
            matches!(template.priority, Priority::Dilemma)
                && template.condition.is_none_or(|condition| condition(player))
        })
        .collect();
    let fresh: Vec<&Template> = eligible
        .iter()
        .copied()
        .filter(|template| !events.recent_ids.iter().any(|id| id == template.id))
        .collect();
    let pool = if fresh.is_empty() { &eligible } else { &fresh };
    if !pool.is_empty() {
        let dilemma_prob = if days_since >= 65 { 0.95 } else { 0.52 };
        if rng() < dilemma_prob {
            return Some(build_event(pick(pool, rng), player));
        }
    }
    let fallback: Vec<&Template> = role_templates
        .iter()
        .copied()
        .filter(|template| {
            matches!(template.priority, Priority::Crisis)
                && template.condition.is_none_or(|condition| condition(player))
        })
        .collect();
    if !fallback.is_empty() && days_since >= 85 && rng() < 0.7 {
        return Some(build_event(pick(&fallback, rng), player));
    }
    None
}

fn build_event(template: &Template, player: &NationEconomy) -> PendingEvent {
    PendingEvent {
        template_id: template.id.into(),
        title: (template.title)(player),
        description: (template.description)(player),
        opposition: matches!(template.role, Role::Opposition),
        choices: template
            .choices
            .iter()
            .map(|choice| pending_choice_for(choice, player))
            .collect(),
    }
}

fn pending_choice_for(choice: &Choice, player: &NationEconomy) -> PendingChoice {
    let treasury_delta_b = scale_treasury_b(choice.treasury, player.gdp_b);
    let creates_debt = treasury_delta_b < 0.0 && player.treasury_b + treasury_delta_b < 0.0;
    PendingChoice {
        id: choice.id.into(),
        label: choice.label.into(),
        description: choice.description.into(),
        preview: format_choice_preview(choice, player),
        required_cp: 0.0,
        treasury_delta_b,
        creates_debt,
    }
}

fn catalog_choice(template_id: &str, choice_id: &str) -> Option<&'static Choice> {
    if template_id == "gov_solar_storm" {
        return SOLAR_CHOICES.iter().find(|choice| choice.id == choice_id);
    }
    TEMPLATES
        .iter()
        .find(|template| template.id == template_id)
        .and_then(|template| {
            template
                .choices
                .iter()
                .find(|choice| choice.id == choice_id)
        })
}

fn apply_choice(
    nation: &mut NationEconomy,
    campaign: &mut CampaignState,
    intel: &mut IntelState,
    choice: &Choice,
    player_government: bool,
) {
    let scaled_treasury = scale_treasury_b(choice.treasury, nation.gdp_b);
    if scaled_treasury < 0.0 {
        // Not rounded to 0.01: on a large GDP that step is worth billions, and on a
        // small one the cost itself is a few millions.
        let funding = funding_for(nation, -scaled_treasury);
        nation.treasury_b -= funding.cash_b;
        nation.debt_to_gdp_pct =
            (nation.debt_to_gdp_pct + funding.borrowed_b / nation.gdp_b * 100.0).min(320.0);
    } else {
        nation.move_treasury(scaled_treasury);
    }
    if choice.debt != 0.0 {
        nation.debt_to_gdp_pct = round2(clamp(nation.debt_to_gdp_pct + choice.debt, 0.0, 320.0));
    }
    if choice.growth != 0.0 {
        nation.gdp_growth_pct = round2(clamp(nation.gdp_growth_pct + choice.growth, -9.5, 11.0));
    }
    nation.stability_pct = round2(clamp(nation.stability_pct + choice.stability, 0.0, 100.0));
    nation.inflation_pct = round2(clamp(nation.inflation_pct + choice.inflation, -1.5, 35.0));
    nation.unrest_pct = round2(clamp(nation.unrest_pct + choice.unrest, 0.0, 100.0));
    if choice.energy_gw > 0.0 {
        let scaled_gw = scale_energy_gw(choice.energy_gw, nation.energy_demand_gw());
        if choice.energy_days > 0 {
            nation.add_emergency_power(choice.label, scaled_gw, choice.energy_days);
        } else {
            nation.open_gas_site(scaled_gw);
        }
    }
    let broad = choice.approval * 0.7;
    if choice.approval != 0.0 || !choice.groups.is_empty() {
        for group in &mut nation.social_groups {
            let specific = choice
                .groups
                .iter()
                .find(|(id, _)| *id == group.id)
                .map(|(_, delta)| *delta)
                .unwrap_or(0.0);
            group.approval = round2(clamp(group.approval + broad + specific, 0.0, 100.0));
        }
        nation.approval_pct = weighted_approval(&nation.social_groups);
    }
    if choice.party != 0.0 && nation.parties.len() > 1 {
        for party in &mut nation.parties {
            if party.is_player_party {
                party.support_pct = clamp(party.support_pct + choice.party, 3.0, 64.0);
            } else if choice.party > 0.0 && party.in_coalition != player_government {
                party.support_pct = clamp(party.support_pct - choice.party * 0.45, 3.0, 60.0);
            } else if choice.party < 0.0 && party.in_coalition != player_government {
                party.support_pct = clamp(party.support_pct - choice.party * 0.35, 3.0, 60.0);
            }
        }
        let sum: f64 = nation.parties.iter().map(|party| party.support_pct).sum();
        if sum > 0.0 {
            for party in &mut nation.parties {
                party.support_pct = round2(party.support_pct / sum * 100.0);
            }
        }
    }
    if choice.relations != 0.0 {
        for partner in intel.relation_targets(&nation.iso_num) {
            let linked = nation.partner_isos().iter().any(|iso| iso == &partner)
                || nation
                    .energy_partner_isos()
                    .iter()
                    .any(|iso| iso == &partner);
            if linked {
                intel.shift_one_way(&nation.iso_num, &partner, choice.relations);
            }
        }
    }
    if choice.funds != 0.0 || choice.credibility != 0.0 {
        campaign.funds_m = round2((campaign.funds_m + choice.funds).max(0.0));
        campaign.credibility = round2(clamp(campaign.credibility + choice.credibility, 0.0, 100.0));
    }
    if choice.momentum != 0.0 {
        campaign.momentum = round2(clamp(campaign.momentum + choice.momentum, -20.0, 30.0));
    }
}

fn pick<'a>(items: &'a [&'a Template], rng: &mut impl FnMut() -> f64) -> &'a Template {
    let index =
        ((rng().clamp(0.0, 1.0) * items.len() as f64).floor() as usize).min(items.len() - 1);
    items[index]
}

fn same_role(left: Role, right: Role) -> bool {
    matches!(
        (left, right),
        (Role::Government, Role::Government) | (Role::Opposition, Role::Opposition)
    )
}

fn party_label(player: &NationEconomy) -> String {
    player
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map(|party| {
            if party.name.is_empty() {
                party.id.clone()
            } else {
                party.name.clone()
            }
        })
        .unwrap_or_else(|| "il tuo partito".into())
}

fn weighted_approval(groups: &[crate::economy::SocialGroup]) -> f64 {
    if groups.is_empty() {
        return 50.0;
    }
    let mut weight = 0.0;
    let mut sum = 0.0;
    for group in groups {
        let share = group.share_pct.max(0.1);
        weight += share;
        sum += group.approval * share;
    }
    round2(clamp(sum / weight, 0.0, 100.0))
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

const fn c(
    id: &'static str,
    label: &'static str,
    description: &'static str,
    preview: &'static str,
) -> Choice {
    Choice {
        id,
        label,
        description,
        preview,
        treasury: 0.0,
        political: 0.0,
        approval: 0.0,
        stability: 0.0,
        inflation: 0.0,
        unrest: 0.0,
        energy_gw: 0.0,
        energy_days: 0,
        storm_days: 0,
        party: 0.0,
        momentum: 0.0,
        funds: 0.0,
        credibility: 0.0,
        relations: 0.0,
        debt: 0.0,
        growth: 0.0,
        groups: &[],
    }
}

const SOLAR_CHOICES: [Choice; 2] = [
    Choice {
        storm_days: 4,
        treasury: -6.0,
        stability: 2.0,
        ..c(
            "storm_shield",
            "Proteggi inverter e richiama riserve fossili",
            "Spendi cassa per accorciare il blackout delle rinnovabili.",
            "Cassa -$6B | Tempesta 4 giorni | Stabilità +2",
        )
    },
    Choice {
        storm_days: 10,
        approval: -3.0,
        groups: &[
            (SocialGroupId::Business, -4.0),
            (SocialGroupId::MiddleClass, -2.0),
        ],
        ..c(
            "storm_ride",
            "Lascia che la rete assorba il disturbo",
            "Nessuna spesa immediata, ma solare ed eolico restano deboli più a lungo.",
            "Tempesta 10 giorni | Consenso -3 | Imprese -4",
        )
    },
];

const TEMPLATES: &[Template] = &[
    Template {
        id: "gov_blackout_risk",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_blackout_risk", player)),
        title: |_| "Emergenza Rete Elettrica: Rischio Blackout Programmati".into(),
        description: |player| {
            format!(
                "La domanda elettrica ({:.1} GW) supera la produzione ({:.1} GW). Le industrie energivore minacciano fermi produttivi e le bollette stanno salendo rapidamente.",
                player.energy_demand_gw(),
                player.energy_supply_gw()
            )
        },
        choices: &[
            Choice {
                treasury: -7.0,
                stability: 4.0,
                approval: 3.0,
                energy_gw: 3.0,
                energy_days: 120,
                ..c(
                    "import_emergency",
                    "Acquisto d’emergenza energia e gas all’estero",
                    "Scongiura subito i distacchi pagando un forte sovrapprezzo sui mercati spot.",
                    "Cassa -$7B | Stabilità +4 | Consenso +3 | +3.0 GW per 120 giorni",
                )
            },
            Choice {
                stability: -5.0,
                approval: -5.0,
                growth: -0.25,
                groups: &[
                    (SocialGroupId::Business, -9.0),
                    (SocialGroupId::Workers, -6.0),
                    (SocialGroupId::MiddleClass, -4.0),
                ],
                ..c(
                    "ration_industry",
                    "Razionamento notturno e riduzione consumi pubblici",
                    "Risparmia cassa pubblica ma rallenta le fabbriche e irrita imprese e famiglie.",
                    "Cassa $0 | Imprenditori -9 | Operai -6 | Stabilità -5 | PIL -0.25%",
                )
            },
            Choice {
                treasury: -11.0,
                political: -9.0,
                approval: 6.0,
                stability: 5.0,
                energy_gw: 4.2,
                energy_days: 180,
                ..c(
                    "emergency_fasttrack",
                    "Decreto d’urgenza: turbine mobili + crediti bolletta",
                    "Intervento misto rapido per proteggere le famiglie mentre si potenzia la rete.",
                    "Cassa -$11B | Capitale Politico -9 | Consenso +6 | +4.2 GW per 180 giorni",
                )
            },
        ],
    },
    Template {
        id: "gov_gas_corridor_shock",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_gas_corridor_shock", player)),
        title: |_| "Tensione sui Gasdotti: Prezzo Spot del Gas +28%".into(),
        description: |player| {
            format!(
                "Un guasto tecnico e frizioni geopolitiche lungo una direttrice chiave del gas naturale colpiscono le importazioni di {}. I fornitori chiedono contratti più onerosi per l’inverno.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -6.5,
                inflation: -0.4,
                approval: 4.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 6.0),
                    (SocialGroupId::Workers, 5.0),
                    (SocialGroupId::Retirees, 4.0),
                ],
                ..c(
                    "subsidize_gas_bills",
                    "Scudo temporaneo sulle bollette di famiglie e PMI",
                    "Assorbe lo shock sul bilancio pubblico evitando una fiammata inflattiva.",
                    "Cassa -$6.5B | Inflazione -0.4% | Famiglie +6 | Operai +5",
                )
            },
            Choice {
                treasury: -4.5,
                political: -8.0,
                relations: 4.0,
                energy_gw: 2.0,
                energy_days: 120,
                ..c(
                    "diversify_lng",
                    "Contratti GNL spot con nuovi partner esteri",
                    "Riduce il rischio forniture e rafforza i legami diplomatici, ma costa in cassa e CP.",
                    "Cassa -$4.5B | Capitale Politico -8 | Relazioni +4 | +2.0 GW per 120 giorni",
                )
            },
            Choice {
                inflation: 0.7,
                unrest: 7.0,
                approval: -5.0,
                groups: &[
                    (SocialGroupId::Workers, -7.0),
                    (SocialGroupId::Business, -6.0),
                    (SocialGroupId::Retirees, -5.0),
                ],
                ..c(
                    "pass_through_prices",
                    "Lascia assorbire l’aumento ai mercati",
                    "Protegge i conti pubblici ma scarica il caro energia su bollette e fabbriche.",
                    "Cassa $0 | Inflazione +0.7% | Proteste +7% | Consenso -5",
                )
            },
        ],
    },
    Template {
        id: "gov_summer_drought",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_summer_drought", player)),
        title: |_| "Emergenza Siccità: Bacini Idrici ai Minimi Storici".into(),
        description: |player| {
            format!(
                "Mesi di precipitazioni ridotte stanno svuotando gli invasi di {}: la resa idroelettrica cala e gli agricoltori chiedono indennizzi immediati per i raccolti perduti.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -5.5,
                inflation: -0.3,
                stability: 3.0,
                groups: &[
                    (SocialGroupId::Farmers, 12.0),
                    (SocialGroupId::MiddleClass, 3.0),
                    (SocialGroupId::Greens, 2.0),
                ],
                ..c(
                    "water_emergency_fund",
                    "Stato di calamità e ristori agricoli + dissalatori",
                    "Sostiene filiera agroalimentare e prezzi del cibo a spese del bilancio.",
                    "Cassa -$5.5B | Agricoltori +12 | Inflazione -0.3% | Stabilità +3",
                )
            },
            Choice {
                treasury: -1.2,
                unrest: 6.0,
                inflation: 0.4,
                groups: &[
                    (SocialGroupId::Farmers, -13.0),
                    (SocialGroupId::Business, 3.0),
                ],
                ..c(
                    "water_rationing",
                    "Razionamento idrico prioritario per la rete elettrica",
                    "Salva la produzione idroelettrica ma scatena le proteste delle campagne.",
                    "Cassa -$1.2B | Agricoltori -13 | Proteste +6% | Inflazione +0.4%",
                )
            },
            Choice {
                treasury: -3.5,
                political: -10.0,
                stability: 2.0,
                groups: &[
                    (SocialGroupId::Farmers, 6.0),
                    (SocialGroupId::Greens, 6.0),
                    (SocialGroupId::Youth, 3.0),
                ],
                ..c(
                    "green_irrigation_plan",
                    "Piano infrastrutturale anti-spreco con fondi locali",
                    "Impegna capitale politico e risorse medie per modernizzare gli acquedotti.",
                    "Cassa -$3.5B | Capitale Politico -10 | Agricoltori +6 | Ambientalisti +6",
                )
            },
        ],
    },
    Template {
        id: "gov_nimby_energy_site",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Comitati Locali bloccano un Nuovo Polo Energetico".into(),
        description: |player| {
            format!(
                "Sindaci e comitati territoriali di {} si oppongono alla localizzazione di nuove linee elettriche e impianti di generazione, bloccando i cantieri con ricorsi e presidi.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -4.0,
                energy_gw: 2.2,
                stability: 3.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 4.0),
                    (SocialGroupId::Farmers, 4.0),
                    (SocialGroupId::Business, 4.0),
                ],
                ..c(
                    "compensate_municipalities",
                    "Compensazioni economiche e sconti bolletta ai Comuni",
                    "Il consenso locale sblocca il cantiere di una nuova centrale a gas.",
                    "Cassa -$4.0B | Centrale a gas da 2.2 GW | Stabilità +3 | Ceto Medio +4",
                )
            },
            Choice {
                political: -12.0,
                energy_gw: 2.2,
                unrest: 7.0,
                stability: -3.0,
                groups: &[
                    (SocialGroupId::Greens, -8.0),
                    (SocialGroupId::Farmers, -6.0),
                    (SocialGroupId::Business, 6.0),
                ],
                ..c(
                    "override_decree",
                    "Commissariamento statale per interesse strategico",
                    "Apre il cantiere della nuova centrale a gas con la forza della legge: impopolare.",
                    "Capitale Politico -12 | Centrale a gas da 2.2 GW | Proteste +7% | Ambientalisti -8",
                )
            },
            Choice {
                unrest: -4.0,
                groups: &[
                    (SocialGroupId::Greens, 6.0),
                    (SocialGroupId::Business, -6.0),
                    (SocialGroupId::Workers, -3.0),
                ],
                ..c(
                    "suspend_project",
                    "Sospendi l’opera e apri un dibattito pubblico di un anno",
                    "Calma le piazze locali ma lascia la rete senza nuova potenza.",
                    "Cassa $0 | Proteste -4% | Ambientalisti +6 | Imprenditori -6",
                )
            },
        ],
    },
    Template {
        id: "gov_spread_storm",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_spread_storm", player)),
        title: |player| {
            format!(
                "Tempesta sui Mercati: Lo Spread tocca {} punti",
                js_round(player.spread_bps) as i64
            )
        },
        description: |player| {
            format!(
                "Gli investitori chiedono rendimenti più alti sul debito pubblico ({:.1}% del PIL, saldo {:.1}B/mese). Le aste dei titoli di Stato diventano più costose.",
                player.debt_to_gdp_pct, player.monthly_balance_b
            )
        },
        choices: &[
            Choice {
                treasury: 8.0,
                debt: -1.2,
                stability: -4.0,
                approval: -4.0,
                groups: &[
                    (SocialGroupId::Business, 6.0),
                    (SocialGroupId::Workers, -8.0),
                    (SocialGroupId::Retirees, -7.0),
                ],
                ..c(
                    "fiscal_reassurance",
                    "Manovra correttiva e tagli lineari ai ministeri",
                    "Invia un segnale netto di disciplina fiscale per calmare le agenzie di rating.",
                    "Cassa +$8B | Debito -1.2% | Imprenditori +6 | Operai -8 | Stabilità -4",
                )
            },
            Choice {
                treasury: 5.0,
                debt: 0.8,
                political: -10.0,
                stability: 2.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 4.0),
                    (SocialGroupId::Retirees, 3.0),
                ],
                ..c(
                    "patriot_bonds",
                    "Emissione straordinaria di Titoli Retail per i cittadini",
                    "Colloca debito presso i risparmiatori nazionali offrendo premi fedeltà.",
                    "Cassa +$5B | Debito +0.8% | Capitale Politico -10 | Ceto Medio +4",
                )
            },
            Choice {
                inflation: 0.5,
                debt: 1.0,
                groups: &[
                    (SocialGroupId::Workers, 5.0),
                    (SocialGroupId::Business, -10.0),
                ],
                ..c(
                    "hold_firm",
                    "Difendi la spesa sociale sfidando i mercati",
                    "Rifiuta l’austerità ma accetta nuove tensioni su rendimenti e prezzi.",
                    "Operai +5 | Imprenditori -10 | Inflazione +0.5% | Debito +1.0%",
                )
            },
        ],
    },
    Template {
        id: "gov_excessive_deficit",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_excessive_deficit", player)),
        title: |player| {
            let readings = crisis_readings("gov_excessive_deficit", player);
            if !readings[0].breached {
                // Only the treasury is short: the balance may even be positive (#195).
                "Allarme Cassa: Riserve dello Stato sotto il Minimo".into()
            } else if player.in_eu() {
                "Procedura per Deficit Eccessivo: Ultimatum di Bruxelles".into()
            } else {
                "Allarme Fondo Monetario: Deficit Strutturale Fuori Controllo".into()
            }
        },
        description: |player| {
            format!(
                "I creditori internazionali richiamano lo Stato per {}. Chiedono un piano credibile di rientro sul debito.",
                breached_text(&crisis_readings("gov_excessive_deficit", player))
            )
        },
        choices: &[
            Choice {
                treasury: 9.5,
                relations: 5.0,
                approval: -6.0,
                unrest: 6.0,
                groups: &[
                    (SocialGroupId::Workers, -6.0),
                    (SocialGroupId::MiddleClass, -5.0),
                    (SocialGroupId::Business, 5.0),
                ],
                ..c(
                    "accept_fiscal_pact",
                    "Accetta il piano di rientro e taglia bonus non essenziali",
                    "Recupera liquidità e fiducia estera al prezzo di impopolarità interna.",
                    "Cassa +$9.5B | Relazioni +5 | Consenso -6 | Proteste +6%",
                )
            },
            Choice {
                political: -14.0,
                treasury: 4.0,
                stability: 2.0,
                relations: 2.0,
                ..c(
                    "negotiate_flexibility",
                    "Negozia flessibilità in cambio di riforme digitali",
                    "Usa peso diplomatico e capitale politico per diluire il rientro.",
                    "Capitale Politico -14 | Cassa +$4B | Stabilità +2 | Relazioni +2",
                )
            },
            Choice {
                relations: -8.0,
                debt: 1.4,
                inflation: 0.4,
                approval: 3.0,
                groups: &[
                    (SocialGroupId::Farmers, 5.0),
                    (SocialGroupId::Workers, 3.0),
                    (SocialGroupId::Business, -9.0),
                ],
                ..c(
                    "reject_ultimatum",
                    "Respingi l’ingerenza esterna sui conti sovrani",
                    "Raccoglie applausi sovranisti ma fa crescere sfiducia dei mercati e attriti esteri.",
                    "Relazioni -8 | Debito +1.4% | Inflazione +0.4% | Consenso +3",
                )
            },
        ],
    },
    Template {
        id: "gov_rating_agency_warning",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_rating_agency_warning", player)),
        title: |_| "Agenzie di Rating: Outlook Negativo sul Debito Sovrano".into(),
        description: |player| {
            format!(
                "Due grandi agenzie internazionali minacciano di declassare i titoli di Stato di {} se non arriveranno segnali su crescita ({:.1}%) e sostenibilità del debito ({:.0}%).",
                player.name, player.gdp_growth_pct, player.debt_to_gdp_pct
            )
        },
        choices: &[
            Choice {
                treasury: 7.5,
                debt: -1.5,
                groups: &[
                    (SocialGroupId::Business, 7.0),
                    (SocialGroupId::Workers, -8.0),
                    (SocialGroupId::Retirees, -4.0),
                ],
                ..c(
                    "privatization_tranche",
                    "Cedi quote di minoranza in partecipate pubbliche",
                    "Incassa subito risorse per ridurre il debito, irritando sindacati e sinistra.",
                    "Cassa +$7.5B | Debito -1.5% | Imprenditori +7 | Operai -8",
                )
            },
            Choice {
                treasury: -4.5,
                growth: 0.35,
                groups: &[
                    (SocialGroupId::Business, 6.0),
                    (SocialGroupId::Youth, 5.0),
                ],
                ..c(
                    "growth_package",
                    "Presenta un piano industriale pro-investimenti",
                    "Scommette sulla crescita del PIL spendendo cassa nel breve periodo.",
                    "Cassa -$4.5B | PIL +0.35% | Imprenditori +6 | Giovani +5",
                )
            },
            Choice {
                debt: 0.9,
                growth: -0.2,
                stability: -2.0,
                groups: &[(SocialGroupId::Business, -7.0)],
                ..c(
                    "ignore_agencies",
                    "Minimizza il report e conferma la linea attuale",
                    "Evita scossoni in Parlamento ma lascia salire la diffidenza degli investitori.",
                    "Debito +0.9% | PIL -0.2% | Imprenditori -7 | Stabilità -2",
                )
            },
        ],
    },
    Template {
        id: "gov_inflation_cart",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_inflation_cart", player)),
        title: |_| "Caro-Spesa: Fiammata sui Beni Alimentari e Carburanti".into(),
        description: |player| {
            format!(
                "L’inflazione al {:.1}% colpisce il carrello della spesa e i pendolari. Le associazioni dei consumatori chiedono un intervento immediato sui margini della grande distribuzione.",
                player.inflation_pct
            )
        },
        choices: &[
            Choice {
                treasury: -5.5,
                inflation: -0.6,
                approval: 5.0,
                unrest: -6.0,
                groups: &[
                    (SocialGroupId::Workers, 7.0),
                    (SocialGroupId::Retirees, 7.0),
                    (SocialGroupId::MiddleClass, 5.0),
                ],
                ..c(
                    "anti_inflation_basket",
                    "Patto paniere calmierato + carta spesa famiglie",
                    "Raffredda i prezzi e aiuta redditi medio-bassi a costo di bilancio.",
                    "Cassa -$5.5B | Inflazione -0.6% | Consenso +5 | Proteste -6%",
                )
            },
            Choice {
                political: -9.0,
                inflation: -0.3,
                groups: &[
                    (SocialGroupId::Business, -7.0),
                    (SocialGroupId::MiddleClass, 4.0),
                    (SocialGroupId::Workers, 4.0),
                ],
                ..c(
                    "antitrust_crackdown",
                    "Ispezioni Antitrust su filiere e grande distribuzione",
                    "Poca spesa ma scontro frontale con imprese e associazioni di categoria.",
                    "Capitale Politico -9 | Inflazione -0.3% | Imprenditori -7 | Famiglie +4",
                )
            },
            Choice {
                inflation: 0.4,
                unrest: 6.0,
                groups: &[
                    (SocialGroupId::Workers, -7.0),
                    (SocialGroupId::Retirees, -6.0),
                    (SocialGroupId::Business, 4.0),
                ],
                ..c(
                    "no_price_controls",
                    "Nessun controllo prezzi per non distorcere il mercato",
                    "Mantiene la cassa intatta ma lascia il carovita erodere la fiducia.",
                    "Inflazione +0.4% | Proteste +6% | Operai -7 | Pensionati -6",
                )
            },
        ],
    },
    Template {
        id: "gov_tech_ai_consortium",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Consorzio Industriale propone un Mega-Polo AI & Robotica".into(),
        description: |player| {
            format!(
                "Un consorzio internazionale vuole aprire un centro di calcolo e ricerca industriale in {}, ma chiede incentivi fiscali importanti ed energia stabile dedicata.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -6.5,
                growth: 0.35,
                stability: 2.0,
                approval: 4.0,
                groups: &[
                    (SocialGroupId::Youth, 8.0),
                    (SocialGroupId::Business, 8.0),
                    (SocialGroupId::MiddleClass, 3.0),
                ],
                ..c(
                    "co_invest",
                    "Co-finanzia il Polo Tecnologico",
                    "Spinge innovazione, occupazione qualificata e crescita del PIL a costo immediato.",
                    "Cassa -$6.5B | PIL +0.35% | Giovani +8 | Imprenditori +8",
                )
            },
            Choice {
                treasury: -3.5,
                political: -7.0,
                growth: 0.15,
                groups: &[
                    (SocialGroupId::Greens, 9.0),
                    (SocialGroupId::Youth, 5.0),
                    (SocialGroupId::Business, 2.0),
                ],
                ..c(
                    "strict_green",
                    "Approva solo con vincolo 100% rinnovabili e fondi UE",
                    "Investimento più contenuto e alto consenso ambientale, ma attriti burocratici.",
                    "Cassa -$3.5B | Capitale Politico -7 | Ambientalisti +9 | Giovani +5",
                )
            },
            Choice {
                groups: &[
                    (SocialGroupId::Business, -6.0),
                    (SocialGroupId::Youth, -4.0),
                ],
                ..c(
                    "decline",
                    "Declina per proteggere bilancio e rete elettrica attuale",
                    "Evita uscite di cassa e sovraccarichi sulla rete, ma delude il mondo produttivo.",
                    "Nessun costo | Imprenditori -6 | Giovani -4",
                )
            },
        ],
    },
    Template {
        id: "gov_credit_crunch",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Stretta sul Credito alle PMI: Banche in Difensiva".into(),
        description: |player| {
            let group = if player.iso_num == "380" {
                "Confartigianato e distretti industriali"
            } else {
                "Le associazioni d’impresa e i distretti industriali"
            };
            format!(
                "I tassi elevati spingono gli istituti bancari di {} a tagliare i prestiti a piccole e medie imprese. {group} lanciano l’allarme liquidità.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -5.0,
                growth: 0.25,
                groups: &[
                    (SocialGroupId::Business, 9.0),
                    (SocialGroupId::Workers, 4.0),
                    (SocialGroupId::MiddleClass, 3.0),
                ],
                ..c(
                    "state_guarantee_fund",
                    "Rifinanziamento del Fondo Centrale di Garanzia PMI",
                    "Sblocca credito e salva posti di lavoro impegnando risorse statali.",
                    "Cassa -$5.0B | PIL +0.25% | Imprenditori +9 | Operai +4",
                )
            },
            Choice {
                treasury: 6.0,
                stability: -2.0,
                groups: &[
                    (SocialGroupId::Business, -10.0),
                    (SocialGroupId::Workers, 7.0),
                    (SocialGroupId::MiddleClass, 4.0),
                ],
                ..c(
                    "bank_windfall_tax",
                    "Contributo straordinario sugli extraprofitti bancari",
                    "Porta entrate in cassa e piace ai lavoratori, ma gela i mercati finanziari.",
                    "Cassa +$6.0B | Imprenditori -10 | Operai +7 | Stabilità -2",
                )
            },
            Choice {
                growth: -0.3,
                groups: &[
                    (SocialGroupId::Business, -6.0),
                    (SocialGroupId::MiddleClass, -3.0),
                ],
                ..c(
                    "prudential_wait",
                    "Lascia la vigilanza alle autorità bancarie",
                    "Preserva i conti ma frena gli investimenti nei distretti produttivi.",
                    "PIL -0.3% | Imprenditori -6 | Ceto Medio -3",
                )
            },
        ],
    },
    Template {
        id: "gov_coalition_revolt",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Fronda nella Maggioranza: Alleati chiedono un Rimpasto".into(),
        description: |player| {
            format!(
                "Un partito alleato della coalizione di {} minaccia di non votare i prossimi decreti se non ottiene nuove risorse per i propri territori e maggiore peso nelle scelte del Governo.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -5.5,
                stability: 6.0,
                political: 6.0,
                groups: &[(SocialGroupId::MiddleClass, -3.0)],
                ..c(
                    "grant_territorial_funds",
                    "Concedi un fondo investimenti ai collegi degli alleati",
                    "Ricuce subito la maggioranza pagando un conto salato in bilancio.",
                    "Cassa -$5.5B | Stabilità +6 | Capitale Politico +6 | Ceto Medio -3",
                )
            },
            Choice {
                political: -12.0,
                stability: -5.0,
                party: 2.0,
                credibility: 4.0,
                ..c(
                    "tough_line_parliament",
                    "Imponi la linea del Premier senza cedere a ricatti",
                    "Preserva il bilancio e la credibilità, ma apre tensioni in Parlamento.",
                    "Capitale Politico -12 | Stabilità -5 | Tuo Partito +2.0%",
                )
            },
            Choice {
                political: -8.0,
                treasury: -2.0,
                stability: 3.0,
                ..c(
                    "negotiate_pact",
                    "Vertice di maggioranza con cronoprogramma condiviso",
                    "Mediazione politica faticosa ma equilibrata.",
                    "Capitale Politico -8 | Cassa -$2.0B | Stabilità +3",
                )
            },
        ],
    },
    Template {
        id: "gov_budget_obstruction",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Ostruzionismo in Aula: 3.000 Emendamenti sulla Manovra".into(),
        description: |_| {
            "Le opposizioni hanno depositato migliaia di emendamenti per rallentare l’approvazione dei provvedimenti economici. I mercati osservano se la maggioranza reggerà la prova d’Aula.".into()
        },
        choices: &[
            Choice {
                political: -10.0,
                stability: 3.0,
                unrest: 5.0,
                groups: &[
                    (SocialGroupId::Youth, -4.0),
                    (SocialGroupId::Workers, -3.0),
                    (SocialGroupId::Business, 4.0),
                ],
                ..c(
                    "confidence_vote",
                    "Poni la questione di fiducia per blindare il testo",
                    "Approva il provvedimento in 48 ore ma irrigidisce il clima politico e sociale.",
                    "Capitale Politico -10 | Stabilità +3 | Proteste +5% | Giovani -4",
                )
            },
            Choice {
                treasury: -3.5,
                stability: 5.0,
                approval: 3.0,
                unrest: -4.0,
                ..c(
                    "bipartisan_amendments",
                    "Accogli due emendamenti sociali dell’opposizione",
                    "Distende il Parlamento ma riduce il margine di cassa previsto.",
                    "Cassa -$3.5B | Stabilità +5 | Consenso +3 | Proteste -4%",
                )
            },
            Choice {
                political: -14.0,
                credibility: 4.0,
                stability: -2.0,
                ..c(
                    "marathon_debate",
                    "Affronta la maratona parlamentare voto per voto",
                    "Rispetta le prerogative dell’Aula ma consuma settimane di agenda politica.",
                    "Capitale Politico -14 | Credibilità +4 | Stabilità -2",
                )
            },
        ],
    },
    Template {
        id: "gov_procurement_inquiry",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Inchiesta della Magistratura su Grandi Appalti Pubblici".into(),
        description: |player| {
            format!(
                "Un’indagine giudiziaria su presunte tangenti nelle infrastrutture di {} travolge dirigenti di nomina pubblica e domina le prime pagine nazionali.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -2.5,
                growth: -0.15,
                credibility: 8.0,
                stability: 3.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 5.0),
                    (SocialGroupId::Youth, 6.0),
                ],
                ..c(
                    "full_transparency",
                    "Rimuovi i dirigenti e commissaria gli appalti subito",
                    "Mossa trasparente che rallenta i cantieri ma salva credibilità e consenso.",
                    "Cassa -$2.5B | PIL -0.15% | Credibilità +8 | Ceto Medio +5",
                )
            },
            Choice {
                approval: -6.0,
                credibility: -9.0,
                unrest: 6.0,
                party: -2.2,
                stability: -4.0,
                ..c(
                    "shield_officials",
                    "Difendi l’operato dell’amministrazione fino a sentenza",
                    "Evita lo stop ai cantieri ma scatena l’offensiva mediatica dell’opposizione.",
                    "Consenso -6 | Credibilità -9 | Proteste +6% | Tuo Partito -2.2%",
                )
            },
            Choice {
                political: -13.0,
                treasury: -1.5,
                stability: 4.0,
                groups: &[
                    (SocialGroupId::Youth, 5.0),
                    (SocialGroupId::MiddleClass, 4.0),
                ],
                ..c(
                    "anticorruption_decree",
                    "Vara una task force digitale sugli appalti",
                    "Risposta istituzionale forte che costa capitale politico ma rafforza lo Stato.",
                    "Capitale Politico -13 | Cassa -$1.5B | Stabilità +4 | Giovani +5",
                )
            },
        ],
    },
    Template {
        id: "gov_regional_autonomy",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Braccio di Ferro con i Governatori Regionali sulla Sanità".into(),
        description: |player| {
            format!(
                "I presidenti delle regioni di {} denunciano tagli ai trasferimenti per ospedali e trasporti locali, minacciando di bloccare l’intesa in Conferenza Stato-Regioni.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -5.0,
                stability: 5.0,
                approval: 3.0,
                groups: &[
                    (SocialGroupId::Retirees, 6.0),
                    (SocialGroupId::MiddleClass, 5.0),
                    (SocialGroupId::Workers, 4.0),
                ],
                ..c(
                    "extra_regional_transfer",
                    "Trasferimento straordinario per sanità e trasporti locali",
                    "Chiude lo scontro istituzionale e migliora il clima tra famiglie e pensionati.",
                    "Cassa -$5.0B | Stabilità +5 | Pensionati +6 | Famiglie +5",
                )
            },
            Choice {
                treasury: 2.0,
                stability: -2.0,
                groups: &[
                    (SocialGroupId::Business, 6.0),
                    (SocialGroupId::Workers, -6.0),
                    (SocialGroupId::Retirees, -4.0),
                ],
                ..c(
                    "fiscal_autonomy_deal",
                    "Concedi più autonomia fiscale in cambio di tetti di spesa",
                    "Apprezzato dalle regioni più ricche e dalle imprese, contestato al Sud e dai sindacati.",
                    "Cassa +$2.0B | Imprenditori +6 | Operai -6 | Stabilità -2",
                )
            },
            Choice {
                treasury: 3.0,
                political: -10.0,
                unrest: 5.0,
                stability: -3.0,
                ..c(
                    "central_audit",
                    "Imponi commissariamenti sulle regioni in disavanzo",
                    "Linea dura che risparmia fondi ma alimenta conflitti locali.",
                    "Cassa +$3.0B | Capitale Politico -10 | Proteste +5% | Stabilità -3",
                )
            },
        ],
    },
    Template {
        id: "gov_court_ruling",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Sentenza della Corte Costituzionale: Bocciata una Norma Fiscale".into(),
        description: |_| {
            "L’Alta Corte dichiara incostituzionale un prelievo straordinario della precedente legge di bilancio, imponendo rimborsi o una copertura finanziaria alternativa entro 30 giorni.".into()
        },
        choices: &[
            Choice {
                treasury: -5.5,
                stability: 4.0,
                credibility: 5.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 5.0),
                    (SocialGroupId::Business, 5.0),
                ],
                ..c(
                    "immediate_refund",
                    "Rispetta subito la sentenza con rimborsi in cassa",
                    "Colpo diretto ai conti pubblici, ma massima correttezza istituzionale.",
                    "Cassa -$5.5B | Stabilità +4 | Ceto Medio +5 | Credibilità +5",
                )
            },
            Choice {
                treasury: -2.0,
                political: -11.0,
                stability: 1.0,
                ..c(
                    "phased_tax_credit",
                    "Spalma i rimborsi in 4 anni tramite crediti d’imposta",
                    "Limita l’impatto immediato ma richiede un decreto complesso in Aula.",
                    "Cassa -$2.0B | Capitale Politico -11 | Stabilità +1",
                )
            },
            Choice {
                treasury: 1.0,
                stability: -3.0,
                groups: &[
                    (SocialGroupId::Business, -10.0),
                    (SocialGroupId::Workers, 5.0),
                    (SocialGroupId::MiddleClass, -2.0),
                ],
                ..c(
                    "new_substitute_levy",
                    "Introduci un contributo sostitutivo su grandi patrimoni",
                    "Copre il buco senza toccare la cassa, ma infiamma imprese e mercati.",
                    "Cassa +$1.0B | Imprenditori -10 | Operai +5 | Stabilità -3",
                )
            },
        ],
    },
    Template {
        id: "gov_general_strike",
        role: Role::Government,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("gov_general_strike", player)),
        title: |_| "Sciopero Generale: Piazze piene contro il Governo".into(),
        description: |_| {
            "I sindacati e diverse categorie sociali hanno bloccato trasporti, porti e scuole chiedendo misure immediate sul potere d’acquisto, salari e servizi pubblici.".into()
        },
        choices: &[
            Choice {
                treasury: -8.0,
                unrest: -16.0,
                approval: 7.0,
                stability: 5.0,
                groups: &[
                    (SocialGroupId::Workers, 10.0),
                    (SocialGroupId::MiddleClass, 6.0),
                    (SocialGroupId::Youth, 5.0),
                ],
                ..c(
                    "negotiate_table",
                    "Apri tavolo di trattativa con bonus famiglie e salari",
                    "Concede un pacchetto sociale immediato per disinnescare la protesta.",
                    "Cassa -$8.0B | Proteste -16% | Consenso +7 | Stabilità +5",
                )
            },
            Choice {
                unrest: -4.0,
                stability: -5.0,
                groups: &[
                    (SocialGroupId::Workers, -12.0),
                    (SocialGroupId::Youth, -8.0),
                    (SocialGroupId::Business, 6.0),
                ],
                ..c(
                    "precettazione",
                    "Precettazione e ordine pubblico nei servizi essenziali",
                    "Riduce i disagi immediati ma polarizza il Paese e infiamma l’opposizione.",
                    "Cassa $0 | Proteste -4% | Operai -12 | Imprenditori +6 | Stabilità -5",
                )
            },
            Choice {
                treasury: -3.5,
                political: -16.0,
                unrest: -11.0,
                stability: 4.0,
                approval: 3.0,
                ..c(
                    "parliament_dialogue",
                    "Patto nazionale in Parlamento con le parti sociali",
                    "Usa capitale politico per mediare un compromesso sostenibile a costo contenuto.",
                    "Capitale Politico -16 | Cassa -$3.5B | Proteste -11% | Stabilità +4",
                )
            },
        ],
    },
    Template {
        id: "gov_ports_blockade",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Blocco di Porti e Autostrade: Autotrasportatori in Rivolta".into(),
        description: |player| {
            format!(
                "Carburanti cari e pedaggi scatenano il blocco dei tir e dei principali scali merci di {}. I supermercati e le fabbriche segnalano ritardi nelle consegne.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -4.5,
                unrest: -10.0,
                stability: 3.0,
                groups: &[
                    (SocialGroupId::Farmers, 7.0),
                    (SocialGroupId::Business, 5.0),
                    (SocialGroupId::Workers, 4.0),
                    (SocialGroupId::Greens, -5.0),
                ],
                ..c(
                    "fuel_rebate",
                    "Taglio temporaneo accise gasolio per la logistica",
                    "Sblocca subito merci e rifornimenti con impatto sul bilancio statale.",
                    "Cassa -$4.5B | Proteste -10% | Agricoltori +7 | Ambientalisti -5",
                )
            },
            Choice {
                unrest: 6.0,
                stability: -4.0,
                groups: &[
                    (SocialGroupId::Farmers, -9.0),
                    (SocialGroupId::Workers, -6.0),
                    (SocialGroupId::Business, 3.0),
                ],
                ..c(
                    "police_clear_highways",
                    "Sgombero forzato dei blocchi stradali",
                    "Riapre gli snodi logistici ma genera forte risentimento sociale.",
                    "Proteste +6% | Stabilità -4 | Agricoltori -9 | Operai -6",
                )
            },
            Choice {
                treasury: -2.5,
                political: -9.0,
                unrest: -5.0,
                groups: &[
                    (SocialGroupId::Greens, 5.0),
                    (SocialGroupId::Business, 2.0),
                    (SocialGroupId::Farmers, 2.0),
                ],
                ..c(
                    "rail_freight_incentive",
                    "Tavolo logistico con incentivi al trasporto ferroviario",
                    "Compromesso moderato che richiede capitale politico e fondi mirati.",
                    "Cassa -$2.5B | Capitale Politico -9 | Proteste -5% | Ambientalisti +5",
                )
            },
        ],
    },
    Template {
        id: "gov_healthcare_overload",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Sovraccarico nei Pronto Soccorso e Fuga dei Medici".into(),
        description: |_| {
            "Un’ondata influenzale severa e la carenza di personale mettono sotto pressione gli ospedali nazionali, allungando le liste d’attesa e scatenando il dibattito sui media.".into()
        },
        choices: &[
            Choice {
                treasury: -5.0,
                stability: 4.0,
                approval: 4.0,
                groups: &[
                    (SocialGroupId::Retirees, 9.0),
                    (SocialGroupId::MiddleClass, 6.0),
                    (SocialGroupId::Workers, 5.0),
                ],
                ..c(
                    "fund_hospitals",
                    "Stanzia fondi straordinari per turni e assunzioni",
                    "Risolve rapidamente la crisi sanitaria rafforzando la fiducia pubblica.",
                    "Cassa -$5.0B | Pensionati +9 | Famiglie +6 | Stabilità +4",
                )
            },
            Choice {
                treasury: -2.5,
                groups: &[
                    (SocialGroupId::Business, 5.0),
                    (SocialGroupId::Retirees, 3.0),
                    (SocialGroupId::Workers, -6.0),
                ],
                ..c(
                    "private_vouchers",
                    "Convenzioni temporanee con cliniche private",
                    "Spesa più contenuta, gradita alle imprese ma criticata dai sindacati.",
                    "Cassa -$2.5B | Imprenditori +5 | Operai -6 | Pensionati +3",
                )
            },
            Choice {
                unrest: 7.0,
                approval: -4.0,
                groups: &[
                    (SocialGroupId::Retirees, -8.0),
                    (SocialGroupId::MiddleClass, -6.0),
                    (SocialGroupId::Workers, -4.0),
                ],
                ..c(
                    "reorganize_shifts",
                    "Riorganizzazione interna senza fondi extra",
                    "Non grava sul bilancio ma lascia esplodere le proteste dei camici bianchi.",
                    "Cassa $0 | Pensionati -8 | Famiglie -6 | Proteste +7%",
                )
            },
        ],
    },
    Template {
        id: "gov_youth_housing",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Tende davanti alle Università: Rivolta contro il Caro-Affitti".into(),
        description: |player| {
            format!(
                "Studenti e giovani lavoratori occupano le piazze delle grandi città di {} denunciando affitti insostenibili e fuga di cervelli verso l’estero.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -4.0,
                unrest: -6.0,
                groups: &[
                    (SocialGroupId::Youth, 12.0),
                    (SocialGroupId::MiddleClass, 5.0),
                ],
                ..c(
                    "student_housing_fund",
                    "Fondo nazionale studentati e bonus affitto under-35",
                    "Investimento mirato molto apprezzato dai giovani e dalle famiglie.",
                    "Cassa -$4.0B | Giovani +12 | Famiglie +5 | Proteste -6%",
                )
            },
            Choice {
                political: -8.0,
                groups: &[
                    (SocialGroupId::Youth, 8.0),
                    (SocialGroupId::Business, -7.0),
                    (SocialGroupId::MiddleClass, -3.0),
                ],
                ..c(
                    "short_rent_cap",
                    "Stretta sugli affitti brevi turistici nei centri storici",
                    "Poca spesa pubblica ma forte protesta di proprietari e settore turistico.",
                    "Capitale Politico -8 | Giovani +8 | Imprenditori -7 | Ceto Medio -3",
                )
            },
            Choice {
                unrest: 5.0,
                growth: -0.1,
                groups: &[
                    (SocialGroupId::Business, 5.0),
                    (SocialGroupId::Youth, -10.0),
                ],
                ..c(
                    "free_market_housing",
                    "Difendi la piena libertà del mercato immobiliare",
                    "Apprezzato dai proprietari ma alimenta protesta giovanile ed emigrazione.",
                    "Imprenditori +5 | Giovani -10 | Proteste +5% | PIL -0.1%",
                )
            },
        ],
    },
    Template {
        id: "gov_pension_clash",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Piazze dei Pensionati chiedono la Rivalutazione Integrale".into(),
        description: |_| {
            "Le federazioni dei pensionati chiedono l’adeguamento completo degli assegni all’inflazione. La Ragioneria dello Stato avverte che la misura peserebbe sui conti pubblici.".into()
        },
        choices: &[
            Choice {
                treasury: -6.5,
                debt: 0.6,
                approval: 4.0,
                groups: &[
                    (SocialGroupId::Retirees, 12.0),
                    (SocialGroupId::Workers, 3.0),
                    (SocialGroupId::Youth, -4.0),
                ],
                ..c(
                    "full_indexation",
                    "Concedi la rivalutazione piena delle pensioni",
                    "Grande popolarità tra gli anziani ma duro colpo alla cassa pubblica.",
                    "Cassa -$6.5B | Pensionati +12 | Consenso +4 | Debito +0.6%",
                )
            },
            Choice {
                treasury: -2.8,
                political: -6.0,
                groups: &[
                    (SocialGroupId::Retirees, 5.0),
                    (SocialGroupId::Workers, 2.0),
                ],
                ..c(
                    "low_pensions_only",
                    "Rivaluta al 100% solo le pensioni minime",
                    "Compromesso sostenibile che protegge le fasce fragili limitando la spesa.",
                    "Cassa -$2.8B | Pensionati +5 | Capitale Politico -6",
                )
            },
            Choice {
                treasury: 1.5,
                unrest: 6.0,
                groups: &[
                    (SocialGroupId::Retirees, -11.0),
                    (SocialGroupId::Business, 4.0),
                ],
                ..c(
                    "freeze_indexation",
                    "Conferma il tetto di spesa per proteggere il bilancio",
                    "Mantiene la disciplina fiscale ma crolla il consenso della terza età.",
                    "Cassa +$1.5B | Pensionati -11 | Proteste +6% | Imprenditori +4",
                )
            },
        ],
    },
    Template {
        id: "gov_maritime_tension",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Tensione sulle Rotte Marittime: Noli e Idrocarburi in Rialzo".into(),
        description: |_| {
            "Nuove tensioni geopolitiche lungo gli stretti marittimi fanno impennare i costi assicurativi delle navi cargo e i prezzi internazionali di gas e petrolio.".into()
        },
        choices: &[
            Choice {
                treasury: -5.5,
                inflation: -0.5,
                approval: 4.0,
                groups: &[
                    (SocialGroupId::Farmers, 6.0),
                    (SocialGroupId::Workers, 5.0),
                    (SocialGroupId::MiddleClass, 4.0),
                ],
                ..c(
                    "release_reserves",
                    "Rilascia scorte strategiche e taglia accise temporanee",
                    "Attutisce l’impatto su trasporti e inflazione a carico del bilancio.",
                    "Cassa -$5.5B | Inflazione -0.5% | Consenso +4 | Agricoltori +6",
                )
            },
            Choice {
                treasury: -3.0,
                relations: 6.0,
                stability: 2.0,
                groups: &[
                    (SocialGroupId::Business, 4.0),
                    (SocialGroupId::Greens, -3.0),
                ],
                ..c(
                    "naval_escort_mission",
                    "Partecipa alla missione navale internazionale di scorta",
                    "Rafforza prestigio diplomatico e sicurezza rotte con un costo militare contenuto.",
                    "Cassa -$3.0B | Relazioni +6 | Stabilità +2 | Ambientalisti -3",
                )
            },
            Choice {
                inflation: 0.6,
                groups: &[
                    (SocialGroupId::Greens, 4.0),
                    (SocialGroupId::Workers, -6.0),
                    (SocialGroupId::Farmers, -6.0),
                ],
                ..c(
                    "let_market_adjust",
                    "Lascia agire il mercato senza intervenire",
                    "Preserva la cassa ma fa salire temporaneamente prezzi e malumore.",
                    "Inflazione +0.6% | Operai -6 | Agricoltori -6 | Ambientalisti +4",
                )
            },
        ],
    },
    Template {
        id: "gov_export_summit",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Vertice Commerciale Internazionale: Dazi o Apertura?".into(),
        description: |player| {
            format!(
                "Delegazioni estere propongono a {} un grande pacchetto di commesse per manifattura e agroalimentare, ma chiedono in cambio la riduzione di barriere doganali su importazioni concorrenti.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -3.5,
                growth: 0.25,
                relations: 5.0,
                groups: &[
                    (SocialGroupId::Business, 7.0),
                    (SocialGroupId::Workers, 4.0),
                    (SocialGroupId::Farmers, -3.0),
                ],
                ..c(
                    "export_credit",
                    "Garanzie pubbliche all’export e apertura selettiva",
                    "Sblocca nuovi ordini esteri e sostiene PIL e relazioni internazionali.",
                    "Cassa -$3.5B | PIL +0.25% | Relazioni +5 | Imprenditori +7",
                )
            },
            Choice {
                relations: -5.0,
                inflation: 0.25,
                groups: &[
                    (SocialGroupId::Farmers, 8.0),
                    (SocialGroupId::Business, -5.0),
                ],
                ..c(
                    "protect_domestic",
                    "Difendi i dazi nazionali a tutela delle filiere locali",
                    "Piace ad agricoltori e settori tradizionali ma raffredda i partner commerciali.",
                    "Relazioni -5 | Agricoltori +8 | Imprenditori -5 | Inflazione +0.25%",
                )
            },
            Choice {
                political: 10.0,
                relations: 4.0,
                groups: &[
                    (SocialGroupId::Greens, 6.0),
                    (SocialGroupId::Youth, 5.0),
                ],
                ..c(
                    "green_tech_accord",
                    "Punta su cooperazione tecnologica e brevetti verdi",
                    "Accresce capitale politico e immagine internazionale senza grandi spese.",
                    "Capitale Politico +10 | Relazioni +4 | Ambientalisti +6 | Giovani +5",
                )
            },
        ],
    },
    Template {
        id: "gov_border_pressure",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Pressione Straordinaria su Confini e Rotte di Transito".into(),
        description: |player| {
            format!(
                "Crisi regionali nell’area vicina fanno crescere drasticamente gli arrivi irregolari verso {}, mettendo sotto pressione prefetture, comuni di confine e opinione pubblica.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -4.0,
                stability: 4.0,
                relations: -3.0,
                groups: &[
                    (SocialGroupId::Retirees, 6.0),
                    (SocialGroupId::Farmers, 5.0),
                    (SocialGroupId::Youth, -4.0),
                ],
                ..c(
                    "border_security_surge",
                    "Rafforza pattugliamenti e centri di gestione confini",
                    "Risposta ferma apprezzata dai conservatori ma costosa e criticata da alcuni partner.",
                    "Cassa -$4.0B | Stabilità +4 | Pensionati +6 | Relazioni -3 | Giovani -4",
                )
            },
            Choice {
                political: -12.0,
                treasury: -2.0,
                relations: 6.0,
                stability: 2.0,
                groups: &[
                    (SocialGroupId::MiddleClass, 3.0),
                    (SocialGroupId::Youth, 3.0),
                ],
                ..c(
                    "multilateral_quota_deal",
                    "Negozia un piano condiviso di redistribuzione e accordi",
                    "Usa capitale politico per ottenere cooperazione internazionale.",
                    "Capitale Politico -12 | Cassa -$2.0B | Relazioni +6 | Stabilità +2",
                )
            },
            Choice {
                growth: 0.2,
                unrest: 4.0,
                groups: &[
                    (SocialGroupId::Business, 7.0),
                    (SocialGroupId::Farmers, 4.0),
                    (SocialGroupId::Retirees, -5.0),
                ],
                ..c(
                    "work_visas_integration",
                    "Apri canali regolari legati al fabbisogno di imprese e campi",
                    "Risponde alla carenza di manodopera ma divide l’elettorato.",
                    "PIL +0.2% | Imprenditori +7 | Agricoltori +4 | Proteste +4% | Pensionati -5",
                )
            },
        ],
    },
    Template {
        id: "gov_cyber_hybrid",
        role: Role::Government,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Attacco Cyber Ibrido a Banche e Infrastrutture Portuali".into(),
        description: |player| {
            format!(
                "Un’ondata coordinata di attacchi ransomware paralizza per ore sistemi doganali, pagamenti elettronici e nodi logistici di {}. I servizi segnalano matrice straniera.",
                player.name
            )
        },
        choices: &[
            Choice {
                treasury: -4.5,
                stability: 5.0,
                groups: &[
                    (SocialGroupId::Business, 6.0),
                    (SocialGroupId::Youth, 4.0),
                    (SocialGroupId::MiddleClass, 3.0),
                ],
                ..c(
                    "cyber_shield_emergency",
                    "Stanzia piano cyber-difesa d’emergenza e task force",
                    "Ripristina rapidamente i sistemi e blinda le reti critiche.",
                    "Cassa -$4.5B | Stabilità +5 | Imprenditori +6 | Giovani +4",
                )
            },
            Choice {
                political: -8.0,
                relations: 5.0,
                stability: 2.0,
                growth: -0.15,
                ..c(
                    "public_attribution",
                    "Attribuzione pubblica e risposta diplomatica con gli alleati",
                    "Compatta gli alleati ma crea nervosismo sui mercati e tensioni esterne.",
                    "Capitale Politico -8 | Relazioni +5 | Stabilità +2 | PIL -0.15%",
                )
            },
            Choice {
                growth: -0.3,
                stability: -4.0,
                credibility: -4.0,
                groups: &[
                    (SocialGroupId::Business, -6.0),
                    (SocialGroupId::MiddleClass, -4.0),
                ],
                ..c(
                    "quiet_containment",
                    "Contenimento riservato senza fondi straordinari",
                    "Evita panico immediato e spese, ma i disservizi rallentano l’economia.",
                    "PIL -0.3% | Imprenditori -6 | Stabilità -4 | Credibilità -4",
                )
            },
        ],
    },
    Template {
        id: "opp_gov_scandal_leak",
        role: Role::Opposition,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("opp_gov_scandal_leak", player)),
        title: |_| "Dossier Esplosivo su un Ministro del Governo".into(),
        description: |player| {
            format!(
                "Fonti giornalistiche consegnano a {} documenti riservati su un conflitto di interessi nell’Esecutivo di {}. Come scegli di giocare la carta?",
                party_label(player),
                player.name
            )
        },
        choices: &[
            Choice {
                approval: -5.0,
                party: 3.2,
                momentum: 6.0,
                political: -6.0,
                ..c(
                    "press_conference_blitz",
                    "Conferenza stampa esplosiva a reti unificate",
                    "Colpisce subito il Governo nei sondaggi e mobilita i tuoi elettori.",
                    "Consenso Governo -5% | Tuo Partito +3.2% | Slancio +6 | CP -6",
                )
            },
            Choice {
                approval: -3.0,
                party: 2.0,
                credibility: 7.0,
                political: 4.0,
                ..c(
                    "parliamentary_commission",
                    "Chiedi una Commissione Parlamentare d’Inchiesta",
                    "Approccio istituzionale più lento ma rafforza credibilità e stabilità.",
                    "Consenso Governo -3% | Tuo Partito +2.0% | Credibilità +7 | CP +4",
                )
            },
            Choice {
                political: 12.0,
                funds: 1.8,
                credibility: -6.0,
                ..c(
                    "quiet_leverage",
                    "Usa il dossier come leva riservata per ottenere concessioni",
                    "Raccoglie risorse politiche ma rischia di deludere la base se trapela.",
                    "Capitale Politico +12 | Fondi +$1.8M | Credibilità -6",
                )
            },
        ],
    },
    Template {
        id: "opp_tv_primetime_clash",
        role: Role::Opposition,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Faccia a Faccia TV in Prima Serata contro il Governo".into(),
        description: |player| {
            format!(
                "Sei invitato al principale talk show nazionale di {} con milioni di spettatori indecisi. Il conduttore ti incalza su bollette, tasse e credibilità della tua alternativa.",
                player.name
            )
        },
        choices: &[
            Choice {
                party: 3.5,
                approval: -4.0,
                momentum: 7.0,
                credibility: -5.0,
                ..c(
                    "populist_attack",
                    "Attacco frontale sul carovita e promesse forti",
                    "Infiamma gli indecisi e abbatte il Governo, ma i commentatori ti accusano di demagogia.",
                    "Tuo Partito +3.5% | Consenso Governo -4% | Slancio +7 | Credibilità -5",
                )
            },
            Choice {
                party: 2.2,
                credibility: 8.0,
                funds: 1.2,
                momentum: 4.0,
                ..c(
                    "technical_statesman",
                    "Presenta cifre, coperture e squadra di governo ombra",
                    "Guadagno più graduale ma enorme autorevolezza verso ceto medio e mercati.",
                    "Tuo Partito +2.2% | Credibilità +8 | Fondi +$1.2M | Slancio +4",
                )
            },
            Choice {
                political: 10.0,
                approval: -3.0,
                party: 1.5,
                momentum: 5.0,
                ..c(
                    "broad_front_appeal",
                    "Lancia un appello unitario a tutte le forze d’opposizione",
                    "Costruisce ponti parlamentari in vista della sfiducia o del voto.",
                    "Capitale Politico +10 | Consenso Governo -3% | Tuo Partito +1.5% | Slancio +5",
                )
            },
        ],
    },
    Template {
        id: "opp_coalition_pact",
        role: Role::Opposition,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "I Partiti Minori propongono un Patto di Coalizione".into(),
        description: |player| {
            format!(
                "Due movimenti d’opposizione offrono a {} un’alleanza elettorale coordinata per battere il Governo, ma chiedono di smussare i punti più radicali del tuo programma.",
                party_label(player)
            )
        },
        choices: &[
            Choice {
                party: 2.6,
                funds: 1.5,
                political: 8.0,
                momentum: 4.0,
                ..c(
                    "sign_broad_pact",
                    "Firma l’accordo di coalizione moderando i toni",
                    "Aumenta le chance di maggioranza e porta fondi, ma raffredda la base dura.",
                    "Tuo Partito +2.6% | Fondi +$1.5M | CP +8 | Slancio +4",
                )
            },
            Choice {
                party: 3.0,
                momentum: 8.0,
                credibility: 3.0,
                political: -6.0,
                ..c(
                    "go_solo_identity",
                    "Rifiuta compromessi e corri con identità forte",
                    "Esalta i tuoi militanti e spinge lo slancio, ma rende più duro costruire alleanze.",
                    "Tuo Partito +3.0% | Slancio +8 | Credibilità +3 | CP -6",
                )
            },
            Choice {
                funds: -1.0,
                party: 2.4,
                credibility: 6.0,
                momentum: 6.0,
                ..c(
                    "demand_primaries",
                    "Accetta solo con primarie aperte per la leadership",
                    "Coinvolge gli elettori con un costo organizzativo iniziale.",
                    "Fondi -$1.0M | Tuo Partito +2.4% | Credibilità +6 | Slancio +6",
                )
            },
        ],
    },
    Template {
        id: "opp_union_piazza",
        role: Role::Opposition,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("opp_union_piazza", player)),
        title: |_| "I Sindacati ti invitano sul Palco dello Sciopero Nazionale".into(),
        description: |player| {
            format!(
                "Migliaia di lavoratori e cittadini scendono in piazza in {} contro il caro bollette e le scelte dell’Esecutivo. Gli organizzatori ti offrono l’intervento di chiusura.",
                player.name
            )
        },
        choices: &[
            Choice {
                approval: -6.0,
                unrest: 9.0,
                party: 3.2,
                momentum: 7.0,
                credibility: -3.0,
                ..c(
                    "lead_protest_stage",
                    "Sali sul palco e guida la piazza contro il Governo",
                    "Logora duramente il Governo e fa volare la mobilitazione, ma spaventa i moderati.",
                    "Consenso Governo -6% | Proteste +9% | Tuo Partito +3.2% | Credibilità -3",
                )
            },
            Choice {
                approval: -3.0,
                party: 2.0,
                credibility: 4.0,
                momentum: 4.0,
                ..c(
                    "constructive_solidarity",
                    "Partecipa con un messaggio responsabile e proposte concrete",
                    "Sostiene i lavoratori senza radicalizzare lo scontro sociale.",
                    "Consenso Governo -3% | Tuo Partito +2.0% | Credibilità +4 | Slancio +4",
                )
            },
            Choice {
                credibility: 6.0,
                funds: 1.4,
                momentum: -3.0,
                party: 0.8,
                ..c(
                    "institutional_distance",
                    "Resta in Parlamento e proponi una mediazione istituzionale",
                    "Rassicura imprese e ceto medio moderato, deludendo però le piazze.",
                    "Credibilità +6 | Fondi +$1.4M | Slancio -3 | Tuo Partito +0.8%",
                )
            },
        ],
    },
    Template {
        id: "opp_internal_rift",
        role: Role::Opposition,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Correnti Interne contestano la Linea del Tuo Partito".into(),
        description: |player| {
            format!(
                "Alcuni dirigenti storici di {} rilasciano interviste critiche contro la tua strategia elettorale, minacciando una scissione a pochi mesi dal voto.",
                party_label(player)
            )
        },
        choices: &[
            Choice {
                political: -10.0,
                momentum: 4.0,
                credibility: 4.0,
                party: 1.2,
                ..c(
                    "assert_leadership",
                    "Chiudi subito la fronda riaffermando la tua leadership",
                    "Mostra polso fermo ma costa capitale politico e crea qualche attrito.",
                    "Capitale Politico -10 | Slancio +4 | Credibilità +4 | Tuo Partito +1.2%",
                )
            },
            Choice {
                political: 6.0,
                funds: 0.8,
                momentum: -2.0,
                ..c(
                    "share_roles",
                    "Apri la segreteria alle correnti per evitare scissioni",
                    "Mantiene il partito compatto rallentando un po’ la spinta comunicativa.",
                    "Capitale Politico +6 | Fondi +$0.8M | Slancio -2",
                )
            },
            Choice {
                party: -1.8,
                credibility: -4.0,
                momentum: -3.0,
                ..c(
                    "ignore_dissidents",
                    "Ignora le polemiche e continua la campagna sul territorio",
                    "Nessun costo immediato, ma le divisioni interne confondono gli elettori.",
                    "Tuo Partito -1.8% | Credibilità -4 | Slancio -3",
                )
            },
        ],
    },
    Template {
        id: "opp_shadow_budget",
        role: Role::Opposition,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("opp_shadow_budget", player)),
        title: |_| "La Stampa Economica sfida la Tua Manovra Ombra".into(),
        description: |player| {
            format!(
                "Con il bilancio di {} sotto pressione ({:.1}B/mese, debito {:.0}%), gli editorialisti ti chiedono dove troverai i fondi per le tue promesse.",
                player.name, player.monthly_balance_b, player.debt_to_gdp_pct
            )
        },
        choices: &[
            Choice {
                credibility: 9.0,
                party: 2.4,
                approval: -3.0,
                political: -5.0,
                ..c(
                    "credible_coverages",
                    "Pubblica coperture dettagliate su evasione e sprechi",
                    "Rassicura i mercati e rafforza la tua immagine da futuro Premier.",
                    "Credibilità +9 | Tuo Partito +2.4% | Consenso Governo -3% | CP -5",
                )
            },
            Choice {
                party: 3.8,
                momentum: 7.0,
                credibility: -9.0,
                ..c(
                    "bold_tax_welfare_promise",
                    "Prometti subito tagli fiscali e aumento stipendi in deficit",
                    "Grande presa emotiva sui sondaggi, ma pesante colpo alla credibilità.",
                    "Tuo Partito +3.8% | Slancio +7 | Credibilità -9",
                )
            },
            Choice {
                approval: -5.0,
                party: 1.8,
                momentum: 4.0,
                stability: -3.0,
                ..c(
                    "attack_gov_record",
                    "Rovescia la domanda attaccando i fallimenti del Governo",
                    "Mossa tattica aggressiva che logora la maggioranza in carica.",
                    "Consenso Governo -5% | Tuo Partito +1.8% | Slancio +4 | Stabilità -3",
                )
            },
        ],
    },
    Template {
        id: "opp_donor_lobby",
        role: Role::Opposition,
        priority: Priority::Dilemma,
        condition: None,
        title: |_| "Grandi Gruppi Industriali offrono Finanziamenti alla Campagna".into(),
        description: |_| {
            "Una cordata di imprenditori e lobby di settore propone un contributo sostanzioso alla tua cassa elettorale, lasciando intendere aspettative su appalti e fiscalità futura.".into()
        },
        choices: &[
            Choice {
                funds: 3.8,
                momentum: 3.0,
                credibility: -8.0,
                party: -0.8,
                ..c(
                    "accept_big_donors",
                    "Accetta i fondi per potenziare TV e comizi",
                    "Riempie la cassa elettorale ma espone il partito ad accuse di conflitto d’interessi.",
                    "Fondi +$3.8M | Slancio +3 | Credibilità -8 | Tuo Partito -0.8%",
                )
            },
            Choice {
                funds: 0.9,
                credibility: 9.0,
                party: 2.5,
                momentum: 5.0,
                ..c(
                    "public_refusal_crowdfund",
                    "Rifiuta pubblicamente e lancia una sottoscrizione popolare",
                    "Meno risorse immediate ma grande spinta di immagine e fiducia.",
                    "Fondi +$0.9M | Credibilità +9 | Tuo Partito +2.5% | Slancio +5",
                )
            },
            Choice {
                funds: 2.0,
                credibility: 2.0,
                party: 1.0,
                ..c(
                    "transparent_cap_donors",
                    "Accetta solo con tetto trasparente e registro pubblico",
                    "Equilibrio tra risorse utili e integrità politica.",
                    "Fondi +$2.0M | Credibilità +2 | Tuo Partito +1.0%",
                )
            },
        ],
    },
    Template {
        id: "opp_energy_crisis_attack",
        role: Role::Opposition,
        priority: Priority::Crisis,
        condition: Some(|player| crisis_condition("opp_energy_crisis_attack", player)),
        title: |_| "Caro-Bollette: L’Opposizione lancia l’Offensiva sull’Energia".into(),
        description: |player| {
            format!(
                "La rete elettrica di {} è sotto tensione ({}% copertura, indice prezzi {}). Le famiglie chiedono un’alternativa credibile.",
                player.name,
                js_round(player.energy_reserve_ratio * 100.0) as i64,
                js_round(player.electricity_price_idx) as i64
            )
        },
        choices: &[
            Choice {
                approval: -5.0,
                party: 3.0,
                momentum: 6.0,
                funds: -0.8,
                ..c(
                    "bill_freeze_campaign",
                    "Raccolta firme nazionale per il blocco immediato delle bollette",
                    "Grande mobilitazione di piazze e media contro l’inerzia dell’Esecutivo.",
                    "Consenso Governo -5% | Tuo Partito +3.0% | Slancio +6 | Fondi -$0.8M",
                )
            },
            Choice {
                party: 2.1,
                credibility: 8.0,
                approval: -2.5,
                ..c(
                    "energy_whitepaper",
                    "Presenta un Piano Energetico 2030 con tecnici indipendenti",
                    "Rafforza la tua credibilità istituzionale e conquista elettori moderati.",
                    "Tuo Partito +2.1% | Credibilità +8 | Consenso Governo -2.5%",
                )
            },
            Choice {
                political: 8.0,
                party: 2.3,
                approval: -3.5,
                ..c(
                    "regional_townhalls",
                    "Assemblee nei distretti industriali colpiti dal caro-energia",
                    "Avvicina PMI e lavoratori aumentando capitale politico e sostegno.",
                    "Capitale Politico +8 | Tuo Partito +2.3% | Consenso Governo -3.5%",
                )
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, world_isos, ClimateState, GlobalMarket};
    use crate::game::GameClock;

    #[test]
    fn solar_storm_waits_for_a_player_choice() {
        let _web = crate::game::WebCalendar::start();
        let mut clock = GameClock::default();
        let mut market = GlobalMarket {
            oil_shock: 8.0,
            ..GlobalMarket::default()
        };
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect::<Vec<_>>();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = CampaignState::default();
        let mut events = EventState::default();
        // With EVENT_MIN_INTERVAL_DAYS = 75 (#273), opening crisis alerts can escalate before day 75.
        // Mark template crises recently resolved so this test isolates gov_solar_storm.
        for tpl in TEMPLATES {
            events.last_resolved_day.insert(tpl.id.into(), 1);
        }
        // `events::maybe_trigger` runs at month-end (`economy.rs:1153`), so advance
        // through the 3rd month-end (day 90 >= EVENT_MIN_INTERVAL_DAYS = 75).
        for _ in 0..95 {
            crate::economy::advance_world(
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
                &mut || 0.0,
            );
        }
        let pending = events.pending.as_ref().expect("solar storm");
        assert_eq!(pending.template_id, "gov_solar_storm");
        let italy = nations
            .iter()
            .position(|nation| nation.iso_num == "380")
            .expect("italy");
        let cash_before = nations[italy].treasury_b;
        let debt_before = nations[italy].debt_to_gdp_pct;
        let stability_before = nations[italy].stability_pct;
        let ratio_before = nations[italy].energy_reserve_ratio;
        resolve_choice(
            "380",
            &mut events,
            &mut nations,
            &mut campaign,
            &mut intel,
            &market,
            &wars,
            &diplomacy,
            clock.day,
            "storm_shield",
        )
        .expect("storm_shield should succeed");
        assert!(events.pending.is_none());
        assert_eq!(events.solar_storm_days, 4);
        // Cost 6.0: paid from cash first, shortfall added to debt (Issue #217).
        let cash_paid = (cash_before - nations[italy].treasury_b).max(0.0);
        let borrowed_b =
            (nations[italy].debt_to_gdp_pct - debt_before) * nations[italy].gdp_b / 100.0;
        assert!((cash_paid + borrowed_b - 6.0).abs() <= 0.05);
        assert!((nations[italy].stability_pct - (stability_before + 2.0)).abs() <= 0.05);
        assert!((nations[italy].energy_reserve_ratio - (ratio_before - 0.08)).abs() <= 0.01);
        assert!(nations[italy].grid_shock);
    }
}

#[cfg(test)]
mod crisis_alert_tests {
    use super::*;
    use crate::economy::economy_for;

    /// Italy tuned so only `gov_spread_storm` (spread >= 165) is true among the
    /// earlier crisis templates: healthy grid reserve, normal electricity price.
    /// Drought stays at the seed default (0.0), so `gov_summer_drought` is false.
    /// Makes the "raise" path deterministic.
    fn italy_spread_crisis() -> NationEconomy {
        let mut nation = economy_for("380").expect("italy");
        nation.spread_bps = 200.0;
        nation.energy_reserve_ratio = 1.05;
        nation.electricity_price_idx = 100.0;
        nation
    }

    fn alert_for(template_id: &str, since_day: u32, deadline: u32) -> EventState {
        EventState {
            alerts: vec![CrisisAlert {
                template_id: template_id.into(),
                since_day,
                deadline,
            }],
            ..EventState::default()
        }
    }

    #[test]
    fn alert_raises_with_deadline_and_warning_news() {
        let nation = italy_spread_crisis();
        let mut events = EventState::default();
        let drafts = update_crisis_alerts(&mut events, &nation, 10, true);
        assert_eq!(events.alerts.len(), 1);
        assert_eq!(events.alerts[0].template_id, "gov_spread_storm");
        assert_eq!(events.alerts[0].since_day, 10);
        assert_eq!(events.alerts[0].deadline, 10 + CRISIS_ALERT_WINDOW_DAYS);
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].severity, "warning");
        assert_eq!(drafts[0].category, "economy");
        assert!(drafts[0].title.starts_with("Allerta"));
        assert!(events.pending.is_none());
    }

    /// Every alert shows figure, limit, days left and a remedy (#195).
    #[test]
    fn issue195_every_alert_explains_itself() {
        let mut nation = italy_spread_crisis();
        nation.energy_reserve_ratio = 0.9;
        nation.electricity_price_idx = 120.0;
        nation.drought_severity = 0.5;
        nation.monthly_balance_b = -20.0;
        nation.treasury_b = -5.0;
        nation.debt_to_gdp_pct = 140.0;
        nation.gdp_growth_pct = 0.1;
        nation.inflation_pct = 6.0;
        nation.unrest_pct = 60.0;
        nation.approval_pct = 40.0;
        for template in TEMPLATES
            .iter()
            .filter(|template| matches!(template.priority, Priority::Crisis))
        {
            assert!(crisis_condition(template.id, &nation), "{}", template.id);
            let readings = crisis_readings(template.id, &nation);
            let alert = CrisisAlert {
                template_id: template.id.into(),
                since_day: 10,
                deadline: 40,
            };
            let (_, text) = alert.brief(&nation, 25).expect("active alert");
            for reading in readings.iter().filter(|reading| reading.breached) {
                assert!(text.contains(&reading.value), "{text}");
                assert!(text.contains(&reading.limit), "{text}");
            }
            assert!(text.contains("entro 15 giorni"), "{text}");
            let tab = match alert.category() {
                "energy" => "scheda Energia",
                "economy" => "scheda Economia",
                _ => "scheda Politica",
            };
            assert!(text.contains(tab), "{}: {text}", template.id);
        }
    }

    /// Egypt, April 2026: a positive balance was reported as an out of control deficit.
    #[test]
    fn issue195_a_cash_shortage_is_not_called_a_deficit() {
        let template = TEMPLATES
            .iter()
            .find(|template| template.id == "gov_excessive_deficit")
            .unwrap();
        for iso in ["818", "380"] {
            let mut nation = economy_for(iso).expect(iso);
            nation.monthly_balance_b = 1.4;
            nation.treasury_b = 0.0;
            assert!(crisis_condition(template.id, &nation));
            let title = (template.title)(&nation);
            let description = (template.description)(&nation);
            assert!(title.contains("Cassa"), "{title}");
            for text in [&title, &description] {
                let text = text.to_lowercase();
                assert!(!text.contains("deficit") && !text.contains("disavanzo"));
            }
            nation.monthly_balance_b = -nation.gdp_b;
            assert!((template.title)(&nation).contains("Deficit"));
        }
    }

    #[test]
    fn alert_escalates_to_crisis_at_deadline() {
        let nation = italy_spread_crisis();
        let mut events = alert_for("gov_spread_storm", 10, 40);
        let drafts = update_crisis_alerts(&mut events, &nation, 40, true);
        assert!(events.alerts.is_empty());
        let pending = events.pending.as_ref().expect("crisis fires at deadline");
        assert_eq!(pending.template_id, "gov_spread_storm");
        assert!(events.recent_ids.iter().any(|id| id == "gov_spread_storm"));
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].severity, "critical");
    }

    #[test]
    fn government_alert_is_dropped_once_in_opposition() {
        let nation = italy_spread_crisis();
        let mut events = alert_for("gov_spread_storm", 10, 40);
        update_crisis_alerts(&mut events, &nation, 40, false);
        assert!(events.pending.is_none());
        assert!(!events
            .alerts
            .iter()
            .any(|alert| alert.template_id == "gov_spread_storm"));
    }

    #[test]
    fn alert_resolves_when_condition_fixed() {
        let mut events = alert_for("gov_spread_storm", 10, 40);
        let mut fixed = italy_spread_crisis();
        fixed.spread_bps = 120.0;
        let drafts = update_crisis_alerts(&mut events, &fixed, 20, true);
        assert!(events.alerts.is_empty());
        assert!(events.pending.is_none());
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].severity, "info");
        assert!(drafts[0].title.starts_with("Allerta rientrata"));
    }

    #[test]
    fn alert_holds_until_deadline_when_condition_persists() {
        let nation = italy_spread_crisis();
        let mut events = alert_for("gov_spread_storm", 10, 40);
        let drafts = update_crisis_alerts(&mut events, &nation, 25, true);
        assert_eq!(events.alerts.len(), 1);
        assert!(events.pending.is_none());
        assert!(drafts.is_empty());
    }

    #[test]
    fn no_alerts_while_crisis_pending() {
        let nation = italy_spread_crisis();
        let mut events = EventState {
            pending: Some(PendingEvent {
                template_id: "gov_solar_storm".into(),
                title: "x".into(),
                description: "x".into(),
                opposition: false,
                choices: vec![],
            }),
            ..EventState::default()
        };
        let drafts = update_crisis_alerts(&mut events, &nation, 100, true);
        assert!(drafts.is_empty());
        assert!(events.alerts.is_empty());
    }

    #[test]
    fn issue124_every_template_has_free_cp_choice_and_engine_rejects_unaffordable() {
        use crate::economy::{world_isos, GlobalMarket};
        // Every template (including solar storm) must expose at least one choice requiring 0 CP.
        assert!(
            SOLAR_CHOICES.iter().any(|c| c.political >= 0.0),
            "solar storm must have a 0-CP choice"
        );
        for tpl in TEMPLATES {
            assert!(
                tpl.choices.iter().any(|c| c.political >= 0.0),
                "template {} has no 0-CP choice",
                tpl.id
            );
        }

        // Since #266/#271, CP is removed: every crisis choice has required_cp == 0 and is never blocked by CP.
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let idx = nations.iter().position(|n| n.iso_num == "380").unwrap();
        let tpl = TEMPLATES
            .iter()
            .find(|t| t.id == "gov_general_strike")
            .unwrap();
        let mut events = EventState {
            pending: Some(build_event(tpl, &nations[idx])),
            ..Default::default()
        };
        let pending_choice = events
            .pending
            .as_ref()
            .unwrap()
            .choices
            .iter()
            .find(|c| c.id == "parliament_dialogue")
            .unwrap();
        assert_eq!(pending_choice.required_cp, 0.0);
        let mut campaign = CampaignState::default();
        let mut intel = IntelState::default();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        resolve_choice(
            "380",
            &mut events,
            &mut nations,
            &mut campaign,
            &mut intel,
            &market,
            &wars,
            &diplomacy,
            50,
            "parliament_dialogue",
        )
        .expect("crisis choice must remain selectable without CP (#271)");
        assert!(events.pending.is_none());

        // Debt warning metadata flags cash-shortfall choices.
        nations[idx].treasury_b = 1.0;
        let built = build_event(tpl, &nations[idx]);
        let costly = built
            .choices
            .iter()
            .find(|c| c.id == "negotiate_table")
            .unwrap();
        assert!(costly.creates_debt);
        assert!(costly.treasury_delta_b < -1.0);
    }

    #[test]
    fn issue125_event_amounts_and_thresholds_scale_with_gdp_and_demand() {
        use crate::economy::{world_isos, GlobalMarket};
        let deficit_tpl = TEMPLATES
            .iter()
            .find(|t| t.id == "gov_excessive_deficit")
            .unwrap();
        let blackout_tpl = TEMPLATES
            .iter()
            .find(|t| t.id == "gov_blackout_risk")
            .unwrap();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        // Healthy micro-states (< $10B treasury) must NOT trigger gov_excessive_deficit trivially.
        for iso in ["084", "548"] {
            let mut n = economy_for(iso).expect(iso);
            n.monthly_balance_b = 0.0;
            assert!(
                !(deficit_tpl.condition.unwrap())(&n),
                "{iso} with balanced budget must not trigger excessive deficit"
            );
        }

        // Belize ($3.4B), Vanuatu ($1.2B), Italy ($2370B), USA ($29800B):
        // no single blackout choice spikes debt/GDP by > 5 percentage points.
        for iso in ["084", "548", "380", "840"] {
            let mut nations: Vec<NationEconomy> =
                world_isos().map(|i| economy_for(i).expect(i)).collect();
            let idx = nations.iter().position(|n| n.iso_num == iso).unwrap();
            let debt_before = nations[idx].debt_to_gdp_pct;
            let built = build_event(blackout_tpl, &nations[idx]);
            let imp = built
                .choices
                .iter()
                .find(|c| c.id == "import_emergency")
                .unwrap();
            if nations[idx].gdp_b < 20.0 {
                assert!(
                    imp.preview.contains('M'),
                    "{iso} preview should display $M, got {}",
                    imp.preview
                );
            }
            let mut events = EventState {
                pending: Some(built),
                ..Default::default()
            };
            let mut campaign = CampaignState::default();
            let mut intel = IntelState::default();
            resolve_choice(
                iso,
                &mut events,
                &mut nations,
                &mut campaign,
                &mut intel,
                &market,
                &wars,
                &diplomacy,
                10,
                "import_emergency",
            )
            .expect("resolve blackout");
            let debt_jump = nations[idx].debt_to_gdp_pct - debt_before;
            assert!(
                debt_jump < 5.0,
                "{iso} debt jumped by {debt_jump:.2} pt from one blackout choice!"
            );
        }
    }

    #[test]
    fn issue127_resolving_crisis_clears_alert_and_prevents_back_to_back_repeat() {
        use crate::economy::{world_isos, GlobalMarket};
        let mut nations: Vec<NationEconomy> =
            world_isos().map(|i| economy_for(i).expect(i)).collect();
        let idx = nations.iter().position(|n| n.iso_num == "380").unwrap();
        nations[idx].spread_bps = 210.0;
        let spread_tpl = TEMPLATES
            .iter()
            .find(|t| t.id == "gov_spread_storm")
            .unwrap();
        let mut events = EventState {
            pending: Some(build_event(spread_tpl, &nations[idx])),
            alerts: vec![CrisisAlert {
                template_id: "gov_spread_storm".into(),
                since_day: 30,
                deadline: 60,
            }],
            last_event_day: 59,
            ..Default::default()
        };
        let mut campaign = CampaignState::default();
        let mut intel = IntelState::default();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        resolve_choice(
            "380",
            &mut events,
            &mut nations,
            &mut campaign,
            &mut intel,
            &market,
            &wars,
            &diplomacy,
            60,
            "hold_firm",
        )
        .expect("resolve");
        assert!(
            events.alerts.is_empty(),
            "matching alert must be removed on resolution"
        );
        assert_eq!(events.last_resolved_day.get("gov_spread_storm"), Some(&60));
        // Even with spread still >= 165, the same crisis cannot re-alert or re-fire next day.
        nations[idx].spread_bps = 220.0;
        let drafts = update_crisis_alerts(&mut events, &nations[idx], 61, true);
        assert!(drafts.iter().all(|d| !d.title.contains("Spread")));
        assert!(events.pending.is_none());

        // Dynamic crisis must also skip templates currently in alerts.
        let mut ev2 = EventState {
            alerts: vec![CrisisAlert {
                template_id: "gov_spread_storm".into(),
                since_day: 100,
                deadline: 130,
            }],
            last_event_day: 0,
            ..Default::default()
        };
        for d in 101..120 {
            if let Some(p) = dynamic_crisis(&ev2, &nations[idx], &campaign, d, &mut || 0.0) {
                assert_ne!(p.template_id, "gov_spread_storm");
                ev2.last_event_day = d;
            }
        }
    }

    /// Answer `choice` to `template` in a live game, with the political capital to do it.
    fn answer(run: &mut crate::sim::harness::Run, template: &str, choice: &str) -> String {
        let iso = run.iso.clone();
        let index = run.nations.iter().position(|n| n.iso_num == iso).unwrap();
        let template = TEMPLATES.iter().find(|t| t.id == template).unwrap();
        let pending = build_event(template, &run.nations[index]);
        let preview = pending
            .choices
            .iter()
            .find(|c| c.id == choice)
            .unwrap()
            .preview
            .clone();
        let mut events = EventState {
            pending: Some(pending),
            ..Default::default()
        };
        resolve_choice(
            &iso,
            &mut events,
            &mut run.nations,
            &mut run.campaign,
            &mut run.intel,
            &run.market,
            &run.wars,
            &run.diplomacy,
            run.clock.day,
            choice,
        )
        .expect(choice);
        preview
    }

    /// Issue #126: emergency GW end on the declared day and leave nothing behind.
    #[test]
    fn issue126_emergency_power_expires_and_is_never_a_plant() {
        use crate::nexus::ScenarioId;
        use crate::sim::harness::Run;
        for (iso, template, choice, days) in [
            ("380", "gov_blackout_risk", "import_emergency", 120),
            ("840", "gov_blackout_risk", "import_emergency", 120),
            ("380", "gov_blackout_risk", "emergency_fasttrack", 180),
            ("380", "gov_gas_corridor_shock", "diversify_lng", 120),
        ] {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 9);
            run.advance(1);
            let plants = run.player().plant_count();
            let goals: Vec<_> = run.mandate.objectives.iter().map(|o| o.done).collect();
            let known_plants = crate::choices::domestic(run.player(), &run.campaign)
                .iter()
                .filter(|c| c.key.starts_with("plant:"))
                .count();
            let supply = run.player().energy_supply_gw();
            let preview = answer(&mut run, template, choice);
            assert!(
                preview.contains(&format!("GW per {days} giorni")),
                "{preview}"
            );
            let gw = run.player().emergency_gw();
            assert!(gw > 0.0);
            assert!((run.player().energy_supply_gw() - supply - gw).abs() < 0.02);
            assert_eq!(run.player().plant_count(), plants);
            assert_eq!(
                crate::choices::domestic(run.player(), &run.campaign)
                    .iter()
                    .filter(|c| c.key.starts_with("plant:"))
                    .count(),
                known_plants
            );

            // The same game, without the emergency GW from here on.
            let mut base = Run::new(iso, ScenarioId::Sandbox2026, 9);
            base.clone_world(&run);
            for nation in &mut base.nations {
                nation.emergency_power.clear();
            }
            run.advance(1);
            base.advance(1);
            assert!(run.player().energy_reserve_ratio > base.player().energy_reserve_ratio);
            let now: Vec<_> = run.mandate.objectives.iter().map(|o| o.done).collect();
            assert_eq!(now, goals, "{iso} {choice}: goals moved overnight");
            assert!(run
                .mandate
                .promises
                .iter()
                .all(|p| p.metric != "promise_energy_invest" || p.current == 0.0));

            run.advance(days - 2);
            assert_eq!(run.player().emergency_power[0].days_left, 1);
            run.advance(1);
            assert_eq!(run.player().emergency_gw(), 0.0);
            assert_eq!(run.player().plant_count(), plants);
            // Supply over demand and nothing else: the reserve has no trace of it.
            let kept = run.player().energy_reserve_ratio;
            let mut fresh = run.nations.clone();
            refresh_nation(
                &mut fresh,
                iso,
                &run.market,
                &run.wars,
                &run.diplomacy,
                run.clock.day,
            );
            let clean = fresh.iter().find(|n| n.iso_num == iso).unwrap();
            assert_eq!(clean.energy_reserve_ratio, kept);
            base.advance(days - 1);
            assert!(
                (base.player().energy_reserve_ratio - kept).abs() <= 0.02,
                "{iso} {choice}: {} vs {kept}",
                base.player().energy_reserve_ratio
            );
        }
    }

    /// Issue #126: the permanent choices say so and go through a building site.
    #[test]
    fn issue126_permanent_choices_open_a_building_site() {
        use crate::nexus::ScenarioId;
        use crate::sim::harness::Run;
        for choice in ["compensate_municipalities", "override_decree"] {
            let mut run = Run::new("380", ScenarioId::Sandbox2026, 9);
            run.advance(1);
            let (plants, working) = (
                run.player().plant_count(),
                run.player().operational_plant_count(),
            );
            let supply = run.player().energy_supply_gw();
            let preview = answer(&mut run, "gov_nimby_energy_site", choice);
            assert!(
                preview.contains("permanente") && preview.contains("cantiere di 140 giorni"),
                "{preview}"
            );
            assert_eq!(run.player().energy_supply_gw(), supply);
            assert_eq!(run.player().plant_count(), plants + 1);
            assert_eq!(run.player().operational_plant_count(), working);
            assert_eq!(
                run.player().plant_infos().pop().unwrap().build_days_left,
                140
            );
            run.advance(140);
            assert_eq!(run.player().operational_plant_count(), working + 1);
        }
    }

    /// Issue #126: the expiry is saved, and saves from before it still load.
    #[test]
    fn issue126_emergency_power_survives_a_save_and_old_saves_load() {
        let mut nation = economy_for("380").expect("italy");
        nation.add_emergency_power("prova", 3.0, 40);
        let mut json = serde_json::to_value(&nation).unwrap();
        let back: NationEconomy = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(back.emergency_power, nation.emergency_power);
        json.as_object_mut().unwrap().remove("emergency_power");
        let old: NationEconomy = serde_json::from_value(json).unwrap();
        assert_eq!(old.emergency_gw(), 0.0);
        assert_eq!(old.plant_count(), nation.plant_count());
    }

    #[test]
    fn issue217_an_emergency_is_paid_once_from_cash_or_debt() {
        let choice = TEMPLATES
            .iter()
            .flat_map(|template| template.choices)
            .find(|choice| choice.treasury <= -5.0 && choice.debt == 0.0)
            .expect("costly choice");
        for iso in ["840", "233", "548"] {
            let base = economy_for(iso).expect(iso);
            let cost = -scale_treasury_b(choice.treasury, base.gdp_b);
            // Enough cash, part of it, none, already in the red.
            for (treasury, cash) in [
                (cost * 3.0, cost),
                (cost * 0.25, cost * 0.25),
                (0.0, 0.0),
                (-cost, 0.0),
            ] {
                let mut nation = base.clone();
                nation.treasury_b = treasury;
                let debt_b = |n: &NationEconomy| n.gdp_b * n.debt_to_gdp_pct / 100.0;
                let debt_before = debt_b(&nation);
                let preview = format_choice_preview(choice, &nation);
                apply_choice(
                    &mut nation,
                    &mut CampaignState::default(),
                    &mut IntelState::default(),
                    choice,
                    true,
                );
                let paid = treasury - nation.treasury_b;
                let borrowed = debt_b(&nation) - debt_before;
                let label = format!("{iso}, treasury {treasury}: {preview}");
                assert!((paid - cash).abs() < 1e-6, "{label}: paid {paid}");
                assert!((paid + borrowed - cost).abs() < 1e-6, "{label}: {borrowed}");
                assert_eq!(borrowed > 1e-6, preview.contains("debito +"), "{label}");
                if borrowed > 1e-6 {
                    assert!(
                        preview.contains(&format!(
                            "cassa {}, debito {}",
                            format_scaled_cash(-cash),
                            format_scaled_cash(cost - cash)
                        )),
                        "{label}"
                    );
                }
            }
            // The debt ceiling refuses the loan: the cost stays on the treasury.
            let mut full = base.clone();
            full.debt_to_gdp_pct = 320.0;
            full.treasury_b = 0.0;
            assert_eq!(funding_for(&full, cost).borrowed_b, 0.0);
            assert_eq!(funding_for(&full, cost).cash_b, cost);
        }
    }

    #[test]
    fn world_shock_warns_first_is_deterministic_and_hits_foreign_nation() {
        let run_once = || {
            let mut events = EventState::default();
            let mut nations = crate::economy::opening_snapshot("380", true).nations;
            let mut intel = IntelState::default();
            let mut seq = [0.001_f64, 0.2, 0.1, 0.3, 0.0].into_iter();
            let mut rng = || seq.next().unwrap_or(0.5);
            let warn =
                advance_world_shocks("380", &mut events, &mut nations, &mut intel, 60, &mut rng);
            assert_eq!(warn.len(), 1);
            assert_eq!(warn[0].severity, "warning");
            let pending = events
                .breaking
                .pending_shock
                .clone()
                .expect("pending shock");
            assert_ne!(pending.nation_iso, "380");
            let before_stab = nations
                .iter()
                .find(|n| n.iso_num == pending.nation_iso)
                .unwrap()
                .stability_pct;
            let hit = advance_world_shocks(
                "380",
                &mut events,
                &mut nations,
                &mut intel,
                pending.trigger_day,
                &mut rng,
            );
            assert_eq!(hit.len(), 1);
            assert_eq!(hit[0].severity, "critical");
            let after_stab = nations
                .iter()
                .find(|n| n.iso_num == pending.nation_iso)
                .unwrap()
                .stability_pct;
            assert!(after_stab < before_stab);
            assert_eq!(events.breaking.queue.len(), 1);
            (pending.nation_iso, hit[0].title.clone(), after_stab)
        };
        assert_eq!(run_once(), run_once());
    }

    #[test]
    fn issue273_event_pacing_constants_and_throttling() {
        assert_eq!(EVENT_MIN_INTERVAL_DAYS, 75);
        assert_eq!(CRISIS_REPEAT_COOLDOWN_DAYS, 180);
        let italy = crate::economy::economy_for("380").expect("italy");
        let campaign = CampaignState::default();
        let events = EventState {
            last_event_day: 50,
            ..Default::default()
        };
        assert!(dynamic_crisis(&events, &italy, &campaign, 50 + 74, &mut || 0.0).is_none());
        assert!(solar_storm(&events, &italy, &campaign, 50 + 74, &mut || 0.0).is_none());
    }
}
