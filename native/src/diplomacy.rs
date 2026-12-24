use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cabinet::{Ministry, Politician, TraitId};
use crate::economy::{player_iso, NationEconomy, SocialGroupId};
use crate::intel::IntelState;
use crate::war::ActiveWars;

/// Live treaties and incoming proposals. Monthly maintenance runs before intelligence settle.
/// shortcut: diplomacy news stays out until the news panel exists
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiplomacyState {
    pub treaties: Vec<Treaty>,
    #[serde(default)]
    pub proposals: Vec<Proposal>,
    #[serde(default)]
    pub exchanges: u32,
    #[serde(default)]
    pub summit_cooldowns: HashMap<String, u32>,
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
    diplomacy: &mut DiplomacyState,
    intel: &IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
) {
    diplomacy.proposals.clear();
    if let Some(proposal) = opening_proposal(&diplomacy.treaties, intel, wars, nations) {
        diplomacy.proposals.push(proposal);
    }
}

pub fn settle_month(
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
            TreatyKind::NonAggression | TreatyKind::PreferentialTrade | TreatyKind::DefensePact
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
    if let Some(proposal) =
        monthly_proposal(diplomacy, intel, wars, nations, day, player_government)
    {
        diplomacy.proposals.insert(0, proposal);
    }
    diplomacy.summit_cooldowns.retain(|_, ready| *ready > day);
}

