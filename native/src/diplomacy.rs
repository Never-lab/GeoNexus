use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::blocs::BlocId;
use crate::cabinet::{Ministry, Politician, TraitId};
use crate::economy::{NationEconomy, SocialGroupId};
use crate::intel::IntelState;
use crate::war::ActiveWars;

/// Bilateral summit record shown in the "Storico" list (web `OfficialExchangeRecord`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRecord {
    pub id: String,
    pub day: u32,
    pub date_str: String,
    pub host_iso: String,
    pub guest_iso: String,
    pub track: SummitTrack,
    pub host_official_id: String,
    pub guest_official_id: String,
    pub host_official_name: String,
    pub guest_official_name: String,
    /// `breakthrough` | `positive` | `stalled`.
    pub outcome: String,
    pub headline: String,
    pub effects_summary: String,
}

/// Live treaties and incoming proposals. Monthly maintenance runs before intelligence settle.
/// shortcut: diplomacy news stays out until the news panel exists
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiplomacyState {
    pub treaties: Vec<Treaty>,
    #[serde(default)]
    pub proposals: Vec<Proposal>,
    #[serde(default)]
    pub exchanges: u32,
    /// Recorded bilateral summits, newest first (web `diplomacy.exchanges`, cap 50).
    #[serde(default)]
    pub exchange_log: Vec<ExchangeRecord>,
    #[serde(default)]
    pub summit_cooldowns: HashMap<String, u32>,
    /// Day each nation at war can receive the player's next aid package (#148).
    #[serde(default)]
    pub aid_ready: BTreeMap<String, u32>,
    /// Web `WorldState.euFederationProgress` (0..=100, seed 22).
    #[serde(default = "opening_eu_progress")]
    pub eu_federation_progress: f64,
    /// Web `WorldState.euFederated` (seed false).
    #[serde(default)]
    pub eu_federated: bool,
    /// Goals, rivalries and memory of the major nations (#89).
    #[serde(default)]
    pub initiative: crate::initiative::InitiativeState,
}

/// Days the bill relief of an Energy summit lasts.
const ENERGY_SUMMIT_DAYS: u32 = 90;

pub fn opening_eu_progress() -> f64 {
    22.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Treaty {
    pub kind: TreatyKind,
    pub a: String,
    pub b: String,
    pub level: u8,
    pub expires_day: u32,
    #[serde(default = "treaty_active")]
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreatyKind {
    PreferentialTrade,
    EnergyCorridor,
    DefensePact,
    TechExchange,
    IntelSharing,
    NonAggression,
    /// Bilateral alliance (#129): signed from the diplomacy panel, never a
    /// membership of a bloc. Saves older than v1.9.0 do not contain it.
    Alliance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub from_iso: String,
    pub to_iso: String,
    pub expires_day: u32,
    pub kind: ProposalKind,
    pub treaty: Option<TreatyKind>,
    pub track: Option<SummitTrack>,
    pub aid_b: Option<f64>,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Treaty,
    Summit,
    AidExchange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummitTrack {
    HeadsOfGovernment,
    Foreign,
    Economy,
    Energy,
    Defense,
    Intelligence,
}

/// UI metadata for a bilateral summit track (web `SUMMIT_TRACKS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SummitTrackMeta {
    pub track: SummitTrack,
    pub label: &'static str,
    pub short_label: &'static str,
    pub description: &'static str,
    pub political_cost: f64,
    pub treasury_cost_b: f64,
    pub cooldown_days: u32,
    pub effects_preview: &'static str,
    pub tradeoff_preview: &'static str,
}

impl SummitTrack {
    /// Web `SUMMIT_TRACK_ORDER`.
    pub const ORDER: [Self; 6] = [
        Self::HeadsOfGovernment,
        Self::Foreign,
        Self::Economy,
        Self::Energy,
        Self::Defense,
        Self::Intelligence,
    ];

    pub fn meta(self) -> SummitTrackMeta {
        let (label, short_label, description, effects_preview, tradeoff_preview) = match self {
            Self::HeadsOfGovernment => (
                "Vertice Capi di Governo",
                "Capi di Governo",
                "Incontro bilaterale ai massimi livelli tra i Capi di Governo: consolida la linea politica, migliora le relazioni e accelera l'integrazione europea (se entrambi UE).",
                "Relazioni +8/+24 · Stabilità +1.5 · Unità UE +4/+6% (se UE) · Consenso",
                "Contropartita: -2.0 Coesione coalizione se il partner è fuori dalle tue alleanze",
            ),
            Self::Foreign => (
                "Consultazioni Affari Esteri",
                "Esteri",
                "Colloqui diretti tra i Ministri degli Esteri per sbloccare crisi diplomatiche, costruire fiducia e preparare nuovi trattati bilaterali.",
                "Relazioni +10/+26 · Stabilità +1 · +5 CP in caso di Svolta Strategica",
                "Contropartita: compromesso diplomatico (-1.5 Consenso Agricoltori/Operai se tensioni > 40%)",
            ),
            Self::Economy => (
                "Tavolo Economico & Industriale",
                "Economia",
                "Vertice tra i dicasteri dell'Economia su commesse industriali, scambi commerciali e attrazione di investimenti produttivi.",
                "Dividendo export +$1B–$5.5B · +0.18% PIL · +2.5 pt Linea Chip · Relazioni +6/+16",
                "Contropartita partner: taglio dazi -1.0 pp (se > 2%) e -2.0 Consenso Agricoltori",
            ),
            Self::Energy => (
                "Cabina di Regia Energia & Reti",
                "Energia",
                "Scambio tecnico-ministeriale su interconnessioni elettriche, approvvigionamento gas, accumulo di rete e contenimento bollette.",
                "Prezzo elettrico -3/-8 pt per 90 giorni · +1.4 Infrastrutture · +4.5 pt Accumulo Rete · Partner Energia",
                "Contropartita partner: -$0.6B co-finanziamento rete e -1.5 Ambientalisti",
            ),
            Self::Defense => (
                "Consiglio Difesa & Stati Maggiori",
                "Difesa",
                "Riunione congiunta dei Ministri della Difesa su esercitazioni alleate, interoperabilità terra-aria-mare e medicina da campo.",
                "+1.5/+3.6 Forza Militare · Prontezza Forze · +3 pt Medicina da Campo · Stabilità",
                "Contropartita alleata: se Spesa Difesa < 2.0% PIL impone +0.2% Difesa e -2.5 Giovani/Ambientalisti",
            ),
            Self::Intelligence => (
                "Scambio Intelligence & Cyber-Difesa",
                "Intelligence",
                "Tavolo riservato tra i vertici dei servizi per condivisione di dossier, mitigazione cyber-sabotaggi e rafforzamento del controspionaggio.",
                "+6/+15 Punti Intelligence · Aggiornamento Dossier · Mitigazione Cyber · Stabilità",
                "Contropartita riservata: -4 Relazioni con un rivale geopolitico del partner",
            ),
        };
        let (political_cost, treasury_cost_b) = summit_cost(self);
        SummitTrackMeta {
            track: self,
            label,
            short_label,
            description,
            political_cost,
            treasury_cost_b,
            cooldown_days: summit_cooldown(self),
            effects_preview,
            tradeoff_preview,
        }
    }
}

/// Bilateral summit official lookup exposed to the Foreign inspector:
/// `fallback = false` for the host (vacant ministry blocks the summit),
/// `fallback = true` for the guest (falls back to the Head of Government).
pub fn summit_official(
    nation: &NationEconomy,
    track: SummitTrack,
    fallback: bool,
) -> Option<&Politician> {
    official(nation, track, fallback)
}

/// Remaining cooldown days for `(player, target_iso, track)` at `day`
/// (web `getSummitCooldownRemaining`); 0 when ready.
pub fn summit_cooldown_remaining(
    diplomacy: &DiplomacyState,
    target_iso: &str,
    track: SummitTrack,
    day: u32,
) -> u32 {
    let key = format!("{}:{target_iso}", track_key(track));
    diplomacy
        .summit_cooldowns
        .get(&key)
        .copied()
        .unwrap_or(0)
        .saturating_sub(day)
}

/// Human label for a treaty kind (web `TREATY_CATALOG[kind].label`).
pub fn treaty_kind_label(kind: TreatyKind) -> &'static str {
    treaty_label(kind)
}

pub fn summit_track_short_label(track: SummitTrack) -> &'static str {
    track_short_label(track)
}

fn treaty_active() -> bool {
    true
}

impl Default for DiplomacyState {
    fn default() -> Self {
        opening().clone()
    }
}

impl DiplomacyState {
    #[cfg(test)]
    pub fn active_count(&self) -> usize {
        self.treaties.iter().filter(|treaty| treaty.active).count()
    }
}

/// Rebuild the day-zero proposal after the player nation changes.
pub fn reseat_opening(
    player_iso: &str,
    diplomacy: &mut DiplomacyState,
    intel: &IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
) {
    diplomacy.proposals.clear();
    if let Some(proposal) = opening_proposal(player_iso, &diplomacy.treaties, intel, wars, nations)
    {
        diplomacy.proposals.push(proposal);
    }
}

pub fn settle_month(
    player_iso: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
    day: u32,
    player_government: bool,
) {
    for treaty in &mut diplomacy.treaties {
        if !treaty.active {
            continue;
        }
        if wars.at_war(&treaty.a, &treaty.b) || day >= treaty.expires_day {
            treaty.active = false;
            continue;
        }
        let drifts = matches!(
            treaty.kind,
            TreatyKind::NonAggression
                | TreatyKind::PreferentialTrade
                | TreatyKind::DefensePact
                | TreatyKind::Alliance
        );
        if drifts && intel.relation(&treaty.a, &treaty.b) < 65.0 {
            intel.shift_relation(&treaty.a, &treaty.b, 1.0);
        }
        if treaty.kind == TreatyKind::IntelSharing {
            let boost = if treaty.level >= 2 { 2.0 } else { 1.5 };
            intel.add_points(&treaty.a, boost);
            intel.add_points(&treaty.b, boost);
        }
    }
    let active: Vec<Treaty> = diplomacy
        .treaties
        .iter()
        .filter(|treaty| treaty.active)
        .cloned()
        .collect();
    let inactive: Vec<Treaty> = diplomacy
        .treaties
        .iter()
        .filter(|treaty| !treaty.active)
        .take(15)
        .cloned()
        .collect();
    diplomacy.treaties = active;
    diplomacy.treaties.extend(inactive);
    diplomacy.proposals.retain(|proposal| {
        if day >= proposal.expires_day {
            return false;
        }
        let from = nations
            .iter()
            .any(|nation| nation.iso_num == proposal.from_iso);
        let to = nations
            .iter()
            .any(|nation| nation.iso_num == proposal.to_iso);
        from && to && !wars.at_war(&proposal.from_iso, &proposal.to_iso)
    });
    if let Some(proposal) = monthly_proposal(
        player_iso,
        diplomacy,
        intel,
        wars,
        nations,
        day,
        player_government,
    ) {
        diplomacy.proposals.insert(0, proposal);
    }
    diplomacy.summit_cooldowns.retain(|_, ready| *ready > day);
    diplomacy.aid_ready.retain(|_, ready| *ready > day);
}

/// Result of a bilateral official summit, exposed for the UI and tests.
#[derive(Clone, Debug, PartialEq)]
pub struct SummitOutcome {
    pub message: String,
    pub headline: String,
    pub effects_summary: String,
    pub news: Vec<crate::news::NewsDraft>,
}

