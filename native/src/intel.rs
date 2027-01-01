use std::collections::HashMap;
use std::sync::OnceLock;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::economy::{format_billions, NationEconomy};
use crate::events::scale_treasury_b;
use crate::war::ActiveWars;

/// Sanction instrument packages (web `SanctionInstrument`, `systems.ts:10`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SanctionInstrument {
    Trade,
    Finance,
    Energy,
}

impl SanctionInstrument {
    pub const ALL: [Self; 3] = [Self::Trade, Self::Finance, Self::Energy];

    pub fn label(self) -> &'static str {
        match self {
            Self::Trade => "Comm.",
            Self::Finance => "Finanza",
            Self::Energy => "Energia",
        }
    }

    pub fn plural_label(self) -> &'static str {
        match self {
            Self::Trade => "commerciali",
            Self::Finance => "finanziarie",
            Self::Energy => "energetiche",
        }
    }
}

/// Covert agencies, networks, and monthly AI.
/// shortcut: dossier text, agent names, and news stay out until the intel panel lists them
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelState {
    pub agencies: Vec<Agency>,
    relations: HashMap<String, HashMap<String, f64>>,
    sanctions_against: HashMap<String, Vec<String>>,
    /// Instrument packages per sender -> target (`from -> to -> instruments`).
    /// Legacy saves lack it: a sanctioned pair without a list falls back to all three.
    #[serde(default)]
    sanction_instruments: HashMap<String, HashMap<String, Vec<SanctionInstrument>>>,
    /// Player-sanctioned targets awaiting monthly AI retaliation (#6).
    #[serde(default)]
    pending_sanction_retaliation: Vec<String>,
    nation_order: Vec<String>,
    incidents: Vec<Incident>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Agency {
    pub iso: String,
    specialty: Specialty,
    intel_points: f64,
    #[serde(default = "standard_budget")]
    pub budget_level: BudgetLevel,
    pub posture: Posture,
    last_sweep_day: i32,
    director_competence: Option<f64>,
    spymaster: bool,
    agents: Vec<Agent>,
    networks: HashMap<String, Network>,
    dossiers: HashMap<String, f64>,
    pub operations: Vec<CovertOp>,
    cooldowns: HashMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Agent {
    id: String,
    /// Deterministic display name or codename persisted in saves (`#186`).
    #[serde(default)]
    name: String,
    skill: f64,
    stealth: f64,
    status: AgentStatus,
    assigned: Option<String>,
    completed: u32,
}

const AGENT_FIRST_NAMES: &[&str] = &[
    "Marco", "Elena", "Davide", "Chiara", "Matteo", "Sofia", "Lorenzo", "Giulia", "Andrea",
    "Federica", "Luca", "Beatrice", "Simone", "Martina", "Filippo", "Alessia",
];
const AGENT_CODENAMES: &[&str] = &[
    "Vela", "Corvo", "Marea", "Bruma", "Lince", "Falco", "Borea", "Sabbia", "Scudo", "Ago", "Faro",
    "Ombra", "Ponte", "Riva", "Spada", "Vento",
];

/// Deterministic human name + codename derived from an agent id (`#186`).
pub fn agent_display_name(id: &str) -> String {
    let mut hash = 2_166_136_261u32;
    for byte in id.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    let first = AGENT_FIRST_NAMES[(hash as usize) % AGENT_FIRST_NAMES.len()];
    let code = AGENT_CODENAMES[((hash >> 8) as usize) % AGENT_CODENAMES.len()];
    format!("{first} «{code}»")
}

/// Read-only agent row for the native intelligence panels: a human label
/// (`Agente 1 · skill 72 · stealth 68`) plus status and assignment instead of
/// the internal `agent_{iso}_{day}_{n}` id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentCard {
    pub id: String,
    pub label: String,
    pub status: &'static str,
    pub assigned: Option<String>,
    pub ready: bool,
}

impl AgentStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Ready => "Pronto",
            Self::Deployed => "Schierato",
            Self::Compromised => "Compromesso",
            Self::Arrested => "Arrestato",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Network {
    strength: f64,
    cover: f64,
    infiltration: f64,
    compromised: bool,
    assigned: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CovertOp {
    pub id: String,
    pub kind: OpKind,
    pub target: String,
    pub days_left: u32,
    assigned: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Incident {
    day: u32,
    target: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Specialty {
    Humint,
    Sigint,
    Sabotage,
    Counterintel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetLevel {
    Minimal,
    Standard,
    Expanded,
    Wartime,
}

impl BudgetLevel {
    pub const ALL: [Self; 4] = [Self::Minimal, Self::Standard, Self::Expanded, Self::Wartime];

    pub fn label(self) -> &'static str {
        match self {
            Self::Minimal => "Minimo",
            Self::Standard => "Ordinario",
            Self::Expanded => "Potenziato",
            Self::Wartime => "Emergenza",
        }
    }

    /// Same weight on every economy (#219).
    pub(crate) fn monthly_cost(self, gdp_b: f64) -> f64 {
        let base_b = match self {
            Self::Minimal => 0.2,
            Self::Standard => 0.6,
            Self::Expanded => 1.4,
            Self::Wartime => 2.5,
        };
        scale_treasury_b(base_b, gdp_b)
    }

    pub(crate) fn monthly_points(self) -> f64 {
        match self {
            Self::Minimal => 4.0,
            Self::Standard => 8.0,
            Self::Expanded => 13.0,
            Self::Wartime => 18.0,
        }
    }

    fn op_bonus(self) -> f64 {
        match self {
            Self::Minimal => -10.0,
            Self::Standard => 0.0,
            Self::Expanded => 12.0,
            Self::Wartime => 22.0,
        }
    }

    fn max_ops(self) -> usize {
        match self {
            Self::Minimal => 2,
            Self::Standard | Self::Expanded => 3,
            Self::Wartime => 4,
        }
    }

    fn defense_bonus(self) -> f64 {
        match self {
            Self::Minimal => -5.0,
            Self::Standard => 0.0,
            Self::Expanded => 8.0,
            Self::Wartime => 14.0,
        }
    }
}

fn standard_budget() -> BudgetLevel {
    BudgetLevel::Standard
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    Passive,
    Vigilant,
    Lockdown,
}

impl Posture {
    pub const ALL: [Self; 3] = [Self::Passive, Self::Vigilant, Self::Lockdown];

    pub fn label(self) -> &'static str {
        match self {
            Self::Passive => "Passiva",
            Self::Vigilant => "Vigilante",
            Self::Lockdown => "Allerta",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AgentStatus {
    Ready,
    Deployed,
    Compromised,
    Arrested,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpKind {
    InfiltrateNetwork,
    ExtractDossier,
    DisinformationUnrest,
    GridSabotage,
    IndustrialCyberSabotage,
    MilitarySabotage,
    LeakCompromat,
}

impl OpKind {
    pub const ALL: [Self; 7] = [
        Self::InfiltrateNetwork,
        Self::ExtractDossier,
        Self::DisinformationUnrest,
        Self::GridSabotage,
        Self::IndustrialCyberSabotage,
        Self::MilitarySabotage,
        Self::LeakCompromat,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::InfiltrateNetwork => "Infiltra",
            Self::ExtractDossier => "Dossier",
            Self::DisinformationUnrest => "Disinforma",
            Self::GridSabotage => "Rete elettrica",
            Self::IndustrialCyberSabotage => "Cyber",
            Self::MilitarySabotage => "Sabotaggio",
            Self::LeakCompromat => "Compromat",
        }
    }

    /// UI-facing operation costs/requirements for this economy (same values as
    /// the engine charges, without exposing the private blueprint struct).
    pub(crate) fn ui_cost(self, gdp_b: f64) -> (f64, f64, f64, f64, u32) {
        let blueprint = blueprint(self);
        (
            blueprint.cost_ip,
            scale_treasury_b(blueprint.cost_b, gdp_b),
            blueprint.min_infiltration,
            blueprint.min_dossier,
            blueprint.duration,
        )
    }
}

struct OpBlueprint {
    min_infiltration: f64,
    min_dossier: f64,
    duration: u32,
    cost_ip: f64,
    cost_b: f64,
    success: f64,
    detection: f64,
    cooldown: u32,
}

impl Default for IntelState {
    fn default() -> Self {
        opening().clone()
    }
}

impl IntelState {
    pub fn agency(&self, iso: &str) -> Option<&Agency> {
        self.agencies.iter().find(|agency| agency.iso == iso)
    }

    pub fn sanctions_against(&self, from: &str, to: &str) -> bool {
        self.sanctions_against
            .get(from)
            .is_some_and(|list| list.iter().any(|iso| iso == to))
    }

    pub fn relation(&self, from: &str, to: &str) -> f64 {
        self.relations
            .get(from)
            .and_then(|row| row.get(to))
            .copied()
            .unwrap_or(0.0)
    }

    pub fn shift_relation(&mut self, left: &str, right: &str, delta: f64) {
        adjust_relations(self, left, right, delta);
    }

    pub fn set_relation_pair(&mut self, left: &str, right: &str, value: f64) {
        let next = js_round(clamp(value, -100.0, 100.0));
        self.relations
            .entry(left.to_string())
            .or_default()
            .insert(right.to_string(), next);
        self.relations
            .entry(right.to_string())
            .or_default()
            .insert(left.to_string(), next);
    }

    pub fn add_sanction(&mut self, from: &str, to: &str) {
        let list = self.sanctions_against.entry(from.to_string()).or_default();
        if !list.iter().any(|iso| iso == to) {
            list.push(to.to_string());
        }
    }

    /// Store the full cumulative instrument package for a sanctioned pair.
    pub fn set_sanction_instruments(
        &mut self,
        player_iso: &str,
        from: &str,
        to: &str,
        instruments: &[SanctionInstrument],
    ) {
        let row = self
            .sanction_instruments
            .entry(from.to_string())
            .or_default();
        row.insert(to.to_string(), instruments.to_vec());
        if from == player_iso
            && !instruments.is_empty()
            && !self
                .pending_sanction_retaliation
                .iter()
                .any(|iso| iso == to)
        {
            self.pending_sanction_retaliation.push(to.to_string());
        }
    }

    pub fn remove_sanction(&mut self, player_iso: &str, from: &str, to: &str) {
        if let Some(list) = self.sanctions_against.get_mut(from) {
            list.retain(|iso| iso != to);
        }
        if let Some(row) = self.sanction_instruments.get_mut(from) {
            row.remove(to);
        }
        if from == player_iso {
            self.pending_sanction_retaliation.retain(|iso| iso != to);
        }
    }

    pub fn pending_retaliation_targets(&self) -> &[String] {
        &self.pending_sanction_retaliation
    }

    pub fn clear_pending_retaliation(&mut self) {
        self.pending_sanction_retaliation.clear();
    }

    pub fn take_pending_retaliation(&mut self, iso: &str) -> bool {
        if let Some(pos) = self
            .pending_sanction_retaliation
            .iter()
            .position(|entry| entry == iso)
        {
            self.pending_sanction_retaliation.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn sanctions_by(&self, from: &str) -> Vec<String> {
        self.sanctions_against
            .get(from)
            .cloned()
            .unwrap_or_default()
    }

    /// Web `instrumentsFrom(sender, target)`: empty if the pair is not
    /// sanctioned; otherwise the stored list or all three (legacy fallback).
    pub fn instruments_from(&self, from: &str, to: &str) -> Vec<SanctionInstrument> {
        if !self.sanctions_against(from, to) {
            return Vec::new();
        }
        match self
            .sanction_instruments
            .get(from)
            .and_then(|row| row.get(to))
        {
            Some(list) if !list.is_empty() => list.clone(),
            _ => SanctionInstrument::ALL.to_vec(),
        }
    }

    /// Web `sanctionPressure(target)`: for every sender sanctioning the
    /// target, count one point per instrument package applied.
    pub fn sanction_pressure(&self, target: &str) -> (f64, f64, f64) {
        let mut trade = 0.0;
        let mut finance = 0.0;
        let mut energy = 0.0;
        for (from, list) in &self.sanctions_against {
            if !list.iter().any(|iso| iso == target) {
                continue;
            }
            for instrument in self.instruments_from(from, target) {
                match instrument {
                    SanctionInstrument::Trade => trade += 1.0,
                    SanctionInstrument::Finance => finance += 1.0,
                    SanctionInstrument::Energy => energy += 1.0,
                }
            }
        }
        (trade, finance, energy)
    }

    pub fn shift_one_way(&mut self, from: &str, to: &str, delta: f64) {
        bump_relation(self, from, to, delta);
    }

    pub fn relation_targets(&self, iso: &str) -> Vec<String> {
        self.relations
            .get(iso)
            .map(|row| row.keys().cloned().collect())
            .unwrap_or_default()
    }

    pub fn add_points(&mut self, iso: &str, delta: f64) {
        if let Some(agency) = self.agencies.iter_mut().find(|agency| agency.iso == iso) {
            agency.intel_points = round2(clamp(agency.intel_points + delta, 0.0, 100.0));
        }
    }
}

/// Cash paid to recruit one agent, for this economy.
pub(crate) fn recruit_cost_b(gdp_b: f64) -> f64 {
    scale_treasury_b(0.4, gdp_b)
}

/// GDP-scaled treasury floor for covert operations and agent recruitment (Bug #7):
/// keeps classic `-$30B` floor for small/medium states while scaling with GDP for majors.
fn intel_treasury_floor(gdp_b: f64) -> f64 {
    -(gdp_b * 0.045).max(30.0)
}

/// Ensure the player's chosen nation always has an operational intelligence agency,
/// even if it is one of the 122 minor nations (`is_major == false`, Bug #2).
pub fn ensure_player_agency(player: &str, intel: &mut IntelState, nations: &[NationEconomy]) {
    if intel.agencies.iter().any(|a| a.iso == player) {
        return;
    }
    let Some(nation) = nations.iter().find(|n| n.iso_num == player) else {
        return;
    };
    if nation.is_annexed() {
        return;
    }
    let spec_idx = seeded_int(&format!("minor_spec:{player}"), 0, 3);
    let specialty = match spec_idx {
        0 => Specialty::Humint,
        1 => Specialty::Sigint,
        2 => Specialty::Sabotage,
        _ => Specialty::Counterintel,
    };
    let director = nation
        .politicians
        .iter()
        .find(|p| p.ministry == Some(crate::cabinet::Ministry::Intelligence));
    intel.agencies.push(Agency {
        iso: player.to_string(),
        specialty,
        intel_points: 25.0,
        budget_level: BudgetLevel::Minimal,
        posture: Posture::Passive,
        last_sweep_day: -999,
        director_competence: director.map(|p| p.competence),
        spymaster: director.is_some_and(|p| p.traits.contains(&crate::cabinet::TraitId::Spymaster)),
        agents: vec![
            {
                let id = format!("agent_{player}_0_1");
                Agent {
                    name: agent_display_name(&id),
                    id,
                    skill: seeded_int(&format!("minor_ag1_sk:{player}"), 60, 78) as f64,
                    stealth: seeded_int(&format!("minor_ag1_st:{player}"), 62, 78) as f64,
                    status: AgentStatus::Ready,
                    assigned: None,
                    completed: 0,
                }
            },
            {
                let id = format!("agent_{player}_0_2");
                Agent {
                    name: agent_display_name(&id),
                    id,
                    skill: seeded_int(&format!("minor_ag2_sk:{player}"), 58, 76) as f64,
                    stealth: seeded_int(&format!("minor_ag2_st:{player}"), 60, 76) as f64,
                    status: AgentStatus::Ready,
                    assigned: None,
                    completed: 0,
                }
            },
        ],
        networks: HashMap::new(),
        dossiers: HashMap::new(),
        operations: Vec::new(),
        cooldowns: HashMap::new(),
    });
}

fn refresh_directors(intel: &mut IntelState, nations: &[NationEconomy]) {
    for agency in &mut intel.agencies {
        let Some(nation) = nations.iter().find(|nation| nation.iso_num == agency.iso) else {
            continue;
        };
        if nation.politicians.is_empty() {
            continue;
        }
        let director = nation
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::Intelligence));
        agency.director_competence = director.map(|person| person.competence);
        agency.spymaster = director
            .is_some_and(|person| person.traits.contains(&crate::cabinet::TraitId::Spymaster));
    }
}

impl Agency {
    pub fn intel_points(&self) -> f64 {
        self.intel_points
    }

    pub fn agent_count(&self) -> usize {
        self.agents
            .iter()
            .filter(|agent| agent.status != AgentStatus::Arrested)
            .count()
    }

    /// Human-readable roster with named agents/codenames (`#186`) for the UI.
    pub fn agent_cards(&self) -> Vec<AgentCard> {
        self.agents
            .iter()
            .map(|agent| {
                let display = if agent.name.trim().is_empty() {
                    agent_display_name(&agent.id)
                } else {
                    agent.name.clone()
                };
                AgentCard {
                    id: agent.id.clone(),
                    label: format!(
                        "{display} · Abilità {:.0} · Furtività {:.0}",
                        agent.skill, agent.stealth
                    ),
                    status: agent.status.label(),
                    assigned: agent.assigned.clone(),
                    ready: agent.status == AgentStatus::Ready,
                }
            })
            .collect()
    }

    /// Current intelligence dossier level (`0..=100`) on `target` (#9).
    pub fn dossier(&self, target: &str) -> f64 {
        self.dossiers.get(target).copied().unwrap_or(0.0)
    }

    /// Read-only intelligence summary for a specific foreign target (#55).
    pub fn target_summary(&self, target: &str) -> TargetIntelSummary {
        let net = self.networks.get(target);
        let active_ops = self
            .operations
            .iter()
            .filter(|op| op.target == target)
            .count();
        TargetIntelSummary {
            has_network: net.is_some(),
            infiltration_pct: net.map_or(0.0, |n| n.infiltration),
            cover_pct: net.map_or(0.0, |n| n.cover),
            compromised: net.is_some_and(|n| n.compromised),
            dossier_pct: self.dossier(target),
            active_ops,
        }
    }

    /// All foreign targets with an active network or non-zero dossier, sorted by ISO.
    pub fn active_network_targets(&self) -> Vec<(String, TargetIntelSummary)> {
        let mut keys: Vec<String> = self
            .networks
            .keys()
            .chain(
                self.dossiers
                    .iter()
                    .filter(|(_, &v)| v > 0.0)
                    .map(|(k, _)| k),
            )
            .cloned()
            .collect();
        keys.sort();
        keys.dedup();
        keys.into_iter()
            .map(|iso| {
                let summary = self.target_summary(&iso);
                (iso, summary)
            })
            .collect()
    }
}

/// Read-only intelligence summary for one foreign nation (#55).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TargetIntelSummary {
    pub has_network: bool,
    pub infiltration_pct: f64,
    pub cover_pct: f64,
    pub compromised: bool,
    pub dossier_pct: f64,
    pub active_ops: usize,
}

#[cfg(test)]
impl Agency {
    pub fn network_count(&self) -> usize {
        self.networks.len()
    }

    pub fn newest_agent(&self) -> Option<(&str, f64, f64)> {
        self.agents
            .last()
            .map(|agent| (agent.id.as_str(), agent.skill, agent.stealth))
    }

    pub fn network(&self, target: &str) -> Option<(f64, f64, f64)> {
        self.networks
            .get(target)
            .map(|network| (network.strength, network.cover, network.infiltration))
    }

    pub fn running_ops(&self) -> usize {
        self.operations.len()
    }

    pub fn agent_skill(&self, id: &str) -> Option<(bool, f64, u32)> {
        self.agents
            .iter()
            .find(|agent| agent.id == id)
            .map(|agent| {
                (
                    agent.status == AgentStatus::Deployed,
                    agent.skill,
                    agent.completed,
                )
            })
    }
}

#[cfg(test)]
pub fn defense_of(intel: &IntelState, nations: &[NationEconomy], iso: &str) -> f64 {
    counterintel_defense(intel, nations, iso)
}

#[cfg(test)]
pub fn preview_success(
    intel: &IntelState,
    nations: &[NationEconomy],
    actor: &str,
    target: &str,
    kind: OpKind,
) -> f64 {
    preview_pct(intel, nations, actor, target, kind, None).0
}

pub fn set_budget_level(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &[NationEconomy],
    government: bool,
    level: BudgetLevel,
) -> Result<String, String> {
    let gdp_b = nations
        .iter()
        .find(|nation| nation.iso_num == player_iso)
        .map_or(0.0, |nation| nation.gdp_b);
    let agency = player_agency(player_iso, intel, nations, government)?;
    if agency.budget_level == level {
        return Err(format!("Bilancio già impostato su {}", level.label()));
    }
    agency.budget_level = level;
    Ok(format!(
        "Bilancio {} ({} al mese, +{:.0} IP)",
        level.label(),
        format_billions(level.monthly_cost(gdp_b)),
        level.monthly_points()
    ))
}

pub fn set_posture(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &[NationEconomy],
    government: bool,
    posture: Posture,
) -> Result<String, String> {
    let agency = player_agency(player_iso, intel, nations, government)?;
    if agency.posture == posture {
        return Err(format!("Postura già impostata su {}", posture.label()));
    }
    agency.posture = posture;
    Ok(format!("Postura {}", posture.label()))
}

pub fn assign_agent(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &[NationEconomy],
    government: bool,
    target: &str,
    agent_id: &str,
) -> Result<String, String> {
    player_agency(player_iso, intel, nations, government)?;
    let Some(agency) = intel
        .agencies
        .iter_mut()
        .find(|agency| agency.iso == player_iso)
    else {
        return Err("Agenzia assente".into());
    };
    if !agency.networks.contains_key(target) {
        return Err("Nessuna rete su questo bersaglio".into());
    }
    let Some(agent) = agency.agents.iter().find(|agent| agent.id == agent_id) else {
        return Err("Agente assente".into());
    };
    if agent.status != AgentStatus::Ready {
        return Err("Agente non disponibile".into());
    }
    let previous = agency
        .networks
        .get(target)
        .and_then(|network| network.assigned.clone());
    for agent in &mut agency.agents {
        if previous.as_deref() == Some(agent.id.as_str()) && agent.id != agent_id {
            agent.status = AgentStatus::Ready;
            agent.assigned = None;
        }
        if agent.id == agent_id {
            agent.status = AgentStatus::Deployed;
            agent.assigned = Some(target.to_string());
        }
    }
    if let Some(network) = agency.networks.get_mut(target) {
        network.assigned = Some(agent_id.to_string());
    }
    Ok(format!("{agent_id} assegnato a {target}"))
}

pub fn exfiltrate_network(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &[NationEconomy],
    government: bool,
    target: &str,
) -> Result<String, String> {
    player_agency(player_iso, intel, nations, government)?;
    let Some(agency) = intel
        .agencies
        .iter_mut()
        .find(|agency| agency.iso == player_iso)
    else {
        return Err("Agenzia assente".into());
    };
    let Some(network) = agency.networks.remove(target) else {
        return Err("Nessuna rete da ripiegare".into());
    };
    if let Some(agent_id) = network.assigned {
        for agent in &mut agency.agents {
            if agent.id == agent_id && agent.status != AgentStatus::Arrested {
                agent.status = AgentStatus::Ready;
                agent.assigned = None;
            }
        }
    }
    agency.operations.retain(|op| op.target != target);
    Ok(format!("Rete ritirata da {target}"))
}

#[allow(clippy::too_many_arguments)]
pub fn launch_player_op(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    day: u32,
    government: bool,
    target: &str,
    kind: OpKind,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo dirige i servizi".into());
    }
    if target == player_iso {
        return Err("Non puoi operare contro la tua nazione".into());
    }
    ensure_player_agency(player_iso, intel, nations);
    if let Some(reason) = launch_block(player_iso, intel, nations, player_iso, target, kind, day) {
        return Err(reason.into());
    }
    if launch(
        player_iso, intel, nations, wars, player_iso, target, kind, day,
    ) {
        Ok(format!("{} avviata contro {target}", kind.label()))
    } else {
        Err("Operazione rifiutata".into())
    }
}

pub fn recruit_agent(
    player: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    day: u32,
    government: bool,
) -> Result<String, String> {
    let slot = {
        let agency = player_agency(player, intel, nations, government)?;
        let active = agency
            .agents
            .iter()
            .filter(|agent| agent.status != AgentStatus::Arrested)
            .count();
        if active >= 6 {
            return Err("Organico completo: massimo 6 agenti".into());
        }
        if agency.intel_points < 15.0 {
            return Err(format!(
                "Servono 15 IP, ne hai {:.0}",
                agency.intel_points.floor()
            ));
        }
        agency.agents.len()
    };
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let floor = intel_treasury_floor(nation.gdp_b);
    if nation.treasury_b <= floor {
        return Err(format!("Cassa al limite di {:.0} mld", floor));
    }
    nation.move_treasury(-recruit_cost_b(nation.gdp_b));
    let seed = format!("agent:{player}:{}:{day}", slot + 1);
    let skill = seeded_int(&format!("{seed}:skill"), 62, 86) as f64;
    let stealth = seeded_int(&format!("{seed}:stealth"), 64, 86) as f64;
    let Some(agency) = intel
        .agencies
        .iter_mut()
        .find(|agency| agency.iso == player)
    else {
        return Err("Agenzia assente".into());
    };
    agency.intel_points = round2(clamp(agency.intel_points - 15.0, 0.0, 100.0));
    let id = format!("agent_{player}_{day}_{}", slot + 1);
    let name = agent_display_name(&id);
    agency.agents.push(Agent {
        id,
        name: name.clone(),
        skill,
        stealth,
        status: AgentStatus::Ready,
        assigned: None,
        completed: 0,
    });
    Ok(format!("Reclutato {name}, Abilità {skill:.0}"))
}

pub fn player_sweep(
    player: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    day: u32,
    government: bool,
) -> Result<String, String> {
    refresh_directors(intel, nations);
    {
        let agency = player_agency(player, intel, nations, government)?;
        let waited = day as i32 - agency.last_sweep_day;
        if waited < 30 {
            return Err(format!(
                "Rastrellamento disponibile tra {} giorni",
                30 - waited
            ));
        }
        if agency.intel_points < 12.0 {
            return Err(format!(
                "Servono 12 IP, ne hai {:.0}",
                agency.intel_points.floor()
            ));
        }
    }
    run_sweep(intel, nations, player, day);
    Ok("Rastrellamento completato".into())
}

fn player_agency<'a>(
    player: &str,
    intel: &'a mut IntelState,
    nations: &[NationEconomy],
    government: bool,
) -> Result<&'a mut Agency, String> {
    if !government {
        return Err("Solo il governo dirige i servizi".into());
    }
    let Some(nation) = nations.iter().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if nation.is_annexed() {
        return Err("Questa nazione non ha un servizio autonomo".into());
    }
    ensure_player_agency(player, intel, nations);
    intel
        .agencies
        .iter_mut()
        .find(|agency| agency.iso == player)
        .ok_or_else(|| "Agenzia assente".into())
}

/// Daily operation countdown and resolution. Returns nations whose books changed.
pub fn advance_day(
    player: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    day: u32,
) -> Vec<String> {
    refresh_directors(intel, nations);
    let mut mutated = Vec::new();
    let order: Vec<String> = intel
        .agencies
        .iter()
        .map(|agency| agency.iso.clone())
        .collect();
    for iso in order {
        let Some(index) = intel.agencies.iter().position(|agency| agency.iso == iso) else {
            continue;
        };
        if intel.agencies[index].operations.is_empty() {
            continue;
        }
        let ops = intel.agencies[index].operations.clone();
        let mut remaining = Vec::new();
        for op in ops {
            let days_left = op.days_left.saturating_sub(1);
            if days_left > 0 {
                remaining.push(CovertOp { days_left, ..op });
                continue;
            }
            resolve_op(player, intel, nations, wars, day, &iso, &op, &mut mutated);
        }
        if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == iso) {
            agency.operations = remaining;
        }
    }
    mutated
}

pub fn settle_month(player: &str, intel: &mut IntelState, nations: &mut [NationEconomy], day: u32) {
    ensure_player_agency(player, intel, nations);
    refresh_directors(intel, nations);
    let snapshot: Vec<(String, Posture)> = intel
        .agencies
        .iter()
        .map(|agency| (agency.iso.clone(), agency.posture))
        .collect();
    for index in 0..intel.agencies.len() {
        let iso = intel.agencies[index].iso.clone();
        let Some(nation_index) = nations.iter().position(|nation| nation.iso_num == iso) else {
            continue;
        };
        if (!nations[nation_index].is_major && iso != player) || nations[nation_index].is_annexed()
        {
            continue;
        }
        let budget = intel.agencies[index].budget_level;
        let (treasury_floor, treasury_cap) =
            crate::economy::treasury_bounds_for_gdp(nations[nation_index].gdp_b);
        let safe_floor = (treasury_floor * 100.0).ceil() / 100.0;
        let safe_cap = (treasury_cap * 100.0).floor() / 100.0;
        let nation = &mut nations[nation_index];
        nation.move_treasury(-budget.monthly_cost(nation.gdp_b));
        nation.treasury_b = clamp(nation.treasury_b, safe_floor, safe_cap);
        let security = js_round(nations[nation_index].budget_security * 0.8);
        let director = intel.agencies[index]
            .director_competence
            .map(|competence| js_round((competence - 55.0) / 15.0))
            .unwrap_or(0.0);
        let spy = if intel.agencies[index].spymaster {
            2.0
        } else {
            0.0
        };
        let posture_cost = match intel.agencies[index].posture {
            Posture::Passive => 0.0,
            Posture::Vigilant => 2.0,
            Posture::Lockdown => 5.0,
        };
        let gain = budget.monthly_points() + security + director + spy - posture_cost;
        intel.agencies[index].intel_points =
            round2(clamp(intel.agencies[index].intel_points + gain, 0.0, 100.0));

        let networks = intel.agencies[index].networks.clone();
        let mut next_networks = HashMap::new();
        for (target, net) in networks {
            let Some(target_nation) = nations.iter().find(|nation| nation.iso_num == target) else {
                continue;
            };
            if target_nation.is_annexed() {
                continue;
            }
            let target_posture = snapshot
                .iter()
                .find(|(other, _)| other == &target)
                .map(|(_, posture)| *posture)
                .unwrap_or(Posture::Passive);
            let cover_delta = match target_posture {
                Posture::Lockdown => -9.0,
                Posture::Vigilant => -4.0,
                _ if net.compromised => 0.0,
                _ if net.cover < 85.0 => 2.0,
                _ => 0.0,
            };
            let cover = round1(clamp(net.cover + cover_delta, 0.0, 100.0));
            let compromised = cover < 25.0;
            let mut infiltration = net.infiltration;
            if !compromised && cover >= 25.0 {
                let gain = if net.assigned.is_some() { 5.0 } else { 2.0 };
                infiltration = round1(clamp(net.infiltration + gain, 0.0, 100.0));
                if infiltration >= 15.0 {
                    let passive = if net.assigned.is_some() || infiltration >= 45.0 {
                        6.0
                    } else {
                        3.0
                    };
                    let previous = intel.agencies[index]
                        .dossiers
                        .get(&target)
                        .copied()
                        .unwrap_or(0.0);
                    intel.agencies[index].dossiers.insert(
                        target.clone(),
                        round1(clamp(previous + passive, 0.0, 100.0)),
                    );
                }
            }
            next_networks.insert(
                target,
                Network {
                    cover,
                    infiltration,
                    compromised,
                    ..net
                },
            );
        }
        intel.agencies[index].networks = next_networks;
        let assignments = active_assignments(&intel.agencies[index], nations);
        for agent in &mut intel.agencies[index].agents {
            if agent.status == AgentStatus::Compromised {
                agent.status = AgentStatus::Ready;
                agent.assigned = None;
            } else if agent.status == AgentStatus::Deployed {
                match assignments.get(&agent.id) {
                    None => {
                        agent.status = AgentStatus::Ready;
                        agent.assigned = None;
                    }
                    Some(target) if agent.assigned.as_deref() != Some(target.as_str()) => {
                        agent.assigned = Some(target.clone());
                    }
                    Some(_) => {}
                }
            }
        }
    }
    let _ = day;
}

pub fn run_ai(
    player: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    day: u32,
) {
    refresh_directors(intel, nations);
    let majors: Vec<String> = intel
        .nation_order
        .iter()
        .filter(|iso| {
            iso.as_str() != player
                && nations.iter().any(|nation| {
                    nation.iso_num == **iso && nation.is_major && !nation.is_annexed()
                })
        })
        .cloned()
        .collect();
    if majors.is_empty() {
        return;
    }
    let start = (deterministic_hash(&format!("ai_intel_turn:{day}")) as usize) % majors.len();
    let mut started = 0;
    for offset in 0..majors.len() {
        let iso = majors[(offset + start) % majors.len()].clone();
        let at_war = nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .map(|nation| nation.war_count > 0.0)
            .unwrap_or(false);
        let recent = intel
            .incidents
            .iter()
            .any(|incident| incident.target == iso && day.saturating_sub(incident.day) <= 31);
        let Some(agency) = intel.agency(&iso) else {
            continue;
        };
        let desired = if at_war && agency.intel_points >= 20.0 {
            Posture::Lockdown
        } else if (at_war || recent) && agency.intel_points >= 12.0 {
            Posture::Vigilant
        } else if agency.intel_points < 8.0 {
            Posture::Passive
        } else {
            agency.posture
        };
        if desired != agency.posture {
            if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == iso) {
                agency.posture = desired;
            }
        }
        let sweep_ready = intel.agency(&iso).is_some_and(|agency| {
            (at_war || recent)
                && agency.intel_points >= 15.0
                && day as i32 - agency.last_sweep_day >= 28
        });
        if sweep_ready {
            run_sweep(intel, nations, &iso, day);
        }
        if started >= 3 {
            continue;
        }
        let Some(agency) = intel.agency(&iso) else {
            continue;
        };
        if agency.intel_points < 12.0 {
            continue;
        }
        let Some(target) = best_target(intel, nations, wars, &iso) else {
            continue;
        };
        let net = intel
            .agency(&iso)
            .and_then(|agency| agency.networks.get(&target));
        let dossier = intel
            .agency(&iso)
            .and_then(|agency| agency.dossiers.get(&target).copied())
            .unwrap_or(0.0);
        let infiltration = net.map(|network| network.infiltration).unwrap_or(0.0);
        let at_war_target = wars.at_war(&iso, &target);
        let rel = intel.relation(&iso, &target);
        let mut kinds = Vec::new();
        if net.is_none() || infiltration < 20.0 {
            kinds.push(OpKind::InfiltrateNetwork);
        } else if dossier < 35.0 {
            kinds.push(OpKind::ExtractDossier);
        } else if at_war_target || rel < -45.0 {
            if at_war_target {
                kinds.push(OpKind::MilitarySabotage);
            }
            kinds.extend([
                OpKind::GridSabotage,
                OpKind::IndustrialCyberSabotage,
                OpKind::DisinformationUnrest,
            ]);
            if dossier >= 70.0 {
                kinds.push(OpKind::LeakCompromat);
            }
            kinds.extend([OpKind::ExtractDossier, OpKind::InfiltrateNetwork]);
        } else {
            kinds.extend([OpKind::ExtractDossier, OpKind::InfiltrateNetwork]);
        }
        for kind in kinds {
            if launch(player, intel, nations, wars, &iso, &target, kind, day) {
                started += 1;
                break;
            }
        }
    }
}

