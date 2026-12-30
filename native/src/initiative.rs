//! Initiative of the major nations (#89): what each of them wants, whom it sees
//! as a rival, what it remembers of the others and how a dispute climbs from
//! tension to demand, ultimatum and finally sanctions, war or a settlement.
//!
//! Agendas use no randomness: with the same world they are always the same.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::diplomacy::DiplomacyState;
use crate::economy::{geo_distance_km, nation_label, NationEconomy};
use crate::intel::{IntelState, SanctionInstrument};
use crate::news::NewsDraft;
use crate::nexus::{RedPhoneCall, RedPhoneChoice};
use crate::war::{ActiveWars, AiCrisis, CrisisStage};

/// A goal is kept at least this long before it can change.
const GOAL_MIN_DAYS: u32 = 90;
/// Days after which a remembered fact no longer weighs.
const MEMORY_DAYS: u32 = 1825;
/// A rival is replaced only by one that is clearly worse.
const RIVAL_HYSTERESIS: f64 = 10.0;
/// Relations at which a rivalry can turn into a dispute.
pub(crate) const DISPUTE_RELATION: f64 = -20.0;
/// Once a dispute is over, the same nation asks for nothing else for a year.
const DISPUTE_PAUSE_DAYS: u32 = 360;
/// Sanctions born from a dispute are lifted after two years.
const DISPUTE_SANCTION_DAYS: u32 = 720;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    HoldTogether,
    SecureEnergy,
    RestoreFinances,
    ContainRival,
    LeadBloc,
    Grow,
}

impl Goal {
    pub fn label(self) -> &'static str {
        match self {
            Self::HoldTogether => "Tenere unito il Paese",
            Self::SecureEnergy => "Mettere al sicuro l’energia",
            Self::RestoreFinances => "Risanare i conti",
            Self::ContainRival => "Contenere il rivale",
            Self::LeadBloc => "Guidare i propri alleati",
            Self::Grow => "Crescere e commerciare",
        }
    }

    /// What a nation with this goal asks of its rival.
    fn demand(self) -> &'static str {
        match self {
            Self::HoldTogether => "la fine delle ingerenze nella sua politica interna",
            Self::SecureEnergy => "forniture di energia a prezzo ridotto",
            Self::RestoreFinances => "un risarcimento economico",
            Self::ContainRival => "il ritiro delle forze vicine ai confini",
            Self::LeadBloc => "la fine delle pressioni sui suoi alleati",
            Self::Grow => "l’apertura dei mercati alle sue imprese",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Agenda {
    pub goal: Goal,
    pub goal_day: u32,
    pub rival: Option<String>,
    pub rival_reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryKind {
    Aid,
    Sanctions,
    Betrayal,
    Attack,
    Conceded,
    Defied,
}

impl MemoryKind {
    fn weight(self) -> f64 {
        match self {
            Self::Aid => 15.0,
            Self::Conceded => 12.0,
            Self::Defied => -12.0,
            Self::Sanctions => -20.0,
            Self::Betrayal => -30.0,
            Self::Attack => -45.0,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Aid => "ricorda gli aiuti ricevuti",
            Self::Conceded => "ricorda le concessioni ottenute",
            Self::Defied => "ricorda un ultimatum respinto",
            Self::Sanctions => "ricorda le sanzioni subite",
            Self::Betrayal => "ricorda un trattato revocato",
            Self::Attack => "ricorda la guerra subita",
        }
    }
}

/// One fact a major nation remembers about another nation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub holder: String,
    pub about: String,
    pub kind: MemoryKind,
    pub day: u32,
}

impl Memory {
    fn weight(&self, day: u32) -> f64 {
        let age = f64::from(day.saturating_sub(self.day)) / f64::from(MEMORY_DAYS);
        self.kind.weight() * (1.0 - age).max(0.0)
    }
}

/// A nation at odds with its own bloc: it recovers or leaves the next month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocStrain {
    pub iso: String,
    pub pact: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InitiativeState {
    #[serde(default)]
    pub agendas: BTreeMap<String, Agenda>,
    #[serde(default)]
    pub memories: Vec<Memory>,
    #[serde(default)]
    pub strain: Option<BlocStrain>,
}

impl InitiativeState {
    /// Record a fact; a repeated one only becomes recent again.
    pub fn remember(&mut self, holder: &str, about: &str, kind: MemoryKind, day: u32) {
        if let Some(known) = self
            .memories
            .iter_mut()
            .find(|m| m.kind == kind && m.holder == holder && m.about == about)
        {
            known.day = day;
            return;
        }
        self.memories.push(Memory {
            holder: holder.to_string(),
            about: about.to_string(),
            kind,
            day,
        });
    }

    fn about<'a>(&'a self, holder: &'a str, about: &'a str) -> impl Iterator<Item = &'a Memory> {
        self.memories
            .iter()
            .filter(move |m| m.holder == holder && m.about == about)
    }

    pub fn memory_score(&self, holder: &str, about: &str, day: u32) -> f64 {
        self.about(holder, about).map(|m| m.weight(day)).sum()
    }

    fn strongest_memory<'a>(
        &'a self,
        holder: &'a str,
        about: &'a str,
        day: u32,
    ) -> Option<&'a Memory> {
        self.about(holder, about)
            .filter(|m| m.weight(day).abs() >= 3.0)
            .max_by(|a, b| a.weight(day).abs().total_cmp(&b.weight(day).abs()))
    }

    /// True when `nation` holds a real grudge against the player.
    pub(crate) fn resents(&self, nation: &str, player: &str, intel: &IntelState, day: u32) -> bool {
        intel.relation(nation, player) <= DISPUTE_RELATION
            && (intel.sanctions_against(player, nation)
                || self.memory_score(nation, player, day) <= -10.0)
    }

    /// True while a dispute that has just ended keeps `attacker` quiet.
    pub(crate) fn in_truce(&self, attacker: &str, defender: &str, day: u32) -> bool {
        self.about(attacker, defender).any(|m| {
            matches!(m.kind, MemoryKind::Conceded | MemoryKind::Defied)
                && day < m.day + DISPUTE_PAUSE_DAYS
        })
    }
}