#[allow(clippy::too_many_arguments)]
pub fn respond_with_news(
    player: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    player_government: bool,
    proposal_id: &str,
    accept: bool,
    trust: f64,
) -> Result<Vec<crate::news::NewsDraft>, String> {
    if !player_government {
        return Err("solo il governo risponde alle proposte".into());
    }
    let Some(index) = diplomacy
        .proposals
        .iter()
        .position(|proposal| proposal.id == proposal_id && proposal.to_iso == player)
    else {
        return Err("proposta non trovata".into());
    };
    let proposal = diplomacy.proposals.remove(index);
    if !accept {
        intel.shift_relation(player, &proposal.from_iso, -3.0);
        return Ok(Vec::new());
    }
    if wars.at_war(player, &proposal.from_iso) {
        return Err("proposta rifiutata per stato di guerra".into());
    }
    match proposal.kind {
        ProposalKind::Treaty => {
            let Some(kind) = proposal.treaty else {
                return Err("proposta senza trattato".into());
            };
            let has_sanctions = intel.sanctions_against(player, &proposal.from_iso)
                || intel.sanctions_against(&proposal.from_iso, player);
            let partner_name = nations
                .iter()
                .find(|nation| nation.iso_num == proposal.from_iso)
                .map(|nation| nation.name.as_str())
                .unwrap_or(proposal.from_iso.as_str());
            if let Some(blocker) = treaty_proposal_sanction_block(kind, has_sanctions, partner_name)
            {
                return Err(blocker);
            }
            let exists = diplomacy.treaties.iter().any(|treaty| {
                treaty.active && treaty.kind == kind && pair(treaty, player, &proposal.from_iso)
            });
            if exists {
                intel.shift_relation(player, &proposal.from_iso, 4.0);
                return Ok(Vec::new());
            }
            if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) {
                let cost = nation.political_capital.min(4.0);
                nation.political_capital =
                    round2(clamp(nation.political_capital - cost, 0.0, 100.0));
                if kind == TreatyKind::PreferentialTrade {
                    nation.add_trade_partner(&proposal.from_iso);
                }
                if kind == TreatyKind::EnergyCorridor {
                    nation.add_energy_partner(&proposal.from_iso);
                }
            }
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == proposal.from_iso)
            {
                if kind == TreatyKind::PreferentialTrade {
                    nation.add_trade_partner(player);
                }
                if kind == TreatyKind::EnergyCorridor {
                    nation.add_energy_partner(player);
                }
            }
            intel.shift_relation(player, &proposal.from_iso, 8.0);
            diplomacy.treaties.insert(
                0,
                Treaty {
                    kind,
                    a: player.to_string(),
                    b: proposal.from_iso,
                    level: 1,
                    expires_day: day + treaty_days(kind),
                    active: true,
                },
            );
            Ok(Vec::new())
        }
        ProposalKind::AidExchange => {
            let aid = proposal.aid_b.unwrap_or(2.5);
            if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) {
                nation.move_treasury(aid);
                nation.stability_pct = round2(clamp(nation.stability_pct + 1.5, 0.0, 100.0));
            }
            if let Some(sender) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == proposal.from_iso)
            {
                sender.move_treasury(-aid);
            }
            intel.shift_relation(player, &proposal.from_iso, 10.0);
            Ok(Vec::new())
        }
        ProposalKind::Summit => {
            let track = proposal.track.unwrap_or(SummitTrack::Foreign);
            match hold_summit(
                player,
                diplomacy,
                intel,
                wars,
                nations,
                day,
                &proposal.from_iso,
                track,
                true,
                trust,
            ) {
                Ok(outcome) => Ok(outcome.news),
                Err(_) => {
                    intel.shift_relation(player, &proposal.from_iso, 8.0);
                    Ok(Vec::new())
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn hold_summit(
    player_iso: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    trust: f64,
) -> Result<SummitOutcome, String> {
    hold_summit_roll(
        player_iso, diplomacy, intel, wars, nations, day, target_iso, track, free, None, trust,
    )
}

/// Test seam mirroring the web `rollOverride` option of the deterministic roll.
#[allow(clippy::too_many_arguments)]
pub fn hold_summit_roll(
    player_iso: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    roll_override: Option<f64>,
    trust: f64,
) -> Result<SummitOutcome, String> {
    hold_summit_inner(
        player_iso,
        diplomacy,
        intel,
        wars,
        nations,
        day,
        target_iso,
        track,
        free,
        roll_override,
        trust,
    )
}

#[allow(clippy::too_many_arguments)]
fn hold_summit_inner(
    player: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    roll_override: Option<f64>,
    trust: f64,
) -> Result<SummitOutcome, String> {
    if wars.at_war(player, target_iso) {
        return Err("guerra".into());
    }
    let Some(host) = nations.iter().find(|nation| nation.iso_num == player) else {
        return Err("giocatore assente".into());
    };
    let Some(guest) = nations.iter().find(|nation| nation.iso_num == target_iso) else {
        return Err("partner assente".into());
    };
    if guest.is_annexed() {
        return Err("annesso".into());
    }
    let Some(host_official) = official(host, track, false) else {
        return Err("dicastero vacante".into());
    };
    let Some(guest_official) = official(guest, track, true) else {
        return Err("controparte assente".into());
    };
    let key = format!("{}:{target_iso}", track_key(track));
    if !free && diplomacy.summit_cooldowns.get(&key).copied().unwrap_or(0) > day {
        return Err("vertice in ricarica".into());
    }
    let (cp_cost, treasury_cost) = if free { (0.0, 0.0) } else { summit_cost(track) };
    if host.political_capital < cp_cost {
        return Err("capitale insufficiente".into());
    }
    if treasury_cost > 0.0 && host.treasury_b - treasury_cost < -30.0 {
        return Err("cassa insufficiente".into());
    }
    let host_score = (host_official.competence * 0.55 + host_official.charisma * 0.45) / 100.0;
    let guest_score = (guest_official.competence * 0.55 + guest_official.charisma * 0.45) / 100.0;
    let trait_bonus = trait_bonus(host_official, track) + trait_bonus(guest_official, track) * 0.5;
    let synergy = clamp(
        0.52 * host_score
            + 0.34 * guest_score
            + 0.14 * clamp(0.55 + diplomacy_bonus(host), 0.1, 1.35)
            + trait_bonus,
        0.32,
        1.18,
    );
    let rel = intel.relation(player, target_iso);
    let shared = host.shares_alliance(guest);
    let host_has_ue = host.has_alliance("UE");
    let guest_has_ue = guest.has_alliance("UE");
    let host_capital = host.capital.clone();
    let guest_capital = guest.capital.clone();
    let sanctioned =
        intel.sanctions_against(player, target_iso) || intel.sanctions_against(target_iso, player);
    let breakthrough = clamp(
        js_round(
            18.0 + synergy * 34.0
                + if rel >= 35.0 {
                    12.0
                } else if rel < -10.0 {
                    -14.0
                } else {
                    0.0
                }
                + if shared { 10.0 } else { 0.0 }
                + crate::nexus::trust_summit_points(trust)
                - if sanctioned { 22.0 } else { 0.0 },
        ),
        6.0,
        78.0,
    );
    let stalled = clamp(
        js_round(
            28.0 - synergy * 20.0 - if rel >= 20.0 { 10.0 } else { 0.0 }
                + if rel < -20.0 { 18.0 } else { 0.0 }
                - crate::nexus::trust_summit_points(trust)
                + if sanctioned { 18.0 } else { 0.0 },
        ),
        5.0,
        55.0,
    );
    let host_id = host_official.id.clone();
    let guest_id = guest_official.id.clone();
    let host_name = host_official.full_name();
    let guest_name = guest_official.full_name();
    let roll = roll_override
        .map(|value| clamp(value, 0.0, 99.99))
        .unwrap_or_else(|| {
            deterministic_roll(&format!(
                "summit:{day}:{player}:{target_iso}:{}:{}:{host_id}:{guest_id}",
                track_key(track),
                diplomacy.exchanges
            ))
        });
    let outcome = if roll < breakthrough {
        1.45
    } else if roll >= 100.0 - stalled && !free {
        0.4
    } else {
        1.0
    };
    let is_breakthrough = outcome > 1.4;
    let is_stalled = outcome < 0.9;
    let outcome_tag = if is_breakthrough {
        "Svolta Strategica"
    } else if !is_stalled {
        "Intesa Positiva"
    } else {
        "Colloqui Cauti"
    };
    let player_index = nations
        .iter()
        .position(|nation| nation.iso_num == player)
        .expect("player");
    let target_index = nations
        .iter()
        .position(|nation| nation.iso_num == target_iso)
        .expect("target");
    nations[player_index].political_capital = round2(clamp(
        nations[player_index].political_capital - cp_cost,
        0.0,
        100.0,
    ));
    nations[player_index].treasury_b = round2(nations[player_index].treasury_b - treasury_cost);
    let mut effect_parts: Vec<String> = Vec::new();
    let mut news_category = "diplomacy";
    let rel_gain = match track {
        SummitTrack::HeadsOfGovernment => {
            let gain = js_round(clamp((10.0 + synergy * 8.0) * outcome, 4.0, 24.0));
            let stab = round2(1.5 * outcome);
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct + stab,
                0.0,
                100.0,
            ));
            nations[player_index].shift_groups(&[
                (SocialGroupId::MiddleClass, round2(1.2 * outcome)),
                (SocialGroupId::Business, round2(1.2 * outcome)),
            ]);
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            effect_parts.push(format!("+{stab:.1} Stabilità"));
            if host_has_ue && guest_has_ue && !diplomacy.eu_federated {
                let eu_boost = if is_breakthrough {
                    6.0
                } else if !is_stalled {
                    4.0
                } else {
                    1.0
                };
                diplomacy.eu_federation_progress = round2(clamp(
                    diplomacy.eu_federation_progress + eu_boost,
                    0.0,
                    100.0,
                ));
                effect_parts.push(format!("+{eu_boost:.0}% Unità UE"));
            }
            if is_breakthrough {
                nations[player_index].political_capital = round2(clamp(
                    nations[player_index].political_capital + 4.0,
                    0.0,
                    100.0,
                ));
                effect_parts.push("+4 CP".into());
            }
            if !free && !shared {
                nations[player_index].coalition_cohesion = round2(clamp(
                    nations[player_index].coalition_cohesion - 2.0,
                    0.0,
                    100.0,
                ));
                effect_parts.push("Contropartita: -2 Coesione coalizione".into());
            }
            gain
        }
        SummitTrack::Foreign => {
            let gain = js_round(clamp((12.0 + synergy * 9.0) * outcome, 5.0, 26.0));
            let stab = round2(outcome);
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct + stab,
                0.0,
                100.0,
            ));
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            effect_parts.push(format!("+{stab:.1} Stabilità"));
            if is_breakthrough {
                nations[player_index].political_capital = round2(clamp(
                    nations[player_index].political_capital + 5.0,
                    0.0,
                    100.0,
                ));
                effect_parts.push("+5 CP".into());
            }
            if !is_stalled && host_has_ue && guest_has_ue && !diplomacy.eu_federated {
                diplomacy.eu_federation_progress =
                    round2(clamp(diplomacy.eu_federation_progress + 2.0, 0.0, 100.0));
                effect_parts.push("+2% Unità UE".into());
            }
            if !free && nations[player_index].unrest_pct > 40.0 {
                nations[player_index].shift_groups(&[
                    (SocialGroupId::Farmers, -1.5),
                    (SocialGroupId::Workers, -1.5),
                ]);
                effect_parts.push("Contropartita: -1.5 Consenso base interna".into());
            }
            gain
        }
        SummitTrack::Economy => {
            news_category = "economy";
            let gain = js_round(clamp((6.0 + synergy * 6.0) * outcome, 2.0, 16.0));
            let dividend = round2(clamp(
                (1.4 + (nations[player_index].gdp_b / 2400.0) * 1.8 * synergy) * outcome,
                0.6,
                5.5,
            ));
            let gdp_bump = round2(0.18 * outcome);
            nations[player_index].add_research_points(1, round1(2.5 * outcome));
            nations[player_index].move_treasury(dividend);
            nations[player_index].gdp_growth_pct = round2(clamp(
                nations[player_index].gdp_growth_pct + gdp_bump,
                -9.5,
                11.0,
            ));
            nations[player_index].shift_groups(&[
                (SocialGroupId::Business, round2(2.0 * outcome)),
                (SocialGroupId::Workers, round2(outcome)),
            ]);
            effect_parts.push(format!(
                "+{} Export",
                crate::economy::format_billions(dividend)
            ));
            effect_parts.push(format!("+{gdp_bump:.2}% PIL"));
            effect_parts.push(format!("+{:.1} pt Ricerca Chip", round1(2.5 * outcome)));
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            if !free {
                if nations[player_index].tariffs() > 2.0 {
                    nations[player_index].nudge_tariffs_by(-1.0);
                    effect_parts.push("Contropartita: Dazi -1.0 pp".into());
                }
                nations[player_index].shift_groups(&[(SocialGroupId::Farmers, -2.0)]);
                effect_parts.push("Agricoltori -2.0".into());
            }
            if is_breakthrough && !sanctioned {
                let needs_trade = !nations[player_index].trades_with(target_iso);
                if needs_trade {
                    nations[player_index].add_trade_partner(target_iso);
                    nations[target_index].add_trade_partner(player);
                    effect_parts.push("Nuovo Partner Commerciale".into());
                }
            }
            gain
        }
        SummitTrack::Energy => {
            news_category = "energy";
            let gain = js_round(clamp((6.0 + synergy * 6.0) * outcome, 2.0, 16.0));
            let relief = round1(clamp((3.0 + synergy * 3.5) * outcome, 1.5, 8.5));
            let infra = round2(clamp(1.4 * outcome, 0.5, 2.5));
            nations[player_index].add_research_points(0, round1(4.5 * outcome));
            nations[player_index].add_energy_effect(
                "Vertice Energia",
                0.0,
                -relief,
                ENERGY_SUMMIT_DAYS,
            );
            nations[player_index].infrastructure_quality = round2(clamp(
                nations[player_index].infrastructure_quality + infra,
                0.0,
                100.0,
            ));
            effect_parts.push(format!(
                "Prezzi elettrici -{relief:.1} per {ENERGY_SUMMIT_DAYS} giorni"
            ));
            effect_parts.push(format!("+{infra:.1} Infrastrutture"));
            effect_parts.push(format!("+{:.1} pt Accumulo Rete", round1(4.5 * outcome)));
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            if !free {
                if nations[player_index].treasury_b > -25.0 {
                    nations[player_index].treasury_b =
                        round2(nations[player_index].treasury_b - 0.6);
                }
                nations[player_index].shift_groups(&[(SocialGroupId::Greens, -1.5)]);
                effect_parts.push("Contropartita: -$0.6B rete, Ambientalisti -1.5".into());
            }
            if !is_stalled && !sanctioned {
                let needs_energy = !nations[player_index]
                    .energy_partner_isos()
                    .iter()
                    .any(|iso| iso == target_iso);
                if needs_energy {
                    nations[player_index].add_energy_partner(target_iso);
                    nations[target_index].add_energy_partner(player);
                    effect_parts.push("Partner Energetico attivato".into());
                }
            }
            gain
        }
        SummitTrack::Defense => {
            let gain = js_round(clamp((6.0 + synergy * 6.0) * outcome, 2.0, 16.0));
            let mil = round2(clamp((1.4 + synergy * 1.4) * outcome, 0.5, 3.6));
            let stab = round2(1.2 * outcome);
            nations[player_index].add_research_points(2, round1(3.0 * outcome));
            nations[player_index].military_strength = round2(clamp(
                nations[player_index].military_strength + mil,
                0.0,
                100.0,
            ));
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct + stab,
                0.0,
                100.0,
            ));
            nations[player_index].forces.land = round2(clamp(
                nations[player_index].forces.land + 1.2 * outcome,
                0.0,
                100.0,
            ));
            nations[player_index].forces.air = round2(clamp(
                nations[player_index].forces.air + 1.2 * outcome,
                0.0,
                100.0,
            ));
            nations[player_index].forces.sea = round2(clamp(
                nations[player_index].forces.sea + 1.2 * outcome,
                0.0,
                100.0,
            ));
            effect_parts.push(format!("+{mil:.1} Forza Militare"));
            effect_parts.push(format!("+{stab:.1} Stabilità"));
            effect_parts.push(format!("+{:.1} pt Medicina", round1(3.0 * outcome)));
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            if !free && nations[player_index].budget_defense() < 2.0 {
                nations[player_index].nudge_defense_budget(0.2);
                nations[player_index]
                    .shift_groups(&[(SocialGroupId::Youth, -2.5), (SocialGroupId::Greens, -2.5)]);
                effect_parts.push(
                    "Contropartita alleata: +0.2% Spesa Difesa, -2.5 Giovani/Ambientalisti".into(),
                );
            }
            gain
        }
        SummitTrack::Intelligence => {
            news_category = "intelligence";
            let gain = js_round(clamp((5.0 + synergy * 5.0) * outcome, 2.0, 14.0));
            let stab = round2(1.2 * outcome);
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct + stab,
                0.0,
                100.0,
            ));
            if nations[player_index].intel_cyber_sabotage_days > 0 {
                let trim = js_round(10.0 * outcome) as u32;
                nations[player_index].intel_cyber_sabotage_days = nations[player_index]
                    .intel_cyber_sabotage_days
                    .saturating_sub(trim);
            }
            let ip = js_round(clamp((6.0 + synergy * 6.0) * outcome, 3.0, 15.0));
            let intel_delta = js_round(8.0 * outcome);
            intel.add_points(player, ip);
            effect_parts.push(format!("+{ip:.0} Punti Intelligence"));
            effect_parts.push(format!("Dossier +{intel_delta:.0}%"));
            effect_parts.push(format!("+{stab:.1} Stabilità"));
            effect_parts.push(format!("+{gain:.0} Relazioni"));
            if !free {
                let rival = nations
                    .iter()
                    .filter(|n| n.is_major && n.iso_num != player && n.iso_num != target_iso)
                    .min_by(|a, b| {
                        intel
                            .relation(target_iso, &a.iso_num)
                            .partial_cmp(&intel.relation(target_iso, &b.iso_num))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|n| (n.iso_num.clone(), n.name.clone()));
                if let Some((rival_iso, rival_name)) = rival {
                    intel.shift_relation(player, &rival_iso, -4.0);
                    effect_parts.push(format!("Contropartita: -4 Relazioni con {rival_name}"));
                }
            }
            gain
        }
    };
    intel.shift_relation(player, target_iso, rel_gain);
    let effects_summary = effect_parts.join(" • ");
    let headline = format!(
        "{} {host_capital}–{guest_capital}: {outcome_tag} tra {host_name} e {guest_name}",
        track_short_label(track)
    );
    let exchange_outcome = if is_breakthrough {
        "breakthrough"
    } else if is_stalled {
        "stalled"
    } else {
        "positive"
    };
    diplomacy.exchange_log.insert(
        0,
        ExchangeRecord {
            id: format!(
                "exch_{}_{player}_{target_iso}_{day}_{}",
                track_key(track),
                diplomacy.exchanges
            ),
            day,
            date_str: format_italian_date(day),
            host_iso: player.to_string(),
            guest_iso: target_iso.to_string(),
            track,
            host_official_id: host_id.clone(),
            guest_official_id: guest_id.clone(),
            host_official_name: host_name.clone(),
            guest_official_name: guest_name.clone(),
            outcome: exchange_outcome.to_string(),
            headline: headline.clone(),
            effects_summary: effects_summary.clone(),
        },
    );
    diplomacy.exchange_log.truncate(50);
    diplomacy.exchanges += 1;
    diplomacy
        .summit_cooldowns
        .insert(key, day + summit_cooldown(track));
    let mut news = vec![crate::news::NewsDraft {
        day,
        category: news_category,
        severity: "info",
        title: headline.clone(),
        body: format!(
            "Vertice ufficiale ({}) concluso con esito \"{outcome_tag}\". Effetti: {effects_summary}.",
            track_label(track)
        ),
        nation_iso: target_iso.to_string(),
    }];
    if diplomacy.eu_federation_progress >= 100.0 && !diplomacy.eu_federated {
        if let Some(milestone) =
            crate::politics::apply_eu_federation_milestone(player, diplomacy, nations, day)
        {
            news.push(milestone);
        }
    }
    Ok(SummitOutcome {
        message: format!("{outcome_tag}! {host_name} e {guest_name}: {effects_summary}."),
        headline,
        effects_summary,
        news,
    })
}

fn track_short_label(track: SummitTrack) -> &'static str {
    match track {
        SummitTrack::HeadsOfGovernment => "Capi di Governo",
        SummitTrack::Foreign => "Esteri",
        SummitTrack::Economy => "Economia",
        SummitTrack::Energy => "Energia",
        SummitTrack::Defense => "Difesa",
        SummitTrack::Intelligence => "Intelligence",
    }
}

fn track_label(track: SummitTrack) -> &'static str {
    match track {
        SummitTrack::HeadsOfGovernment => "Vertice Capi di Governo",
        SummitTrack::Foreign => "Vertice Esteri",
        SummitTrack::Economy => "Vertice Economia",
        SummitTrack::Energy => "Vertice Energia",
        SummitTrack::Defense => "Vertice Difesa",
        SummitTrack::Intelligence => "Vertice Intelligence",
    }
}

fn opening_proposal(
    player: &str,
    treaties: &[Treaty],
    intel: &IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
) -> Option<Proposal> {
    let preferred = ["578", "724", "250", "276", "826", "840"];
    let partner = preferred.iter().copied().find(|iso| {
        nations.iter().any(|nation| nation.iso_num == *iso)
            && !wars.at_war(player, iso)
            && !intel.sanctions_against(player, iso)
            && !intel.sanctions_against(iso, player)
            && intel.relation(player, iso) >= 20.0
    })?;
    let has_energy = treaties.iter().any(|treaty| {
        treaty.active && treaty.kind == TreatyKind::EnergyCorridor && pair(treaty, player, partner)
    });
    let kind = if has_energy {
        TreatyKind::PreferentialTrade
    } else {
        TreatyKind::EnergyCorridor
    };
    let name = nations
        .iter()
        .find(|nation| nation.iso_num == partner)
        .map(|nation| nation.name.as_str())
        .unwrap_or(partner);
    Some(Proposal {
        id: format!("prop_init_{partner}_{player}_0"),
        from_iso: partner.to_string(),
        to_iso: player.to_string(),
        expires_day: 90,
        kind: ProposalKind::Treaty,
        treaty: Some(kind),
        track: None,
        aid_b: None,
        title: format!("{} con {name}", treaty_label(kind)),
    })
}