fn best_target(
    intel: &IntelState,
    nations: &[NationEconomy],
    wars: &ActiveWars,
    iso: &str,
) -> Option<String> {
    let sanctions = intel
        .sanctions_against
        .get(iso)
        .cloned()
        .unwrap_or_default();
    let mut scored: Vec<(String, f64)> = intel
        .nation_order
        .iter()
        .filter(|target| target.as_str() != iso)
        .filter(|target| {
            nations
                .iter()
                .any(|nation| nation.iso_num == **target && !nation.is_annexed())
        })
        .filter_map(|target| {
            let rel = intel.relation(iso, target);
            let war = if wars.at_war(iso, target) {
                1000.0
            } else {
                0.0
            };
            let sanction = if sanctions.iter().any(|item| item == target) {
                350.0
            } else {
                0.0
            };
            let hostile = if rel < -20.0 { -rel } else { 0.0 };
            let score = war + sanction + hostile;
            (score > 20.0).then(|| (target.clone(), score))
        })
        .collect();
    scored.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scored.into_iter().next().map(|(target, _)| target)
}

#[allow(clippy::too_many_arguments)]
fn launch(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    actor: &str,
    target: &str,
    kind: OpKind,
    day: u32,
) -> bool {
    let _ = wars;
    if !can_launch(player_iso, intel, nations, actor, target, kind, day) {
        return false;
    }
    let blueprint = blueprint(kind);
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == actor) else {
        return false;
    };
    nation.move_treasury(-scale_treasury_b(blueprint.cost_b, nation.gdp_b));
    let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) else {
        return false;
    };
    let assigned = agency
        .networks
        .get(target)
        .and_then(|network| network.assigned.clone())
        .filter(|id| {
            agency
                .agents
                .iter()
                .any(|agent| agent.id == *id && agent.status != AgentStatus::Arrested)
        });
    let op_id = format!(
        "op_{actor}_{target}_{}_{day}_{}",
        kind_key(kind),
        agency.operations.len() + 1
    );
    if let Some(id) = &assigned {
        for agent in &mut agency.agents {
            if agent.id == *id && agent.status == AgentStatus::Ready {
                agent.status = AgentStatus::Deployed;
                agent.assigned = Some(target.to_string());
            }
        }
    }
    agency.intel_points = round2(clamp(agency.intel_points - blueprint.cost_ip, 0.0, 100.0));
    agency.operations.push(CovertOp {
        id: op_id,
        kind,
        target: target.to_string(),
        days_left: blueprint.duration,
        assigned,
    });
    agency.cooldowns.insert(
        format!("{}:{target}", kind_key(kind)),
        day + blueprint.cooldown,
    );
    true
}