/// Hostility of `nation` towards `other`: the lower, the more it is a rival.
fn rivalry(
    state: &InitiativeState,
    nation: &NationEconomy,
    other: &NationEconomy,
    intel: &IntelState,
    day: u32,
) -> Option<f64> {
    if other.iso_num == nation.iso_num
        || !other.is_major
        || other.annexed
        || crate::economy::shares_defensive_bloc(nation, other)
    {
        return None;
    }
    let feeling = intel.relation(&nation.iso_num, &other.iso_num)
        + state.memory_score(&nation.iso_num, &other.iso_num, day);
    if feeling >= 10.0 {
        return None;
    }
    let opposed = nation.bloc.is_some() && other.bloc.is_some() && nation.bloc != other.bloc;
    let distance = geo_distance_km(nation.lat, nation.lon, other.lat, other.lon);
    Some(feeling - if opposed { 10.0 } else { 0.0 } + distance / 300.0)
}

/// Goal, rival and reasons of a major nation, from the data already in the world.
pub fn derive_agenda<'a>(
    state: &InitiativeState,
    nation: &NationEconomy,
    others: impl Iterator<Item = &'a NationEconomy>,
    wars: &ActiveWars,
    intel: &IntelState,
    day: u32,
) -> Agenda {
    let iso = nation.iso_num.as_str();
    let previous = state.agendas.get(iso);
    let kept = previous.and_then(|agenda| agenda.rival.as_deref());
    let rival = others
        .filter_map(|other| {
            let score = rivalry(state, nation, other, intel, day)?;
            let bonus = if kept == Some(other.iso_num.as_str()) {
                RIVAL_HYSTERESIS
            } else {
                0.0
            };
            Some((score - bonus, other))
        })
        .min_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.1.iso_num.cmp(&b.1.iso_num))
        })
        .map(|(_, other)| other);
    let rival_reason = rival.map_or_else(String::new, |other| {
        let them = other.iso_num.as_str();
        if wars.at_war(iso, them) {
            "sono in guerra".into()
        } else if intel.sanctions_against(them, iso) {
            "ne subisce le sanzioni".into()
        } else if let Some(memory) = state
            .strongest_memory(iso, them, day)
            .filter(|m| m.kind.weight() < 0.0)
        {
            memory.kind.label().into()
        } else if nation.bloc.is_some() && other.bloc.is_some() && nation.bloc != other.bloc {
            "è nel blocco opposto".into()
        } else if geo_distance_km(nation.lat, nation.lon, other.lat, other.lon) <= 2000.0 {
            "è un vicino con rapporti tesi".into()
        } else {
            "i rapporti sono tesi".into()
        }
    });
    let hostile_rival = rival.is_some_and(|other| intel.relation(iso, &other.iso_num) <= -35.0);
    let wanted = if nation.stability_pct < 45.0 || nation.unrest_pct > 55.0 {
        Goal::HoldTogether
    } else if nation.energy_reserve_ratio < 1.0 {
        Goal::SecureEnergy
    } else if nation.debt_to_gdp_pct > 120.0 || nation.spread_bps > 300.0 {
        Goal::RestoreFinances
    } else if hostile_rival {
        Goal::ContainRival
    } else if nation.has_any_alliance() && nation.gdp_b >= 1500.0 {
        Goal::LeadBloc
    } else {
        Goal::Grow
    };
    let (goal, goal_day) = match previous {
        Some(agenda) if agenda.goal == wanted || day < agenda.goal_day + GOAL_MIN_DAYS => {
            (agenda.goal, agenda.goal_day)
        }
        _ => (wanted, day),
    };
    Agenda {
        goal,
        goal_day,
        rival: rival.map(|other| other.iso_num.clone()),
        rival_reason,
    }
}