#[allow(clippy::too_many_arguments)]
pub fn respond(
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    player_government: bool,
    proposal_id: &str,
    accept: bool,
) -> Result<(), String> {
    if !player_government {
        return Err("solo il governo risponde alle proposte".into());
    }
    let Some(index) = diplomacy
        .proposals
        .iter()
        .position(|proposal| proposal.id == proposal_id && proposal.to_iso == player_iso())
    else {
        return Err("proposta non trovata".into());
    };
    let proposal = diplomacy.proposals.remove(index);
    let player = player_iso();
    if !accept {
        intel.shift_relation(player, &proposal.from_iso, -3.0);
        return Ok(());
    }
    if wars.at_war(player, &proposal.from_iso) {
        return Err("proposta rifiutata per stato di guerra".into());
    }
    match proposal.kind {
        ProposalKind::Treaty => {
            let Some(kind) = proposal.treaty else {
                return Err("proposta senza trattato".into());
            };
            let exists = diplomacy.treaties.iter().any(|treaty| {
                treaty.active && treaty.kind == kind && pair(treaty, player, &proposal.from_iso)
            });
            if exists {
                intel.shift_relation(player, &proposal.from_iso, 4.0);
                return Ok(());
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
            Ok(())
        }
        ProposalKind::AidExchange => {
            let aid = proposal.aid_b.unwrap_or(2.5);
            if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) {
                nation.treasury_b = round2(nation.treasury_b + aid);
                nation.stability_pct = round2(clamp(nation.stability_pct + 1.5, 0.0, 100.0));
            }
            intel.shift_relation(player, &proposal.from_iso, 10.0);
            Ok(())
        }
        ProposalKind::Summit => {
            let track = proposal.track.unwrap_or(SummitTrack::Foreign);
            if hold_summit(
                diplomacy,
                intel,
                wars,
                nations,
                day,
                &proposal.from_iso,
                track,
                true,
            )
            .is_err()
            {
                intel.shift_relation(player, &proposal.from_iso, 8.0);
            }
            Ok(())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn hold_summit(
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    nations: &mut [NationEconomy],
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
) -> Result<(), String> {
    let player = player_iso();
    if wars.at_war(player, target_iso) {
        return Err("guerra".into());
    }
    let Some(host) = nations.iter().find(|nation| nation.iso_num == player) else {
        return Err("giocatore assente".into());
    };
    let Some(guest) = nations.iter().find(|nation| nation.iso_num == target_iso) else {
        return Err("partner assente".into());
    };
    if guest.annexed {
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
                - if sanctioned { 22.0 } else { 0.0 },
        ),
        6.0,
        78.0,
    );
    let stalled = clamp(
        js_round(
            28.0 - synergy * 20.0 - if rel >= 20.0 { 10.0 } else { 0.0 }
                + if rel < -20.0 { 18.0 } else { 0.0 }
                + if sanctioned { 18.0 } else { 0.0 },
        ),
        5.0,
        55.0,
    );
    let host_id = host_official.id.clone();
    let guest_id = guest_official.id.clone();
    let roll = deterministic_roll(&format!(
        "summit:{day}:{player}:{target_iso}:{}:{}:{host_id}:{guest_id}",
        track_key(track),
        diplomacy.exchanges
    ));
    let outcome = if roll < breakthrough {
        1.45
    } else if roll >= 100.0 - stalled && !free {
        0.4
    } else {
        1.0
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
            if outcome > 1.4 {
                nations[player_index].political_capital = round2(clamp(
                    nations[player_index].political_capital + 4.0,
                    0.0,
                    100.0,
                ));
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
            if outcome > 1.4 {
                nations[player_index].political_capital = round2(clamp(
                    nations[player_index].political_capital + 5.0,
                    0.0,
                    100.0,
                ));
            }
            gain
        }
        SummitTrack::Economy => {
            let gain = js_round(clamp((6.0 + synergy * 6.0) * outcome, 2.0, 16.0));
            let dividend = round2(clamp(
                (1.4 + (nations[player_index].gdp_b / 2400.0) * 1.8 * synergy) * outcome,
                0.6,
                5.5,
            ));
            let gdp_bump = round2(0.18 * outcome);
            nations[player_index].add_research_points(1, round1(2.5 * outcome));
            nations[player_index].treasury_b = round2(nations[player_index].treasury_b + dividend);
            nations[player_index].gdp_growth_pct = round2(clamp(
                nations[player_index].gdp_growth_pct + gdp_bump,
                -9.5,
                11.0,
            ));
            nations[player_index].shift_groups(&[
                (SocialGroupId::Business, round2(2.0 * outcome)),
                (SocialGroupId::Workers, round2(outcome)),
            ]);
            if outcome > 1.4 && !sanctioned {
                nations[player_index].add_trade_partner(target_iso);
                nations[target_index].add_trade_partner(player);
            }
            gain
        }
        SummitTrack::Energy => {
            let gain = js_round(clamp((6.0 + synergy * 6.0) * outcome, 2.0, 16.0));
            let relief = round1(clamp((3.0 + synergy * 3.5) * outcome, 1.5, 8.5));
            let infra = round2(clamp(1.4 * outcome, 0.5, 2.5));
            nations[player_index].add_research_points(0, round1(4.5 * outcome));
            nations[player_index].electricity_price_idx = round1(clamp(
                nations[player_index].electricity_price_idx - relief,
                65.0,
                420.0,
            ));
            nations[player_index].infrastructure_quality = round2(clamp(
                nations[player_index].infrastructure_quality + infra,
                0.0,
                100.0,
            ));
            if outcome >= 1.0 && !sanctioned {
                nations[player_index].add_energy_partner(target_iso);
                nations[target_index].add_energy_partner(player);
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
            gain
        }
        SummitTrack::Intelligence => {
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
            intel.add_points(player, ip);
            gain
        }
    };
    intel.shift_relation(player, target_iso, rel_gain);
    diplomacy.exchanges += 1;
    diplomacy
        .summit_cooldowns
        .insert(key, day + summit_cooldown(track));
    Ok(())
}

fn opening_proposal(
    treaties: &[Treaty],
    intel: &IntelState,
    wars: &ActiveWars,
    nations: &[NationEconomy],
) -> Option<Proposal> {
    let player = player_iso();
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
    let player = player_iso();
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
                && !nation.annexed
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
    let aid = round2(clamp(1.5 + (sender.gdp_b / 5000.0) * 2.0, 1.5, 4.5));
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
    let mut bonus = 0.0;
    let mut filled_foreign = false;
    let mut seen = Vec::new();
    for person in &nation.politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        if seen.contains(&ministry) {
            continue;
        }
        seen.push(ministry);
        let comp = (person.competence - 50.0) / 50.0;
        let charm = (person.charisma - 50.0) / 50.0;
        let loyalty = if person.loyalty < 40.0 {
            0.55 + (person.loyalty / 40.0) * 0.45
        } else {
            1.0
        };
        let effect = if comp > 0.0 {
            comp * loyalty
        } else {
            comp * (2.0 - loyalty)
        };
        if ministry == Ministry::Foreign {
            filled_foreign = true;
            bonus += effect * 0.26 + charm * 0.12;
        }
        if person.traits.contains(&TraitId::CharismaticOrator) {
            bonus += 0.06;
        }
        if person.traits.contains(&TraitId::DiplomaticEnvoy) {
            bonus += 0.2;
        }
    }
    if !filled_foreign {
        bonus -= 0.15;
    }
    round2(clamp(bonus, -0.3, 0.75))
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
    match kind {
        TreatyKind::PreferentialTrade => "Accordo Commerciale Preferenziale",
        TreatyKind::EnergyCorridor => "Corridoio Energetico",
        TreatyKind::DefensePact => "Patto di Difesa & Co-produzione",
        TreatyKind::TechExchange => "Scambio Tecnologico & Chip",
        TreatyKind::IntelSharing => "Condivisione Intelligence",
        TreatyKind::NonAggression => "Patto di Non Aggressione",
    }
}

fn treaty_days(kind: TreatyKind) -> u32 {
    match kind {
        TreatyKind::NonAggression => 540,
        TreatyKind::DefensePact => 1080,
        _ => 720,
    }
}

fn treaty_min_relation(kind: TreatyKind) -> f64 {
    match kind {
        TreatyKind::PreferentialTrade => 15.0,
        TreatyKind::EnergyCorridor => 20.0,
        TreatyKind::DefensePact => 45.0,
        TreatyKind::TechExchange => 30.0,
        TreatyKind::IntelSharing => 50.0,
        TreatyKind::NonAggression => -25.0,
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

fn opening() -> &'static DiplomacyState {
    static DIPLOMACY: OnceLock<DiplomacyState> = OnceLock::new();
    DIPLOMACY.get_or_init(|| {
        load_opening().unwrap_or_else(|err| panic!("world_2026.json diplomacy: {err}"))
    })
}

fn load_opening() -> Result<DiplomacyState, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/world_2026.json");
    let text =
        std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let file: DiplomacyFile = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    if file.treaties.len() != 12 {
        return Err(format!("expected 12 treaties, got {}", file.treaties.len()));
    }
    let nations: Vec<NationEconomy> = crate::economy::world_isos()
        .filter_map(crate::economy::economy_for)
        .collect();
    let intel = IntelState::default();
    let wars = ActiveWars::default();
    let mut proposals = Vec::new();
    if let Some(proposal) = opening_proposal(&file.treaties, &intel, &wars, &nations) {
        proposals.push(proposal);
    }
    Ok(DiplomacyState {
        treaties: file.treaties,
        proposals,
        exchanges: 0,
        summit_cooldowns: HashMap::new(),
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
                assert_eq!(diplomacy.proposals[0].aid_b, Some(2.79));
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