fn can_launch(
    player_iso: &str,
    intel: &IntelState,
    nations: &[NationEconomy],
    actor: &str,
    target: &str,
    kind: OpKind,
    day: u32,
) -> bool {
    launch_block(player_iso, intel, nations, actor, target, kind, day).is_none()
}

fn launch_block(
    player_iso: &str,
    intel: &IntelState,
    nations: &[NationEconomy],
    actor: &str,
    target: &str,
    kind: OpKind,
    day: u32,
) -> Option<&'static str> {
    let Some(actor_nation) = nations.iter().find(|nation| nation.iso_num == actor) else {
        return Some("Nazione giocatore assente");
    };
    let Some(target_nation) = nations.iter().find(|nation| nation.iso_num == target) else {
        return Some("Nazione bersaglio assente");
    };
    let Some(agency) = intel.agency(actor) else {
        return Some("Agenzia assente");
    };
    if (!actor_nation.is_major && actor != player_iso)
        || actor_nation.is_annexed()
        || target_nation.is_annexed()
        || actor == target
    {
        return Some("Bersaglio non operativo");
    }
    let blueprint = blueprint(kind);
    if agency.operations.len() >= agency.budget_level.max_ops() {
        return Some("Operazioni simultanee al massimo");
    }
    if agency
        .operations
        .iter()
        .any(|op| op.target == target && op.kind == kind)
    {
        return Some("Missione già in corso");
    }
    if day
        < agency
            .cooldowns
            .get(&format!("{}:{target}", kind_key(kind)))
            .copied()
            .unwrap_or(0)
    {
        return Some("Operazione in ricarica");
    }
    let infiltration = agency
        .networks
        .get(target)
        .map(|network| network.infiltration)
        .unwrap_or(0.0);
    let dossier = agency.dossiers.get(target).copied().unwrap_or(0.0);
    if infiltration < blueprint.min_infiltration {
        return Some("Infiltrazione insufficiente");
    }
    if dossier < blueprint.min_dossier {
        return Some("Dossier insufficiente");
    }
    if agency.intel_points < blueprint.cost_ip {
        return Some("Punti intelligence insufficienti");
    }
    let floor = if actor == player_iso || day > 60 {
        intel_treasury_floor(actor_nation.gdp_b)
    } else {
        -30.0
    };
    if actor_nation.treasury_b <= floor {
        return Some("Cassa al limite per operazioni coperte");
    }
    None
}

