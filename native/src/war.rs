use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::economy::{player_iso, NationEconomy};

/// Live fronts. shortcut: ally defense stays at the opening snapshot until diplomacy moves relations
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveWars {
    pub fronts: Vec<WarFront>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WarFront {
    pub attacker: String,
    pub defender: String,
    pub intensity: f64,
    pub attacker_progress: f64,
    pub attacker_commit: ForceCommit,
    pub defender_commit: ForceCommit,
    pub capitulated: bool,
    pub winner: String,
    pub loser: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ForceCommit {
    pub land: f64,
    pub air: f64,
    pub sea: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Forces {
    pub land: f64,
    pub air: f64,
    pub sea: f64,
}

impl Default for ActiveWars {
    fn default() -> Self {
        Self {
            fronts: crate::economy::opening_fronts(),
        }
    }
}

impl ActiveWars {
    pub fn involves(&self, iso: &str) -> Option<&WarFront> {
        self.fronts
            .iter()
            .find(|war| war.attacker == iso || war.defender == iso)
    }

    pub fn at_war(&self, left: &str, right: &str) -> bool {
        self.fronts.iter().any(|war| {
            (war.attacker == left && war.defender == right)
                || (war.attacker == right && war.defender == left)
        })
    }
}

pub fn advance_wars(wars: &mut ActiveWars, nations: &mut [NationEconomy]) {
    let player = player_iso();
    let mut next = Vec::new();
    for mut war in wars.fronts.drain(..) {
        let Some(atk_i) = index_of(nations, &war.attacker) else {
            continue;
        };
        let Some(def_i) = index_of(nations, &war.defender) else {
            continue;
        };
        if war.capitulated {
            if !war.winner.is_empty() && war.winner != player && !war.loser.is_empty() {
                apply_occupation(nations, &war.winner, &war.loser);
                continue;
            }
            next.push(war);
            continue;
        }
        if war.attacker != player {
            let commit = ai_commit(&nations[atk_i], true);
            war.attacker_commit = commit;
        }
        if war.defender != player {
            let commit = ai_commit(&nations[def_i], false);
            war.defender_commit = commit;
        }
        let atk_power = side_power(&nations[atk_i], &nations[def_i], war.attacker_commit, true);
        let def_power = side_power(&nations[def_i], &nations[atk_i], war.defender_commit, false)
            * (1.0 + nations[def_i].ally_defense_bonus);
        let pace = (land_mobility(nations[atk_i].infrastructure_quality)
            + land_mobility(nations[def_i].infrastructure_quality))
            / 2.0;
        let delta = clamp(
            (atk_power - def_power) * 0.04 * front_factor(&nations[atk_i], &nations[def_i]) * pace,
            -1.6,
            1.6,
        );
        war.attacker_progress = round2(clamp(war.attacker_progress + delta, -100.0, 100.0));
        war.intensity = round2(clamp(war.intensity * 0.999 + 0.05, 25.0, 100.0));
        nations[atk_i].war_exhaustion =
            round2(clamp(nations[atk_i].war_exhaustion + 0.25, 0.0, 100.0));
        nations[def_i].war_exhaustion =
            round2(clamp(nations[def_i].war_exhaustion + 0.25, 0.0, 100.0));
        attrit(&mut nations[atk_i], war.attacker_commit);
        attrit(&mut nations[def_i], war.defender_commit);

        let Some((winner, loser)) = capitulation(&war, &nations[atk_i], &nations[def_i]) else {
            next.push(war);
            continue;
        };
        let involves_player = war.attacker == player || war.defender == player;
        if involves_player && winner == player {
            war.capitulated = true;
            war.winner = winner;
            war.loser = loser;
            next.push(war);
            continue;
        }
        let mutual = nations[atk_i].war_exhaustion > 88.0
            && nations[def_i].war_exhaustion > 88.0
            && war.attacker_progress.abs() < 55.0;
        if mutual {
            end_hostilities(nations, &winner, &loser);
        } else {
            apply_occupation(nations, &winner, &loser);
        }
    }
    wars.fronts = next;
}

pub fn recover_forces(nation: &mut NationEconomy) {
    let target = default_forces(nation.military_strength, nation.endowment[5]);
    let rate = if nation.war_count > 0.0 { 0.04 } else { 0.1 };
    nation.forces.land = round2(nation.forces.land * (1.0 - rate) + target.land * rate);
    nation.forces.air = round2(nation.forces.air * (1.0 - rate) + target.air * rate);
    nation.forces.sea = round2(nation.forces.sea * (1.0 - rate) + target.sea * rate);
}

fn default_forces(military: f64, tech: f64) -> Forces {
    let mil = if military == 0.0 { 40.0 } else { military };
    Forces {
        land: round2(clamp(mil, 8.0, 100.0)),
        air: round2(clamp(mil * (0.62 + (tech * 0.12).min(0.28)), 6.0, 100.0)),
        sea: round2(clamp(mil * 0.74, 5.0, 100.0)),
    }
}

fn ai_commit(nation: &NationEconomy, attacker: bool) -> ForceCommit {
    let fuel = fuel_readiness(nation);
    ForceCommit {
        land: if attacker { 72.0 } else { 78.0 },
        air: js_round(clamp(38.0 + fuel * 22.0, 20.0, 70.0)),
        sea: js_round(clamp(18.0 + fuel * 16.0, 10.0, 45.0)),
    }
}

fn fuel_readiness(nation: &NationEconomy) -> f64 {
    let energy = clamp(0.45 + nation.energy_reserve_ratio * 0.5, 0.4, 1.15);
    let oil = clamp(1.0 - nation.oil_shortage_pct() / 140.0, 0.35, 1.05);
    round2(energy * oil)
}

fn side_power(
    nation: &NationEconomy,
    opponent: &NationEconomy,
    commit: ForceCommit,
    attacker: bool,
) -> f64 {
    let ready = 1.0 - nation.war_exhaustion * 0.004;
    let mobility = land_mobility(nation.infrastructure_quality);
    let theater = if attacker {
        land_mobility(opponent.infrastructure_quality)
    } else {
        1.0
    };
    let fuel = fuel_readiness(nation);
    let land = nation.forces.land * (commit.land / 100.0) * mobility * theater * ready;
    let air = nation.forces.air * (commit.air / 100.0) * fuel * ready;
    let sea = nation.forces.sea * (commit.sea / 100.0) * fuel * ready;
    land * 1.15 + air * 0.7 + sea * 0.55
}

fn land_mobility(infrastructure: f64) -> f64 {
    clamp(0.38 + (infrastructure / 100.0) * 0.78, 0.38, 1.16)
}

fn front_factor(attacker: &NationEconomy, defender: &NationEconomy) -> f64 {
    clamp(1.12 - capital_km(attacker, defender) / 14000.0, 0.38, 1.08)
}

fn capital_km(left: &NationEconomy, right: &NationEconomy) -> f64 {
    let to_rad = std::f64::consts::PI / 180.0;
    let d_lat = (right.lat - left.lat) * to_rad;
    let d_lon = (right.lon - left.lon) * to_rad;
    let lat1 = left.lat * to_rad;
    let lat2 = right.lat * to_rad;
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    6371.0 * 2.0 * h.sqrt().atan2((1.0 - h).sqrt())
}

fn attrit(nation: &mut NationEconomy, commit: ForceCommit) {
    nation.forces.land = round2(clamp(
        nation.forces.land - 0.035 * (commit.land / 100.0),
        4.0,
        100.0,
    ));
    nation.forces.air = round2(clamp(
        nation.forces.air - 0.03 * (commit.air / 100.0),
        3.0,
        100.0,
    ));
    nation.forces.sea = round2(clamp(
        nation.forces.sea - 0.025 * (commit.sea / 100.0),
        3.0,
        100.0,
    ));
}

fn capitulation(
    war: &WarFront,
    atk: &NationEconomy,
    def: &NationEconomy,
) -> Option<(String, String)> {
    let atk_broken = war.attacker_progress <= -100.0
        || (atk.war_exhaustion >= 78.0 && war.attacker_progress <= -55.0);
    let def_broken = war.attacker_progress >= 100.0
        || (def.war_exhaustion >= 78.0 && war.attacker_progress >= 55.0);
    if def_broken && !atk_broken {
        return Some((atk.iso_num.clone(), def.iso_num.clone()));
    }
    if atk_broken && !def_broken {
        return Some((def.iso_num.clone(), atk.iso_num.clone()));
    }
    if atk_broken && def_broken {
        return Some(if war.attacker_progress >= 0.0 {
            (atk.iso_num.clone(), def.iso_num.clone())
        } else {
            (def.iso_num.clone(), atk.iso_num.clone())
        });
    }
    if atk.war_exhaustion > 88.0 && def.war_exhaustion > 88.0 {
        return Some(if war.attacker_progress >= 0.0 {
            (atk.iso_num.clone(), def.iso_num.clone())
        } else {
            (def.iso_num.clone(), atk.iso_num.clone())
        });
    }
    None
}

fn apply_occupation(nations: &mut [NationEconomy], winner: &str, loser: &str) {
    if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == loser) {
        nation.controller_iso = winner.to_string();
        nation.occupied = true;
        nation.stability_pct = round2(clamp(nation.stability_pct - 8.0, 0.0, 100.0));
    }
    end_hostilities(nations, winner, loser);
}

fn end_hostilities(nations: &mut [NationEconomy], winner: &str, loser: &str) {
    if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == winner) {
        nation.war_count = (nation.war_count - 1.0).max(0.0);
        nation.war_exhaustion = round2((nation.war_exhaustion - 20.0).max(0.0));
        nation.stability_pct = round2(clamp(nation.stability_pct + 4.0, 0.0, 100.0));
    }
    if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == loser) {
        nation.war_count = (nation.war_count - 1.0).max(0.0);
        nation.war_exhaustion = round2((nation.war_exhaustion - 20.0).max(0.0));
        nation.stability_pct = round2(clamp(nation.stability_pct + 2.0, 0.0, 100.0));
    }
}

fn index_of(nations: &[NationEconomy], iso: &str) -> Option<usize> {
    nations.iter().position(|nation| nation.iso_num == iso)
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

fn round2(value: f64) -> f64 {
    js_round(value * 100.0) / 100.0
}