fn monthly_proposal(
    player: &str,
    diplomacy: &DiplomacyState,
    intel: &IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
    day: u32,
    player_government: bool,
) -> Option<Proposal> {
    if !player_government {
        return None;
    }
    let incoming = diplomacy
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player)
        .count();
    if incoming >= 3 {
        return None;
    }
    let roll = deterministic_roll(&format!("ai_prop_trigger:{day}:{player}:{incoming}"));
    if roll >= 62.0 {
        return None;
    }
    let mut candidates: Vec<&NationEconomy> = nations
        .iter()
        .filter(|nation| {
            nation.iso_num != player
                && nation.is_major
                && !nation.is_annexed()
                && !diplomacy.proposals.iter().any(|proposal| {
                    proposal.to_iso == player && proposal.from_iso == nation.iso_num
                })
                && !wars.at_war(player, &nation.iso_num)
                && !intel.sanctions_against(player, &nation.iso_num)
                && !intel.sanctions_against(&nation.iso_num, player)
                && intel.relation(player, &nation.iso_num) >= 10.0
        })
        .collect();
    candidates.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    if candidates.is_empty() {
        return None;
    }
    let pick =
        hash_deterministic(&format!("ai_prop_pick:{day}:{player}")) as usize % candidates.len();
    let sender = candidates[pick];
    let rel = intel.relation(player, &sender.iso_num);
    let kinds = [
        TreatyKind::PreferentialTrade,
        TreatyKind::EnergyCorridor,
        TreatyKind::TechExchange,
        TreatyKind::DefensePact,
        TreatyKind::IntelSharing,
        TreatyKind::NonAggression,
    ];
    let open: Vec<TreatyKind> = kinds
        .into_iter()
        .filter(|kind| {
            let taken = diplomacy.treaties.iter().any(|treaty| {
                treaty.active && treaty.kind == *kind && pair(treaty, player, &sender.iso_num)
            });
            !taken && rel >= treaty_min_relation(*kind)
        })
        .collect();
    let kind_roll =
        hash_deterministic(&format!("ai_prop_kind:{day}:{}:{player}", sender.iso_num)) % 100;
    if !open.is_empty() && kind_roll < 60 {
        let index = hash_deterministic(&format!("ai_prop_ttype:{day}:{}", sender.iso_num)) as usize
            % open.len();
        let treaty = open[index];
        return Some(Proposal {
            id: format!("prop_tr_{}_{player}_{day}", sender.iso_num),
            from_iso: sender.iso_num.clone(),
            to_iso: player.to_string(),
            expires_day: day + 90,
            kind: ProposalKind::Treaty,
            treaty: Some(treaty),
            track: None,
            aid_b: None,
            title: format!("Proposta: {} con {}", treaty_label(treaty), sender.name),
        });
    }
    if kind_roll < 86 {
        let tracks = [
            SummitTrack::HeadsOfGovernment,
            SummitTrack::Foreign,
            SummitTrack::Economy,
            SummitTrack::Energy,
            SummitTrack::Defense,
            SummitTrack::Intelligence,
        ];
        let track = tracks[hash_deterministic(&format!("ai_prop_track:{day}:{}", sender.iso_num))
            as usize
            % tracks.len()];
        return Some(Proposal {
            id: format!("prop_sum_{}_{player}_{day}", sender.iso_num),
            from_iso: sender.iso_num.clone(),
            to_iso: player.to_string(),
            expires_day: day + 75,
            kind: ProposalKind::Summit,
            treaty: None,
            track: Some(track),
            aid_b: None,
            title: format!("Invito: vertice con {}", sender.name),
        });
    }
    // Sized on the smaller economy, paid by the sender: who has no cash offers none (#219).
    let player_gdp_b = nations.iter().find(|n| n.iso_num == player)?.gdp_b;
    let aid = crate::events::scale_treasury_b(2.5, sender.gdp_b.min(player_gdp_b));
    if sender.treasury_b < aid {
        return None;
    }
    Some(Proposal {
        id: format!("prop_aid_{}_{player}_{day}", sender.iso_num),
        from_iso: sender.iso_num.clone(),
        to_iso: player.to_string(),
        expires_day: day + 75,
        kind: ProposalKind::AidExchange,
        treaty: None,
        track: None,
        aid_b: Some(aid),
        title: format!("Fondo di Co-Investimento con {}", sender.name),
    })
}

fn official(nation: &NationEconomy, track: SummitTrack, fallback: bool) -> Option<&Politician> {
    let ministry = track_ministry(track);
    if ministry == Ministry::HeadOfGovernment {
        if let Some(head) = nation
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
        {
            return Some(head);
        }
        return fallback.then(|| nation.politicians.first()).flatten();
    }
    if let Some(minister) = nation
        .politicians
        .iter()
        .find(|person| person.ministry == Some(ministry))
    {
        return Some(minister);
    }
    if !fallback {
        return None;
    }
    nation
        .politicians
        .iter()
        .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
        .or_else(|| nation.politicians.first())
}

fn diplomacy_bonus(nation: &NationEconomy) -> f64 {
    crate::cabinet::diplomacy_bonus(nation)
}

fn trait_bonus(official: &Politician, track: SummitTrack) -> f64 {
    let mut bonus = 0.0;
    if official.traits.contains(&TraitId::DiplomaticEnvoy) {
        bonus += 0.1;
    }
    if official.traits.contains(&TraitId::CharismaticOrator) {
        bonus += 0.06;
    }
    if track == SummitTrack::HeadsOfGovernment && official.traits.contains(&TraitId::IronChancellor)
    {
        bonus += 0.08;
    }
    if track == SummitTrack::Economy
        && (official.traits.contains(&TraitId::PragmaticIndustrialist)
            || official.traits.contains(&TraitId::FiscalHawk))
    {
        bonus += 0.09;
    }
    if track == SummitTrack::Energy
        && (official.traits.contains(&TraitId::EnergyTechnocrat)
            || official.traits.contains(&TraitId::GreenVisionary))
    {
        bonus += 0.1;
    }
    if track == SummitTrack::Defense && official.traits.contains(&TraitId::DefenseArchitect) {
        bonus += 0.1;
    }
    if track == SummitTrack::Intelligence && official.traits.contains(&TraitId::Spymaster) {
        bonus += 0.12;
    }
    bonus
}

fn pair(treaty: &Treaty, left: &str, right: &str) -> bool {
    (treaty.a == left && treaty.b == right) || (treaty.a == right && treaty.b == left)
}

fn treaty_label(kind: TreatyKind) -> &'static str {
    treaty_meta(kind).label
}

/// Web `TREATY_CATALOG[kind].allowsSanctions`: only non-aggression may be
/// negotiated/renewed while bilateral sanctions are active.
pub fn treaty_allows_sanctions(kind: TreatyKind) -> bool {
    treaty_meta(kind).allows_sanctions
}

/// Web `evaluateTreatyAcceptance` blocker for sanction regimes.
pub fn treaty_proposal_sanction_block(
    kind: TreatyKind,
    has_sanctions: bool,
    partner_name: &str,
) -> Option<String> {
    (has_sanctions && !treaty_allows_sanctions(kind)).then(|| {
        format!(
            "Sanzioni attive con {partner_name}: revoca le sanzioni prima di proporre questo trattato."
        )
    })
}

/// Web `renewTreaty` sanction guard (web B3-SAN-23).
pub fn treaty_renew_sanction_block(
    kind: TreatyKind,
    has_sanctions: bool,
    partner_name: &str,
) -> Option<String> {
    (has_sanctions && !treaty_allows_sanctions(kind))
        .then(|| format!("Sanzioni attive con {partner_name}: impossibile rinnovare il trattato."))
}

/// Web `evaluateTreatyAcceptance` sanction reason/penalty.
pub fn treaty_acceptance_sanction_penalty(
    kind: TreatyKind,
    has_sanctions: bool,
) -> Option<(&'static str, f64)> {
    if !has_sanctions {
        return None;
    }
    if treaty_allows_sanctions(kind) {
        Some(("Tensioni dovute a sanzioni attive", -14.0))
    } else {
        Some(("Regime di sanzioni bilaterali attivo", -100.0))
    }
}

fn treaty_days(kind: TreatyKind) -> u32 {
    treaty_meta(kind).duration_days
}

fn treaty_min_relation(kind: TreatyKind) -> f64 {
    treaty_meta(kind).min_relation
}

// ============================================================================
// DETAILED TREATY CATALOG, EVALUATION, PROPOSE, REVOKE & RENEW (web 573eaa5)
// ============================================================================

/// UI metadata for a treaty kind (web `TREATY_CATALOG`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreatyMeta {
    pub kind: TreatyKind,
    pub label: &'static str,
    pub short_label: &'static str,
    pub description: &'static str,
    pub political_cost: f64,
    pub treasury_cost_b: f64,
    pub duration_days: u32,
    pub min_relation: f64,
    pub allows_sanctions: bool,
    pub monthly_bonus_summary: &'static str,
    pub requirements_summary: &'static str,
}

/// Web `TREATY_ORDER`: display order of the six bilateral treaties.
pub const TREATY_ORDER: [TreatyKind; 6] = [
    TreatyKind::PreferentialTrade,
    TreatyKind::EnergyCorridor,
    TreatyKind::DefensePact,
    TreatyKind::TechExchange,
    TreatyKind::IntelSharing,
    TreatyKind::NonAggression,
];

/// Web `TREATY_CATALOG[kind]` with Italian labels, costs and summaries.
pub fn treaty_meta(kind: TreatyKind) -> TreatyMeta {
    let (
        label,
        short_label,
        description,
        political_cost,
        treasury_cost_b,
        duration_days,
        min_relation,
        allows_sanctions,
        monthly_bonus_summary,
        requirements_summary,
    ) = match kind {
        TreatyKind::PreferentialTrade => (
            "Accordo Commerciale Preferenziale",
            "Commercio Pref.",
            "Abbatte i dazi bilaterali, integra le filiere manifatturiere e consolida le esportazioni strategiche tra i due Governi.",
            10.0,
            0.0,
            720,
            15.0,
            false,
            "+4% Export bilaterale • +0.08% PIL/anno • -5 bps Spread",
            "Relazioni ≥ +15, nessuna guerra o sanzioni attive",
        ),
        TreatyKind::EnergyCorridor => (
            "Corridoio Energetico",
            "Corridoio Energia",
            "Attiva interconnessioni elettriche dedicate e contratti di fornitura a lungo termine per proteggere la rete dai picchi stagionali.",
            12.0,
            2.0,
            720,
            20.0,
            false,
            "+Capacità elettrica interconnessa • Rete più resiliente • -4 bps Spread",
            "Relazioni ≥ +20, cassa disponibile (-$2.0B), nessuna guerra o sanzioni",
        ),
        TreatyKind::DefensePact => (
            "Patto di Difesa & Co-produzione",
            "Patto Difesa",
            "Coordina gli stati maggiori, avvia programmi congiunti nell’industria aerospaziale e militare e rafforza la deterrenza comune.",
            16.0,
            1.5,
            1080,
            45.0,
            false,
            "+2.5 Forza Militare • +1.2 Stabilità • -5 bps Spread",
            "Relazioni ≥ +45, blocchi compatibili, cassa (-$1.5B), nessuna guerra o sanzioni",
        ),
        TreatyKind::TechExchange => (
            "Scambio Tecnologico & Chip",
            "Scambio Tech",
            "Consorzio bilaterale su semiconduttori, accumulo energetico di rete e laboratori industriali ad alta intensità tecnologica.",
            14.0,
            1.0,
            720,
            30.0,
            false,
            "+2.2 pt/mese Ricerca • +0.06% PIL/anno • +1.5% Export Tech",
            "Relazioni ≥ +30, cassa (-$1.0B), nessuna guerra o sanzioni",
        ),
        TreatyKind::IntelSharing => (
            "Condivisione Intelligence",
            "Intesa Intel",
            "Protocollo classificato di scambio dossier, allerta precoce anti-sabotaggio e difesa cibernetica congiunta tra i servizi.",
            14.0,
            0.0,
            720,
            50.0,
            false,
            "+6 Difesa Controspionaggio • +2 PI/mese Agenzia • +0.8 Stabilità",
            "Relazioni ≥ +50, alta fiducia bilaterale, nessuna guerra o sanzioni",
        ),
        TreatyKind::NonAggression => (
            "Patto di Non Aggressione",
            "Non Aggressione",
            "Impegno diplomatico solenne alla de-escalation strategica e alla risoluzione pacifica delle crisi: rassicura mercati e frontiere.",
            8.0,
            0.0,
            540,
            -25.0,
            true,
            "-8 bps Spread sovrano • +1.5 Stabilità • Distensione progressiva",
            "Relazioni ≥ -25, nessuna guerra attiva (negoziabile anche con rivali)",
        ),
        TreatyKind::Alliance => (
            "Alleanza bilaterale",
            "Alleanza",
            "Impegno reciproco tra due Paesi: chi attacca uno trova anche l’altro. Non fa entrare in nessun blocco.",
            18.0,
            0.0,
            1080,
            60.0,
            false,
            "+2 Forza Militare • +1 Stabilità • Intervento reciproco se uno dei due è attaccato (relazioni ≥ +50)",
            "Relazioni ≥ +60, nessuna guerra o sanzioni attive",
        ),
    };
    TreatyMeta {
        kind,
        label,
        short_label,
        description,
        political_cost,
        treasury_cost_b,
        duration_days,
        min_relation,
        allows_sanctions,
        monthly_bonus_summary,
        requirements_summary,
    }
}

fn treaty_key(kind: TreatyKind) -> &'static str {
    match kind {
        TreatyKind::PreferentialTrade => "preferential_trade",
        TreatyKind::EnergyCorridor => "energy_corridor",
        TreatyKind::DefensePact => "defense_pact",
        TreatyKind::TechExchange => "tech_exchange",
        TreatyKind::IntelSharing => "intel_sharing",
        TreatyKind::NonAggression => "non_aggression",
        TreatyKind::Alliance => "alliance",
    }
}

fn treaty_track(kind: TreatyKind) -> SummitTrack {
    match kind {
        TreatyKind::PreferentialTrade | TreatyKind::TechExchange => SummitTrack::Economy,
        TreatyKind::EnergyCorridor => SummitTrack::Energy,
        TreatyKind::DefensePact | TreatyKind::Alliance => SummitTrack::Defense,
        TreatyKind::IntelSharing => SummitTrack::Intelligence,
        TreatyKind::NonAggression => SummitTrack::Foreign,
    }
}

fn minister_trait_bonus(official: &Politician, kind: TreatyKind) -> f64 {
    let mut bonus = 0.0;
    if official.traits.contains(&TraitId::DiplomaticEnvoy) {
        bonus += 5.0;
    }
    if official.traits.contains(&TraitId::CharismaticOrator) {
        bonus += 3.0;
    }
    match kind {
        TreatyKind::PreferentialTrade
            if official.traits.contains(&TraitId::PragmaticIndustrialist)
                || official.traits.contains(&TraitId::FiscalHawk) =>
        {
            bonus += 4.0;
        }
        TreatyKind::EnergyCorridor
            if official.traits.contains(&TraitId::EnergyTechnocrat)
                || official.traits.contains(&TraitId::GreenVisionary) =>
        {
            bonus += 5.0;
        }
        TreatyKind::DefensePact if official.traits.contains(&TraitId::DefenseArchitect) => {
            bonus += 5.0;
        }
        TreatyKind::IntelSharing if official.traits.contains(&TraitId::Spymaster) => {
            bonus += 5.0;
        }
        TreatyKind::TechExchange if official.traits.contains(&TraitId::PragmaticIndustrialist) => {
            bonus += 4.0;
        }
        _ => {}
    }
    bonus
}

fn compute_ideology_centroid(nation: &NationEconomy) -> (f64, f64, f64) {
    let mut seats_sum = 0.0;
    let mut econ = 0.0;
    let mut social = 0.0;
    let mut green = 0.0;
    for party in &nation.parties {
        if !party.in_coalition {
            continue;
        }
        let weight = (party.seats as f64).max(1.0);
        seats_sum += weight;
        econ += party.econ_axis * weight;
        social += party.social_axis * weight;
        green += party.green_axis * weight;
    }
    if seats_sum > 0.0 {
        return (econ / seats_sum, social / seats_sum, green / seats_sum);
    }
    if let Some(leader) = crate::cabinet::head_of_government(&nation.politicians) {
        return (leader.econ_axis, leader.social_axis, leader.green_axis);
    }
    (0.0, 0.0, 0.0)
}

fn ideology_distance(a: &NationEconomy, b: &NationEconomy) -> f64 {
    let ca = compute_ideology_centroid(a);
    let cb = compute_ideology_centroid(b);
    let de = ca.0 - cb.0;
    let ds = ca.1 - cb.1;
    let dg = ca.2 - cb.2;
    (de * de + ds * ds + dg * dg).sqrt()
}

/// Active treaties between `iso_a` and `iso_b` in either signatory order
/// (web `getTreatiesBetween`).
pub fn get_treaties_between<'a>(
    diplomacy: &'a DiplomacyState,
    iso_a: &str,
    iso_b: &str,
) -> Vec<&'a Treaty> {
    diplomacy
        .treaties
        .iter()
        .filter(|treaty| treaty.active && pair(treaty, iso_a, iso_b))
        .collect()
}

/// Active treaties where `iso` is signatory A or B
/// (web `getNationActiveTreaties`).
#[cfg(test)]
pub fn active_partner_treaties<'a>(diplomacy: &'a DiplomacyState, iso: &str) -> Vec<&'a Treaty> {
    diplomacy
        .treaties
        .iter()
        .filter(|treaty| treaty.active && (treaty.a == iso || treaty.b == iso))
        .collect()
}