/// Monthly review of every agenda; also forgets what is too old.
pub(crate) fn refresh(
    state: &mut InitiativeState,
    nations: &[NationEconomy],
    wars: &ActiveWars,
    intel: &IntelState,
    day: u32,
) {
    state.memories.retain(|m| day < m.day + MEMORY_DAYS);
    let agendas = nations
        .iter()
        .filter(|nation| nation.is_major && !nation.annexed)
        .map(|nation| {
            (
                nation.iso_num.clone(),
                derive_agenda(state, nation, nations.iter(), wars, intel, day),
            )
        })
        .collect();
    state.agendas = agendas;
}

/// Why a nation looks at the player the way it does, in one line.
pub fn attitude(
    state: &InitiativeState,
    nation: &NationEconomy,
    player: &NationEconomy,
    wars: &ActiveWars,
    intel: &IntelState,
    day: u32,
) -> String {
    let (iso, them) = (nation.iso_num.as_str(), player.iso_num.as_str());
    let relation = intel.relation(iso, them);
    let mood = if relation >= 50.0 {
        "Amichevole"
    } else if relation >= 15.0 {
        "Cordiale"
    } else if relation > -15.0 {
        "Neutrale"
    } else if relation > -50.0 {
        "Diffidente"
    } else {
        "Ostile"
    };
    let shared = nation.shared_alliances(player);
    let reason = if wars.at_war(iso, them) {
        "siete in guerra".to_string()
    } else if intel.sanctions_against(them, iso) {
        "subisce le nostre sanzioni".into()
    } else if intel.sanctions_against(iso, them) {
        "ci ha imposto sanzioni".into()
    } else if let Some(memory) = state.strongest_memory(iso, them, day) {
        memory.kind.label().into()
    } else if state
        .agendas
        .get(iso)
        .is_some_and(|agenda| agenda.rival.as_deref() == Some(them))
    {
        "ci considera il suo rivale".into()
    } else if !shared.is_empty() {
        format!("alleati in {}", shared.join(", "))
    } else if nation.trades_with(them) {
        "siamo partner commerciali".into()
    } else {
        "nessun legame particolare".into()
    };
    format!("{mood} ({relation:+.0}): {reason}")
}

// ---------------------------------------------------------------------------
// Disputes
// ---------------------------------------------------------------------------

/// Grounds of a dispute this month. `war` is set when an attack is possible.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Grounds {
    pub attacker: String,
    pub defender: String,
    pub war: Option<WarGrounds>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WarGrounds {
    pub distance_km: f64,
    pub sanctioned: bool,
}

fn goal_of(state: &InitiativeState, iso: &str) -> Goal {
    state
        .agendas
        .get(iso)
        .map_or(Goal::ContainRival, |a| a.goal)
}

/// Announce a new dispute. It takes three more months to reach its end.
pub(crate) fn open_dispute(
    grounds: Grounds,
    wars: &mut ActiveWars,
    nations: &[NationEconomy],
    intel: &IntelState,
    player: &str,
    day: u32,
) -> NewsDraft {
    let (att, def) = (
        nation_label(nations, &grounds.attacker),
        nation_label(nations, &grounds.defender),
    );
    let relation = intel.relation(&grounds.attacker, &grounds.defender);
    let to_player = grounds.defender == player;
    let hint = if to_player {
        " Possiamo ancora evitarlo: migliorare le relazioni, togliere le sanzioni, firmare un patto di non aggressione o rafforzare la difesa."
    } else {
        ""
    };
    let draft = NewsDraft {
        day,
        category: "diplomacy",
        severity: if to_player { "critical" } else { "warning" },
        title: format!("Crisi grave tra {att} e {def}"),
        body: format!(
            "{att} accusa {def} (relazioni a {relation:.0}). Se la tensione non rientra seguiranno una richiesta formale e un ultimatum.{hint}"
        ),
        nation_iso: grounds.defender.clone(),
    };
    wars.crisis = Some(AiCrisis {
        attacker: grounds.attacker,
        defender: grounds.defender,
        stage: CrisisStage::Tension,
        notified: false,
        answered: false,
    });
    draft
}