fn run_sweep(intel: &mut IntelState, nations: &mut [NationEconomy], actor: &str, day: u32) {
    let defense = counterintel_defense(intel, nations, actor);
    let sweep_bonus = intel
        .agency(actor)
        .map(|agency| agency.budget_level.op_bonus() * 0.5)
        .unwrap_or(0.0);
    let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) else {
        return;
    };
    agency.intel_points = round2(clamp(agency.intel_points - 12.0, 0.0, 100.0));
    agency.last_sweep_day = day as i32;
    let foreigners: Vec<String> = intel
        .agencies
        .iter()
        .filter(|agency| agency.iso != actor && agency.networks.contains_key(actor))
        .map(|agency| agency.iso.clone())
        .collect();
    let mut detected = 0;
    for foreign in foreigners {
        let Some(network) = intel
            .agency(&foreign)
            .and_then(|agency| agency.networks.get(actor))
            .cloned()
        else {
            continue;
        };
        let roll = deterministic_roll(&format!("sweep:{day}:{actor}:{foreign}"));
        let chance = clamp(
            defense + sweep_bonus + (100.0 - network.cover) * 0.45 - network.strength * 0.15,
            15.0,
            96.0,
        );
        if network.cover >= 45.0 && roll >= chance {
            continue;
        }
        detected += 1;
        let infil_drop = seeded_int(&format!("sweep_inf:{day}:{foreign}"), 20, 40) as f64;
        let cover_drop = seeded_int(&format!("sweep_cov:{day}:{foreign}"), 25, 45) as f64;
        let next_infil = round1((network.infiltration - infil_drop).max(0.0));
        let next_cover = round1((network.cover - cover_drop).max(0.0));
        let neutralized = next_infil <= 0.0 || next_cover <= 10.0;
        if let Some(agency) = intel
            .agencies
            .iter_mut()
            .find(|agency| agency.iso == foreign)
        {
            if neutralized {
                agency.networks.remove(actor);
                if let Some(agent_id) = &network.assigned {
                    for agent in &mut agency.agents {
                        if agent.id == *agent_id {
                            agent.status = if next_cover <= 5.0 {
                                AgentStatus::Arrested
                            } else {
                                AgentStatus::Compromised
                            };
                            agent.assigned = None;
                        }
                    }
                }
                agency.operations.retain(|op| op.target != actor);
            } else if let Some(network) = agency.networks.get_mut(actor) {
                network.infiltration = next_infil;
                network.cover = next_cover;
                network.compromised = next_cover < 25.0;
            }
        }
        intel.incidents.insert(
            0,
            Incident {
                day,
                target: actor.to_string(),
            },
        );
        intel.incidents.truncate(60);
        adjust_relations(
            intel,
            actor,
            &foreign,
            if neutralized { -18.0 } else { -10.0 },
        );
    }
    if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == actor) {
        let posture = intel
            .agency(actor)
            .map(|agency| agency.posture)
            .unwrap_or(Posture::Passive);
        if (detected > 0 || posture != Posture::Passive)
            && (nation.intel_grid_sabotage_days > 0 || nation.intel_cyber_sabotage_days > 0)
        {
            nation.intel_grid_sabotage_days = nation.intel_grid_sabotage_days.saturating_sub(5);
            nation.intel_cyber_sabotage_days = nation.intel_cyber_sabotage_days.saturating_sub(5);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_op(
    player_iso: &str,
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    day: u32,
    actor: &str,
    op: &CovertOp,
    mutated: &mut Vec<String>,
) {
    let target_ok = nations
        .iter()
        .any(|nation| nation.iso_num == op.target && !nation.is_annexed());
    let actor_ok = nations
        .iter()
        .any(|nation| nation.iso_num == actor && !nation.is_annexed());
    if !target_ok || !actor_ok {
        free_agent(intel, actor, op);
        return;
    }
    let preview = preview_pct(
        intel,
        nations,
        actor,
        &op.target,
        op.kind,
        op.assigned.as_deref(),
    );
    let success_roll = deterministic_roll(&format!("op_res:{day}:{}:success", op.id));
    let detection_roll = deterministic_roll(&format!("op_res:{day}:{}:detect", op.id));
    let succeeded = success_roll < preview.0;
    let detected = detection_roll < preview.1;
    if succeeded {
        apply_success(intel, nations, wars, actor, op, day, mutated);
        if let Some(agent_id) = &op.assigned {
            let stays = intel
                .agency(actor)
                .and_then(|agency| agency.networks.get(&op.target))
                .and_then(|network| network.assigned.as_deref())
                == Some(agent_id.as_str());
            if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) {
                for agent in &mut agency.agents {
                    if agent.id == *agent_id {
                        agent.completed += 1;
                        agent.skill = (agent.skill + 1.0).min(98.0);
                        agent.status = if stays {
                            AgentStatus::Deployed
                        } else {
                            AgentStatus::Ready
                        };
                        agent.assigned = if stays { Some(op.target.clone()) } else { None };
                    }
                }
            }
        }
    }
    if detected {
        if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) {
            if let Some(network) = agency.networks.get(&op.target).cloned() {
                let cover = round1((network.cover - 30.0).max(0.0));
                let strength =
                    round1((network.strength - if succeeded { 10.0 } else { 35.0 }).max(0.0));
                agency.networks.insert(
                    op.target.clone(),
                    Network {
                        cover,
                        strength,
                        compromised: cover < 25.0,
                        ..network
                    },
                );
            }
            if !succeeded {
                if let Some(agent_id) = &op.assigned {
                    let critical = agency
                        .networks
                        .get(&op.target)
                        .map(|network| network.cover < 35.0 || network.strength < 25.0)
                        .unwrap_or(true);
                    for agent in &mut agency.agents {
                        if agent.id == *agent_id {
                            agent.status = if critical {
                                AgentStatus::Arrested
                            } else {
                                AgentStatus::Compromised
                            };
                            agent.assigned = None;
                        }
                    }
                    if let Some(network) = agency.networks.get_mut(&op.target) {
                        if network.assigned.as_deref() == Some(agent_id.as_str()) {
                            network.assigned = None;
                        }
                    }
                }
            }
        }
        adjust_relations(
            intel,
            actor,
            &op.target,
            if succeeded { -22.0 } else { -32.0 },
        );
        mark(mutated, actor);
        mark(mutated, &op.target);
        intel.incidents.insert(
            0,
            Incident {
                day,
                target: op.target.clone(),
            },
        );
        intel.incidents.truncate(60);
    } else if succeeded {
        let alert = !matches!(op.kind, OpKind::InfiltrateNetwork | OpKind::ExtractDossier);
        if alert || actor == player_iso || op.target == player_iso {
            intel.incidents.insert(
                0,
                Incident {
                    day,
                    target: op.target.clone(),
                },
            );
            intel.incidents.truncate(60);
        }
    } else {
        free_agent(intel, actor, op);
        intel.incidents.insert(
            0,
            Incident {
                day,
                target: op.target.clone(),
            },
        );
        intel.incidents.truncate(60);
    }
}