/// True while a bilateral alliance binds the two nations.
pub fn are_allied(diplomacy: &DiplomacyState, left: &str, right: &str) -> bool {
    diplomacy.treaties.iter().any(|treaty| {
        treaty.active && treaty.kind == TreatyKind::Alliance && pair(treaty, left, right)
    })
}

fn other_signatory(treaty: &Treaty, iso: &str) -> Option<String> {
    if treaty.a == iso {
        Some(treaty.b.clone())
    } else if treaty.b == iso {
        Some(treaty.a.clone())
    } else {
        None
    }
}

fn treaty_display_title(treaty: &Treaty, nations: &[NationEconomy]) -> String {
    let name_a = nations
        .iter()
        .find(|nation| nation.iso_num == treaty.a)
        .map(|nation| nation.name.as_str())
        .unwrap_or(treaty.a.as_str());
    let name_b = nations
        .iter()
        .find(|nation| nation.iso_num == treaty.b)
        .map(|nation| nation.name.as_str())
        .unwrap_or(treaty.b.as_str());
    format!("{} {}–{}", treaty_label(treaty.kind), name_a, name_b)
}

/// Web `formatSimDate` (UTC date from 1 Jan 2026 + day, Italian month).
pub fn format_italian_date(day: u32) -> String {
    let (year, month, date) = crate::game::GameClock { day }.date_parts();
    format!(
        "{date:02} {} {year}",
        crate::economy::MONTHS_IT[(month - 1) as usize]
    )
}

fn js_num(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

fn signed_int(value: f64) -> String {
    let rounded = js_round(value) as i64;
    if rounded >= 0 {
        format!("+{rounded}")
    } else {
        format!("{rounded}")
    }
}

/// One weighted acceptance factor shown to the UI (web
/// `TreatyAcceptanceReason`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreatyAcceptanceReason {
    pub label: String,
    pub delta: f64,
}

/// Result of evaluating a treaty proposal against the target nation (web
/// `evaluateTreatyAcceptance`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreatyEvaluation {
    pub kind: TreatyKind,
    pub target_iso: String,
    pub probability_pct: u32,
    pub can_propose: bool,
    pub blocker: Option<String>,
    pub reasons: Vec<TreatyAcceptanceReason>,
    pub host_official: Option<String>,
    pub guest_official: Option<String>,
    pub political_cost: f64,
    pub treasury_cost_b: f64,
}

/// Outcome of propose/revoke/renew for the UI (`news` drafts are prepended by
/// the caller, `treaty_index` points into `DiplomacyState.treaties`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreatyActionResult {
    pub ok: bool,
    pub accepted: bool,
    pub message: String,
    pub news: Vec<crate::news::NewsDraft>,
    pub treaty_index: Option<usize>,
}

/// Web `evaluateTreatyAcceptance`: probability, blockers and weighted reasons
/// for proposing `kind` from `player_iso` to `target_iso`.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_treaty_acceptance(
    player_iso: &str,
    target_iso: &str,
    kind: TreatyKind,
    nations: &[NationEconomy],
    intel: &IntelState,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    player_government: bool,
    trust: f64,
) -> TreatyEvaluation {
    let meta = treaty_meta(kind);
    let invalid = || TreatyEvaluation {
        kind,
        target_iso: target_iso.to_string(),
        probability_pct: 0,
        can_propose: false,
        blocker: Some("Nazione di destinazione non valida.".into()),
        reasons: Vec::new(),
        host_official: None,
        guest_official: None,
        political_cost: meta.political_cost,
        treasury_cost_b: meta.treasury_cost_b,
    };
    if target_iso == player_iso {
        return invalid();
    }
    let Some(player) = nations.iter().find(|nation| nation.iso_num == player_iso) else {
        return invalid();
    };
    let Some(target) = nations.iter().find(|nation| nation.iso_num == target_iso) else {
        return invalid();
    };

    let track = treaty_track(kind);
    let host_official = official(player, track, true);
    let guest_official = official(target, track, true);
    let host_official_name = host_official.map(|person| person.full_name());
    let guest_official_name = guest_official.map(|person| person.full_name());

    let rel = js_round(intel.relation(player_iso, target_iso));
    let at_war = wars.at_war(player_iso, target_iso);
    let has_sanctions = intel.sanctions_against(player_iso, target_iso)
        || intel.sanctions_against(target_iso, player_iso);
    let active_between = get_treaties_between(diplomacy, player_iso, target_iso);
    let already_active = active_between.iter().any(|treaty| treaty.kind == kind);

    let mut blocker: Option<String> = None;
    if !player_government {
        blocker = Some(
            "Sei all’opposizione: solo il Governo in carica può negoziare trattati internazionali."
                .into(),
        );
    } else if target.is_annexed() {
        blocker = Some(format!(
            "{} è un territorio annesso e non conduce politica estera autonoma.",
            target.name
        ));
    } else if at_war {
        blocker = Some(format!(
            "Impossibile negoziare trattati con {} durante uno stato di guerra.",
            target.name
        ));
    } else if let Some(sanction_block) =
        treaty_proposal_sanction_block(kind, has_sanctions, &target.name)
    {
        blocker = Some(sanction_block);
    } else if already_active {
        blocker = Some(format!(
            "Esiste già un {} attivo con {}: puoi rinnovarlo dall’elenco.",
            meta.short_label, target.name
        ));
    } else if rel < treaty_min_relation(kind) {
        blocker = Some(format!(
            "Relazioni insufficienti ({}): servono almeno {}.",
            signed_int(rel),
            signed_int(treaty_min_relation(kind))
        ));
    } else if player.political_capital < meta.political_cost {
        blocker = Some(format!(
            "Capitale Politico insufficiente (servono {} CP, disponibili {}).",
            js_num(meta.political_cost),
            js_num(player.political_capital.floor())
        ));
    } else if meta.treasury_cost_b > 0.0 && player.treasury_b - meta.treasury_cost_b < -30.0 {
        blocker = Some(format!(
            "Fondi in cassa insufficienti per l’investimento bilaterale (-{}).",
            crate::economy::format_billions(meta.treasury_cost_b)
        ));
    }

    if at_war || (has_sanctions && !treaty_allows_sanctions(kind)) || target.is_annexed() {
        let label = if at_war {
            "Conflitto armato in corso"
        } else if has_sanctions {
            "Regime di sanzioni bilaterali attivo"
        } else {
            "Territorio non sovrano"
        };
        return TreatyEvaluation {
            kind,
            target_iso: target_iso.to_string(),
            probability_pct: 0,
            can_propose: false,
            blocker,
            reasons: vec![TreatyAcceptanceReason {
                label: label.into(),
                delta: -100.0,
            }],
            host_official: host_official_name,
            guest_official: guest_official_name,
            political_cost: meta.political_cost,
            treasury_cost_b: meta.treasury_cost_b,
        };
    }

    let mut reasons: Vec<TreatyAcceptanceReason> = Vec::new();
    let base = match kind {
        TreatyKind::PreferentialTrade => 34.0,
        TreatyKind::EnergyCorridor => 30.0,
        TreatyKind::DefensePact | TreatyKind::Alliance => 14.0,
        TreatyKind::TechExchange => 24.0,
        TreatyKind::IntelSharing => 10.0,
        TreatyKind::NonAggression => 42.0,
    };
    let mut score = base;
    reasons.push(TreatyAcceptanceReason {
        label: format!("Base negoziale ({})", meta.short_label),
        delta: score,
    });

    let rel_delta = js_round(rel * 0.55);
    if rel_delta != 0.0 {
        score += rel_delta;
        reasons.push(TreatyAcceptanceReason {
            label: format!("Relazioni bilaterali ({})", signed_int(rel)),
            delta: rel_delta,
        });
    }

    let trust_delta = crate::nexus::trust_treaty_points(trust);
    if trust_delta != 0.0 {
        score += trust_delta;
        reasons.push(TreatyAcceptanceReason {
            label: format!("Fiducia del leader ({})", signed_int(js_round(trust))),
            delta: trust_delta,
        });
    }

    let shared_alliances: Vec<&str> = player
        .alliances
        .iter()
        .filter(|alliance| target.alliances.contains(alliance))
        .map(String::as_str)
        .collect();
    if !shared_alliances.is_empty() {
        let mut alliance_bonus = if shared_alliances.len() >= 2 {
            18.0
        } else {
            12.0
        };
        if matches!(kind, TreatyKind::DefensePact | TreatyKind::IntelSharing)
            && shared_alliances
                .iter()
                .any(|alliance| *alliance == "NATO" || *alliance == "UE")
        {
            alliance_bonus += 6.0;
        }
        score += alliance_bonus;
        reasons.push(TreatyAcceptanceReason {
            label: format!("Alleanze condivise ({})", shared_alliances.join(", ")),
            delta: alliance_bonus,
        });
    }

    if let (Some(player_bloc), Some(target_bloc)) = (player.bloc, target.bloc) {
        if player_bloc == target_bloc && player_bloc != BlocId::Nonaligned {
            score += 8.0;
            reasons.push(TreatyAcceptanceReason {
                label: "Allineamento nello stesso blocco geopolitico".into(),
                delta: 8.0,
            });
        } else if (player_bloc == BlocId::Western && target_bloc == BlocId::Eastern)
            || (player_bloc == BlocId::Eastern && target_bloc == BlocId::Western)
        {
            let bloc_drag = if matches!(kind, TreatyKind::DefensePact | TreatyKind::IntelSharing) {
                -32.0
            } else {
                -20.0
            };
            score += bloc_drag;
            reasons.push(TreatyAcceptanceReason {
                label: "Appartenenza a blocchi geopolitici contrapposti".into(),
                delta: bloc_drag,
            });
        }
    }

    let dist = ideology_distance(player, target);
    if dist <= 0.6 {
        score += 7.0;
        reasons.push(TreatyAcceptanceReason {
            label: "Affinità ideologica tra i due esecutivi".into(),
            delta: 7.0,
        });
    } else if dist >= 1.25 {
        let ideo_drag = -js_round(clamp((dist - 1.05) * 11.0, 4.0, 18.0));
        score += ideo_drag;
        reasons.push(TreatyAcceptanceReason {
            label: "Distanza ideologica tra i Governi".into(),
            delta: ideo_drag,
        });
    }

    if let Some((label, delta)) = treaty_acceptance_sanction_penalty(kind, has_sanctions) {
        score += delta;
        reasons.push(TreatyAcceptanceReason {
            label: label.into(),
            delta,
        });
    }

    if let Some(host) = host_official {
        let host_base = js_round(
            (host.competence * 0.55 + host.charisma * 0.45 - 58.0) * 0.36
                + minister_trait_bonus(host, kind)
                + crate::cabinet::compute_modifiers(player).diplomacy_bonus * 12.0,
        );
        if host_base != 0.0 {
            score += host_base;
            reasons.push(TreatyAcceptanceReason {
                label: format!(
                    "Delegazione {} (Comp. {}, Car. {})",
                    host.full_name(),
                    js_num(host.competence),
                    js_num(host.charisma)
                ),
                delta: host_base,
            });
        }
    }

    if let Some(guest) = guest_official {
        let guest_base = js_round(
            (guest.competence * 0.5 + guest.charisma * 0.5 - 58.0) * 0.25
                + if guest.traits.contains(&TraitId::DiplomaticEnvoy) {
                    4.0
                } else {
                    0.0
                },
        );
        if guest_base != 0.0 {
            score += guest_base;
            reasons.push(TreatyAcceptanceReason {
                label: format!(
                    "Controparte {} (Comp. {}, Car. {})",
                    guest.full_name(),
                    js_num(guest.competence),
                    js_num(guest.charisma)
                ),
                delta: guest_base,
            });
        }
    }

    // endowment order: energy, oil/gas, minerals, agriculture, manufacturing, tech, services, defense
    if kind == TreatyKind::EnergyCorridor
        && (target.energy_reserve_ratio >= 1.05 || target.endowment[1] >= 1.0)
    {
        score += 10.0;
        reasons.push(TreatyAcceptanceReason {
            label: format!("Capacità energetica esportabile di {}", target.name),
            delta: 10.0,
        });
    }
    if kind == TreatyKind::TechExchange
        && (target.endowment[5] >= 0.95 || target.budget_research() >= 1.8)
    {
        score += 7.0;
        reasons.push(TreatyAcceptanceReason {
            label: "Complementarità tecnologica e ricerca".into(),
            delta: 7.0,
        });
    }
    if kind == TreatyKind::PreferentialTrade
        && player
            .partner_isos()
            .iter()
            .any(|iso| iso.as_str() == target_iso)
    {
        score += 6.0;
        reasons.push(TreatyAcceptanceReason {
            label: "Canali commerciali già consolidati".into(),
            delta: 6.0,
        });
    }
    if !active_between.is_empty() {
        let count = active_between.len();
        let trust_bonus = (count as f64 * 4.0).min(10.0);
        score += trust_bonus;
        reasons.push(TreatyAcceptanceReason {
            label: format!(
                "Fiducia da {count} {}",
                if count == 1 {
                    "trattato attivo"
                } else {
                    "trattati attivi"
                }
            ),
            delta: trust_bonus,
        });
    }

    let probability_pct = js_round(clamp(score, 5.0, 98.0)) as u32;
    let can_propose = blocker.is_none();
    TreatyEvaluation {
        kind,
        target_iso: target_iso.to_string(),
        probability_pct,
        can_propose,
        blocker,
        reasons,
        host_official: host_official_name,
        guest_official: guest_official_name,
        political_cost: meta.political_cost,
        treasury_cost_b: meta.treasury_cost_b,
    }
}

/// Web `proposeDetailedTreaty`: deterministic roll, acceptance/rejection costs,
/// relation/stability/partner/group effects, news and treaty insertion at index 0.
#[allow(clippy::too_many_arguments)]
pub fn propose_detailed_treaty(
    player: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    day: u32,
    player_government: bool,
    target_iso: &str,
    kind: TreatyKind,
    roll_override: Option<f64>,
    trust: f64,
) -> TreatyActionResult {
    let evaluation = evaluate_treaty_acceptance(
        player,
        target_iso,
        kind,
        nations,
        intel,
        wars,
        diplomacy,
        player_government,
        trust,
    );
    let meta = treaty_meta(kind);
    let player_index = nations.iter().position(|nation| nation.iso_num == player);
    let target_index = nations
        .iter()
        .position(|nation| nation.iso_num == target_iso);
    let (Some(player_index), Some(target_index)) = (player_index, target_index) else {
        return TreatyActionResult {
            ok: false,
            accepted: false,
            message: evaluation
                .blocker
                .unwrap_or_else(|| "Impossibile proporre questo trattato.".into()),
            news: Vec::new(),
            treaty_index: None,
        };
    };
    if !evaluation.can_propose {
        return TreatyActionResult {
            ok: false,
            accepted: false,
            message: evaluation
                .blocker
                .unwrap_or_else(|| "Impossibile proporre questo trattato.".into()),
            news: Vec::new(),
            treaty_index: None,
        };
    }

    let roll = roll_override
        .map(|value| clamp(value, 0.0, 99.99))
        .unwrap_or_else(|| {
            deterministic_roll(&format!(
                "treaty:{day}:{player}:{target_iso}:{}:{}:{}",
                treaty_key(kind),
                diplomacy.treaties.len(),
                js_num(js_round(nations[player_index].political_capital))
            ))
        });
    let accepted = roll < f64::from(evaluation.probability_pct);

    let player_name = nations[player_index].name.clone();
    let player_capital = nations[player_index].capital.clone();
    let target_name = nations[target_index].name.clone();
    let target_capital = nations[target_index].capital.clone();
    let host_label = evaluation
        .host_official
        .clone()
        .unwrap_or_else(|| format!("Delegazione {player_capital}"));
    let guest_label = evaluation
        .guest_official
        .clone()
        .unwrap_or_else(|| format!("Governo di {target_capital}"));

    if !accepted {
        let spent_cp = (meta.political_cost * 0.5).ceil().max(2.0);
        let mut worst: Option<&TreatyAcceptanceReason> = None;
        for reason in &evaluation.reasons {
            if reason.delta < 0.0 && worst.is_none_or(|current| reason.delta < current.delta) {
                worst = Some(reason);
            }
        }
        let worst_reason = worst
            .map(|reason| reason.label.clone())
            .unwrap_or_else(|| "mancata convergenza politica sulle clausole bilaterali".into());
        let pc = nations[player_index].political_capital;
        nations[player_index].political_capital = round2(clamp(pc - spent_cp, 0.0, 100.0));
        intel.shift_relation(player, target_iso, -2.0);
        let news = vec![crate::news::NewsDraft {
            day,
            category: "diplomacy",
            severity: "warning",
            title: format!(
                "{target_capital} respinge il {} proposto da {player_name}",
                meta.short_label
            ),
            body: format!(
                "La delegazione di {guest_label} ha declinato la proposta di {host_label} (probabilità stimata {}%): ostacolo principale \"{worst_reason}\".",
                evaluation.probability_pct
            ),
            nation_iso: target_iso.to_string(),
        }];
        return TreatyActionResult {
            ok: false,
            accepted: false,
            message: format!(
                "{target_name} ha respinto il {} ({}%): {worst_reason}. (-{} CP)",
                meta.label,
                evaluation.probability_pct,
                js_num(spent_cp)
            ),
            news,
            treaty_index: None,
        };
    }

    let level: u8 = if evaluation.probability_pct >= 86 {
        2
    } else {
        1
    };
    let rel_boost = match kind {
        TreatyKind::DefensePact | TreatyKind::IntelSharing => 12.0,
        TreatyKind::NonAggression => 10.0,
        _ => 8.0,
    };
    {
        let nation = &mut nations[player_index];
        nation.political_capital = round2(clamp(
            nation.political_capital - meta.political_cost,
            0.0,
            100.0,
        ));
        nation.treasury_b = round2(nation.treasury_b - meta.treasury_cost_b);
        if kind == TreatyKind::PreferentialTrade {
            nation.add_trade_partner(target_iso);
        }
        if kind == TreatyKind::EnergyCorridor {
            nation.add_energy_partner(target_iso);
        }
        nation.stability_pct = round2(clamp(
            nation.stability_pct
                + if kind == TreatyKind::NonAggression {
                    1.5
                } else {
                    0.8
                },
            0.0,
            100.0,
        ));
        match kind {
            TreatyKind::PreferentialTrade | TreatyKind::TechExchange => {
                nation.shift_groups(&[
                    (SocialGroupId::Business, 2.0),
                    (SocialGroupId::Workers, 1.0),
                ]);
            }
            TreatyKind::EnergyCorridor => {
                nation.shift_groups(&[
                    (SocialGroupId::Business, 1.5),
                    (SocialGroupId::MiddleClass, 1.5),
                ]);
            }
            _ => {}
        }
    }
    {
        let nation = &mut nations[target_index];
        if kind == TreatyKind::PreferentialTrade {
            nation.add_trade_partner(player);
        }
        if kind == TreatyKind::EnergyCorridor {
            nation.add_energy_partner(player);
        }
    }
    intel.shift_relation(player, target_iso, rel_boost);

    let title = format!("{} {}–{}", meta.label, player_name, target_name);
    let news_category = match kind {
        TreatyKind::PreferentialTrade | TreatyKind::TechExchange => "economy",
        TreatyKind::EnergyCorridor => "energy",
        TreatyKind::IntelSharing => "intelligence",
        _ => "diplomacy",
    };
    let news = vec![crate::news::NewsDraft {
        day,
        category: news_category,
        severity: "info",
        title: format!("Trattato firmato: {title}"),
        body: format!(
            "{host_label} ({player_name}) e {guest_label} ({target_name}) ratificano l’intesa di Livello {level}. Effetti: {}.",
            meta.monthly_bonus_summary
        ),
        nation_iso: target_iso.to_string(),
    }];
    diplomacy.treaties.insert(
        0,
        Treaty {
            kind,
            a: player.to_string(),
            b: target_iso.to_string(),
            level,
            expires_day: day + treaty_days(kind),
            active: true,
        },
    );
    TreatyActionResult {
        ok: true,
        accepted: true,
        message: format!(
            "Trattato ratificato con {target_name}: {} (Liv. {level}, +{} relazioni).",
            meta.label,
            js_num(rel_boost)
        ),
        news,
        treaty_index: Some(0),
    }
}