/// One month of the dispute under way: a step up, or its end.
#[allow(clippy::too_many_arguments)]
pub(crate) fn advance_dispute(
    mut crisis: AiCrisis,
    grounds: Option<Grounds>,
    can_open_front: bool,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    player: &str,
    day: u32,
    rng: &mut impl FnMut() -> f64,
) -> NewsDraft {
    let (attacker, defender) = (crisis.attacker.clone(), crisis.defender.clone());
    let (att, def) = (
        nation_label(nations, &attacker),
        nation_label(nations, &defender),
    );
    let news = |category, severity, title: String, body: String| NewsDraft {
        day,
        category,
        severity,
        title,
        body,
        nation_iso: defender.clone(),
    };
    let Some(grounds) = grounds else {
        intel.shift_relation(&attacker, &defender, 8.0);
        return news(
            "diplomacy",
            "info",
            format!("Rientra la crisi tra {att} e {def}"),
            format!(
                "Sono venute meno le ragioni dello scontro: {att} riapre il dialogo con {def}."
            ),
        );
    };
    let demand = goal_of(&diplomacy.initiative, &attacker).demand();
    let to_player = defender == player;
    match crisis.stage {
        CrisisStage::Tension => {
            crisis.stage = CrisisStage::Demand;
            wars.crisis = Some(crisis);
            return news(
                "diplomacy",
                if to_player { "critical" } else { "warning" },
                format!("{att} presenta una richiesta a {def}"),
                format!("{att} chiede {demand}. Senza risposta arriverà un ultimatum tra un mese."),
            );
        }
        CrisisStage::Demand => {
            crisis.stage = CrisisStage::Ultimatum;
            crisis.notified = false;
            crisis.answered = false;
            wars.crisis = Some(crisis);
            intel.shift_relation(&attacker, &defender, -5.0);
            return news(
                "diplomacy",
                "critical",
                format!("Ultimatum di {att} a {def}"),
                format!("{att} pretende {demand} entro un mese, altrimenti passerà a sanzioni o alle armi."),
            );
        }
        CrisisStage::Ultimatum => {}
    }

    // An AI nation much weaker than the other side may give in. The player's
    // answer, when there is one, has already closed or delayed the dispute.
    let strength = |iso: &str| {
        nations
            .iter()
            .find(|n| n.iso_num == iso)
            .map_or(0.0, |n| n.military_strength)
    };
    let weaker = strength(&defender) < strength(&attacker) * 0.8;
    if !to_player && rng() < if weaker { 0.35 } else { 0.15 } {
        intel.shift_relation(&attacker, &defender, 20.0);
        diplomacy
            .initiative
            .remember(&attacker, &defender, MemoryKind::Conceded, day);
        return news(
            "diplomacy",
            "info",
            format!("{def} tratta e chiude la crisi con {att}"),
            format!("{def} accetta un compromesso su {demand}. L’ultimatum è ritirato."),
        );
    }
    diplomacy
        .initiative
        .remember(&attacker, &defender, MemoryKind::Defied, day);
    if let Some(war) = grounds.war.filter(|_| can_open_front) {
        let relation = intel.relation(&attacker, &defender);
        let allies = crate::foreign::open_front(
            player, &attacker, &defender, nations, wars, intel, diplomacy, day,
        );
        let cause = if war.sanctioned {
            "con sanzioni già in vigore"
        } else {
            "dopo un ultimatum senza accordo"
        };
        let support = if allies.is_empty() {
            String::new()
        } else {
            let names: Vec<String> = allies
                .iter()
                .map(|iso| nation_label(nations, iso))
                .collect();
            format!(" In difesa di {def} intervengono {}.", names.join(", "))
        };
        return news(
            "war",
            "critical",
            format!("{att} dichiara guerra a {def}"),
            format!(
                "Escalation regionale ({:.0} km, relazioni a {relation:.0}) {cause}: {att} apre un fronte militare contro {def}.{support}",
                war.distance_km
            ),
        );
    }
    if intel.sanctions_against(&attacker, &defender) {
        intel.shift_relation(&attacker, &defender, 8.0);
        return news(
            "diplomacy",
            "info",
            format!("Stallo tra {att} e {def}"),
            format!("L’ultimatum scade senza seguito: le sanzioni di {att} restano, ma si torna a trattare."),
        );
    }
    impose_sanctions(player, &attacker, &defender, nations, intel);
    diplomacy
        .initiative
        .remember(&defender, &attacker, MemoryKind::Sanctions, day);
    news(
        "diplomacy",
        if to_player { "critical" } else { "warning" },
        format!("{att} impone sanzioni a {def}"),
        format!("L’ultimatum è scaduto: {att} blocca il commercio con {def}. La richiesta era {demand}."),
    )
}