fn apply_success(
    intel: &mut IntelState,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    actor: &str,
    op: &CovertOp,
    day: u32,
    mutated: &mut Vec<String>,
) {
    match op.kind {
        OpKind::InfiltrateNetwork => {
            if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) {
                let next = if let Some(existing) = agency.networks.get(&op.target) {
                    let cover = round1(clamp(existing.cover + 8.0, 0.0, 100.0));
                    Network {
                        strength: round1(clamp(existing.strength + 22.0, 0.0, 100.0)),
                        infiltration: round1(clamp(existing.infiltration + 18.0, 0.0, 100.0)),
                        cover,
                        compromised: existing.cover + 8.0 < 25.0,
                        assigned: existing.assigned.clone(),
                    }
                } else {
                    Network {
                        strength: 22.0,
                        cover: 75.0,
                        infiltration: 18.0,
                        compromised: false,
                        assigned: op.assigned.clone(),
                    }
                };
                agency.networks.insert(op.target.clone(), next);
            }
        }
        OpKind::ExtractDossier => {
            if let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) {
                let previous = agency.dossiers.get(&op.target).copied().unwrap_or(0.0);
                agency.dossiers.insert(
                    op.target.clone(),
                    round1(clamp(previous + 28.0, 0.0, 100.0)),
                );
            }
        }
        OpKind::DisinformationUnrest => {
            let lockdown = intel
                .agency(&op.target)
                .is_some_and(|agency| agency.posture == Posture::Lockdown);
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == op.target)
            {
                nation.unrest_pct = round2(clamp(
                    nation.unrest_pct + if lockdown { 3.5 } else { 7.0 },
                    0.0,
                    100.0,
                ));
                if !lockdown {
                    nation.stability_pct = round2(clamp(nation.stability_pct - 3.5, 0.0, 100.0));
                }
                nation.shift_approval(-4.5);
                mark(mutated, &op.target);
            }
        }
        OpKind::GridSabotage => {
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == op.target)
            {
                nation.intel_grid_sabotage_days = nation.intel_grid_sabotage_days.max(25);
                nation.delay_building(10);
                mark(mutated, &op.target);
            }
        }
        OpKind::IndustrialCyberSabotage => {
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == op.target)
            {
                nation.intel_cyber_sabotage_days = nation.intel_cyber_sabotage_days.max(25);
                nation.infrastructure_quality =
                    round2(clamp(nation.infrastructure_quality - 2.5, 5.0, 100.0));
                nation.cut_research(12.0);
                mark(mutated, &op.target);
            }
        }
        OpKind::MilitarySabotage => {
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == op.target)
            {
                nation.forces.land = round2(clamp(nation.forces.land - 6.0, 0.0, 100.0));
                nation.forces.air = round2(clamp(nation.forces.air - 6.0, 0.0, 100.0));
                nation.forces.sea = round2(clamp(nation.forces.sea - 6.0, 0.0, 100.0));
                nation.military_strength =
                    round2(clamp(nation.military_strength - 4.0, 5.0, 100.0));
                mark(mutated, &op.target);
            }
            for war in &mut wars.fronts {
                let matched = (war.attacker == actor && war.defender == op.target)
                    || (war.attacker == op.target && war.defender == actor);
                if !matched || war.capitulated {
                    continue;
                }
                let blow = crate::war::SABOTAGE_FRONT;
                let delta = if war.attacker == actor { blow } else { -blow };
                war.attacker_progress = round2(clamp(war.attacker_progress + delta, -100.0, 100.0));
                war.log.sabotage.push(crate::war::FrontSabotage {
                    day,
                    by: actor.to_string(),
                });
            }
        }
        OpKind::LeakCompromat => {
            // shortcut: ministerial scandal waits until politicians are stored
            if let Some(nation) = nations
                .iter_mut()
                .find(|nation| nation.iso_num == op.target)
            {
                nation.stability_pct = round2(clamp(nation.stability_pct - 6.0, 0.0, 100.0));
                mark(mutated, &op.target);
            }
        }
    }
    let _ = day;
}