fn failed_treaty_action(message: impl Into<String>) -> TreatyActionResult {
    TreatyActionResult {
        ok: false,
        accepted: false,
        message: message.into(),
        news: Vec::new(),
        treaty_index: None,
    }
}

/// Web `revokeTreaty`: government-only unilateral termination with relation,
/// stability, CP penalty and diplomacy warning news.
pub fn revoke_treaty(
    player: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    day: u32,
    player_government: bool,
    treaty_index: usize,
) -> TreatyActionResult {
    if !player_government {
        return failed_treaty_action(
            "Sei all’opposizione: solo il Governo in carica può revocare trattati internazionali.",
        );
    }
    let Some(treaty) = diplomacy.treaties.get(treaty_index) else {
        return failed_treaty_action("Trattato attivo non trovato.");
    };
    if !treaty.active {
        return failed_treaty_action("Trattato attivo non trovato.");
    }
    let Some(partner_iso) = other_signatory(treaty, player) else {
        return failed_treaty_action("Non sei firmatario di questo trattato.");
    };
    let Some(player_index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return failed_treaty_action("Stato firmatario non trovato.");
    };
    let Some(partner_index) = nations
        .iter()
        .position(|nation| nation.iso_num == partner_iso)
    else {
        return failed_treaty_action("Stato firmatario non trovato.");
    };
    let kind = treaty.kind;
    let title = treaty_display_title(treaty, nations);
    let player_name = nations[player_index].name.clone();
    let partner_name = nations[partner_index].name.clone();
    let rel_penalty = if matches!(
        kind,
        TreatyKind::DefensePact | TreatyKind::IntelSharing | TreatyKind::Alliance
    ) {
        -15.0
    } else {
        -10.0
    };
    let cp_cost = nations[player_index].political_capital.min(3.0);
    {
        let nation = &mut nations[player_index];
        nation.political_capital = round2(clamp(nation.political_capital - cp_cost, 0.0, 100.0));
        let stability_loss = if matches!(kind, TreatyKind::DefensePact | TreatyKind::Alliance) {
            1.5
        } else {
            0.5
        };
        nation.stability_pct = round2(clamp(nation.stability_pct - stability_loss, 0.0, 100.0));
    }
    intel.shift_relation(player, &partner_iso, rel_penalty);
    diplomacy.treaties[treaty_index].active = false;
    diplomacy.initiative.remember(
        &partner_iso,
        player,
        crate::initiative::MemoryKind::Betrayal,
        day,
    );
    let news = vec![crate::news::NewsDraft {
        day,
        category: "diplomacy",
        severity: "warning",
        title: format!("{player_name} revoca il trattato con {partner_name}"),
        body: format!(
            "Interrotto unilateralmente \"{title}\". Le relazioni bilaterali scendono di {} punti.",
            js_num(rel_penalty.abs())
        ),
        nation_iso: partner_iso,
    }];
    TreatyActionResult {
        ok: true,
        accepted: false,
        message: format!(
            "Trattato \"{title}\" revocato ({} relazioni con {partner_name}).",
            js_num(rel_penalty)
        ),
        news,
        treaty_index: Some(treaty_index),
    }
}

/// Web `renewTreaty`: government-only extension/upgrade with reduced CP and
/// treasury costs, war/sanction guards and diplomacy info news.
#[allow(clippy::too_many_arguments)]
pub fn renew_treaty(
    player: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    day: u32,
    player_government: bool,
    treaty_index: usize,
) -> TreatyActionResult {
    if !player_government {
        return failed_treaty_action(
            "Sei all’opposizione: solo il Governo in carica può rinnovare i trattati.",
        );
    }
    let Some(treaty) = diplomacy.treaties.get(treaty_index) else {
        return failed_treaty_action("Trattato attivo non trovato.");
    };
    if !treaty.active {
        return failed_treaty_action("Trattato attivo non trovato.");
    }
    let Some(partner_iso) = other_signatory(treaty, player) else {
        return failed_treaty_action("Non sei firmatario di questo trattato.");
    };
    let Some(player_index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return failed_treaty_action("Stato firmatario non trovato.");
    };
    let Some(partner_index) = nations
        .iter()
        .position(|nation| nation.iso_num == partner_iso)
    else {
        return failed_treaty_action("Stato firmatario non trovato.");
    };
    let kind = treaty.kind;
    let level = treaty.level;
    let expires_day = treaty.expires_day;
    let title = treaty_display_title(treaty, nations);
    let meta = treaty_meta(kind);
    let player_name = nations[player_index].name.clone();
    let partner_name = nations[partner_index].name.clone();

    if wars.at_war(player, &partner_iso) {
        return failed_treaty_action(format!(
            "Impossibile rinnovare un trattato in stato di guerra con {partner_name}."
        ));
    }
    let has_sanctions = intel.sanctions_against(player, &partner_iso)
        || intel.sanctions_against(&partner_iso, player);
    if let Some(block) = treaty_renew_sanction_block(kind, has_sanctions, &partner_name) {
        return failed_treaty_action(block);
    }

    let cp_cost = js_round(meta.political_cost * 0.6).max(5.0);
    let treasury_cost_b = round2(meta.treasury_cost_b * 0.5);
    if nations[player_index].political_capital < cp_cost {
        return failed_treaty_action(format!(
            "Capitale Politico insufficiente per il rinnovo (servono {} CP).",
            js_num(cp_cost)
        ));
    }
    if treasury_cost_b > 0.0 && nations[player_index].treasury_b - treasury_cost_b < -30.0 {
        return failed_treaty_action(format!(
            "Fondi in cassa insufficienti per il rinnovo (-{}).",
            crate::economy::format_billions(treasury_cost_b)
        ));
    }

    let rel = intel.relation(player, &partner_iso);
    let max_expiry = day + meta.duration_days * 2;
    let next_expiry = max_expiry.min(day.max(expires_day) + meta.duration_days);
    let can_upgrade = level < 3 && rel >= meta.min_relation + 20.0;
    let next_level = if can_upgrade { level + 1 } else { level };
    let upgraded_note = if can_upgrade {
        format!(" Potenziato al Livello {next_level}!")
    } else {
        String::new()
    };

    {
        let nation = &mut nations[player_index];
        nation.political_capital = round2(clamp(nation.political_capital - cp_cost, 0.0, 100.0));
        nation.treasury_b = round2(nation.treasury_b - treasury_cost_b);
    }
    intel.shift_relation(player, &partner_iso, 5.0);
    diplomacy.treaties[treaty_index].expires_day = next_expiry;
    diplomacy.treaties[treaty_index].level = next_level;

    let expiry_date = format_italian_date(next_expiry);
    let news = vec![crate::news::NewsDraft {
        day,
        category: "diplomacy",
        severity: "info",
        title: format!("Rinnovato trattato: {title}"),
        body: format!(
            "{player_name} e {partner_name} estendono l’intesa bilaterale fino al {expiry_date}.{upgraded_note}"
        ),
        nation_iso: partner_iso,
    }];
    TreatyActionResult {
        ok: true,
        accepted: false,
        message: format!("Trattato rinnovato fino al {expiry_date} (+5 relazioni).{upgraded_note}"),
        news,
        treaty_index: Some(treaty_index),
    }
}

fn track_ministry(track: SummitTrack) -> Ministry {
    match track {
        SummitTrack::HeadsOfGovernment => Ministry::HeadOfGovernment,
        SummitTrack::Foreign => Ministry::Foreign,
        SummitTrack::Economy => Ministry::Economy,
        SummitTrack::Energy => Ministry::Energy,
        SummitTrack::Defense => Ministry::Defense,
        SummitTrack::Intelligence => Ministry::Intelligence,
    }
}

fn track_key(track: SummitTrack) -> &'static str {
    match track {
        SummitTrack::HeadsOfGovernment => "heads_of_government",
        SummitTrack::Foreign => "foreign",
        SummitTrack::Economy => "economy",
        SummitTrack::Energy => "energy",
        SummitTrack::Defense => "defense",
        SummitTrack::Intelligence => "intelligence",
    }
}

fn summit_cost(track: SummitTrack) -> (f64, f64) {
    match track {
        SummitTrack::HeadsOfGovernment => (10.0, 0.5),
        SummitTrack::Foreign => (6.0, 0.0),
        SummitTrack::Economy => (7.0, 0.0),
        SummitTrack::Energy => (7.0, 0.5),
        SummitTrack::Defense => (8.0, 0.5),
        SummitTrack::Intelligence => (8.0, 0.0),
    }
}

fn summit_cooldown(track: SummitTrack) -> u32 {
    match track {
        SummitTrack::HeadsOfGovernment => 60,
        SummitTrack::Foreign => 45,
        SummitTrack::Economy | SummitTrack::Energy => 50,
        SummitTrack::Defense | SummitTrack::Intelligence => 55,
    }
}

fn hash_deterministic(seed: &str) -> u32 {
    let mut hash = 2_166_136_261u32;
    for byte in seed.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

fn deterministic_roll(seed: &str) -> f64 {
    f64::from(hash_deterministic(seed) % 10_000) / 100.0
}

/// Raw opening treaties from the world seed (pre-Day-0 sync). Loaded without
/// touching `economy_for`/`DiplomacyState` so the Day-0 economy snapshot can
/// compute treaty modifiers without recursion.
pub(crate) fn opening_treaties() -> &'static [Treaty] {
    static TREATIES: OnceLock<Vec<Treaty>> = OnceLock::new();
    TREATIES.get_or_init(|| {
        read_opening_treaties().unwrap_or_else(|err| panic!("world_2026.json diplomacy: {err}"))
    })
}

fn read_opening_treaties() -> Result<Vec<Treaty>, String> {
    let text = include_str!("../assets/world_2026.json");
    let file: DiplomacyFile = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if file.treaties.len() != 12 {
        return Err(format!("expected 12 treaties, got {}", file.treaties.len()));
    }
    Ok(file.treaties)
}

fn opening() -> &'static DiplomacyState {
    static DIPLOMACY: OnceLock<DiplomacyState> = OnceLock::new();
    DIPLOMACY.get_or_init(|| {
        let treaties = opening_treaties().to_vec();
        let nations: Vec<NationEconomy> = crate::economy::world_isos()
            .filter_map(crate::economy::economy_for)
            .collect();
        let intel = IntelState::default();
        let wars = ActiveWars::default();
        let mut proposals = Vec::new();
        if let Some(proposal) = opening_proposal(
            crate::economy::PlayerNation::default().iso(),
            &treaties,
            &intel,
            &wars,
            &nations,
        ) {
            proposals.push(proposal);
        }
        DiplomacyState {
            treaties,
            proposals,
            exchanges: 0,
            exchange_log: Vec::new(),
            summit_cooldowns: HashMap::new(),
            aid_ready: BTreeMap::new(),
            eu_federation_progress: opening_eu_progress(),
            eu_federated: false,
            initiative: Default::default(),
        }
    })
}

#[derive(Deserialize)]
struct DiplomacyFile {
    treaties: Vec<Treaty>,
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
    use crate::campaign::CampaignState;
    use crate::economy::{world_isos, ClimateState, GlobalMarket};
    use crate::events::EventState;
    use crate::game::GameClock;

    fn ids(diplomacy: &DiplomacyState) -> Vec<String> {
        diplomacy
            .proposals
            .iter()
            .map(|proposal| proposal.id.clone())
            .collect()
    }

    #[test]
    fn italy_proposals_match_typescript_through_day_90() {
        let _web = crate::game::WebCalendar::start();
        let opening = DiplomacyState::default();
        assert_eq!(ids(&opening), vec!["prop_init_578_380_0".to_string()]);
        assert_eq!(
            opening.proposals[0].treaty,
            Some(TreatyKind::EnergyCorridor)
        );

        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = world_isos()
            .map(|iso| crate::economy::economy_for(iso).expect(iso))
            .collect::<Vec<_>>();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = CampaignState::default();
        let mut events = EventState::default();
        for day in 1..=90 {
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
                &mut || 0.99,
            );
            if day == 30 {
                assert_eq!(
                    ids(&diplomacy),
                    vec![
                        "prop_sum_372_380_30".to_string(),
                        "prop_init_578_380_0".to_string()
                    ]
                );
                assert_eq!(diplomacy.proposals[0].track, Some(SummitTrack::Economy));
            }
            if day == 60 {
                assert_eq!(
                    ids(&diplomacy),
                    vec![
                        "prop_aid_250_380_60".to_string(),
                        "prop_sum_372_380_30".to_string(),
                        "prop_init_578_380_0".to_string()
                    ]
                );
                assert_eq!(diplomacy.proposals[0].aid_b, Some(2.5));
            }
            if day == 90 {
                assert_eq!(
                    ids(&diplomacy),
                    vec![
                        "prop_aid_250_380_60".to_string(),
                        "prop_sum_372_380_30".to_string()
                    ]
                );
            }
        }
    }
}