fn impose_sanctions(
    player_iso: &str,
    from: &str,
    to: &str,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
) {
    intel.add_sanction(from, to);
    intel.set_sanction_instruments(player_iso, from, to, &[SanctionInstrument::Trade]);
    intel.shift_relation(from, to, -10.0);
    for nation in nations.iter_mut() {
        if nation.iso_num == from {
            nation.remove_trade_partner(to);
        } else if nation.iso_num == to {
            nation.remove_trade_partner(from);
            nation.add_sanctioned_by();
        }
    }
    crate::foreign::apply_sanction_pressure(intel, nations);
}

/// Lift the sanctions a dispute left behind once they are two years old.
pub(crate) fn lift_old_sanctions(
    state: &mut InitiativeState,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    player: &str,
    day: u32,
) -> Vec<NewsDraft> {
    let mut drafts = Vec::new();
    // The nation under sanctions holds the memory; the player lifts its own.
    let expired: Vec<(String, String)> = state
        .memories
        .iter()
        .filter(|m| {
            m.kind == MemoryKind::Sanctions
                && m.about != player
                && day >= m.day + DISPUTE_SANCTION_DAYS
                && intel.sanctions_against(&m.about, &m.holder)
        })
        .map(|m| (m.about.clone(), m.holder.clone()))
        .collect();
    for (from, to) in expired {
        intel.remove_sanction(player, &from, &to);
        intel.shift_relation(&from, &to, 10.0);
        if let Some(nation) = nations.iter_mut().find(|n| n.iso_num == to) {
            nation.remove_sanctioned_by();
        }
        let (from_name, to_name) = (nation_label(nations, &from), nation_label(nations, &to));
        drafts.push(NewsDraft {
            day,
            category: "diplomacy",
            severity: "info",
            title: format!("{from_name} revoca le sanzioni a {to_name}"),
            body: "Dopo due anni cade il blocco commerciale nato dall’ultimatum.".into(),
            nation_iso: to,
        });
    }
    if !drafts.is_empty() {
        crate::foreign::apply_sanction_pressure(intel, nations);
    }
    drafts
}

// ---------------------------------------------------------------------------
// Ultimatum to the player
// ---------------------------------------------------------------------------

/// The ultimatum still waiting for the player's answer.
pub fn open_ultimatum<'a>(wars: &'a ActiveWars, player: &str) -> Option<&'a AiCrisis> {
    wars.crisis.as_ref().filter(|crisis| {
        crisis.stage == CrisisStage::Ultimatum && !crisis.answered && crisis.defender == player
    })
}

/// Disputes move at month end.
pub fn ultimatum_days_left(day: u32) -> u32 {
    crate::game::GameClock { day }.days_to_month_end()
}

pub const ULTIMATUM_CALL: &str = "call_ultimatum";