fn preview_pct(
    intel: &IntelState,
    nations: &[NationEconomy],
    actor: &str,
    target: &str,
    kind: OpKind,
    agent_id: Option<&str>,
) -> (f64, f64) {
    let blueprint = blueprint(kind);
    let Some(agency) = intel.agency(actor) else {
        return (blueprint.success, blueprint.detection);
    };
    let network = agency.networks.get(target);
    let agent = agent_id.and_then(|id| {
        agency
            .agents
            .iter()
            .find(|agent| agent.id == id && agent.status != AgentStatus::Arrested)
    });
    let defense = counterintel_defense(intel, nations, target);
    let specialty = if specialty_matches(agency.specialty, kind) {
        8.0
    } else {
        0.0
    };
    let director = agency
        .director_competence
        .map(|competence| (competence - 55.0) * 0.16)
        .unwrap_or(0.0)
        + if agency.spymaster { 5.0 } else { 0.0 };
    let skill = agent
        .map(|agent| (agent.skill - 50.0) * 0.35)
        .unwrap_or(0.0);
    let infil = network
        .map(|network| (network.infiltration * 0.15).min(12.0))
        .unwrap_or(0.0);
    let success = round1(clamp(
        blueprint.success + agency.budget_level.op_bonus() + specialty + director + skill + infil
            - (defense - 45.0) * 0.38,
        12.0,
        95.0,
    ));
    let cover = network
        .map(|network| (network.cover - 50.0) * 0.22)
        .unwrap_or(0.0);
    let stealth = agent
        .map(|agent| (agent.stealth - 50.0) * 0.25)
        .unwrap_or(0.0);
    let detection = round1(clamp(
        blueprint.detection + (defense - 40.0) * 0.35
            - cover
            - stealth
            - if agency.spymaster { 4.0 } else { 0.0 }
            - if agency.specialty == Specialty::Counterintel {
                3.0
            } else {
                0.0
            },
        5.0,
        85.0,
    ));
    (success, detection)
}