#[cfg(test)]
mod b3_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    fn world() -> (DiplomacyState, IntelState, ActiveWars, Vec<NationEconomy>) {
        (
            DiplomacyState::default(),
            IntelState::default(),
            ActiveWars::default(),
            world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        )
    }

    #[test]
    fn summit_eu_boost_matches_web_even_with_sanctions() {
        // Heads of government breakthrough: +6% UE progress and effects summary.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        intel.set_relation_pair("380", "250", 70.0);
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::HeadsOfGovernment,
            false,
            Some(1.0),
            0.0,
        )
        .expect("breakthrough");
        assert_eq!(diplomacy.eu_federation_progress, 56.0);
        assert!(outcome.effects_summary.contains("+6% Unità UE"));
        assert!(outcome.message.starts_with("Svolta Strategica!"));
        assert!(!outcome.news.is_empty());

        // Positive outcome: +4%.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        intel.set_relation_pair("380", "250", 70.0);
        hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::HeadsOfGovernment,
            false,
            Some(80.0),
            0.0,
        )
        .expect("positive");
        assert_eq!(diplomacy.eu_federation_progress, 54.0);

        // Stalled outcome: +1%.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::HeadsOfGovernment,
            false,
            Some(99.0),
            0.0,
        )
        .expect("stalled");
        assert_eq!(diplomacy.eu_federation_progress, 51.0);
        assert!(outcome.effects_summary.contains("+1% Unità UE"));

        // Sanctioned pairs still receive the EU boost (web B3-EU-23).
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        intel.set_relation_pair("380", "250", 70.0);
        intel.add_sanction("380", "250");
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::HeadsOfGovernment,
            false,
            Some(1.0),
            0.0,
        )
        .expect("sanctioned breakthrough");
        assert_eq!(diplomacy.eu_federation_progress, 56.0);
        assert!(outcome.effects_summary.contains("+6% Unità UE"));
    }

    #[test]
    fn foreign_summit_eu_boost_and_milestone_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        intel.set_relation_pair("380", "250", 70.0);
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::Foreign,
            false,
            Some(50.0),
            0.0,
        )
        .expect("foreign positive");
        assert_eq!(diplomacy.eu_federation_progress, 52.0);
        assert!(outcome.effects_summary.contains("+2% Unità UE"));

        // Stalled foreign summit grants no EU progress.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::Foreign,
            false,
            Some(99.0),
            0.0,
        )
        .expect("foreign stalled");
        assert_eq!(diplomacy.eu_federation_progress, 50.0);
        assert!(!outcome.effects_summary.contains("Unità UE"));

        // Sanctioned foreign positive still grants +2.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 50.0;
        intel.add_sanction("380", "250");
        hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::Foreign,
            false,
            Some(50.0),
            0.0,
        )
        .expect("sanctioned foreign positive");
        assert_eq!(diplomacy.eu_federation_progress, 52.0);

        // Reaching 100 via a summit fires the federation milestone news.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.eu_federation_progress = 98.0;
        intel.set_relation_pair("380", "250", 70.0);
        let outcome = hold_summit_roll(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            "250",
            SummitTrack::HeadsOfGovernment,
            false,
            Some(1.0),
            0.0,
        )
        .expect("milestone summit");
        assert_eq!(diplomacy.eu_federation_progress, 100.0);
        assert!(diplomacy.eu_federated);
        assert!(outcome
            .news
            .iter()
            .any(|draft| draft.title == "EVENTO STORICO: Proclamati gli Stati Uniti d’Europa!"));
        let italy = nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy.gdp_b, 2512.2);
    }
}

#[cfg(test)]
mod b3_treaty_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    fn world() -> (DiplomacyState, IntelState, ActiveWars, Vec<NationEconomy>) {
        (
            DiplomacyState::default(),
            IntelState::default(),
            ActiveWars::default(),
            world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        )
    }

    fn treaty_proposal(kind: TreatyKind) -> Proposal {
        Proposal {
            id: "prop_sanction_test".into(),
            from_iso: "250".into(),
            to_iso: "380".into(),
            expires_day: 90,
            kind: ProposalKind::Treaty,
            treaty: Some(kind),
            track: None,
            aid_b: None,
            title: "Proposta".into(),
        }
    }

    #[test]
    fn treaties_block_sanctioned_pairs_except_non_aggression() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let before_preferential = diplomacy
            .treaties
            .iter()
            .filter(|treaty| treaty.active && treaty.kind == TreatyKind::PreferentialTrade)
            .count();
        intel.add_sanction("380", "250");
        diplomacy
            .proposals
            .push(treaty_proposal(TreatyKind::PreferentialTrade));
        let err = respond_with_news(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            true,
            "prop_sanction_test",
            true,
            0.0,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "Sanzioni attive con Francia: revoca le sanzioni prima di proporre questo trattato."
        );
        assert_eq!(
            diplomacy
                .treaties
                .iter()
                .filter(|treaty| treaty.active && treaty.kind == TreatyKind::PreferentialTrade)
                .count(),
            before_preferential
        );

        // Non-aggression is allowed even with active sanctions.
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        intel.add_sanction("380", "250");
        diplomacy
            .proposals
            .push(treaty_proposal(TreatyKind::NonAggression));
        let drafts = respond_with_news(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            0,
            true,
            "prop_sanction_test",
            true,
            0.0,
        )
        .expect("non aggression accepted");
        assert!(drafts.is_empty());
        assert!(diplomacy
            .treaties
            .iter()
            .any(|treaty| treaty.active && treaty.kind == TreatyKind::NonAggression));

        assert_eq!(
            treaty_renew_sanction_block(TreatyKind::DefensePact, true, "Francia").as_deref(),
            Some("Sanzioni attive con Francia: impossibile rinnovare il trattato.")
        );
        assert!(treaty_renew_sanction_block(TreatyKind::NonAggression, true, "Francia").is_none());
        assert_eq!(
            treaty_acceptance_sanction_penalty(TreatyKind::PreferentialTrade, true),
            Some(("Regime di sanzioni bilaterali attivo", -100.0))
        );
        assert_eq!(
            treaty_acceptance_sanction_penalty(TreatyKind::NonAggression, true),
            Some(("Tensioni dovute a sanzioni attive", -14.0))
        );
        assert!(
            treaty_proposal_sanction_block(TreatyKind::DefensePact, false, "Francia").is_none()
        );
    }

    #[test]
    fn summit_track_metadata_and_cooldown_helpers_match_web_catalog() {
        assert_eq!(SummitTrack::ORDER.len(), 6);
        let hog = SummitTrack::HeadsOfGovernment.meta();
        assert_eq!(hog.label, "Vertice Capi di Governo");
        assert_eq!(hog.short_label, "Capi di Governo");
        assert_eq!(hog.political_cost, 10.0);
        assert_eq!(hog.treasury_cost_b, 0.5);
        assert_eq!(hog.cooldown_days, 60);
        let costs: Vec<(f64, f64)> = SummitTrack::ORDER
            .iter()
            .map(|track| {
                let meta = track.meta();
                (meta.political_cost, meta.treasury_cost_b)
            })
            .collect();
        assert_eq!(
            costs,
            vec![
                (10.0, 0.5),
                (6.0, 0.0),
                (7.0, 0.0),
                (7.0, 0.5),
                (8.0, 0.5),
                (8.0, 0.0),
            ]
        );
        let cooldowns: Vec<u32> = SummitTrack::ORDER
            .iter()
            .map(|track| track.meta().cooldown_days)
            .collect();
        assert_eq!(cooldowns, vec![60, 45, 50, 50, 55, 55]);
        assert!(SummitTrack::ORDER
            .iter()
            .all(|track| !track.meta().effects_preview.is_empty()));

        let mut diplomacy = DiplomacyState::default();
        diplomacy.summit_cooldowns.insert("energy:076".into(), 120);
        assert_eq!(
            summit_cooldown_remaining(&diplomacy, "076", SummitTrack::Energy, 40),
            80
        );
        assert_eq!(
            summit_cooldown_remaining(&diplomacy, "076", SummitTrack::Energy, 120),
            0
        );
        assert_eq!(
            summit_cooldown_remaining(&diplomacy, "076", SummitTrack::Defense, 40),
            0
        );
        assert_eq!(
            summit_track_short_label(SummitTrack::Intelligence),
            "Intelligence"
        );
        assert_eq!(
            treaty_kind_label(TreatyKind::EnergyCorridor),
            "Corridoio Energetico"
        );
    }
}

#[cfg(test)]
mod detailed_treaty_tests {
    use super::*;
    use crate::blocs::BlocId;
    use crate::economy::{economy_for, world_isos};
    use crate::war::OccupationKind;

    fn world() -> (DiplomacyState, IntelState, ActiveWars, Vec<NationEconomy>) {
        (
            DiplomacyState::default(),
            IntelState::default(),
            ActiveWars::default(),
            world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        )
    }

    fn nation_index(nations: &[NationEconomy], iso: &str) -> usize {
        nations
            .iter()
            .position(|nation| nation.iso_num == iso)
            .expect("nation")
    }

    fn group_approval(nation: &NationEconomy, id: SocialGroupId) -> f64 {
        nation
            .social_groups
            .iter()
            .find(|group| group.id == id)
            .expect("social group")
            .approval
    }

    fn war_between(left: &str, right: &str) -> ActiveWars {
        let mut wars = ActiveWars::default();
        let mut front = wars.fronts[0].clone();
        front.attacker = left.to_string();
        front.defender = right.to_string();
        wars.fronts.push(front);
        wars
    }

    fn assert_reason(evaluation: &TreatyEvaluation, label: &str, delta: f64) {
        let reason = evaluation
            .reasons
            .iter()
            .find(|reason| reason.label == label)
            .unwrap_or_else(|| panic!("missing reason {label}: {:?}", evaluation.reasons));
        assert_eq!(reason.delta, delta, "delta for {label}");
    }

    #[test]
    fn treaty_catalog_matches_web() {
        assert_eq!(
            TREATY_ORDER,
            [
                TreatyKind::PreferentialTrade,
                TreatyKind::EnergyCorridor,
                TreatyKind::DefensePact,
                TreatyKind::TechExchange,
                TreatyKind::IntelSharing,
                TreatyKind::NonAggression,
            ]
        );
        let metas: Vec<TreatyMeta> = TREATY_ORDER.iter().map(|kind| treaty_meta(*kind)).collect();
        let labels: Vec<&str> = metas.iter().map(|meta| meta.label).collect();
        assert_eq!(
            labels,
            vec![
                "Accordo Commerciale Preferenziale",
                "Corridoio Energetico",
                "Patto di Difesa & Co-produzione",
                "Scambio Tecnologico & Chip",
                "Condivisione Intelligence",
                "Patto di Non Aggressione",
            ]
        );
        let short_labels: Vec<&str> = metas.iter().map(|meta| meta.short_label).collect();
        assert_eq!(
            short_labels,
            vec![
                "Commercio Pref.",
                "Corridoio Energia",
                "Patto Difesa",
                "Scambio Tech",
                "Intesa Intel",
                "Non Aggressione",
            ]
        );
        let political: Vec<f64> = metas.iter().map(|meta| meta.political_cost).collect();
        assert_eq!(political, vec![10.0, 12.0, 16.0, 14.0, 14.0, 8.0]);
        let treasury: Vec<f64> = metas.iter().map(|meta| meta.treasury_cost_b).collect();
        assert_eq!(treasury, vec![0.0, 2.0, 1.5, 1.0, 0.0, 0.0]);
        let durations: Vec<u32> = metas.iter().map(|meta| meta.duration_days).collect();
        assert_eq!(durations, vec![720, 720, 1080, 720, 720, 540]);
        let relations: Vec<f64> = metas.iter().map(|meta| meta.min_relation).collect();
        assert_eq!(relations, vec![15.0, 20.0, 45.0, 30.0, 50.0, -25.0]);
        let sanctions: Vec<bool> = metas.iter().map(|meta| meta.allows_sanctions).collect();
        assert_eq!(sanctions, vec![false, false, false, false, false, true]);
        for (kind, meta) in TREATY_ORDER.iter().zip(&metas) {
            assert_eq!(meta.kind, *kind);
            assert!(!meta.description.is_empty());
            assert!(!meta.monthly_bonus_summary.is_empty());
            assert!(!meta.requirements_summary.is_empty());
            assert_eq!(treaty_days(*kind), meta.duration_days);
            assert_eq!(treaty_min_relation(*kind), meta.min_relation);
            assert_eq!(treaty_allows_sanctions(*kind), meta.allows_sanctions);
            assert_eq!(treaty_kind_label(*kind), meta.label);
        }
        let trade = treaty_meta(TreatyKind::PreferentialTrade);
        assert_eq!(
            trade.description,
            "Abbatte i dazi bilaterali, integra le filiere manifatturiere e consolida le esportazioni strategiche tra i due Governi."
        );
        assert_eq!(
            trade.monthly_bonus_summary,
            "+4% Export bilaterale • +0.08% PIL/anno • -5 bps Spread"
        );
        assert_eq!(
            trade.requirements_summary,
            "Relazioni ≥ +15, nessuna guerra o sanzioni attive"
        );
        let defense = treaty_meta(TreatyKind::DefensePact);
        assert!(defense.description.contains("nell’industria aerospaziale"));
        assert_eq!(
            defense.monthly_bonus_summary,
            "+2.5 Forza Militare • +1.2 Stabilità • -5 bps Spread"
        );
        let non_aggression = treaty_meta(TreatyKind::NonAggression);
        assert_eq!(
            non_aggression.requirements_summary,
            "Relazioni ≥ -25, nessuna guerra attiva (negoziabile anche con rivali)"
        );
        assert_eq!(
            non_aggression.monthly_bonus_summary,
            "-8 bps Spread sovrano • +1.5 Stabilità • Distensione progressiva"
        );
    }

    #[test]
    fn evaluate_treaty_acceptance_italy_spain_matches_web() {
        let (diplomacy, intel, wars, nations) = world();
        let evaluation = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(evaluation.kind, TreatyKind::PreferentialTrade);
        assert_eq!(evaluation.target_iso, "724");
        assert_eq!(evaluation.probability_pct, 98);
        assert!(evaluation.can_propose);
        assert_eq!(evaluation.blocker, None);
        assert_eq!(evaluation.host_official.as_deref(), Some("Lorenzo Conti"));
        assert_eq!(evaluation.guest_official.as_deref(), Some("Lucia Morales"));
        assert_eq!(evaluation.political_cost, 10.0);
        assert_eq!(evaluation.treasury_cost_b, 0.0);
        let labels_deltas: Vec<(&str, f64)> = evaluation
            .reasons
            .iter()
            .map(|reason| (reason.label.as_str(), reason.delta))
            .collect();
        assert_eq!(
            labels_deltas,
            vec![
                ("Base negoziale (Commercio Pref.)", 34.0),
                ("Relazioni bilaterali (+78)", 43.0),
                ("Alleanze condivise (UE, NATO)", 18.0),
                ("Distanza ideologica tra i Governi", -8.0),
                ("Delegazione Lorenzo Conti (Comp. 90, Car. 64)", 17.0),
                ("Controparte Lucia Morales (Comp. 87, Car. 74)", 6.0),
                ("Canali commerciali già consolidati", 6.0),
            ]
        );

        let defense = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::DefensePact,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(defense.probability_pct, 95);
        assert_eq!(defense.host_official.as_deref(), Some("Marco Valeri"));
        assert_reason(&defense, "Alleanze condivise (UE, NATO)", 24.0);

        let tech = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::TechExchange,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(tech.probability_pct, 98);
        assert_reason(&tech, "Complementarità tecnologica e ricerca", 7.0);

        let intel_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::IntelSharing,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(intel_eval.probability_pct, 90);
        assert_reason(&intel_eval, "Alleanze condivise (UE, NATO)", 24.0);

        let mut intel_20 = intel.clone();
        intel_20.set_relation_pair("380", "724", 20.0);
        let energy = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::EnergyCorridor,
            &nations,
            &intel_20,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(energy.probability_pct, 81);
        assert_reason(&energy, "Relazioni bilaterali (+20)", 11.0);
        assert_reason(&energy, "Capacità energetica esportabile di Spagna", 10.0);
    }

    #[test]
    fn evaluate_treaty_acceptance_blockers_match_web() {
        let (diplomacy, intel, wars, nations) = world();
        let italy_index = nation_index(&nations, "380");
        let spain_index = nation_index(&nations, "724");

        for target in ["380", "999"] {
            let invalid = evaluate_treaty_acceptance(
                "380",
                target,
                TreatyKind::PreferentialTrade,
                &nations,
                &intel,
                &wars,
                &diplomacy,
                true,
                0.0,
            );
            assert_eq!(invalid.probability_pct, 0);
            assert!(!invalid.can_propose);
            assert_eq!(
                invalid.blocker.as_deref(),
                Some("Nazione di destinazione non valida.")
            );
            assert!(invalid.reasons.is_empty());
            assert_eq!(invalid.host_official, None);
            assert_eq!(invalid.guest_official, None);
            assert_eq!(invalid.political_cost, 10.0);
        }

        let opposition = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            false,
            0.0,
        );
        assert!(!opposition.can_propose);
        assert_eq!(
            opposition.blocker.as_deref(),
            Some(
                "Sei all’opposizione: solo il Governo in carica può negoziare trattati internazionali."
            )
        );
        assert!(opposition.probability_pct > 0);