pub fn build_ultimatum_call(
    crisis: &AiCrisis,
    state: &InitiativeState,
    player: &NationEconomy,
    day: u32,
) -> RedPhoneCall {
    let att = crate::economy::nation_name(&crisis.attacker).unwrap_or(&crisis.attacker);
    let accept_cost_b = crate::nexus::ultimatum_price_b(player);
    let demand = goal_of(state, &crisis.attacker).demand();
    RedPhoneCall {
        id: ULTIMATUM_CALL.into(),
        kicker: format!("Telefono rosso · Ultimatum di {att}"),
        title: format!("{att} vuole una risposta"),
        speaker_iso: crisis.attacker.clone(),
        speaker_ministry: None,
        quote: format!("Chiediamo {demand}. La nostra pazienza è finita."),
        context: format!(
            "Restano {} giorni. Se chiudi la linea senza rispondere puoi riaprirla dal riepilogo; alla scadenza il silenzio vale come un rifiuto.",
            ultimatum_days_left(day)
        ),
        chokepoint: None,
        choices: vec![
            RedPhoneChoice {
                id: "ultimatum_accept".into(),
                label: "Accetta le condizioni".into(),
                description: "La crisi si chiude e per un anno non arrivano altre richieste.".into(),
                preview: format!(
                    "-${accept_cost_b:.1}B · -4% Consenso · -2 Stabilità · +20 Relazioni"
                ),
            },
            RedPhoneChoice {
                id: "ultimatum_negotiate".into(),
                label: "Apri una trattativa".into(),
                description: "Guadagni tempo: l’ultimatum torna a essere una richiesta.".into(),
                preview: "-12 CP · +12 Relazioni · Scadenza rinviata di un mese".into(),
            },
            RedPhoneChoice {
                id: "ultimatum_reject".into(),
                label: "Respingi l’ultimatum".into(),
                description: "Il Paese si stringe attorno al governo, ma a fine mese arriveranno sanzioni o guerra.".into(),
                preview: "+3% Consenso · -10 Relazioni · Rischio di sanzioni o guerra".into(),
            },
        ],
    }
}

/// Apply the player's answer. Costs are checked and paid by the caller.
pub(crate) fn answer_ultimatum(
    wars: &mut ActiveWars,
    state: &mut InitiativeState,
    intel: &mut IntelState,
    player: &mut NationEconomy,
    choice_id: &str,
    day: u32,
) -> Result<(String, NewsDraft), String> {
    let iso = player.iso_num.clone();
    let attacker = open_ultimatum(wars, &iso)
        .map(|crisis| crisis.attacker.clone())
        .ok_or("Nessun ultimatum in attesa di risposta.")?;
    let att = crate::economy::nation_name(&attacker).unwrap_or(&attacker);
    let (message, title) = match choice_id {
        "ultimatum_accept" => {
            wars.crisis = None;
            player.shift_approval(-4.0);
            player.stability_pct = (player.stability_pct - 2.0).max(0.0);
            intel.shift_relation(&attacker, &iso, 20.0);
            state.remember(&attacker, &iso, MemoryKind::Conceded, day);
            (
                format!("Condizioni accettate: {att} ritira l’ultimatum."),
                format!("{} cede all’ultimatum di {att}", player.name),
            )
        }
        "ultimatum_negotiate" => {
            step_back(wars);
            intel.shift_relation(&attacker, &iso, 12.0);
            (
                format!("Trattativa aperta con {att}: l’ultimatum è rinviato di un mese."),
                format!("{} tratta con {att}", player.name),
            )
        }
        "ultimatum_reject" => {
            if let Some(crisis) = wars.crisis.as_mut() {
                crisis.answered = true;
            }
            player.shift_approval(3.0);
            intel.shift_relation(&attacker, &iso, -10.0);
            state.remember(&attacker, &iso, MemoryKind::Defied, day);
            (
                format!("Ultimatum respinto: a fine mese {att} deciderà tra sanzioni e guerra."),
                format!("{} respinge l’ultimatum di {att}", player.name),
            )
        }
        _ => return Err("Risposta non disponibile.".into()),
    };
    let draft = NewsDraft {
        day,
        category: "diplomacy",
        severity: "warning",
        title,
        body: message.clone(),
        nation_iso: iso,
    };
    Ok((message, draft))
}

fn step_back(wars: &mut ActiveWars) {
    if let Some(crisis) = wars.crisis.as_mut() {
        crisis.stage = CrisisStage::Demand;
        crisis.notified = false;
    }
}

/// With the player in opposition the government in office opens talks by itself.
pub(crate) fn incumbent_answers(
    wars: &mut ActiveWars,
    intel: &mut IntelState,
    nations: &[NationEconomy],
    player: &str,
    day: u32,
) -> Option<NewsDraft> {
    let attacker = open_ultimatum(wars, player)?.attacker.clone();
    step_back(wars);
    intel.shift_relation(&attacker, player, 12.0);
    let att = nation_label(nations, &attacker);
    Some(NewsDraft {
        day,
        category: "diplomacy",
        severity: "warning",
        title: format!("Il governo tratta con {att}"),
        body: format!("Davanti all’ultimatum di {att} l’esecutivo in carica sceglie la trattativa, senza il tuo partito."),
        nation_iso: player.to_string(),
    })
}