fn counterintel_defense(intel: &IntelState, nations: &[NationEconomy], iso: &str) -> f64 {
    let Some(nation) = nations.iter().find(|nation| nation.iso_num == iso) else {
        return 25.0;
    };
    if !nation.is_major {
        return round2(clamp(
            25.0 + nation.budget_security * 6.0 + nation.stability_pct * 0.25,
            15.0,
            75.0,
        ));
    }
    let agency = intel.agency(iso);
    let budget = agency
        .map(|agency| agency.budget_level.defense_bonus())
        .unwrap_or(0.0);
    let posture = agency
        .map(|agency| match agency.posture {
            Posture::Passive => 0.0,
            Posture::Vigilant => 18.0,
            Posture::Lockdown => 35.0,
        })
        .unwrap_or(0.0);
    let director = agency
        .and_then(|agency| agency.director_competence)
        .map(|competence| (competence - 55.0) * 0.2)
        .unwrap_or(0.0);
    let spy = if agency.is_some_and(|agency| agency.spymaster) {
        10.0
    } else {
        0.0
    };
    let specialty = if agency.is_some_and(|agency| agency.specialty == Specialty::Counterintel) {
        8.0
    } else {
        0.0
    };
    round2(clamp(
        25.0 + nation.budget_security * 5.0
            + nation.stability_pct * 0.18
            + budget
            + posture
            + director
            + spy
            + specialty,
        15.0,
        95.0,
    ))
}

fn free_agent(intel: &mut IntelState, actor: &str, op: &CovertOp) {
    let Some(agent_id) = &op.assigned else {
        return;
    };
    let Some(agency) = intel.agencies.iter_mut().find(|agency| agency.iso == actor) else {
        return;
    };
    let stays = agency
        .networks
        .get(&op.target)
        .and_then(|network| network.assigned.as_deref())
        == Some(agent_id.as_str());
    if stays {
        return;
    }
    for agent in &mut agency.agents {
        if agent.id == *agent_id && agent.status == AgentStatus::Deployed {
            agent.status = AgentStatus::Ready;
            agent.assigned = None;
        }
    }
}

fn active_assignments(agency: &Agency, nations: &[NationEconomy]) -> HashMap<String, String> {
    let mut assignments = HashMap::new();
    for (target, network) in &agency.networks {
        if let Some(agent) = &network.assigned {
            assignments.insert(agent.clone(), target.clone());
        }
    }
    for op in &agency.operations {
        let alive = nations
            .iter()
            .any(|nation| nation.iso_num == op.target && !nation.is_annexed());
        if alive {
            if let Some(agent) = &op.assigned {
                assignments
                    .entry(agent.clone())
                    .or_insert(op.target.clone());
            }
        }
    }
    assignments
}

fn adjust_relations(intel: &mut IntelState, left: &str, right: &str, delta: f64) {
    bump_relation(intel, left, right, delta);
    bump_relation(intel, right, left, delta);
}

fn bump_relation(intel: &mut IntelState, from: &str, to: &str, delta: f64) {
    let current = intel.relation(from, to);
    let next = js_round(clamp(current + delta, -100.0, 100.0));
    intel
        .relations
        .entry(from.to_string())
        .or_default()
        .insert(to.to_string(), next);
}

fn mark(mutated: &mut Vec<String>, iso: &str) {
    if !mutated.iter().any(|item| item == iso) {
        mutated.push(iso.to_string());
    }
}

fn specialty_matches(specialty: Specialty, kind: OpKind) -> bool {
    match specialty {
        Specialty::Humint => matches!(kind, OpKind::InfiltrateNetwork | OpKind::LeakCompromat),
        Specialty::Sigint => matches!(
            kind,
            OpKind::ExtractDossier | OpKind::IndustrialCyberSabotage
        ),
        Specialty::Sabotage => matches!(
            kind,
            OpKind::GridSabotage | OpKind::MilitarySabotage | OpKind::IndustrialCyberSabotage
        ),
        Specialty::Counterintel => {
            matches!(kind, OpKind::DisinformationUnrest | OpKind::ExtractDossier)
        }
    }
}