        let duplicate = evaluate_treaty_acceptance(
            "380",
            "276",
            TreatyKind::TechExchange,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(!duplicate.can_propose);
        assert_eq!(
            duplicate.blocker.as_deref(),
            Some("Esiste già un Scambio Tech attivo con Germania: puoi rinnovarlo dall’elenco.")
        );

        let mut annexed = nations.clone();
        annexed[spain_index].occupation = Some(OccupationKind::Annexed);
        let annexed_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &annexed,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(annexed_eval.probability_pct, 0);
        assert!(!annexed_eval.can_propose);
        assert_eq!(
            annexed_eval.blocker.as_deref(),
            Some("Spagna è un territorio annesso e non conduce politica estera autonoma.")
        );
        assert_eq!(
            annexed_eval.reasons,
            vec![TreatyAcceptanceReason {
                label: "Territorio non sovrano".into(),
                delta: -100.0,
            }]
        );
        assert_eq!(annexed_eval.host_official.as_deref(), Some("Lorenzo Conti"));

        let war_world = war_between("380", "724");
        let war_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &nations,
            &intel,
            &war_world,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(war_eval.probability_pct, 0);
        assert!(!war_eval.can_propose);
        assert_eq!(
            war_eval.blocker.as_deref(),
            Some("Impossibile negoziare trattati con Spagna durante uno stato di guerra.")
        );
        assert_eq!(
            war_eval.reasons,
            vec![TreatyAcceptanceReason {
                label: "Conflitto armato in corso".into(),
                delta: -100.0,
            }]
        );

        let sanctioned_defense = evaluate_treaty_acceptance(
            "380",
            "643",
            TreatyKind::DefensePact,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_eq!(sanctioned_defense.probability_pct, 0);
        assert!(!sanctioned_defense.can_propose);
        assert_eq!(
            sanctioned_defense.blocker.as_deref(),
            Some(
                "Sanzioni attive con Russia: revoca le sanzioni prima di proporre questo trattato."
            )
        );
        assert_eq!(
            sanctioned_defense.reasons,
            vec![TreatyAcceptanceReason {
                label: "Regime di sanzioni bilaterali attivo".into(),
                delta: -100.0,
            }]
        );

        let mut thawed = intel.clone();
        thawed.set_relation_pair("380", "643", -10.0);
        let non_aggression = evaluate_treaty_acceptance(
            "380",
            "643",
            TreatyKind::NonAggression,
            &nations,
            &thawed,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(non_aggression.can_propose);
        assert_eq!(non_aggression.blocker, None);
        assert!(non_aggression.probability_pct > 0);
        assert_reason(&non_aggression, "Tensioni dovute a sanzioni attive", -14.0);

        let mut cold = intel.clone();
        cold.set_relation_pair("380", "724", -10.0);
        let relations_block = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &nations,
            &cold,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(!relations_block.can_propose);
        assert_eq!(
            relations_block.blocker.as_deref(),
            Some("Relazioni insufficienti (-10): servono almeno +15.")
        );

        let mut poor = nations.clone();
        poor[italy_index].political_capital = 5.9;
        let cp_block = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &poor,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(!cp_block.can_propose);
        assert_eq!(
            cp_block.blocker.as_deref(),
            Some("Capitale Politico insufficiente (servono 10 CP, disponibili 5).")
        );

        let mut broke = nations.clone();
        broke[italy_index].political_capital = 100.0;
        broke[italy_index].treasury_b = -29.0;
        let treasury_block = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::EnergyCorridor,
            &broke,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(!treasury_block.can_propose);
        assert_eq!(
            treasury_block.blocker.as_deref(),
            Some("Fondi in cassa insufficienti per l’investimento bilaterale (-$2.00B).")
        );
    }

    #[test]
    fn evaluate_treaty_bonuses_bloc_ideology_and_ministers_match_web() {
        let (diplomacy, intel, wars, nations) = world();
        let italy_index = nation_index(&nations, "380");
        let spain_index = nation_index(&nations, "724");

        let mut same_bloc = nations.clone();
        same_bloc[italy_index].bloc = Some(BlocId::Western);
        same_bloc[spain_index].bloc = Some(BlocId::Western);
        let same_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &same_bloc,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(
            &same_eval,
            "Allineamento nello stesso blocco geopolitico",
            8.0,
        );

        let mut opposite = nations.clone();
        opposite[italy_index].bloc = Some(BlocId::Western);
        opposite[spain_index].bloc = Some(BlocId::Eastern);
        let opposite_trade = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &opposite,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(
            &opposite_trade,
            "Appartenenza a blocchi geopolitici contrapposti",
            -20.0,
        );
        let opposite_defense = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::DefensePact,
            &opposite,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(
            &opposite_defense,
            "Appartenenza a blocchi geopolitici contrapposti",
            -32.0,
        );
        assert_eq!(opposite_defense.probability_pct, 63);
        let opposite_defense_with_same_bloc = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::DefensePact,
            &same_bloc,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(opposite_defense.probability_pct < opposite_defense_with_same_bloc.probability_pct);

        let mut close_ideology = nations.clone();
        for party in &mut close_ideology[spain_index].parties {
            if party.in_coalition {
                party.econ_axis = 0.5;
                party.social_axis = 0.65;
                party.green_axis = -0.35;
            }
        }
        let close_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::DefensePact,
            &close_ideology,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(&close_eval, "Affinità ideologica tra i due esecutivi", 7.0);
        assert_eq!(close_eval.probability_pct, 98);

        let mut far_ideology = nations.clone();
        for party in &mut far_ideology[spain_index].parties {
            if party.in_coalition {
                party.econ_axis = -0.95;
                party.social_axis = -0.95;
                party.green_axis = 0.95;
            }
        }
        let far_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::DefensePact,
            &far_ideology,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(&far_eval, "Distanza ideologica tra i Governi", -16.0);
        assert!(close_eval.probability_pct > far_eval.probability_pct);

        let mut cold_intel = intel.clone();
        cold_intel.set_relation_pair("380", "724", 20.0);
        let mut weak = nations.clone();
        weak[italy_index].remove_trade_partner("724");
        weak[spain_index].remove_trade_partner("380");
        for person in &mut weak[italy_index].politicians {
            if person.ministry == Some(Ministry::Economy) {
                person.competence = 40.0;
                person.charisma = 40.0;
                person.traits.clear();
            }
        }
        let weak_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &weak,
            &cold_intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        let mut strong = weak.clone();
        for person in &mut strong[italy_index].politicians {
            if person.ministry == Some(Ministry::Economy) {
                person.competence = 95.0;
                person.charisma = 95.0;
                person.traits = vec![TraitId::DiplomaticEnvoy];
            }
        }
        let strong_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &strong,
            &cold_intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(strong_eval.probability_pct > weak_eval.probability_pct);

        let mut strong_guest = strong.clone();
        for person in &mut strong_guest[spain_index].politicians {
            if person.ministry == Some(Ministry::Economy) {
                person.competence = 96.0;
                person.charisma = 94.0;
                person.traits = vec![TraitId::DiplomaticEnvoy];
            }
        }
        let strong_both_eval = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &strong_guest,
            &cold_intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert!(strong_both_eval.probability_pct > strong_eval.probability_pct);

        let trust_one = evaluate_treaty_acceptance(
            "380",
            "250",
            TreatyKind::EnergyCorridor,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        assert_reason(&trust_one, "Fiducia da 1 trattato attivo", 4.0);
        let mut more_treaties = diplomacy.clone();
        more_treaties.treaties.push(Treaty {
            kind: TreatyKind::TechExchange,
            a: "380".into(),
            b: "250".into(),
            level: 1,
            expires_day: 900,
            active: true,
        });
        let trust_two = evaluate_treaty_acceptance(
            "380",
            "250",
            TreatyKind::EnergyCorridor,
            &nations,
            &intel,
            &wars,
            &more_treaties,
            true,
            0.0,
        );
        assert_reason(&trust_two, "Fiducia da 2 trattati attivi", 8.0);
        more_treaties.treaties.push(Treaty {
            kind: TreatyKind::DefensePact,
            a: "380".into(),
            b: "250".into(),
            level: 1,
            expires_day: 900,
            active: true,
        });
        let trust_three = evaluate_treaty_acceptance(
            "380",
            "250",
            TreatyKind::EnergyCorridor,
            &nations,
            &intel,
            &wars,
            &more_treaties,
            true,
            0.0,
        );
        assert_reason(&trust_three, "Fiducia da 3 trattati attivi", 10.0);
    }

    #[test]
    fn propose_preferential_trade_success_and_duplicate_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        let spain_index = nation_index(&nations, "724");
        nations[italy_index].remove_trade_partner("724");
        nations[spain_index].remove_trade_partner("380");
        let business_before = group_approval(&nations[italy_index], SocialGroupId::Business);
        let workers_before = group_approval(&nations[italy_index], SocialGroupId::Workers);
        let spain_business_before = group_approval(&nations[spain_index], SocialGroupId::Business);
        let treaties_before = diplomacy.treaties.len();

        let result = propose_detailed_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            0,
            true,
            "724",
            TreatyKind::PreferentialTrade,
            Some(0.0),
            0.0,
        );
        assert!(result.ok);
        assert!(result.accepted);
        assert_eq!(result.treaty_index, Some(0));
        assert_eq!(
            result.message,
            "Trattato ratificato con Spagna: Accordo Commerciale Preferenziale (Liv. 2, +8 relazioni)."
        );
        assert_eq!(diplomacy.treaties.len(), treaties_before + 1);
        let treaty = &diplomacy.treaties[0];
        assert_eq!(treaty.kind, TreatyKind::PreferentialTrade);
        assert_eq!(treaty.a, "380");
        assert_eq!(treaty.b, "724");
        assert_eq!(treaty.level, 2);
        assert_eq!(treaty.expires_day, 720);
        assert!(treaty.active);
        assert_eq!(diplomacy.treaties[0].kind, TreatyKind::PreferentialTrade);

        assert_eq!(nations[italy_index].political_capital, 58.0);
        assert_eq!(nations[italy_index].treasury_b, 18.84);
        assert_eq!(nations[italy_index].stability_pct, 71.8);
        assert_eq!(nations[spain_index].stability_pct, 71.0);
        assert_eq!(intel.relation("380", "724"), 86.0);
        assert_eq!(intel.relation("724", "380"), 86.0);
        assert!(nations[italy_index].trades_with("724"));
        assert!(nations[spain_index].trades_with("380"));
        assert_eq!(
            group_approval(&nations[italy_index], SocialGroupId::Business),
            business_before + 2.0
        );
        assert_eq!(
            group_approval(&nations[italy_index], SocialGroupId::Workers),
            workers_before + 1.0
        );
        assert_eq!(
            group_approval(&nations[spain_index], SocialGroupId::Business),
            spain_business_before
        );

        assert_eq!(result.news.len(), 1);
        let draft = &result.news[0];
        assert_eq!(draft.day, 0);
        assert_eq!(draft.category, "economy");
        assert_eq!(draft.severity, "info");
        assert_eq!(
            draft.title,
            "Trattato firmato: Accordo Commerciale Preferenziale Italia–Spagna"
        );
        assert_eq!(
            draft.body,
            "Lorenzo Conti (Italia) e Lucia Morales (Spagna) ratificano l’intesa di Livello 2. Effetti: +4% Export bilaterale • +0.08% PIL/anno • -5 bps Spread."
        );
        assert_eq!(draft.nation_iso, "724");

        assert_eq!(get_treaties_between(&diplomacy, "724", "380").len(), 1);
        assert!(active_partner_treaties(&diplomacy, "380")
            .iter()
            .any(
                |treaty| treaty.kind == TreatyKind::PreferentialTrade && pair(treaty, "380", "724")
            ));

        let pc_after = nations[italy_index].political_capital;
        let count_after = diplomacy.treaties.len();
        let duplicate = propose_detailed_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            1,
            true,
            "724",
            TreatyKind::PreferentialTrade,
            Some(0.0),
            0.0,
        );
        assert!(!duplicate.ok);
        assert!(!duplicate.accepted);
        assert_eq!(duplicate.treaty_index, None);
        assert!(duplicate.news.is_empty());
        assert_eq!(
            duplicate.message,
            "Esiste già un Commercio Pref. attivo con Spagna: puoi rinnovarlo dall’elenco."
        );
        assert_eq!(nations[italy_index].political_capital, pc_after);
        assert_eq!(diplomacy.treaties.len(), count_after);
    }

    #[test]
    fn propose_energy_level_one_and_other_types_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        let spain_index = nation_index(&nations, "724");
        intel.set_relation_pair("380", "724", 20.0);
        let business_before = group_approval(&nations[italy_index], SocialGroupId::Business);
        let middle_before = group_approval(&nations[italy_index], SocialGroupId::MiddleClass);
        let result = propose_detailed_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            3,
            true,
            "724",
            TreatyKind::EnergyCorridor,
            Some(0.0),
            0.0,
        );
        assert!(result.ok);
        assert!(result.accepted);
        assert_eq!(result.treaty_index, Some(0));
        assert_eq!(
            result.message,
            "Trattato ratificato con Spagna: Corridoio Energetico (Liv. 1, +8 relazioni)."
        );
        let treaty = &diplomacy.treaties[0];
        assert_eq!(treaty.kind, TreatyKind::EnergyCorridor);
        assert_eq!(treaty.level, 1);
        assert_eq!(treaty.expires_day, 723);
        assert_eq!(nations[italy_index].political_capital, 56.0);
        assert_eq!(nations[italy_index].treasury_b, 16.84);
        assert_eq!(nations[italy_index].stability_pct, 71.8);
        assert_eq!(intel.relation("380", "724"), 28.0);
        assert!(nations[italy_index]
            .energy_partner_isos()
            .iter()
            .any(|iso| iso == "724"));
        assert!(nations[spain_index]
            .energy_partner_isos()
            .iter()
            .any(|iso| iso == "380"));
        assert_eq!(
            group_approval(&nations[italy_index], SocialGroupId::Business),
            business_before + 1.5
        );
        assert_eq!(
            group_approval(&nations[italy_index], SocialGroupId::MiddleClass),
            middle_before + 1.5
        );
        assert_eq!(result.news[0].category, "energy");
        assert_eq!(
            result.news[0].title,
            "Trattato firmato: Corridoio Energetico Italia–Spagna"
        );
        assert_eq!(
            result.news[0].body,
            "Alessia Marchetti (Italia) e Fernando Reyes (Spagna) ratificano l’intesa di Livello 1. Effetti: +Capacità elettrica interconnessa • Rete più resiliente • -4 bps Spread."
        );
        assert_eq!(result.news[0].nation_iso, "724");

        let cases = [
            (TreatyKind::TechExchange, "economy", 8.0, 0.8, 1.0, 720),
            (TreatyKind::DefensePact, "diplomacy", 12.0, 0.8, 1.5, 1080),
            (
                TreatyKind::IntelSharing,
                "intelligence",
                12.0,
                0.8,
                0.0,
                720,
            ),
            (TreatyKind::NonAggression, "diplomacy", 10.0, 1.5, 0.0, 540),
        ];
        for (kind, category, rel_boost, stability_delta, treasury_cost, duration) in cases {
            let (mut diplomacy, mut intel, wars, mut nations) = world();
            let italy_index = nation_index(&nations, "380");
            let meta = treaty_meta(kind);
            let result = propose_detailed_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                4,
                true,
                "724",
                kind,
                Some(0.0),
                0.0,
            );
            assert!(result.ok && result.accepted, "{kind:?}");
            let treaty = &diplomacy.treaties[0];
            assert_eq!(treaty.kind, kind);
            assert_eq!(treaty.level, 2);
            assert_eq!(treaty.expires_day, 4 + duration);
            assert!(treaty.active);
            assert_eq!(
                nations[italy_index].political_capital,
                68.0 - meta.political_cost
            );
            assert_eq!(
                nations[italy_index].treasury_b,
                round2(18.84 - treasury_cost)
            );
            assert_eq!(
                nations[italy_index].stability_pct,
                round2(71.0 + stability_delta)
            );
            assert_eq!(intel.relation("380", "724"), 78.0 + rel_boost);
            assert_eq!(intel.relation("724", "380"), 78.0 + rel_boost);
            assert_eq!(result.news.len(), 1);
            assert_eq!(result.news[0].category, category);
            assert_eq!(result.news[0].severity, "info");
            assert_eq!(
                result.news[0].title,
                format!("Trattato firmato: {} Italia–Spagna", meta.label)
            );
            assert_eq!(result.news[0].nation_iso, "724");
            assert_eq!(result.news[0].day, 4);
            assert!(result.message.contains("(Liv. 2,"));
            assert!(result.message.contains(if rel_boost == 12.0 {
                "+12 relazioni"
            } else if rel_boost == 10.0 {
                "+10 relazioni"
            } else {
                "+8 relazioni"
            }));
        }
    }

    #[test]
    fn propose_rejection_spends_cp_and_penalizes_relations_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        let treaties_before = diplomacy.treaties.len();
        let result = propose_detailed_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            5,
            true,
            "724",
            TreatyKind::PreferentialTrade,
            Some(99.9),
            0.0,
        );
        assert!(!result.ok);
        assert!(!result.accepted);
        assert_eq!(result.treaty_index, None);
        assert_eq!(
            result.message,
            "Spagna ha respinto il Accordo Commerciale Preferenziale (98%): Distanza ideologica tra i Governi. (-5 CP)"
        );
        assert_eq!(nations[italy_index].political_capital, 63.0);
        assert_eq!(nations[italy_index].treasury_b, 18.84);
        assert_eq!(intel.relation("380", "724"), 76.0);
        assert_eq!(intel.relation("724", "380"), 76.0);
        assert_eq!(diplomacy.treaties.len(), treaties_before);
        assert_eq!(result.news.len(), 1);
        let draft = &result.news[0];
        assert_eq!(draft.day, 5);
        assert_eq!(draft.category, "diplomacy");
        assert_eq!(draft.severity, "warning");
        assert_eq!(
            draft.title,
            "Madrid respinge il Commercio Pref. proposto da Italia"
        );
        assert_eq!(
            draft.body,
            "La delegazione di Lucia Morales ha declinato la proposta di Lorenzo Conti (probabilità stimata 98%): ostacolo principale \"Distanza ideologica tra i Governi\"."
        );
        assert_eq!(draft.nation_iso, "724");
    }

    #[test]
    fn propose_deterministic_roll_uses_web_seed() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let evaluation = evaluate_treaty_acceptance(
            "380",
            "724",
            TreatyKind::PreferentialTrade,
            &nations,
            &intel,
            &wars,
            &diplomacy,
            true,
            0.0,
        );
        let roll = deterministic_roll("treaty:0:380:724:preferential_trade:12:68");
        let result = propose_detailed_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            0,
            true,
            "724",
            TreatyKind::PreferentialTrade,
            None,
            0.0,
        );
        assert_eq!(
            result.accepted,
            roll < f64::from(evaluation.probability_pct)
        );
        assert_eq!(result.ok, result.accepted);
    }

    #[test]
    fn renew_treaty_extends_upgrades_and_news_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        assert_eq!(diplomacy.treaties[0].kind, TreatyKind::PreferentialTrade);
        assert_eq!(diplomacy.treaties[0].a, "380");
        assert_eq!(diplomacy.treaties[0].b, "250");
        assert_eq!(diplomacy.treaties[0].level, 2);
        assert_eq!(diplomacy.treaties[0].expires_day, 1080);
        let result = renew_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            10,
            true,
            0,
        );
        assert!(result.ok);
        assert!(!result.accepted);
        assert_eq!(result.treaty_index, Some(0));
        assert_eq!(
            result.message,
            "Trattato rinnovato fino al 21 Dic 2029 (+5 relazioni). Potenziato al Livello 3!"
        );
        assert_eq!(diplomacy.treaties[0].expires_day, 1450);
        assert_eq!(diplomacy.treaties[0].level, 3);
        assert_eq!(nations[italy_index].political_capital, 62.0);
        assert_eq!(nations[italy_index].treasury_b, 18.84);
        assert_eq!(intel.relation("380", "250"), 75.0);
        assert_eq!(intel.relation("250", "380"), 75.0);
        assert_eq!(result.news.len(), 1);
        let draft = &result.news[0];
        assert_eq!(draft.day, 10);
        assert_eq!(draft.category, "diplomacy");
        assert_eq!(draft.severity, "info");
        assert_eq!(
            draft.title,
            "Rinnovato trattato: Accordo Commerciale Preferenziale Italia–Francia"
        );
        assert_eq!(
            draft.body,
            "Italia e Francia estendono l’intesa bilaterale fino al 21 Dic 2029. Potenziato al Livello 3!"
        );
        assert_eq!(draft.nation_iso, "250");

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        intel.set_relation_pair("380", "276", 30.0);
        let index = diplomacy
            .treaties
            .iter()
            .position(|treaty| {
                treaty.kind == TreatyKind::TechExchange && pair(treaty, "380", "276")
            })
            .expect("tech treaty");
        assert_eq!(diplomacy.treaties[index].level, 2);
        assert_eq!(diplomacy.treaties[index].expires_day, 900);
        let result = renew_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            10,
            true,
            index,
        );
        assert!(result.ok);
        assert_eq!(
            result.message,
            "Trattato rinnovato fino al 21 Dic 2029 (+5 relazioni)."
        );
        assert_eq!(diplomacy.treaties[index].level, 2);
        assert_eq!(diplomacy.treaties[index].expires_day, 1450);
        assert_eq!(nations[italy_index].political_capital, 60.0);
        assert_eq!(nations[italy_index].treasury_b, 18.34);
        assert_eq!(
            result.news[0].title,
            "Rinnovato trattato: Scambio Tecnologico & Chip Italia–Germania"
        );
        assert_eq!(
            result.news[0].body,
            "Italia e Germania estendono l’intesa bilaterale fino al 21 Dic 2029."
        );

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        diplomacy.treaties.push(Treaty {
            kind: TreatyKind::NonAggression,
            a: "380".into(),
            b: "724".into(),
            level: 1,
            expires_day: 540,
            active: true,
        });
        let index = diplomacy.treaties.len() - 1;
        intel.add_sanction("380", "724");
        let result = renew_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            0,
            true,
            index,
        );
        assert!(result.ok);
        assert_eq!(diplomacy.treaties[index].expires_day, 1080);
        assert_eq!(diplomacy.treaties[index].level, 2);
        assert!(result.message.ends_with("Potenziato al Livello 2!"));
    }

    #[test]
    fn renew_treaty_guards_match_web() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                false,
                0
            )
            .message,
            "Sei all’opposizione: solo il Governo in carica può rinnovare i trattati."
        );
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                999
            )
            .message,
            "Trattato attivo non trovato."
        );
        diplomacy.treaties[0].active = false;
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                0
            )
            .message,
            "Trattato attivo non trovato."
        );

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let foreign_index = diplomacy
            .treaties
            .iter()
            .position(|treaty| treaty.a != "380" && treaty.b != "380")
            .expect("foreign treaty");
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                foreign_index
            )
            .message,
            "Non sei firmatario di questo trattato."
        );

        let (mut diplomacy, mut intel, _wars, mut nations) = world();
        let war_world = war_between("380", "250");
        let result = renew_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &war_world,
            0,
            true,
            0,
        );
        assert!(!result.ok);
        assert_eq!(
            result.message,
            "Impossibile rinnovare un trattato in stato di guerra con Francia."
        );
        assert_eq!(diplomacy.treaties[0].expires_day, 1080);
        assert_eq!(intel.relation("380", "250"), 70.0);

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        intel.add_sanction("380", "250");
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                0
            )
            .message,
            "Sanzioni attive con Francia: impossibile rinnovare il trattato."
        );

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        nations[italy_index].political_capital = 5.0;
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                0
            )
            .message,
            "Capitale Politico insufficiente per il rinnovo (servono 6 CP)."
        );
        assert_eq!(nations[italy_index].political_capital, 5.0);
        assert_eq!(diplomacy.treaties[0].expires_day, 1080);

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        nations[italy_index].treasury_b = -30.0;
        let index = diplomacy
            .treaties
            .iter()
            .position(|treaty| {
                treaty.kind == TreatyKind::TechExchange && pair(treaty, "380", "276")
            })
            .expect("tech treaty");
        let result = renew_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            &wars,
            0,
            true,
            index,
        );
        assert!(!result.ok);
        assert_eq!(
            result.message,
            "Fondi in cassa insufficienti per il rinnovo (-$0.50B)."
        );
        assert_eq!(diplomacy.treaties[index].expires_day, 900);

        let (mut diplomacy, mut intel, wars, mut nations) = world();
        nations.retain(|nation| nation.iso_num != "250");
        assert_eq!(
            renew_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                &wars,
                0,
                true,
                0
            )
            .message,
            "Stato firmatario non trovato."
        );
    }

    #[test]
    fn revoke_treaty_penalties_news_and_guards_match_web() {
        let (mut diplomacy, mut intel, _wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        let result = revoke_treaty("380", &mut diplomacy, &mut intel, &mut nations, 12, true, 0);
        assert!(result.ok);
        assert!(!result.accepted);
        assert_eq!(result.treaty_index, Some(0));
        assert_eq!(
            result.message,
            "Trattato \"Accordo Commerciale Preferenziale Italia–Francia\" revocato (-10 relazioni con Francia)."
        );
        assert!(!diplomacy.treaties[0].active);
        assert_eq!(nations[italy_index].political_capital, 65.0);
        assert_eq!(nations[italy_index].stability_pct, 70.5);
        assert_eq!(intel.relation("380", "250"), 60.0);
        assert_eq!(intel.relation("250", "380"), 60.0);
        assert_eq!(result.news.len(), 1);
        let draft = &result.news[0];
        assert_eq!(draft.day, 12);
        assert_eq!(draft.category, "diplomacy");
        assert_eq!(draft.severity, "warning");
        assert_eq!(draft.title, "Italia revoca il trattato con Francia");
        assert_eq!(
            draft.body,
            "Interrotto unilateralmente \"Accordo Commerciale Preferenziale Italia–Francia\". Le relazioni bilaterali scendono di 10 punti."
        );
        assert_eq!(draft.nation_iso, "250");
        assert_eq!(
            revoke_treaty("380", &mut diplomacy, &mut intel, &mut nations, 13, true, 0).message,
            "Trattato attivo non trovato."
        );

        let (mut diplomacy, mut intel, _wars, mut nations) = world();
        let italy_index = nation_index(&nations, "380");
        let defense_index = diplomacy
            .treaties
            .iter()
            .position(|treaty| treaty.kind == TreatyKind::DefensePact && pair(treaty, "380", "840"))
            .expect("defense treaty");
        let relation_before = intel.relation("380", "840");
        let stability_before = nations[italy_index].stability_pct;
        let result = revoke_treaty(
            "380",
            &mut diplomacy,
            &mut intel,
            &mut nations,
            0,
            true,
            defense_index,
        );
        assert!(result.ok);
        assert!(!diplomacy.treaties[defense_index].active);
        assert_eq!(intel.relation("380", "840"), relation_before - 15.0);
        assert_eq!(intel.relation("840", "380"), relation_before - 15.0);
        assert_eq!(nations[italy_index].stability_pct, stability_before - 1.5);
        assert!(result.message.contains("(-15 relazioni con Stati Uniti)"));

        let (mut diplomacy, mut intel, _wars, mut nations) = world();
        assert_eq!(
            revoke_treaty("380", &mut diplomacy, &mut intel, &mut nations, 0, false, 0).message,
            "Sei all’opposizione: solo il Governo in carica può revocare trattati internazionali."
        );
        assert_eq!(
            revoke_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                0,
                true,
                999
            )
            .message,
            "Trattato attivo non trovato."
        );
        let foreign_index = diplomacy
            .treaties
            .iter()
            .position(|treaty| treaty.a != "380" && treaty.b != "380")
            .expect("foreign treaty");
        assert_eq!(
            revoke_treaty(
                "380",
                &mut diplomacy,
                &mut intel,
                &mut nations,
                0,
                true,
                foreign_index
            )
            .message,
            "Non sei firmatario di questo trattato."
        );
        diplomacy.treaties[0].active = false;
        assert_eq!(
            revoke_treaty("380", &mut diplomacy, &mut intel, &mut nations, 0, true, 0).message,
            "Trattato attivo non trovato."
        );

        let (mut diplomacy, mut intel, _wars, mut nations) = world();
        nations.retain(|nation| nation.iso_num != "250");
        assert_eq!(
            revoke_treaty("380", &mut diplomacy, &mut intel, &mut nations, 0, true, 0).message,
            "Stato firmatario non trovato."
        );
    }

    #[test]
    fn treaty_list_helpers_and_italian_date_match_web() {
        let (mut diplomacy, _intel, _wars, _nations) = world();
        assert_eq!(get_treaties_between(&diplomacy, "380", "250").len(), 1);
        assert_eq!(get_treaties_between(&diplomacy, "250", "380").len(), 1);
        assert_eq!(get_treaties_between(&diplomacy, "380", "724").len(), 0);
        assert_eq!(active_partner_treaties(&diplomacy, "380").len(), 3);
        assert_eq!(active_partner_treaties(&diplomacy, "724").len(), 0);
        diplomacy.treaties[0].active = false;
        assert!(get_treaties_between(&diplomacy, "380", "250").is_empty());
        assert_eq!(active_partner_treaties(&diplomacy, "380").len(), 2);
        diplomacy.treaties.push(Treaty {
            kind: TreatyKind::EnergyCorridor,
            a: "724".into(),
            b: "380".into(),
            level: 1,
            expires_day: 900,
            active: true,
        });
        assert_eq!(active_partner_treaties(&diplomacy, "380").len(), 3);
        assert_eq!(get_treaties_between(&diplomacy, "380", "724").len(), 1);

        assert_eq!(format_italian_date(0), "01 Gen 2026");
        assert_eq!(format_italian_date(10), "11 Gen 2026");
        assert_eq!(format_italian_date(31), "01 Feb 2026");
        assert_eq!(format_italian_date(365), "01 Gen 2027");
        assert_eq!(format_italian_date(1450), "21 Dic 2029");
    }

    #[test]
    fn hold_summit_records_exchange_log_entry_and_keeps_count() {
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let player = nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("player");
        player.political_capital = 95.0;
        player.treasury_b = 60.0;
        let outcome = hold_summit(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            12,
            "724",
            SummitTrack::Foreign,
            false,
            0.0,
        )
        .expect("summit");
        assert!(outcome.headline.contains("Esteri"));
        assert_eq!(diplomacy.exchanges, 1);
        assert_eq!(diplomacy.exchange_log.len(), 1);
        let record = &diplomacy.exchange_log[0];
        assert_eq!(record.id, "exch_foreign_380_724_12_0");
        assert_eq!(record.day, 12);
        assert_eq!(record.date_str, "13 Gen 2026");
        assert_eq!(record.host_iso, "380");
        assert_eq!(record.guest_iso, "724");
        assert_eq!(record.track, SummitTrack::Foreign);
        assert!(!record.host_official_id.is_empty());
        assert!(!record.guest_official_id.is_empty());
        assert!(!record.host_official_name.is_empty());
        assert!(!record.guest_official_name.is_empty());
        assert!(matches!(
            record.outcome.as_str(),
            "breakthrough" | "positive" | "stalled"
        ));
        assert_eq!(record.headline, outcome.headline);
        assert_eq!(record.effects_summary, outcome.effects_summary);
        assert!(
            record.headline.contains("Svolta Strategica")
                || record.headline.contains("Intesa Positiva")
                || record.headline.contains("Colloqui Cauti")
        );
    }

    #[test]
    fn issue36_summit_counter_demands_apply_and_expose_preview() {
        for track in SummitTrack::ORDER {
            assert!(
                !track.meta().tradeoff_preview.is_empty(),
                "every summit track must document its counter-demand/tradeoff"
            );
        }
        let (mut diplomacy, mut intel, wars, mut nations) = world();
        let italy_idx = nations.iter().position(|n| n.iso_num == "380").unwrap();
        nations[italy_idx].political_capital = 95.0;
        nations[italy_idx].treasury_b = 60.0;
        let tariffs_before = nations[italy_idx].tariffs();
        let outcome = hold_summit(
            "380",
            &mut diplomacy,
            &mut intel,
            &wars,
            &mut nations,
            15,
            "276",
            SummitTrack::Economy,
            false,
            0.0,
        )
        .expect("economy summit");
        assert!(outcome.effects_summary.contains("Agricoltori -2.0"));
        if tariffs_before > 2.0 {
            assert!(nations[italy_idx].tariffs() < tariffs_before);
        }

        // Defense summit with budget_defense < 2.0 enforces allied defense commitment (+0.2%).
        let def_before = nations[italy_idx].budget_defense();
        if def_before < 2.0 {
            let def_out = hold_summit(
                "380",
                &mut diplomacy,
                &mut intel,
                &wars,
                &mut nations,
                16,
                "840",
                SummitTrack::Defense,
                false,
                0.0,
            )
            .expect("defense summit");
            assert!(def_out.effects_summary.contains("Contropartita alleata"));
            assert!(nations[italy_idx].budget_defense() > def_before);
        }
    }

    /// Issue #145: the same proposal with trust +50 and -50.
    #[test]
    fn leader_trust_moves_treaties_and_summits() {
        let nations: Vec<NationEconomy> = crate::economy::world_isos()
            .filter_map(crate::economy::economy_for)
            .collect();
        let mut intel = IntelState::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let treaty = |intel: &IntelState, trust| {
            evaluate_treaty_acceptance(
                "380",
                "792",
                TreatyKind::TechExchange,
                &nations,
                intel,
                &wars,
                &diplomacy,
                true,
                trust,
            )
        };
        // An open question, away from the 5% and 98% limits.
        (-60..=90)
            .find(|relation| {
                intel.set_relation_pair("380", "792", f64::from(*relation));
                (40..=60).contains(&treaty(&intel, 0.0).probability_pct)
            })
            .expect("an uncertain proposal");
        let (warm, neutral, cold) = (
            treaty(&intel, 50.0),
            treaty(&intel, 0.0),
            treaty(&intel, -50.0),
        );
        assert!(warm.probability_pct >= neutral.probability_pct + 12);
        assert!(neutral.probability_pct >= cold.probability_pct + 12);
        assert!(warm
            .reasons
            .iter()
            .any(|r| r.label == "Fiducia del leader (+50)" && r.delta == 13.0));
        assert!(!neutral.reasons.iter().any(|r| r.label.contains("leader")));

        let outcomes = |trust| {
            (0..100)
                .map(|roll| {
                    let mut diplomacy = DiplomacyState::default();
                    hold_summit_roll(
                        "380",
                        &mut diplomacy,
                        &mut intel.clone(),
                        &wars,
                        &mut nations.clone(),
                        3,
                        "792",
                        SummitTrack::Foreign,
                        false,
                        Some(f64::from(roll)),
                        trust,
                    )
                    .expect("summit");
                    diplomacy.exchange_log[0].outcome.clone()
                })
                .fold((0, 0), |(best, worst), outcome| {
                    (
                        best + i32::from(outcome == "breakthrough"),
                        worst + i32::from(outcome == "stalled"),
                    )
                })
        };
        let (warm, cold) = (outcomes(50.0), outcomes(-50.0));
        assert!(warm.0 > cold.0, "breakthroughs {warm:?} {cold:?}");
        assert!(warm.1 < cold.1, "stalled {warm:?} {cold:?}");
    }
}