fn blueprint(kind: OpKind) -> OpBlueprint {
    match kind {
        OpKind::InfiltrateNetwork => OpBlueprint {
            min_infiltration: 0.0,
            min_dossier: 0.0,
            duration: 12,
            cost_ip: 10.0,
            cost_b: 0.2,
            success: 82.0,
            detection: 14.0,
            cooldown: 15,
        },
        OpKind::ExtractDossier => OpBlueprint {
            min_infiltration: 15.0,
            min_dossier: 0.0,
            duration: 15,
            cost_ip: 12.0,
            cost_b: 0.2,
            success: 78.0,
            detection: 16.0,
            cooldown: 18,
        },
        OpKind::DisinformationUnrest => OpBlueprint {
            min_infiltration: 25.0,
            min_dossier: 0.0,
            duration: 18,
            cost_ip: 16.0,
            cost_b: 0.4,
            success: 70.0,
            detection: 24.0,
            cooldown: 30,
        },
        OpKind::GridSabotage => OpBlueprint {
            min_infiltration: 35.0,
            min_dossier: 25.0,
            duration: 20,
            cost_ip: 22.0,
            cost_b: 0.8,
            success: 62.0,
            detection: 30.0,
            cooldown: 45,
        },
        OpKind::IndustrialCyberSabotage => OpBlueprint {
            min_infiltration: 35.0,
            min_dossier: 25.0,
            duration: 20,
            cost_ip: 20.0,
            cost_b: 0.7,
            success: 64.0,
            detection: 28.0,
            cooldown: 45,
        },
        OpKind::MilitarySabotage => OpBlueprint {
            min_infiltration: 40.0,
            min_dossier: 35.0,
            duration: 22,
            cost_ip: 24.0,
            cost_b: 0.9,
            success: 58.0,
            detection: 32.0,
            cooldown: 45,
        },
        OpKind::LeakCompromat => OpBlueprint {
            min_infiltration: 30.0,
            min_dossier: 70.0,
            duration: 14,
            cost_ip: 25.0,
            cost_b: 0.5,
            success: 68.0,
            detection: 26.0,
            cooldown: 60,
        },
    }
}

fn kind_key(kind: OpKind) -> &'static str {
    match kind {
        OpKind::InfiltrateNetwork => "infiltrate_network",
        OpKind::ExtractDossier => "extract_dossier",
        OpKind::DisinformationUnrest => "disinformation_unrest",
        OpKind::GridSabotage => "grid_sabotage",
        OpKind::IndustrialCyberSabotage => "industrial_cyber_sabotage",
        OpKind::MilitarySabotage => "military_sabotage",
        OpKind::LeakCompromat => "leak_compromat",
    }
}

fn opening() -> &'static IntelState {
    static INTEL: OnceLock<IntelState> = OnceLock::new();
    INTEL
        .get_or_init(|| load_opening().unwrap_or_else(|err| panic!("world_2026.json intel: {err}")))
}

fn load_opening() -> Result<IntelState, String> {
    let text = include_str!("../assets/world_2026.json");
    let file: IntelFile = serde_json::from_str(text).map_err(|err| err.to_string())?;
    let mut relations = HashMap::new();
    let mut sanctions_against = HashMap::new();
    for nation in file.nations {
        relations.insert(nation.iso_num.clone(), nation.relations);
        sanctions_against.insert(nation.iso_num, nation.sanctions_against);
    }
    let agencies = file
        .agencies
        .into_iter()
        .map(|seed| Agency {
            iso: seed.iso,
            specialty: seed.specialty,
            intel_points: 35.0,
            budget_level: BudgetLevel::Standard,
            posture: Posture::Passive,
            last_sweep_day: -999,
            director_competence: seed.director_competence,
            spymaster: seed.spymaster,
            agents: seed
                .agents
                .into_iter()
                .map(|agent| {
                    let name = agent_display_name(&agent.id);
                    Agent {
                        id: agent.id,
                        name,
                        skill: agent.skill,
                        stealth: agent.stealth,
                        status: AgentStatus::Ready,
                        assigned: None,
                        completed: 0,
                    }
                })
                .collect(),
            networks: seed
                .networks
                .into_iter()
                .map(|network| {
                    (
                        network.target,
                        Network {
                            strength: network.strength,
                            cover: network.cover,
                            infiltration: network.infiltration,
                            compromised: false,
                            assigned: None,
                        },
                    )
                })
                .collect(),
            dossiers: seed
                .dossiers
                .into_iter()
                .map(|dossier| (dossier.target, dossier.intel_level))
                .collect(),
            operations: Vec::new(),
            cooldowns: HashMap::new(),
        })
        .collect();
    Ok(IntelState {
        agencies,
        relations,
        sanctions_against,
        sanction_instruments: HashMap::new(),
        pending_sanction_retaliation: Vec::new(),
        nation_order: file.nation_order,
        incidents: Vec::new(),
    })
}

#[derive(Deserialize)]
struct IntelFile {
    nation_order: Vec<String>,
    agencies: Vec<AgencySeed>,
    nations: Vec<NationIntelSeed>,
}

#[derive(Deserialize)]
struct NationIntelSeed {
    iso_num: String,
    #[serde(default)]
    relations: HashMap<String, f64>,
    #[serde(default)]
    sanctions_against: Vec<String>,
}

#[derive(Deserialize)]
struct AgencySeed {
    iso: String,
    specialty: Specialty,
    director_competence: Option<f64>,
    spymaster: bool,
    agents: Vec<AgentSeed>,
    networks: Vec<NetworkSeed>,
    dossiers: Vec<DossierSeed>,
}

#[derive(Deserialize)]
struct AgentSeed {
    id: String,
    skill: f64,
    stealth: f64,
}

#[derive(Deserialize)]
struct NetworkSeed {
    target: String,
    strength: f64,
    cover: f64,
    infiltration: f64,
}

#[derive(Deserialize)]
struct DossierSeed {
    target: String,
    intel_level: f64,
}

fn deterministic_hash(seed: &str) -> u32 {
    let mut hash = 2_166_136_261u32;
    for unit in seed.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

fn deterministic_roll(seed: &str) -> f64 {
    let hash = deterministic_hash(seed);
    js_round(((hash % 10_000) as f64 / 100.0) * 100.0) / 100.0
}

fn seeded_int(seed: &str, min: u32, max: u32) -> u32 {
    if max <= min {
        return min;
    }
    min + deterministic_hash(seed) % (max - min + 1)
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

    #[test]
    fn instrument_fallback_and_pressure_match_web() {
        let mut intel = IntelState {
            agencies: Vec::new(),
            relations: HashMap::new(),
            sanctions_against: HashMap::new(),
            sanction_instruments: HashMap::new(),
            pending_sanction_retaliation: Vec::new(),
            nation_order: Vec::new(),
            incidents: Vec::new(),
        };
        assert!(intel.instruments_from("380", "250").is_empty());
        assert_eq!(intel.sanction_pressure("250"), (0.0, 0.0, 0.0));
        intel.add_sanction("380", "250");
        assert_eq!(
            intel.instruments_from("380", "250"),
            SanctionInstrument::ALL.to_vec()
        );
        intel.set_sanction_instruments("380", "380", "250", &[SanctionInstrument::Trade]);
        assert_eq!(
            intel.instruments_from("380", "250"),
            vec![SanctionInstrument::Trade]
        );
        assert_eq!(intel.sanction_pressure("250"), (1.0, 0.0, 0.0));
        // A legacy pair without a stored list falls back to all three.
        intel.add_sanction("276", "250");
        assert_eq!(intel.sanction_pressure("250"), (2.0, 1.0, 1.0));
        intel.remove_sanction("380", "380", "250");
        assert!(intel.instruments_from("380", "250").is_empty());
        assert_eq!(intel.sanction_pressure("250"), (1.0, 1.0, 1.0));
        intel.set_sanction_instruments(
            "380",
            "276",
            "250",
            &[SanctionInstrument::Finance, SanctionInstrument::Energy],
        );
        assert_eq!(intel.sanction_pressure("250"), (0.0, 1.0, 1.0));
    }

    #[test]
    fn agent_names_are_deterministic_and_persist_in_saves() {
        let intel = IntelState::default();
        let agency = intel.agency("380").expect("Italy agency");
        let cards = agency.agent_cards();
        assert!(!cards.is_empty());
        assert!(
            cards[0].label.contains('«'),
            "expected named agent with codename, got {}",
            cards[0].label
        );
        assert!(!cards[0].label.starts_with("Agente "));
        let name_a = agent_display_name("agent_380_10_1");
        let name_b = agent_display_name("agent_380_10_1");
        assert_eq!(name_a, name_b);
        let json = serde_json::to_string(&intel).expect("serialize intel");
        let reloaded: IntelState = serde_json::from_str(&json).expect("deserialize intel");
        let reloaded_cards = reloaded
            .agency("380")
            .expect("Italy agency after reload")
            .agent_cards();
        assert_eq!(reloaded_cards[0].label, cards[0].label);
    }
}
