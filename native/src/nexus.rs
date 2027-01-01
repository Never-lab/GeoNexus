//! GeoNexus 2026 core strategic identity layer:
//! - Playable 2026 Scenarios with live objective tracking
//! - Exclusive 5-path National Doctrine Tree (Tier 1 -> Tier 2 -> Tier 3)
//! - Sovereign AI Super-Data Centers tied to real regional GW grid power
//! - Global Strategic Maritime/Energy Chokepoints (Hormuz, Suez, Malacca,
//!   Taiwan Strait, Baltic Spine, Panama) with live map crisis mechanics
//! - Diplomatic Leader Memory & "Telefono Rosso" portrait crisis calls
//! - Tactical War <-> Energy / Cyber operations (Grid Cyberattack, Drone Strike)

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cabinet::Ministry;
use crate::council::{CouncilState, GoalStart, GOAL_SESSIONS};
use crate::countries::CountryLandIndex;
use crate::economy::{
    format_billions, DoctrineEffects, GlobalMarket, NationEconomy, OIL_SHOCK_MAX,
};
use crate::intel::IntelState;
use crate::news::NewsDraft;
use crate::war::ActiveWars;

fn make_news(
    day: u32,
    category: &'static str,
    severity: &'static str,
    nation_iso: &str,
    title: impl Into<String>,
    body: impl Into<String>,
) -> NewsDraft {
    NewsDraft {
        day,
        category,
        severity,
        title: title.into(),
        body: body.into(),
        nation_iso: nation_iso.to_string(),
    }
}

// ---------------------------------------------------------------------------
// 1. Playable Scenarios
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioId {
    #[default]
    Sandbox2026,
    EnergyCrisis2026,
    AiSovereigntyRace,
    DebtRescue,
    GlobalStorm,
}

impl ScenarioId {
    pub const ALL: [Self; 5] = [
        Self::Sandbox2026,
        Self::EnergyCrisis2026,
        Self::AiSovereigntyRace,
        Self::DebtRescue,
        Self::GlobalStorm,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Sandbox2026 => "Sandbox 2026",
            Self::EnergyCrisis2026 => "Crisi Energetica 2026",
            Self::AiSovereigntyRace => "Corsa all'AI Sovrana",
            Self::DebtRescue => "Salva dal Default",
            Self::GlobalStorm => "Tempesta Globale",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Sandbox2026 => {
                "Scenario aperto: scegli liberamente dottrina, energia, AI e alleanze. Per vincere: 3 livelli di dottrina, decisioni approvate in 6 sedute mensili del Consiglio e consenso >= 50%, da tenere per 90 giorni."
            }
            Self::EnergyCrisis2026 => {
                "Blocco parziale a Hormuz e tensioni a Suez: bollette in fiamme e rete sotto stress. Raggiungi >= 104% di riserva elettrica e stabilizza gli stretti."
            }
            Self::AiSovereigntyRace => {
                "La corsa globale al calcolo sovrano è iniziata: costruisci almeno 3 Data Center AI, tienili accesi e porta l'Indice AI >= 70 senza far collassare la rete elettrica."
            }
            Self::DebtRescue => {
                "Mercati in allarme (+110 pb di spread e cassa ridotta): riporta lo Spread <= 135 pb e il bilancio mensile in attivo, e tienili così per 180 giorni senza perdere la maggioranza."
            }
            Self::GlobalStorm => {
                "Tensioni su Stretto di Taiwan e Mar Baltico con rischio escalation: riapri lo Stretto (90 giorni di convogli), porta la difesa 10 punti sopra la partenza (tra 55 e 95) e la stabilità >= 60%, senza altri blocchi. Da tenere per 90 giorni."
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScenarioProgress {
    pub title: &'static str,
    pub goal_text: String,
    pub progress_pct: f32,
    pub completed: bool,
}

// ---------------------------------------------------------------------------
// 2. National Doctrine Tree (5 Exclusive Paths x 3 Tiers)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoctrinePath {
    NuclearRenaissance,
    AiSovereignty,
    MaritimeHub,
    FiscalFortress,
    StrategicShield,
}

impl DoctrinePath {
    pub const ALL: [Self; 5] = [
        Self::NuclearRenaissance,
        Self::AiSovereignty,
        Self::MaritimeHub,
        Self::FiscalFortress,
        Self::StrategicShield,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::NuclearRenaissance => "Rinascimento Nucleare",
            Self::AiSovereignty => "Sovranità AI & Industria 4.0",
            Self::MaritimeHub => "Hub Energetico & Rotte Globali",
            Self::FiscalFortress => "Fortezza Fiscale & Mercati",
            Self::StrategicShield => "Scudo Difensivo & Cyber",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::NuclearRenaissance => {
                "Energia pulita 24/7, indipendenza fossile e export elettrico"
            }
            Self::AiSovereignty => "Data Center sovrani, ricerca rapida, droni e produttività AI",
            Self::MaritimeHub => "Scorte navali, gasdotti sicuri, diplomazia e scambi marittimi",
            Self::FiscalFortress => "Abbattimento spread, credibilità AAA e attrazione capitali",
            Self::StrategicShield => "Guerra ibrida, difesa rete elettrica e deterrenza militare",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DoctrineNode {
    pub id: &'static str,
    pub path: DoctrinePath,
    pub tier: u8,
    pub title: &'static str,
    pub description: &'static str,
    pub effects_summary: &'static str,
    #[allow(dead_code)] // Legacy CP cost metadata retained for table alignment (#266).
    pub cp_cost: f64,
    pub treasury_cost_b: f64,
}

pub const DOCTRINE_NODES: [DoctrineNode; 15] = [
    // Path 1: Nuclear Renaissance
    DoctrineNode {
        id: "nuc_t1",
        path: DoctrinePath::NuclearRenaissance,
        tier: 1,
        title: "Piano Reattori SMR",
        description: "Sblocca cantieri modulari accelerati per l'energia nucleare di quarta generazione.",
        effects_summary: "+3% Riserva elettrica · -12 Indice bollette · -3 Ambientalisti",
        cp_cost: 8.0,
        treasury_cost_b: 2.8,
    },
    DoctrineNode {
        id: "nuc_t2",
        path: DoctrinePath::NuclearRenaissance,
        tier: 2,
        title: "Rete Sovrana ad Alta Tensione",
        description: "Interconnette le dorsali regionali con accumuli nazionali, attenuando gli shock che arrivano dagli stretti.",
        effects_summary: "+5% Riserva elettrica · -35% effetti blocchi sugli stretti · +3 Stabilità",
        cp_cost: 11.0,
        treasury_cost_b: 3.6,
    },
    DoctrineNode {
        id: "nuc_t3",
        path: DoctrinePath::NuclearRenaissance,
        tier: 3,
        title: "Esportatore di Energia Pulita",
        description: "Trasforma la nazione in pilastro energetico continentale con energia a basso costo per industria e AI.",
        effects_summary: "+0.45% Crescita PIL · +6% Riserva elettrica · +$0.8B/mese export",
        cp_cost: 15.0,
        treasury_cost_b: 4.5,
    },
    // Path 2: AI Sovereignty
    DoctrineNode {
        id: "ai_t1",
        path: DoctrinePath::AiSovereignty,
        tier: 1,
        title: "Strategia AI Sovrana",
        description: "Crea il fondo nazionale per chip, modelli sovrani e infrastrutture di calcolo ad alta densità.",
        effects_summary: "-25% costo Data Center AI · +15 Indice AI · +25% punti Ricerca/mese",
        cp_cost: 8.0,
        treasury_cost_b: 3.0,
    },
    DoctrineNode {
        id: "ai_t2",
        path: DoctrinePath::AiSovereignty,
        tier: 2,
        title: "Automazione Industriale & Droni",
        description: "Integra AI in fabbriche, intelligence e sistemi a pilotaggio remoto (tensione sindacale se non compensata).",
        effects_summary: "+0.35% Crescita PIL · +7 Forza Militare · +12 Indice AI · +20% potenza Cyber/Raid · -4 Lavoratori",
        cp_cost: 11.0,
        treasury_cost_b: 4.0,
    },
    DoctrineNode {
        id: "ai_t3",
        path: DoctrinePath::AiSovereignty,
        tier: 3,
        title: "Superpotenza Computazionale",
        description: "Posiziona la nazione tra i poli mondiali dell'intelligenza artificiale e della manifattura avanzata.",
        effects_summary: "+0.60% Crescita PIL · +10 Forza Militare · +16 Indice AI",
        cp_cost: 15.0,
        treasury_cost_b: 5.0,
    },
    // Path 3: Maritime & Energy Hub
    DoctrineNode {
        id: "hub_t1",
        path: DoctrinePath::MaritimeHub,
        tier: 1,
        title: "Corridoi Strategici & Piano Mattei",
        description: "Accordi diretti su gasdotti, porti e cooperazione energetica lungo le rotte marittime chiave.",
        effects_summary: "-35% costo Scorta Stretti · +4% Riserva elettrica · +0.25% Crescita PIL",
        cp_cost: 8.0,
        treasury_cost_b: 2.5,
    },
    DoctrineNode {
        id: "hub_t2",
        path: DoctrinePath::MaritimeHub,
        tier: 2,
        title: "Scudo Riserve Strategiche",
        description: "Stoccaggi nazionali di gas, carburanti e microchip che attutiscono i blocchi navali globali.",
        effects_summary: "-50% effetti blocchi sugli stretti · -0.4% Inflazione · +3 Stabilità",
        cp_cost: 11.0,
        treasury_cost_b: 3.5,
    },
    DoctrineNode {
        id: "hub_t3",
        path: DoctrinePath::MaritimeHub,
        tier: 3,
        title: "Snodo Commerciale Globale",
        description: "I porti e i cavi dati nazionali diventano il passaggio obbligato tra continenti.",
        effects_summary: "+0.50% Crescita PIL · +$1.1B/mese commercio",
        cp_cost: 15.0,
        treasury_cost_b: 4.5,
    },
    // Path 4: Fiscal Fortress
    DoctrineNode {
        id: "fis_t1",
        path: DoctrinePath::FiscalFortress,
        tier: 1,
        title: "Patto di Stabilità Sovrano",
        description: "Regola fiscale credibile che rassicura subito i mercati obbligazionari riducendo gli interessi.",
        effects_summary: "-28 pb Spread · +$0.5B/mese efficienza · -3 Ceto Medio",
        cp_cost: 8.0,
        treasury_cost_b: 0.5,
    },
    DoctrineNode {
        id: "fis_t2",
        path: DoctrinePath::FiscalFortress,
        tier: 2,
        title: "Fondo Sovrano Industriale",
        description: "Capitalizza le filiere strategiche attirando investimenti esteri a basso costo del debito.",
        effects_summary: "-42 pb Spread · +0.30% Crescita PIL · +$0.7B/mese dividendi",
        cp_cost: 11.0,
        treasury_cost_b: 2.0,
    },
    DoctrineNode {
        id: "fis_t3",
        path: DoctrinePath::FiscalFortress,
        tier: 3,
        title: "Credibilità Tripla A",
        description: "Lo Stato rifinanzia il debito ai minimi storici liberando risorse enormi per lo sviluppo.",
        effects_summary: "-60 pb Spread · +0.40% Crescita PIL · +4 Stabilità",
        cp_cost: 15.0,
        treasury_cost_b: 2.0,
    },
    // Path 5: Strategic Shield
    DoctrineNode {
        id: "mil_t1",
        path: DoctrinePath::StrategicShield,
        tier: 1,
        title: "Dottrina Guerra Ibrida & Cyber",
        description: "Comando cibernetico congiunto per proteggere centrali e cavi dati e colpire le reti ostili.",
        effects_summary: "+6 Forza Militare · -30% costo Cyber/Raid · +3 Stabilità",
        cp_cost: 8.0,
        treasury_cost_b: 2.8,
    },
    DoctrineNode {
        id: "mil_t2",
        path: DoctrinePath::StrategicShield,
        tier: 2,
        title: "Industria Aerospaziale & Droni",
        description: "Produzione nazionale di sciami di droni, difesa antiaerea e satelliti tattici.",
        effects_summary: "+12 Forza Militare · +0.25% Crescita PIL · +30% potenza Cyber/Raid",
        cp_cost: 11.0,
        treasury_cost_b: 4.2,
    },
    DoctrineNode {
        id: "mil_t3",
        path: DoctrinePath::StrategicShield,
        tier: 3,
        title: "Deterrenza Strategica Integrata",
        description: "Forze armate moderne e rete resiliente rendono qualsiasi aggressione insostenibile per il nemico.",
        effects_summary: "+16 Forza Militare · +6 Stabilità",
        cp_cost: 15.0,
        treasury_cost_b: 5.5,
    },
];

pub fn doctrine_node(id: &str) -> Option<&'static DoctrineNode> {
    DOCTRINE_NODES.iter().find(|n| n.id == id)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DoctrineModifiers {
    /// Effects on the nation's monthly targets.
    pub(crate) lasting: DoctrineEffects,
    pub ai_index_bonus: f64,
    pub spread_bps_delta: f64,
    pub energy_reserve_bonus: f64,
    pub electricity_price_delta: f64,
    pub monthly_treasury_bonus_b: f64,
    pub monthly_cp_bonus: f64,
    pub ai_dc_cost_mult: f64,
    pub chokepoint_escort_cost_mult: f64,
    pub chokepoint_damage_mult: f64,
    pub war_ops_cost_mult: f64,
    pub war_ops_power_mult: f64,
}

// ---------------------------------------------------------------------------
// 3. Sovereign AI Super-Data Centers (Energia <-> AI <-> Economia <-> Piazza)
// ---------------------------------------------------------------------------

pub const AI_DATACENTER_BASE_COST_B: f64 = 4.2;
pub const AI_DATACENTER_POWER_GW: f64 = 1.4;
pub const AI_DATACENTER_BUILD_DAYS: u32 = 120;
/// Points the AI index moves in a month towards what the active capacity sustains.
const AI_INDEX_STEP_PER_MONTH: f64 = 2.2;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiDataCenter {
    pub region: String,
    pub lat: f32,
    pub lon: f32,
    pub power_gw: f64,
    pub build_days_left: u32,
    pub active: bool,
}

// ---------------------------------------------------------------------------
// 4. Global Strategic Maritime & Energy Chokepoints
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChokepointId {
    Hormuz,
    Suez,
    Malacca,
    TaiwanStrait,
    BalticSpine,
    Panama,
}

impl ChokepointId {
    pub const ALL: [Self; 6] = [
        Self::Hormuz,
        Self::Suez,
        Self::Malacca,
        Self::TaiwanStrait,
        Self::BalticSpine,
        Self::Panama,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Hormuz => "Stretto di Hormuz",
            Self::Suez => "Canale di Suez",
            Self::Malacca => "Stretto di Malacca",
            Self::TaiwanStrait => "Stretto di Taiwan",
            Self::BalticSpine => "Dorsale Mar Baltico",
            Self::Panama => "Canale di Panama",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Hormuz => "HORMUZ",
            Self::Suez => "SUEZ",
            Self::Malacca => "MALACCA",
            Self::TaiwanStrait => "TAIWAN",
            Self::BalticSpine => "BALTICO",
            Self::Panama => "PANAMA",
        }
    }

    pub fn lat_lon(self) -> (f32, f32) {
        match self {
            Self::Hormuz => (26.5, 56.3),
            Self::Suez => (30.5, 32.3),
            Self::Malacca => (2.5, 101.2),
            Self::TaiwanStrait => (24.2, 119.8),
            Self::BalticSpine => (57.5, 18.5),
            Self::Panama => (9.1, -79.7),
        }
    }

    pub fn strategic_role(self) -> &'static str {
        match self {
            Self::Hormuz => "20% del petrolio mondiale e GNL del Golfo",
            Self::Suez => "Corridoio marittimo Europa-Asia e metaniere",
            Self::Malacca => "Arteria commerciale ed elettronica dell'Indo-Pacifico",
            Self::TaiwanStrait => "Semiconduttori avanzati e chip per Data Center AI",
            Self::BalticSpine => "Gasdotti, cavi sottomarini e reti dati Nord Europa",
            Self::Panama => "Snodo commerciale Atlantico-Pacifico",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChokepointStatus {
    #[default]
    Open,
    Tension,
    Blockaded,
}

impl ChokepointStatus {
    pub fn label_it(self) -> &'static str {
        match self {
            Self::Open => "Aperto",
            Self::Tension => "Tensione",
            Self::Blockaded => "Bloccato",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChokepointState {
    pub id: ChokepointId,
    pub status: ChokepointStatus,
    pub days_left: u32,
    pub cause: String,
    /// Opening scenario crisis: the countdown stays frozen until the player
    /// deals with this strait.
    #[serde(default)]
    pub persistent: bool,
    /// Escorted convoys are reopening the strait: it opens when the days run out.
    #[serde(default)]
    pub convoys: bool,
}

pub fn default_chokepoints() -> Vec<ChokepointState> {
    ChokepointId::ALL
        .iter()
        .map(|&id| ChokepointState {
            id,
            status: ChokepointStatus::Open,
            days_left: 0,
            cause: "Transito marittimo ed energetico regolare".into(),
            persistent: false,
            convoys: false,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 5. Diplomatic Leader Memory & "Telefono Rosso" Crisis Calls
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LeaderMemory {
    /// Net trust score remembered by this foreign capital (-100..+100).
    pub trust: f64,
    pub treaties_honored: u32,
    pub betrayals: u32,
    pub last_note: String,
}

pub type LeaderMemories = BTreeMap<String, LeaderMemory>;

/// Points of acceptance probability a leader's trust adds to our treaties: ±25.
pub fn trust_treaty_points(trust: f64) -> f64 {
    // Adding zero turns -0 into 0 for the texts.
    (trust * 0.25).round() + 0.0
}

/// Points moved from a stalled summit to a breakthrough: ±15.
pub fn trust_summit_points(trust: f64) -> f64 {
    (trust * 0.15).round() + 0.0
}

/// Weight on the chance that this leader opens a dispute with us: 0.5 to 1.5.
pub fn trust_dispute_mult(trust: f64) -> f64 {
    1.0 - trust / 200.0
}

/// Monthly move of the relations towards what the leader's trust allows.
const TRUST_PULL: f64 = 10.0;

/// Range of relations compatible with a leader's trust. Zero trust allows
/// everything; at -100 the relations end at -20 or less, at +100 at +20 or more.
pub fn relation_range(trust: f64) -> (f64, f64) {
    (-100.0 + 1.2 * trust.max(0.0), 100.0 + 1.2 * trust.min(0.0))
}

/// Month end: relations out of the range set by trust move back towards it.
pub(crate) fn align_relations_with_trust(
    player_iso: &str,
    nexus: &NexusState,
    intel: &mut IntelState,
) {
    for (iso, memory) in &nexus.leader_memory {
        let relation = intel.relation(player_iso, iso);
        let (floor, ceiling) = relation_range(memory.trust);
        let delta = (relation.clamp(floor, ceiling) - relation).clamp(-TRUST_PULL, TRUST_PULL);
        if delta != 0.0 {
            intel.shift_relation(player_iso, iso, delta);
        }
    }
}

/// What a leader's trust is worth, in one line for the panels.
pub fn trust_effects(trust: f64) -> String {
    format!(
        "Trattati {:+.0} punti · svolta nei vertici {:+.0} · rischio di crisi {:+.0}%",
        trust_treaty_points(trust),
        trust_summit_points(trust),
        ((trust_dispute_mult(trust) - 1.0) * 100.0).round() + 0.0
    )
}

impl LeaderMemory {
    pub fn stance_label(&self) -> &'static str {
        if self.trust >= 35.0 {
            "Alleato Fidato"
        } else if self.trust >= 10.0 {
            "Costruttivo"
        } else if self.trust <= -35.0 {
            "Ostile / Tradito"
        } else if self.trust <= -10.0 {
            "Diffidente"
        } else {
            "Pragmatico"
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RedPhoneChoice {
    pub id: String,
    pub label: String,
    pub description: String,
    pub preview: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RedPhoneCall {
    pub id: String,
    pub kicker: String,
    pub title: String,
    pub speaker_iso: String,
    /// When `Some`, portrait is resolved from the player's cabinet minister;
    /// when `None`, portrait is resolved from `speaker_iso`'s Head of Government.
    pub speaker_ministry: Option<Ministry>,
    pub quote: String,
    pub context: String,
    pub chokepoint: Option<ChokepointId>,
    pub choices: Vec<RedPhoneChoice>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TacticalVfxEvent {
    CyberArc {
        from_lat: f32,
        from_lon: f32,
        to_lat: f32,
        to_lon: f32,
    },
    DroneRaid {
        from_lat: f32,
        from_lon: f32,
        to_lat: f32,
        to_lon: f32,
    },
    NavalEscort {
        from_lat: f32,
        from_lon: f32,
        to_lat: f32,
        to_lon: f32,
    },
    SitePulse {
        lat: f32,
        lon: f32,
        is_ai: bool,
    },
}

// ---------------------------------------------------------------------------
// Unified GeoNexus Resource (Save-Compatible via #[serde(default)])
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NexusState {
    #[serde(default)]
    pub scenario: ScenarioId,
    #[serde(default)]
    pub active_doctrine: Option<DoctrinePath>,
    #[serde(default)]
    pub unlocked_doctrines: Vec<String>,
    #[serde(default)]
    pub ai_datacenters: Vec<AiDataCenter>,
    #[serde(default)]
    pub ai_compute_index: f64,
    /// AI index the nation opened with, before data centers and doctrines (#150).
    #[serde(default)]
    pub ai_base_index: f64,
    #[serde(default = "default_chokepoints")]
    pub chokepoints: Vec<ChokepointState>,
    #[serde(default)]
    pub leader_memory: LeaderMemories,
    #[serde(default)]
    pub pending_call: Option<RedPhoneCall>,
    #[serde(default)]
    pub last_call_day: u32,
    #[serde(default)]
    pub last_war_op_day: u32,
    /// Spread change bought or caused by Red Phone choices; it fades by itself.
    #[serde(default)]
    pub red_phone_spread_bps: f64,
    /// Day of the last call opened by the player; the game's own calls ignore it.
    #[serde(default)]
    pub last_council_call_day: Option<u32>,
    /// Next scheduled day for a random chokepoint flare-up (`#190`).
    #[serde(default)]
    pub next_chokepoint_day: u32,
    /// Per-run seed for chokepoint scheduling, saved for reload parity (`#190`).
    #[serde(default)]
    pub chokepoint_seed: u64,
    /// Shared cooldown and memory note with crisis alerts on energy/spread (`#205`).
    #[serde(default)]
    pub last_energy_decision_day: u32,
    #[serde(default)]
    pub last_energy_decision_note: String,
    #[serde(default)]
    pub last_spread_decision_day: u32,
    #[serde(default)]
    pub last_spread_decision_note: String,
    /// Transient queue of 3D tactical animations (cyber arcs, drone raids,
    /// naval escorts, construction bursts) drained by `world3d`.
    #[serde(skip)]
    pub pending_vfx: Vec<TacticalVfxEvent>,
}

/// Shared cooldown (days) between Red Phone calls and urgent crisis alerts on the same topic (#205).
pub const SHARED_EMERGENCY_COOLDOWN_DAYS: u32 = 90;

/// Countries that hold sovereignty over a strategic chokepoint (#190).
pub fn is_domestic_chokepoint(id: ChokepointId, iso: &str) -> bool {
    match id {
        ChokepointId::Suez => iso == "818",
        ChokepointId::Hormuz => iso == "364",
        ChokepointId::Panama => iso == "591",
        ChokepointId::Malacca => matches!(iso, "702" | "458" | "360"),
        ChokepointId::TaiwanStrait => matches!(iso, "158" | "156"),
        ChokepointId::BalticSpine => matches!(iso, "246" | "233" | "428" | "440" | "752" | "276"),
    }
}

impl Default for NexusState {
    fn default() -> Self {
        Self {
            scenario: ScenarioId::Sandbox2026,
            active_doctrine: None,
            unlocked_doctrines: Vec::new(),
            ai_datacenters: Vec::new(),
            ai_compute_index: 18.0,
            ai_base_index: 18.0,
            chokepoints: default_chokepoints(),
            leader_memory: BTreeMap::new(),
            pending_call: None,
            last_call_day: 0,
            last_war_op_day: 0,
            red_phone_spread_bps: 0.0,
            last_council_call_day: None,
            next_chokepoint_day: 0,
            chokepoint_seed: 0,
            last_energy_decision_day: 0,
            last_energy_decision_note: String::new(),
            last_spread_decision_day: 0,
            last_spread_decision_note: String::new(),
            pending_vfx: Vec::new(),
        }
    }
}

impl NexusState {
    pub fn ensure_chokepoints(&mut self) {
        if self.chokepoints.len() != ChokepointId::ALL.len() {
            let existing = std::mem::take(&mut self.chokepoints);
            self.chokepoints = ChokepointId::ALL
                .iter()
                .map(|&id| {
                    existing
                        .iter()
                        .find(|c| c.id == id)
                        .cloned()
                        .unwrap_or(ChokepointState {
                            id,
                            status: ChokepointStatus::Open,
                            days_left: 0,
                            cause: "Transito marittimo ed energetico regolare".into(),
                            persistent: false,
                            convoys: false,
                        })
                })
                .collect();
        }
    }

    pub fn has_doctrine(&self, id: &str) -> bool {
        self.unlocked_doctrines.iter().any(|k| k == id)
    }

    pub fn doctrine_modifiers(&self) -> DoctrineModifiers {
        let mut m = DoctrineModifiers {
            ai_dc_cost_mult: 1.0,
            chokepoint_escort_cost_mult: 1.0,
            chokepoint_damage_mult: 1.0,
            war_ops_cost_mult: 1.0,
            war_ops_power_mult: 1.0,
            ..Default::default()
        };
        if self.has_doctrine("nuc_t1") {
            m.energy_reserve_bonus += 0.03;
            m.electricity_price_delta -= 12.0;
            m.lasting.greens -= 3.0;
        }
        if self.has_doctrine("nuc_t2") {
            m.energy_reserve_bonus += 0.05;
            m.chokepoint_damage_mult *= 0.65;
            m.lasting.stability += 3.0;
        }
        if self.has_doctrine("nuc_t3") {
            m.lasting.growth += 0.45;
            m.energy_reserve_bonus += 0.06;
            m.monthly_treasury_bonus_b += 0.8;
        }
        if self.has_doctrine("ai_t1") {
            m.ai_dc_cost_mult *= 0.75;
            m.ai_index_bonus += 15.0;
            m.lasting.research += 0.25;
        }
        if self.has_doctrine("ai_t2") {
            m.lasting.growth += 0.35;
            m.lasting.military += 7.0;
            m.lasting.workers -= 4.0;
            m.ai_index_bonus += 12.0;
            m.war_ops_power_mult *= 1.20;
        }
        if self.has_doctrine("ai_t3") {
            m.lasting.growth += 0.60;
            m.lasting.military += 10.0;
            m.ai_index_bonus += 16.0;
            m.monthly_cp_bonus += 1.4;
        }
        if self.has_doctrine("hub_t1") {
            m.chokepoint_escort_cost_mult *= 0.65;
            m.energy_reserve_bonus += 0.04;
            m.lasting.growth += 0.25;
        }
        if self.has_doctrine("hub_t2") {
            m.chokepoint_damage_mult *= 0.50;
            m.lasting.inflation -= 0.40;
            m.lasting.stability += 3.0;
        }
        if self.has_doctrine("hub_t3") {
            m.lasting.growth += 0.50;
            m.monthly_treasury_bonus_b += 1.1;
            m.monthly_cp_bonus += 1.0;
        }
        if self.has_doctrine("fis_t1") {
            m.spread_bps_delta -= 28.0;
            m.lasting.middle_class -= 3.0;
            m.monthly_treasury_bonus_b += 0.5;
        }
        if self.has_doctrine("fis_t2") {
            m.spread_bps_delta -= 42.0;
            m.lasting.growth += 0.30;
            m.monthly_treasury_bonus_b += 0.7;
        }
        if self.has_doctrine("fis_t3") {
            m.spread_bps_delta -= 60.0;
            m.lasting.growth += 0.40;
            m.lasting.stability += 4.0;
            m.monthly_cp_bonus += 1.0;
        }
        if self.has_doctrine("mil_t1") {
            m.war_ops_cost_mult *= 0.70;
            m.lasting.military += 6.0;
            m.lasting.stability += 3.0;
        }
        if self.has_doctrine("mil_t2") {
            m.lasting.growth += 0.25;
            m.lasting.military += 12.0;
            m.war_ops_power_mult *= 1.30;
        }
        if self.has_doctrine("mil_t3") {
            m.monthly_cp_bonus += 1.2;
            m.lasting.military += 16.0;
            m.lasting.stability += 6.0;
        }
        m
    }

    pub fn active_ai_power_gw(&self) -> f64 {
        self.ai_datacenters
            .iter()
            .filter(|dc| dc.active && dc.build_days_left == 0)
            .map(|dc| dc.power_gw)
            .sum()
    }

    /// Data centers built and switched on: standby computes nothing (#150).
    pub fn active_ai_count(&self) -> usize {
        self.ai_datacenters
            .iter()
            .filter(|dc| dc.active && dc.build_days_left == 0)
            .count()
    }

    /// AI index the current computing capacity can sustain.
    fn ai_index_target(&self) -> f64 {
        (self.ai_base_index.max(24.0)
            + self.active_ai_count() as f64 * 18.0
            + self.doctrine_modifiers().ai_index_bonus)
            .min(100.0)
    }

    #[cfg(test)]
    pub fn building_ai_count(&self) -> usize {
        self.ai_datacenters
            .iter()
            .filter(|dc| dc.build_days_left > 0)
            .count()
    }

    pub fn active_chokepoint_alerts(&self) -> usize {
        self.chokepoints
            .iter()
            .filter(|c| c.status != ChokepointStatus::Open)
            .count()
    }

    pub fn record_leader_memory(
        &mut self,
        iso: &str,
        trust_delta: f64,
        honored: bool,
        betrayal: bool,
        note: impl Into<String>,
    ) {
        let entry = self.leader_memory.entry(iso.to_string()).or_default();
        entry.trust = (entry.trust + trust_delta).clamp(-100.0, 100.0);
        if honored {
            entry.treaties_honored = entry.treaties_honored.saturating_add(1);
        }
        if betrayal {
            entry.betrayals = entry.betrayals.saturating_add(1);
        }
        entry.last_note = note.into();
    }

    pub fn memory_for(&self, iso: &str) -> LeaderMemory {
        self.leader_memory.get(iso).cloned().unwrap_or_default()
    }

    pub fn set_chokepoint(
        &mut self,
        id: ChokepointId,
        status: ChokepointStatus,
        days: u32,
        cause: impl Into<String>,
    ) {
        self.ensure_chokepoints();
        if let Some(cp) = self.chokepoints.iter_mut().find(|c| c.id == id) {
            cp.status = status;
            cp.days_left = days;
            cp.cause = cause.into();
            cp.persistent = false;
            cp.convoys = false;
        }
    }

    /// In «Tempesta Globale» the escort only starts the reopening of Taiwan.
    fn reopens_with_convoys(&self, id: ChokepointId) -> bool {
        self.scenario == ScenarioId::GlobalStorm
            && self.chokepoints.iter().any(|cp| {
                cp.id == id
                    && id == ChokepointId::TaiwanStrait
                    && cp.status == ChokepointStatus::Blockaded
            })
    }

    /// Scenario crises wait for the player instead of expiring.
    fn freeze_open_crises(&mut self) {
        for cp in &mut self.chokepoints {
            cp.persistent = cp.status != ChokepointStatus::Open;
        }
    }

    fn shift_red_phone_spread(&mut self, delta_bps: f64) {
        self.red_phone_spread_bps = (self.red_phone_spread_bps + delta_bps).clamp(-120.0, 120.0);
    }

    fn count_straits(&self, status: ChokepointStatus) -> f64 {
        self.chokepoints
            .iter()
            .filter(|cp| cp.status == status)
            .count() as f64
    }

    /// Lasting factors read by the player's daily recalculation. Called every
    /// day and after each choice, so nothing is lost overnight.
    fn sync_player_factors(&self, player: &mut NationEconomy) {
        let mods = self.doctrine_modifiers();
        let stress = (self.count_straits(ChokepointStatus::Blockaded)
            + self.count_straits(ChokepointStatus::Tension) * 0.4)
            * mods.chokepoint_damage_mult;
        player.ai_datacenter_load_gw = self.active_ai_power_gw();
        player.nexus_reserve_bonus = mods.energy_reserve_bonus;
        player.doctrine = mods.lasting;
        player.nexus_spread_bps_delta = mods.spread_bps_delta + self.red_phone_spread_bps;
        player.ai_datacenter_count = self
            .ai_datacenters
            .iter()
            .filter(|dc| dc.build_days_left == 0)
            .count() as u32;
        player.nexus_elec_price_surcharge =
            mods.electricity_price_delta + if stress > 0.1 { stress * 4.5 } else { 0.0 };
    }
}

// ---------------------------------------------------------------------------
// Scenario initialization & live objective tracker
// ---------------------------------------------------------------------------

pub fn initialize_for_scenario(
    scenario: ScenarioId,
    nations: &mut [NationEconomy],
    market: &mut GlobalMarket,
    player_iso_num: &str,
) -> (NexusState, Vec<NewsDraft>) {
    let mut nexus = NexusState {
        scenario,
        ..Default::default()
    };
    let mut drafts = Vec::new();
    let Some(player) = nations.iter_mut().find(|n| n.iso_num == player_iso_num) else {
        return (nexus, drafts);
    };

    // Baseline AI compute scales slightly with GDP & education.
    nexus.ai_compute_index = (14.0 + (player.education_quality * 0.16)).clamp(15.0, 38.0);

    match scenario {
        ScenarioId::Sandbox2026 => {
            // Subtle opening tension on Taiwan Strait so the living map feels alive on Day 0.
            nexus.set_chokepoint(
                ChokepointId::TaiwanStrait,
                ChokepointStatus::Tension,
                65,
                "Esercitazioni aeronavali nello Stretto: transito chip monitorato",
            );
        }
        ScenarioId::EnergyCrisis2026 => {
            nexus.set_chokepoint(
                ChokepointId::Hormuz,
                ChokepointStatus::Blockaded,
                360,
                "Crisi nel Golfo: petroliere e metaniere bloccate a Hormuz",
            );
            nexus.set_chokepoint(
                ChokepointId::Suez,
                ChokepointStatus::Tension,
                300,
                "Attacchi droni nel Mar Rosso: dirottamenti dal Canale di Suez",
            );
            market.oil_shock = OIL_SHOCK_MAX;
            nexus.freeze_open_crises();
            market.scenario_oil_shock_floor = 3.5;
            // Scale energy shock to the chosen nation (Bug #7) so even high-surplus
            // countries like USA (114%) drop clearly below the 104% scenario goal!
            let reserve_drop = (player.energy_reserve_ratio - 0.91).max(0.09);
            player.scenario_reserve_shock = -reserve_drop;
            player.scenario_elec_price_shock = 24.0;
            player.energy_reserve_ratio =
                (player.energy_reserve_ratio - reserve_drop).clamp(0.82, 0.95);
            player.electricity_price_idx = (player.electricity_price_idx + 24.0).min(240.0);
            drafts.push(make_news(
                0,
                "energy",
                "critical",
                player_iso_num,
                "Emergenza Energetica 2026: Stretto di Hormuz bloccato",
                "Petroliere e metaniere bloccate nel Golfo Persico: bollette in fiamme e rete elettrica sotto stress.",
            ));
            nexus.pending_call = Some(build_chokepoint_call(
                &nexus,
                ChokepointId::Hormuz,
                player,
                "Lo Stretto di Hormuz è fermo e le riserve elettriche stanno cedendo. Dobbiamo scegliere subito la linea del governo!",
            ));
        }
        ScenarioId::AiSovereigntyRace => {
            nexus.ai_compute_index = 26.0;
            player.move_treasury(9.0);
            nexus.set_chokepoint(
                ChokepointId::TaiwanStrait,
                ChokepointStatus::Tension,
                240,
                "Corsa ai chip AI: controlli export e tensione nello Stretto di Taiwan",
            );
            drafts.push(make_news(
                0,
                "ai",
                "warning",
                player_iso_num,
                "Corsa all'AI Sovrana: fondi sbloccati per i Data Center",
                "La competizione globale sul calcolo sovrano accelera: bilancia GW elettrici, industria e ricerca.",
            ));
        }
        ScenarioId::DebtRescue => {
            // Scale spread panic to the chosen nation (Bug #7) so low-spread nations
            // like Estonia (15 bps) still experience a genuine sovereign spread crisis!
            let spread_shock = (235.0 - player.spread_bps).max(115.0);
            player.scenario_spread_shock_bps = spread_shock;
            player.spread_bps = (player.spread_bps + spread_shock).min(460.0);
            player.treasury_b = (player.treasury_b * 0.55).max(4.5);
            player.debt_to_gdp_pct = (player.debt_to_gdp_pct + 9.0).min(220.0);
            drafts.push(make_news(
                0,
                "economy",
                "critical",
                player_iso_num,
                format!("Allarme Mercati: Spread a {:.0} pb", player.spread_bps),
                "Le agenzie di rating minacciano il taglio: servono misure rapide per riportare credibilità.",
            ));
            nexus.pending_call = Some(build_spread_emergency_call(player));
        }
        ScenarioId::GlobalStorm => {
            nexus.set_chokepoint(
                ChokepointId::TaiwanStrait,
                ChokepointStatus::Blockaded,
                320,
                "Blocco aeronavale sullo Stretto di Taiwan: shock microchip globale",
            );
            nexus.set_chokepoint(
                ChokepointId::BalticSpine,
                ChokepointStatus::Tension,
                260,
                "Sabotaggi sospetti ai cavi sottomarini nel Mar Baltico",
            );
            market.oil_shock = OIL_SHOCK_MAX;
            nexus.freeze_open_crises();
            market.scenario_oil_shock_floor = 3.2;
            drafts.push(make_news(
                0,
                "war",
                "critical",
                player_iso_num,
                "Tempesta Globale: Stretto di Taiwan bloccato e allerta Baltico",
                "Crisi multipla sulle rotte tecnologiche ed energetiche globali: difendi alleanze e forniture.",
            ));
            nexus.pending_call = Some(build_chokepoint_call(
                &nexus,
                ChokepointId::TaiwanStrait,
                player,
                "Lo Stretto di Taiwan è paralizzato e le forniture tecnologiche globali sono a rischio. Gli alleati chiedono la nostra posizione.",
            ));
        }
    }

    nexus.ai_base_index = nexus.ai_compute_index;
    nexus.sync_player_factors(player);
    (nexus, drafts)
}

/// Defence asked by «Tempesta Globale»: an improvement for everybody, within
/// reach of the weakest and of who already sits at the top (#218).
fn storm_defence_goal(start: Option<GoalStart>) -> f64 {
    start.map_or(75.0, |start| {
        (start.military_strength + 10.0).clamp(55.0, 95.0)
    })
}

/// Growth of GDP asked by the goals that follow a victory.
const NEXT_GOAL_GDP: f64 = 1.03;

fn next_goal_progress(
    council: &CouncilState,
    start: GoalStart,
    player: &NationEconomy,
) -> ScenarioProgress {
    let sessions = council.sessions_with_decisions();
    let target_b = start.gdp_b * NEXT_GOAL_GDP;
    let growth = (player.gdp_b - start.gdp_b) / (target_b - start.gdp_b).max(0.001);
    ScenarioProgress {
        title: "Nuovo traguardo",
        goal_text: format!(
            "PIL {}/{} · Sedute con decisioni {}/{GOAL_SESSIONS} · Consenso {:.0}%/50%",
            format_billions(player.gdp_b),
            format_billions(target_b),
            sessions.min(GOAL_SESSIONS),
            player.approval_pct
        ),
        progress_pct: (growth.clamp(0.0, 1.0) as f32 * 0.4
            + (sessions as f32 / GOAL_SESSIONS as f32).min(1.0) * 0.4
            + (player.approval_pct / 50.0).clamp(0.0, 1.0) as f32 * 0.2)
            .clamp(0.0, 1.0),
        completed: player.gdp_b >= target_b
            && sessions >= GOAL_SESSIONS
            && player.approval_pct >= 50.0,
    }
}

pub fn evaluate_scenario_progress(
    nexus: &NexusState,
    council: &CouncilState,
    player: &NationEconomy,
    day: u32,
) -> ScenarioProgress {
    let start = council.goal_start;
    if let Some(start) = start.filter(|_| council.scenario_won == Some(true)) {
        return next_goal_progress(council, start, player);
    }
    match nexus.scenario {
        ScenarioId::Sandbox2026 => {
            let unlocked = nexus.unlocked_doctrines.len();
            // Games older than v1.11 were not asked for council decisions.
            let sessions = start.map_or(GOAL_SESSIONS, |_| {
                council.sessions_with_decisions().min(GOAL_SESSIONS)
            });
            let pct = ((unlocked as f32 / 3.0).min(1.0) * 0.35
                + sessions as f32 / GOAL_SESSIONS as f32 * 0.35
                + ((player.approval_pct / 50.0).clamp(0.0, 1.0) as f32) * 0.3)
                .clamp(0.0, 1.0);
            let council_text = start.map_or(String::new(), |_| {
                format!(" · Sedute con decisioni {sessions}/{GOAL_SESSIONS}")
            });
            ScenarioProgress {
                title: nexus.scenario.title(),
                goal_text: format!(
                    "Dottrina {unlocked}/3{council_text} · Consenso {:.0}%/50% · Indice AI {:.0}/100 · Giorno {day}",
                    player.approval_pct, nexus.ai_compute_index
                ),
                progress_pct: pct,
                completed: unlocked >= 3
                    && sessions >= GOAL_SESSIONS
                    && player.approval_pct >= 50.0,
            }
        }
        ScenarioId::EnergyCrisis2026 => {
            let reserve_pct = (player.energy_reserve_ratio * 100.0).clamp(0.0, 140.0);
            let open_ratio = nexus
                .chokepoints
                .iter()
                .filter(|c| {
                    matches!(c.id, ChokepointId::Hormuz | ChokepointId::Suez)
                        && c.status == ChokepointStatus::Open
                })
                .count();
            let p1 = ((reserve_pct - 90.0) / 14.0).clamp(0.0, 1.0) as f32;
            let p2 = (open_ratio as f32) / 2.0;
            let done = reserve_pct >= 104.0 && open_ratio == 2;
            ScenarioProgress {
                title: nexus.scenario.title(),
                goal_text: format!(
                    "Riserva {reserve_pct:.0}% / 104% · Stretti sicuri {open_ratio}/2"
                ),
                progress_pct: (p1 * 0.6 + p2 * 0.4).clamp(0.0, 1.0),
                completed: done,
            }
        }
        ScenarioId::AiSovereigntyRace => {
            let dcs = nexus.active_ai_count();
            let ai = nexus.ai_compute_index;
            let grid_ok = player.energy_reserve_ratio >= 1.0;
            let p1 = (dcs as f32 / 3.0).min(1.0);
            let p2 = (ai as f32 / 70.0).min(1.0);
            let done = dcs >= 3 && ai >= 70.0 && grid_ok;
            ScenarioProgress {
                title: nexus.scenario.title(),
                goal_text: format!(
                    "Data Center AI accesi {dcs}/3 · Indice AI {ai:.0}/70 · Rete {}",
                    if grid_ok { "OK" } else { "STRESS" }
                ),
                progress_pct: (p1 * 0.45 + p2 * 0.45 + if grid_ok { 0.10 } else { 0.0 })
                    .clamp(0.0, 1.0),
                completed: done,
            }
        }
        ScenarioId::DebtRescue => {
            let spread_ok = player.spread_bps <= 135.0;
            let balance_ok = player.monthly_balance_b >= 0.0;
            let p1 = ((320.0 - player.spread_bps) / (320.0 - 135.0)).clamp(0.0, 1.0) as f32;
            let p2 = if balance_ok { 1.0 } else { 0.2 };
            ScenarioProgress {
                title: nexus.scenario.title(),
                goal_text: format!(
                    "Spread {:.0} pb (<=135) · Bilancio {:+.1}B/m (>=0)",
                    player.spread_bps, player.monthly_balance_b
                ),
                progress_pct: (p1 * 0.65 + p2 * 0.35).clamp(0.0, 1.0),
                completed: spread_ok && balance_ok,
            }
        }
        ScenarioId::GlobalStorm => {
            let mil = player.military_strength;
            let stab = player.stability_pct;
            let blockades = nexus
                .chokepoints
                .iter()
                .filter(|c| c.status == ChokepointStatus::Blockaded)
                .count();
            let taiwan = nexus
                .chokepoints
                .iter()
                .find(|c| c.id == ChokepointId::TaiwanStrait)
                .map_or(ChokepointStatus::Open, |c| c.status);
            let mil_goal = storm_defence_goal(start);
            let safe = taiwan == ChokepointStatus::Open && blockades == 0;
            let p1 = (mil / mil_goal).min(1.0) as f32;
            let p2 = (stab as f32 / 60.0).min(1.0);
            let p3 = match (safe, blockades) {
                (true, _) => 1.0,
                (false, 0) => 0.5,
                _ => 0.0,
            };
            ScenarioProgress {
                title: nexus.scenario.title(),
                goal_text: format!(
                    "Difesa {mil:.0}/{mil_goal:.0} · Stabilità {stab:.0}%/60% · Taiwan: {} · Blocchi attivi: {blockades}",
                    taiwan.label_it()
                ),
                progress_pct: (p1 * 0.4 + p2 * 0.3 + p3 * 0.3).clamp(0.0, 1.0),
                completed: mil >= mil_goal && stab >= 60.0 && safe,
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Player actions: Doctrine Unlock, AI Data Centers, Chokepoint Escort, War Ops
// ---------------------------------------------------------------------------

/// GDP scaling factor for strategic Nexus investments (`0.12..=1.0`, Bug #3):
/// economies >= $400B keep classic prices; smaller nations scale proportionally.
pub fn nexus_gdp_scale(gdp_b: f64) -> f64 {
    (gdp_b / 400.0).clamp(0.12, 1.0)
}

/// Sovereign credit floor for Nexus investments (Bug #3): allows modest deficit
/// financing up to `-3%` of GDP (min `-$15B`) so normal sovereign deficits do not
/// permanently freeze Doctrines, AI Data Centers, Chokepoint Escorts, or War Ops.
fn nexus_credit_floor(gdp_b: f64) -> f64 {
    -(gdp_b * 0.030).max(15.0)
}

fn scaled_nexus_cost_b(base_b: f64, gdp_b: f64) -> f64 {
    ((base_b * nexus_gdp_scale(gdp_b)) * 10.0).round().max(1.0) / 10.0
}

/// Price of a doctrine for this economy: shown on the button and charged (#214).
pub fn doctrine_cost_b(node: &DoctrineNode, gdp_b: f64) -> f64 {
    scaled_nexus_cost_b(node.treasury_cost_b, gdp_b)
}

fn charge_nexus_investment(player: &mut NationEconomy, cost_b: f64) {
    let (floor, cap) = crate::economy::treasury_bounds_for_gdp(player.gdp_b);
    let safe_floor = (floor * 100.0).ceil() / 100.0;
    let safe_cap = (cap * 100.0).floor() / 100.0;
    let next = ((player.treasury_b - cost_b) * 100.0).round() / 100.0;
    player.treasury_b = next.clamp(safe_floor, safe_cap);
}

pub fn can_unlock_doctrine(
    nexus: &NexusState,
    player: &NationEconomy,
    government: bool,
    node_id: &str,
) -> Result<&'static DoctrineNode, String> {
    if !government {
        return Err("Solo il Governo può adottare una Dottrina Nazionale.".into());
    }
    if let Some(refusal) = player.occupation_refusal() {
        return Err(refusal);
    }
    let node = doctrine_node(node_id).ok_or_else(|| "Dottrina non trovata.".to_string())?;
    if nexus.has_doctrine(node.id) {
        return Err("Dottrina già attiva.".into());
    }
    if let Some(chosen_path) = nexus.active_doctrine {
        if chosen_path != node.path {
            return Err(format!(
                "Percorso esclusivo bloccato: hai già scelto '{}'.",
                chosen_path.title()
            ));
        }
    }
    if node.tier > 1 {
        let prev_tier = node.tier - 1;
        let has_prev = DOCTRINE_NODES
            .iter()
            .any(|n| n.path == node.path && n.tier == prev_tier && nexus.has_doctrine(n.id));
        if !has_prev {
            return Err(format!(
                "Sblocca prima il Livello {prev_tier} di questa Dottrina."
            ));
        }
    }
    let cost_b = doctrine_cost_b(node, player.gdp_b);
    let credit_floor = nexus_credit_floor(player.gdp_b);
    if player.treasury_b - cost_b < credit_floor {
        return Err(format!(
            "Cassa oltre il limite di credito (${credit_floor:.0}B): servono ${cost_b:.1}B (hai ${:.1}B).",
            player.treasury_b
        ));
    }
    Ok(node)
}

pub fn unlock_doctrine(
    nexus: &mut NexusState,
    player: &mut NationEconomy,
    government: bool,
    day: u32,
    node_id: &str,
) -> Result<(String, NewsDraft), String> {
    let node = can_unlock_doctrine(nexus, player, government, node_id)?;
    let cost_b = doctrine_cost_b(node, player.gdp_b);
    charge_nexus_investment(player, cost_b);
    nexus.active_doctrine = Some(node.path);
    nexus.unlocked_doctrines.push(node.id.to_string());

    // Immediate signature impacts on unlock so the player feels it right away.
    match node.id {
        "nuc_t1" => {
            player.energy_reserve_ratio = (player.energy_reserve_ratio + 0.03).min(1.45);
            player.electricity_price_idx = (player.electricity_price_idx - 12.0).max(65.0);
            nudge_social_group(player, "environmentalists", -3.0);
        }
        "nuc_t2" => {
            player.energy_reserve_ratio = (player.energy_reserve_ratio + 0.05).min(1.45);
            player.stability_pct = (player.stability_pct + 3.0).min(100.0);
        }
        "nuc_t3" => {
            player.energy_reserve_ratio = (player.energy_reserve_ratio + 0.06).min(1.45);
        }
        "ai_t1" => {
            nexus.ai_compute_index = (nexus.ai_compute_index + 15.0).min(100.0);
        }
        "ai_t2" => {
            player.military_strength = (player.military_strength + 7.0).min(100.0);
            nexus.ai_compute_index = (nexus.ai_compute_index + 12.0).min(100.0);
            nudge_social_group(player, "workers", -4.0);
        }
        "ai_t3" => {
            player.military_strength = (player.military_strength + 10.0).min(100.0);
            nexus.ai_compute_index = (nexus.ai_compute_index + 16.0).min(100.0);
        }
        "hub_t1" => {
            player.energy_reserve_ratio = (player.energy_reserve_ratio + 0.04).min(1.45);
        }
        "hub_t2" => {
            player.stability_pct = (player.stability_pct + 3.0).min(100.0);
            player.inflation_pct = (player.inflation_pct - 0.4).max(0.2);
        }
        "fis_t1" => {
            player.spread_bps = (player.spread_bps - 28.0).max(25.0);
            nudge_social_group(player, "middle_class", -3.0);
        }
        "fis_t2" => {
            player.spread_bps = (player.spread_bps - 42.0).max(25.0);
        }
        "fis_t3" => {
            player.spread_bps = (player.spread_bps - 60.0).max(25.0);
            player.stability_pct = (player.stability_pct + 4.0).min(100.0);
        }
        "mil_t1" => {
            player.military_strength = (player.military_strength + 6.0).min(100.0);
            player.stability_pct = (player.stability_pct + 3.0).min(100.0);
        }
        "mil_t2" => {
            player.military_strength = (player.military_strength + 12.0).min(100.0);
        }
        "mil_t3" => {
            player.military_strength = (player.military_strength + 16.0).min(100.0);
            player.stability_pct = (player.stability_pct + 6.0).min(100.0);
        }
        _ => {}
    }
    nexus.sync_player_factors(player);

    let msg = format!("Dottrina adottata: {} ({})!", node.title, node.path.title());
    let draft = make_news(
        day,
        "politics",
        "info",
        &player.iso_num,
        format!("{}: varata la dottrina '{}'", player.name, node.title),
        format!(
            "Percorso strategico '{}': {}",
            node.path.title(),
            node.effects_summary
        ),
    );
    Ok((msg, draft))
}

fn nudge_social_group(player: &mut NationEconomy, group_id: &str, delta: f64) {
    for group in &mut player.social_groups {
        let matches_id = match group_id {
            "workers" => matches!(group.id, crate::economy::SocialGroupId::Workers),
            "middle_class" => matches!(group.id, crate::economy::SocialGroupId::MiddleClass),
            "environmentalists" => matches!(group.id, crate::economy::SocialGroupId::Greens),
            "business" => matches!(group.id, crate::economy::SocialGroupId::Business),
            _ => false,
        };
        if matches_id {
            group.approval = (group.approval + delta).clamp(0.0, 100.0);
        }
    }
}

/// Price of an AI data center for this economy: shown on the button and charged (#214).
pub fn ai_datacenter_cost_b(nexus: &NexusState, gdp_b: f64) -> f64 {
    let mods = nexus.doctrine_modifiers();
    let base = ((AI_DATACENTER_BASE_COST_B * mods.ai_dc_cost_mult) * 10.0).round() / 10.0;
    scaled_nexus_cost_b(base, gdp_b)
}

#[allow(clippy::too_many_arguments)]
pub fn build_ai_datacenter(
    nexus: &mut NexusState,
    player: &mut NationEconomy,
    government: bool,
    day: u32,
    region: String,
    lat: f32,
    lon: f32,
    land_index: Option<&CountryLandIndex>,
) -> Result<(String, NewsDraft), String> {
    if !government {
        return Err("Solo il Governo può autorizzare un Super-Data Center AI.".into());
    }
    let cost = ai_datacenter_cost_b(nexus, player.gdp_b);
    let credit_floor = nexus_credit_floor(player.gdp_b);
    if player.treasury_b - cost < credit_floor {
        return Err(format!(
            "Cassa oltre il limite di credito (${credit_floor:.0}B): servono ${cost:.1}B (hai ${:.1}B).",
            player.treasury_b
        ));
    }
    if let Some(land) = land_index {
        if !land.contains_point(&player.iso_num, f64::from(lon), f64::from(lat)) {
            return Err("Posizione non valida: scegli una regione su terraferma.".into());
        }
    }
    charge_nexus_investment(player, cost);
    nexus.ai_datacenters.push(AiDataCenter {
        region: region.clone(),
        lat,
        lon,
        power_gw: AI_DATACENTER_POWER_GW,
        build_days_left: AI_DATACENTER_BUILD_DAYS,
        active: true,
    });
    nexus.pending_vfx.push(TacticalVfxEvent::SitePulse {
        lat,
        lon,
        is_ai: true,
    });
    let msg = format!(
        "Avviato cantiere Super-Data Center AI in {region} (-${cost:.1}B, {AI_DATACENTER_BUILD_DAYS}g, consumo {AI_DATACENTER_POWER_GW:.1} GW)."
    );
    let draft = make_news(
        day,
        "ai",
        "info",
        &player.iso_num,
        format!("{}: cantiere Super-Data Center AI in {region}", player.name),
        format!(
            "Investimento da ${cost:.1}B ({AI_DATACENTER_BUILD_DAYS}g). A regime assorbirà {AI_DATACENTER_POWER_GW:.1} GW dalla rete elettrica."
        ),
    );
    Ok((msg, draft))
}

pub fn toggle_ai_datacenter(
    nexus: &mut NexusState,
    government: bool,
    index: usize,
) -> Result<String, String> {
    if !government {
        return Err("Solo il Governo può accendere o spegnere un Data Center AI.".into());
    }
    let Some(dc) = nexus.ai_datacenters.get_mut(index) else {
        return Err("Data Center non trovato.".into());
    };
    dc.active = !dc.active;
    Ok(if dc.active {
        format!(
            "Data Center AI in {} riattivato ({:.1} GW dalla rete).",
            dc.region, dc.power_gw
        )
    } else {
        format!(
            "Data Center AI in {} messo in standby (liberati {:.1} GW per la rete!).",
            dc.region, dc.power_gw
        )
    })
}

/// `(CP, billions)` of a naval escort, the same from the map and the Red Phone.
fn escort_cost(nexus: &NexusState, player: &NationEconomy) -> (f64, f64) {
    let mult = nexus.doctrine_modifiers().chokepoint_escort_cost_mult;
    (
        (8.0 * mult).round().max(4.0),
        scaled_nexus_cost_b(1.8 * mult, player.gdp_b),
    )
}

/// Days of escorted convoys before Taiwan is open again (#218).
const CONVOY_DAYS: u32 = 90;

pub fn escort_chokepoint(
    nexus: &mut NexusState,
    player: &mut NationEconomy,
    government: bool,
    day: u32,
    id: ChokepointId,
) -> Result<(String, NewsDraft), String> {
    if !government {
        return Err("Solo il Governo può inviare una missione navale di scorta.".into());
    }
    nexus.ensure_chokepoints();
    let current = nexus
        .chokepoints
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.status)
        .unwrap_or(ChokepointStatus::Open);
    if current == ChokepointStatus::Open {
        return Err(format!("{} è già aperto e sicuro.", id.name()));
    }
    if let Some(cp) = nexus.chokepoints.iter().find(|c| c.id == id && c.convoys) {
        return Err(format!(
            "I convogli sono già in mare: {} riapre tra {} giorni.",
            id.name(),
            cp.days_left
        ));
    }
    let convoys = nexus.reopens_with_convoys(id);
    let (_cp_cost, cash_cost) = escort_cost(nexus, player);
    let credit_floor = nexus_credit_floor(player.gdp_b);
    if player.treasury_b - cash_cost < credit_floor {
        return Err(format!(
            "Cassa oltre il limite (${credit_floor:.0}B): servono ${cash_cost:.1}B per la missione navale."
        ));
    }
    charge_nexus_investment(player, cash_cost);

    let new_status =
        if convoys || (current == ChokepointStatus::Blockaded && player.military_strength < 58.0) {
            ChokepointStatus::Tension
        } else {
            ChokepointStatus::Open
        };
    let (days, cause, outcome) = match new_status {
        ChokepointStatus::Open => (
            0,
            format!(
                "Scorta navale {} ripristina il transito sicuro",
                player.name
            ),
            format!(
                "Missione riuscita! {} riaperto (-${cash_cost:.1}B).",
                id.name()
            ),
        ),
        _ if convoys => (
            CONVOY_DAYS,
            format!("Convogli scortati da {}: il transito riprende a tappe", player.name),
            format!(
                "Blocco spezzato a {}: i convogli lo riaprono del tutto in {CONVOY_DAYS} giorni (-${cash_cost:.1}B).",
                id.name()
            ),
        ),
        _ => (
            35,
            format!(
                "Convogli scortati da {}: blocco allentato ma tensioni residue",
                player.name
            ),
            format!(
                "Blocco allentato a {}: servono ulteriori scorte per la piena riapertura.",
                id.name()
            ),
        ),
    };
    nexus.set_chokepoint(id, new_status, days, cause);
    if let Some(cp) = nexus.chokepoints.iter_mut().find(|c| c.id == id) {
        cp.convoys = convoys;
    }
    nexus.sync_player_factors(player);
    let (to_lat, to_lon) = id.lat_lon();
    nexus.pending_vfx.push(TacticalVfxEvent::NavalEscort {
        from_lat: player.lat as f32,
        from_lon: player.lon as f32,
        to_lat,
        to_lon,
    });
    player.shift_approval(1.5);
    let draft = make_news(
        day,
        "diplomacy",
        "info",
        &player.iso_num,
        format!("Marina {}: missione di scorta a {}", player.name, id.name()),
        format!(
            "Stato corridoio aggiornato a '{}'. {}",
            new_status.label_it(),
            id.strategic_role()
        ),
    );
    Ok((outcome, draft))
}

/// Days the enemy grid stays degraded after each operation.
pub const CYBER_GRID_DAYS: u32 = 20;
pub const DRONE_GRID_DAYS: u32 = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TacticalWarOp {
    CyberGridAttack,
    DronePlantStrike,
}

impl TacticalWarOp {
    pub fn label(self) -> &'static str {
        match self {
            Self::CyberGridAttack => "Cyber-Attacco Rete Elettrica",
            Self::DronePlantStrike => "Raid Droni su Centrali",
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn execute_tactical_war_op(
    player_iso: &str,
    nexus: &mut NexusState,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    day: u32,
    target_iso: &str,
    op: TacticalWarOp,
    government: bool,
) -> Result<(String, NewsDraft), String> {
    if !government {
        return Err("Solo il Governo può autorizzare operazioni tattiche di guerra.".into());
    }
    let in_war = wars.fronts.iter().any(|w| {
        w.phase == crate::war::WarPhase::Fighting
            && ((w.attacker == player_iso && w.defender == target_iso)
                || (w.defender == player_iso && w.attacker == target_iso))
    });
    if !in_war {
        return Err("Operazione disponibile solo contro una nazione in guerra attiva.".into());
    }
    let cooldown = 30u32;
    if nexus.last_war_op_day > 0 && day < nexus.last_war_op_day + cooldown {
        let left = nexus.last_war_op_day + cooldown - day;
        return Err(format!("Comando tattico in ricarica: attendi {left}g."));
    }
    let mods = nexus.doctrine_modifiers();
    let (base_cp, base_cash) = match op {
        TacticalWarOp::CyberGridAttack => (7.0, 1.4),
        TacticalWarOp::DronePlantStrike => (9.0, 2.2),
    };
    let player_idx = nations
        .iter()
        .position(|n| n.iso_num == player_iso)
        .ok_or_else(|| "Nazione giocatore non trovata.".to_string())?;
    let target_idx = nations
        .iter()
        .position(|n| n.iso_num == target_iso)
        .ok_or_else(|| "Nazione bersaglio non trovata.".to_string())?;
    let cash_cost = scaled_nexus_cost_b(
        base_cash * mods.war_ops_cost_mult,
        nations[player_idx].gdp_b,
    );
    let _ = (base_cp, mods.war_ops_cost_mult);
    let credit_floor = nexus_credit_floor(nations[player_idx].gdp_b);
    if nations[player_idx].treasury_b - cash_cost < credit_floor {
        return Err(format!(
            "Cassa oltre il limite (${credit_floor:.0}B): servono ${cash_cost:.1}B."
        ));
    }

    charge_nexus_investment(&mut nations[player_idx], cash_cost);
    nexus.last_war_op_day = day;

    let ai_bonus = 1.0 + (nexus.ai_compute_index / 200.0);
    let power = mods.war_ops_power_mult * ai_bonus;
    let target_name = nations[target_idx].name.clone();
    let player_name = nations[player_idx].name.clone();
    let from_lat = nations[player_idx].lat as f32;
    let from_lon = nations[player_idx].lon as f32;
    let to_lat = nations[target_idx].lat as f32;
    let to_lon = nations[target_idx].lon as f32;

    let (msg, headline) = match op {
        TacticalWarOp::CyberGridAttack => {
            nexus.pending_vfx.push(TacticalVfxEvent::CyberArc {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            });
            let reserve_drop = (0.11 * power).clamp(0.08, 0.22);
            nations[target_idx].add_energy_effect(
                op.label(),
                -reserve_drop,
                22.0 * power,
                CYBER_GRID_DAYS,
            );
            nations[target_idx].stability_pct =
                (nations[target_idx].stability_pct - 4.5 * power).max(15.0);
            (
                format!(
                    "Cyber-attacco riuscito contro la rete di {target_name}: riserva -{:.0}% per {CYBER_GRID_DAYS} giorni, stabilità colpita!",
                    reserve_drop * 100.0
                ),
                format!(
                    "CYBER-WAR: blackout diffusi in {target_name} dopo attacco alla rete attribuito a {player_name}"
                ),
            )
        }
        TacticalWarOp::DronePlantStrike => {
            nexus.pending_vfx.push(TacticalVfxEvent::DroneRaid {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            });
            let mil_drop = (5.5 * power).clamp(4.0, 12.0);
            nations[target_idx].military_strength =
                (nations[target_idx].military_strength - mil_drop).max(10.0);
            nations[target_idx].add_energy_effect(op.label(), -0.08 * power, 0.0, DRONE_GRID_DAYS);
            nations[target_idx].stability_pct = (nations[target_idx].stability_pct - 3.5).max(15.0);
            (
                format!(
                    "Raid droni su centrali di {target_name}: capacità militare -{mil_drop:.1} e rete danneggiata per {DRONE_GRID_DAYS} giorni!"
                ),
                format!(
                    "RAID DRONI: centrali elettriche colpite in {target_name}, produzione industriale in crisi"
                ),
            )
        }
    };
    nexus.record_leader_memory(
        target_iso,
        -25.0,
        false,
        false,
        format!("Infrastrutture critiche colpite ({})", op.label()),
    );
    let draft = make_news(day, "war", "critical", target_iso, headline, msg.clone());
    Ok((msg, draft))
}

// ---------------------------------------------------------------------------
// Daily & Monthly Simulation Integration
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn tick_nexus_daily(
    player_iso: &str,
    nexus: &mut NexusState,
    nations: &mut [NationEconomy],
    market: &mut GlobalMarket,
    wars: &ActiveWars,
    day: u32,
    month_end: bool,
    player_government: bool,
) -> Vec<NewsDraft> {
    let mut drafts = Vec::new();
    nexus.ensure_chokepoints();

    // 1. Advance AI Data Center construction timers.
    for dc in &mut nexus.ai_datacenters {
        if dc.build_days_left > 0 {
            dc.build_days_left -= 1;
            if dc.build_days_left == 0 && dc.active {
                nexus.ai_compute_index = (nexus.ai_compute_index + 16.0).min(100.0);
                drafts.push(make_news(
                    day,
                    "ai",
                    "info",
                    player_iso,
                    format!("Super-Data Center AI operativo in {}", dc.region),
                    format!(
                        "Consumo attivo {:.1} GW · Indice AI nazionale salito a {:.0}/100.",
                        dc.power_gw, nexus.ai_compute_index
                    ),
                ));
            }
        }
    }

    // 2. Advance Chokepoint timers & organic crisis triggers.
    for cp in &mut nexus.chokepoints {
        if cp.days_left > 0 && !cp.persistent {
            cp.days_left -= 1;
            if cp.days_left == 0 && cp.status != ChokepointStatus::Open {
                cp.status = ChokepointStatus::Open;
                cp.convoys = false;
                cp.cause = "Transito marittimo ed energetico ripristinato".into();
                drafts.push(make_news(
                    day,
                    "diplomacy",
                    "info",
                    player_iso,
                    format!("Rotte globali: {} riaperto", cp.id.name()),
                    "Ripristinato il transito regolare di petroliere, gas e merci.",
                ));
            }
        }
    }

    // Randomised chokepoint flare-up (no fixed 135-day cadence, #190).
    let hash_seed = |salt: u32| -> u64 {
        let mut h = (u64::from(day) ^ u64::from(salt) ^ nexus.chokepoint_seed)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for b in player_iso.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        }
        h ^= nexus.scenario as u64;
        h ^= wars.fronts.len() as u64;
        h ^ (h >> 27)
    };
    if nexus.next_chokepoint_day == 0 {
        // Seed-like initial offset derived from nation, scenario and front count.
        let offset = (hash_seed(17) % 95) as u32;
        nexus.next_chokepoint_day = 85 + offset;
    }
    if day >= nexus.next_chokepoint_day && nexus.active_chokepoint_alerts() < 2 {
        let step = 95 + (hash_seed(31) % 105) as u32;
        nexus.next_chokepoint_day = day + step;
        let idx = (hash_seed(53) as usize) % ChokepointId::ALL.len();
        let target_cp = ChokepointId::ALL[idx];
        let is_open = nexus
            .chokepoints
            .iter()
            .any(|c| c.id == target_cp && c.status == ChokepointStatus::Open);
        if is_open {
            let escalate = !wars.fronts.is_empty() && (hash_seed(71) % 2 == 0);
            let status = if escalate {
                ChokepointStatus::Blockaded
            } else {
                ChokepointStatus::Tension
            };
            let cause = if target_cp == ChokepointId::BalticSpine {
                if escalate {
                    "Sabotaggio e interruzione della Dorsale Baltica sottomarina"
                } else {
                    "Attività sospette e allarmi di sicurezza attorno a cavi e gasdotti del Baltico"
                }
            } else if escalate {
                "Escalation militare e blocco navale sul corridoio strategico"
            } else {
                "Attacchi ibridi e tensioni militari rallentano il traffico marittimo"
            };
            nexus.set_chokepoint(target_cp, status, 90, cause);
            drafts.push(make_news(
                day,
                "energy",
                if escalate { "critical" } else { "warning" },
                player_iso,
                format!(
                    "Allerta rotte: {} ({})",
                    target_cp.name(),
                    status.label_it()
                ),
                format!("{} — {}.", target_cp.strategic_role(), cause),
            ));
            if nexus.pending_call.is_none() && player_government && day >= nexus.last_call_day + 45
            {
                if let Some(player) = nations.iter().find(|n| n.iso_num == player_iso) {
                    let quote = if is_domestic_chokepoint(target_cp, player_iso) {
                        format!(
                            "{} ricade nella nostra area sovrana: la sicurezza interna, i transiti e le nostre entrate sono direttamente coinvolti.",
                            target_cp.name()
                        )
                    } else if status == ChokepointStatus::Blockaded {
                        format!(
                            "{} è bloccato: le nostre navi e le forniture strategiche sono esposte. Dobbiamo decidere come rispondere.",
                            target_cp.name()
                        )
                    } else {
                        format!(
                            "La tensione cresce attorno a {}: il traffico rallenta e servono misure per prevenire un blocco.",
                            target_cp.name()
                        )
                    };
                    nexus.pending_call =
                        Some(build_chokepoint_call(nexus, target_cp, player, &quote));
                    nexus.last_call_day = day;
                }
            }
        }
    }

    // Sync persistent GeoNexus grid/spread/price factors onto the player nation
    // EVERY day so `economy.rs` includes active AI data center GW draw, doctrine
    // reserve/spread bonuses, and chokepoint electricity surcharges continuously
    // instead of losing them on Day 31 (Issue #86).
    let mods = nexus.doctrine_modifiers();
    let blockaded_count = nexus.count_straits(ChokepointStatus::Blockaded);
    let tension_count = nexus.count_straits(ChokepointStatus::Tension);
    let energy_straits_open = nexus
        .chokepoints
        .iter()
        .filter(|c| {
            matches!(c.id, ChokepointId::Hormuz | ChokepointId::Suez)
                && c.status == ChokepointStatus::Open
        })
        .count()
        == 2;
    let has_blockades = blockaded_count > 0.0;
    // Issue #85: release scenario oil/energy shock floor once the player resolves the chokepoint crisis.
    if (nexus.scenario == ScenarioId::EnergyCrisis2026 && energy_straits_open)
        || (nexus.scenario == ScenarioId::GlobalStorm && !has_blockades)
    {
        market.scenario_oil_shock_floor = 0.0;
    }
    if let Some(player) = nations.iter_mut().find(|n| n.iso_num == player_iso) {
        nexus.sync_player_factors(player);
        if nexus.scenario == ScenarioId::EnergyCrisis2026 && energy_straits_open {
            player.scenario_reserve_shock = 0.0;
            player.scenario_elec_price_shock = 0.0;
        }
    }

    // 3. Monthly Nexus economic / AI compute / doctrine effects on player.
    if month_end {
        let oil_stress =
            (blockaded_count * 0.40 + tension_count * 0.12) * mods.chokepoint_damage_mult;
        nexus.red_phone_spread_bps -= nexus.red_phone_spread_bps.clamp(-15.0, 15.0);
        if oil_stress > 0.05 {
            market.oil_shock = (market.oil_shock + oil_stress).min(OIL_SHOCK_MAX);
        }

        if let Some(player) = nations.iter_mut().find(|n| n.iso_num == player_iso) {
            // AI compute growth & GDP/CP doctrine dividends.
            // Grid GW draw, reserve bonus, spread delta, and chokepoint price
            // surcharge are applied daily inside `economy.rs` (no double-count!).
            let active_dcs = nexus.active_ai_count() as f64;
            let target_ai = nexus.ai_index_target();
            // Only standby takes capacity away: without it the index never falls (#150).
            let idle_capacity = nexus
                .ai_datacenters
                .iter()
                .any(|dc| !dc.active && dc.build_days_left == 0);
            if idle_capacity && nexus.ai_compute_index > target_ai {
                nexus.ai_compute_index =
                    (nexus.ai_compute_index - AI_INDEX_STEP_PER_MONTH).max(target_ai);
            }
            if active_dcs > 0.0 && player.energy_reserve_ratio >= 0.94 {
                if nexus.ai_compute_index < target_ai {
                    nexus.ai_compute_index =
                        (nexus.ai_compute_index + AI_INDEX_STEP_PER_MONTH).min(target_ai);
                }
                // AI boosts GDP growth & military drone readiness, but stresses workers slightly!
                let ai_gdp = active_dcs * 0.16;
                player.gdp_growth_pct = (player.gdp_growth_pct + ai_gdp / 12.0).clamp(-9.5, 11.0);
                player.military_strength =
                    (player.military_strength + active_dcs * 0.25).min(100.0);
                if active_dcs >= 2.0 && player.education_quality < 72.0 {
                    nudge_social_group(player, "workers", -0.8);
                }
            }

            // Doctrine monthly dividends; growth, inflation and the rest are in the
            // targets of `settle_month` (#142).
            player.move_treasury(mods.monthly_treasury_bonus_b);

            // Trigger an immersive Red Phone briefing if spread or grid hits critical stress,
            // respecting the shared cooldown with urgent crisis alerts (#205).
            if nexus.pending_call.is_none() && player_government && day >= nexus.last_call_day + 50
            {
                let energy_ready = nexus.last_energy_decision_day == 0
                    || day >= nexus.last_energy_decision_day + SHARED_EMERGENCY_COOLDOWN_DAYS;
                let spread_ready = nexus.last_spread_decision_day == 0
                    || day >= nexus.last_spread_decision_day + SHARED_EMERGENCY_COOLDOWN_DAYS;
                if player.energy_reserve_ratio < 0.94 && energy_ready {
                    let mut call = build_grid_blackout_call(player, player.ai_datacenter_load_gw);
                    if !nexus.last_energy_decision_note.is_empty() {
                        call.context = format!(
                            "{} Precedente scelta: {}.",
                            call.context, nexus.last_energy_decision_note
                        );
                    }
                    nexus.pending_call = Some(call);
                    nexus.last_call_day = day;
                } else if player.spread_bps > 270.0 && spread_ready {
                    let mut call = build_spread_emergency_call(player);
                    if !nexus.last_spread_decision_note.is_empty() {
                        call.context = format!(
                            "{} Precedente scelta: {}.",
                            call.context, nexus.last_spread_decision_note
                        );
                    }
                    nexus.pending_call = Some(call);
                    nexus.last_call_day = day;
                }
            }
        }
    }

    drafts
}

// ---------------------------------------------------------------------------
// "Telefono Rosso" Portrait Call Builders & Choice Resolver
// ---------------------------------------------------------------------------

/// Days between two calls opened by the player.
pub const COUNCIL_CALL_COOLDOWN_DAYS: u32 = 30;
const STOCK_RELEASE_DAYS: u32 = 60;
const SPOT_IMPORT_DAYS: u32 = 45;
const COAL_OVERDRIVE_DAYS: u32 = 60;
const FOREIGN_PACT_DAYS: u32 = 90;

/// `(CP, billions)` asked by a Red Phone choice; `(0, 0)` for the free ones.
fn red_phone_cost(nexus: &NexusState, player: &NationEconomy, choice_id: &str) -> (f64, f64) {
    let cash = |base: f64| scaled_nexus_cost_b(base, player.gdp_b);
    match choice_id {
        "escort" => escort_cost(nexus, player),
        "reserves" => (0.0, cash(2.5)),
        "diplomacy" => (4.0, 0.0),
        "spot_import" => (0.0, cash(2.4)),
        "ecb_talks" => (8.0, 0.0),
        "foreign_energy_pact" => (4.0, cash(1.5)),
        "foreign_reassure" => (3.0, 0.0),
        "ultimatum_accept" => (0.0, ultimatum_price_b(player)),
        "ultimatum_negotiate" => (12.0, 0.0),
        _ => (0.0, 0.0),
    }
}

/// Price of giving in to an ultimatum: 0.2% of GDP.
pub fn ultimatum_price_b(player: &NationEconomy) -> f64 {
    ((player.gdp_b * 0.002) * 10.0).round().max(1.0) / 10.0
}

/// Answer the ultimatum on the line, under the same rules as any other choice.
#[allow(clippy::too_many_arguments)]
pub fn resolve_ultimatum_choice(
    player_iso: &str,
    nexus: &mut NexusState,
    wars: &mut ActiveWars,
    diplomacy: &mut crate::diplomacy::DiplomacyState,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    government: bool,
    day: u32,
    choice_id: &str,
) -> Result<(String, NewsDraft), String> {
    if !government {
        return Err("Sei all’opposizione: decide il Governo in carica.".into());
    }
    let player = nations
        .iter_mut()
        .find(|n| n.iso_num == player_iso)
        .ok_or("Nazione giocatore assente.")?;
    if let Some(refusal) = red_phone_refusal(nexus, player, choice_id) {
        return Err(refusal);
    }
    let (cp, cash_b) = red_phone_cost(nexus, player, choice_id);
    let done = crate::initiative::answer_ultimatum(
        wars,
        &mut diplomacy.initiative,
        intel,
        player,
        choice_id,
        day,
    )?;
    let _ = cp;
    if cash_b > 0.0 {
        charge_nexus_investment(player, cash_b);
    }
    nexus.pending_call = None;
    Ok(done)
}

/// Why a Red Phone choice cannot be taken now. Emergency spending is paid from
/// the cash at hand, never on credit.
pub fn red_phone_refusal(
    nexus: &NexusState,
    player: &NationEconomy,
    choice_id: &str,
) -> Option<String> {
    let (_cp, cash_b) = red_phone_cost(nexus, player, choice_id);
    if cash_b > 0.0 && player.treasury_b < cash_b {
        return Some(format!(
            "Servono ${cash_b:.1}B in cassa (hai ${:.1}B).",
            player.treasury_b
        ));
    }
    if choice_id == "throttle_ai" && nexus.active_ai_power_gw() <= 0.0 {
        return Some("Nessun data center attivo da rallentare.".into());
    }
    None
}

/// Why the player cannot open a call now.
pub fn council_call_refusal(nexus: &NexusState, government: bool, day: u32) -> Option<String> {
    if !government {
        return Some("Sei all’opposizione: il Telefono rosso è del Governo in carica.".into());
    }
    if nexus.pending_call.is_some() {
        return Some("Una linea è già aperta.".into());
    }
    let left = council_call_days_left(nexus, day);
    (left > 0).then(|| format!("Linea disponibile tra {left} giorni."))
}

pub fn council_call_days_left(nexus: &NexusState, day: u32) -> u32 {
    nexus.last_council_call_day.map_or(0, |last| {
        (last + COUNCIL_CALL_COOLDOWN_DAYS).saturating_sub(day)
    })
}

pub fn build_chokepoint_call(
    nexus: &NexusState,
    id: ChokepointId,
    player: &NationEconomy,
    quote: &str,
) -> RedPhoneCall {
    let (escort_cp, escort_b) = red_phone_cost(nexus, player, "escort");
    let (_, stock_b) = red_phone_cost(nexus, player, "reserves");
    let is_blocked = nexus
        .chokepoints
        .iter()
        .find(|c| c.id == id)
        .is_some_and(|c| c.status == ChokepointStatus::Blockaded);
    let is_baltic = id == ChokepointId::BalticSpine;
    let is_domestic = is_domestic_chokepoint(id, &player.iso_num);
    let (escort_label, escort_text, escort_result) = if is_baltic {
        (
            "Invia Pattuglie & Mezzi Subacquei",
            "Dispiega fregate e sensori sui cavi e gasdotti sottomarini della Dorsale Baltica per proteggerli da sabotaggi.".to_string(),
            if is_blocked {
                "Ripristina/protegge l'infrastruttura"
            } else {
                "Mette in sicurezza cavi e gasdotti"
            }
            .to_string(),
        )
    } else if nexus.reopens_with_convoys(id) {
        (
            "Invia Scorta Navale Immediata",
            "Dispiega fregate nazionali con gli alleati: il blocco cade subito, poi i convogli riaprono il corridoio a tappe.".to_string(),
            format!("Riapertura completa in {CONVOY_DAYS} giorni"),
        )
    } else if is_blocked {
        (
            if is_domestic {
                "Mobilita la Marina Nazionale"
            } else {
                "Invia Scorta Navale Immediata"
            },
            if is_domestic {
                "Impiega unità nazionali per rimuovere il blocco nelle acque sotto la nostra sovranità.".to_string()
            } else {
                "Dispiega fregate nazionali con gli alleati per riaprire subito il corridoio marittimo.".to_string()
            },
            "Riapre lo stretto".to_string(),
        )
    } else {
        (
            if is_domestic {
                "Rafforza il Presidio Nazionale"
            } else {
                "Invia Pattuglia di Sicurezza"
            },
            if is_domestic {
                "Rafforza il controllo sulle acque nazionali per stabilizzare il transito ed evitare un blocco.".to_string()
            } else {
                "Schiera unità di scorta per stabilizzare la rotta e prevenire un blocco del passaggio.".to_string()
            },
            "Stabilizza lo stretto".to_string(),
        )
    };
    let diplo_preview = if is_blocked {
        "-4 CP · Fissa la riapertura, 35g prima del previsto · +5 Fiducia partner"
    } else {
        "-4 CP · Allenta la tensione, 35g prima del previsto · +5 Fiducia partner"
    };
    RedPhoneCall {
        id: format!("call_chokepoint_{:?}", id),
        kicker: if is_domestic {
            "Telefono rosso · Sovranità e rotte".into()
        } else {
            "Telefono rosso · Rotte strategiche".into()
        },
        title: format!("Crisi su {}", id.name()),
        speaker_iso: player.iso_num.clone(),
        speaker_ministry: Some(Ministry::Defense),
        quote: quote.to_string(),
        context: format!(
            "{} — {}. Senza intervento, i prezzi energetici e l'inflazione continueranno a salire.",
            id.name(),
            id.strategic_role()
        ),
        chokepoint: Some(id),
        choices: vec![
            RedPhoneChoice {
                id: "escort".into(),
                label: escort_label.into(),
                description: escort_text,
                preview: format!("-${escort_b:.1}B · -{escort_cp:.0} CP · {escort_result} · +1.5% Consenso"),
            },
            RedPhoneChoice {
                id: "reserves".into(),
                label: "Sblocca Scorte Strategiche & Sussidi".into(),
                description: "Attutisci subito l'impatto sulle bollette senza esporti militarmente nello stretto.".into(),
                preview: format!("-${stock_b:.1}B · -12 Bollette per {STOCK_RELEASE_DAYS} giorni · +2% Consenso · Lo stretto resta teso"),
            },
            RedPhoneChoice {
                id: "diplomacy".into(),
                label: "Vertice d'Emergenza con le Cancellerie".into(),
                description: "Mediazione diplomatica rapida: costo basso ma riduce solo parzialmente la durata della crisi.".into(),
                preview: diplo_preview.into(),
            },
            RedPhoneChoice {
                id: "wait_out".into(),
                label: "Attendi l'evoluzione".into(),
                description: "Nessun intervento: il Paese assorbe i rincari finché la crisi non rientra.".into(),
                preview: "Nessun costo · -1.5% Consenso · Lo stretto resta com'è".into(),
            },
        ],
    }
}

pub fn build_grid_blackout_call(player: &NationEconomy, ai_gw: f64) -> RedPhoneCall {
    let spot_b = scaled_nexus_cost_b(2.4, player.gdp_b);
    let ai_note = if ai_gw > 0.5 {
        format!(" I tuoi Data Center AI stanno assorbendo {ai_gw:.1} GW dalla rete!")
    } else {
        String::new()
    };
    RedPhoneCall {
        id: "call_grid_blackout".into(),
        kicker: "SALA CRISI · EMERGENZA RETE ELETTRICA".into(),
        title: "Rischio Blackout Regionale!".into(),
        speaker_iso: player.iso_num.clone(),
        speaker_ministry: Some(Ministry::Energy),
        quote: format!(
            "Presidente, la riserva elettrica è scesa al {:.0}%.{ai_note} Le regioni industriali segnalano cali di tensione: cosa ordina?",
            player.energy_reserve_ratio * 100.0
        ),
        context: "Un blackout prolungato paralizza fabbriche, ospedali e fa crollare la stabilità del governo.".into(),
        chokepoint: None,
        choices: vec![
            RedPhoneChoice {
                id: "spot_import".into(),
                label: "Acquisto d'Emergenza Gas & Elettricità Spot".into(),
                description: "Compra carico base sui mercati internazionali a qualunque prezzo per salvare subito la rete.".into(),
                preview: format!("-${spot_b:.1}B · +7% Riserva elettrica per {SPOT_IMPORT_DAYS} giorni"),
            },
            RedPhoneChoice {
                id: "throttle_ai".into(),
                label: "Sospendi Data Center AI & Razionamento Industriale".into(),
                description: "Metti in standby i Data Center AI e riduci i picchi industriali per proteggere le famiglie.".into(),
                preview: format!("Libera {ai_gw:.1} GW finché non li riattivi · -0.2% PIL"),
            },
            RedPhoneChoice {
                id: "coal_overdrive".into(),
                label: "Riaccendi Centrali Termiche al Massimo".into(),
                description: "Spingi gas e carbone oltre soglia per 60 giorni ignorando i limiti CO2.".into(),
                preview: format!("+6% Riserva per {COAL_OVERDRIVE_DAYS} giorni · -5 Ambientalisti · -1.5% Consenso"),
            },
        ]
        .into_iter()
        .filter(|choice| choice.id != "throttle_ai" || ai_gw > 0.0)
        .collect(),
    }
}

/// Cash raised by the "Decreto Rigore" of the Red Phone (#219).
fn fiscal_shield_cash_b(gdp_b: f64) -> f64 {
    crate::events::scale_treasury_b(1.2, gdp_b)
}

pub fn build_spread_emergency_call(player: &NationEconomy) -> RedPhoneCall {
    RedPhoneCall {
        id: "call_spread_emergency".into(),
        kicker: "Telefono rosso · Mercati e spread".into(),
        title: format!("Spread a {:.0} pb: Pressione sui Titoli di Stato", player.spread_bps),
        speaker_iso: player.iso_num.clone(),
        speaker_ministry: Some(Ministry::Economy),
        quote: "I rendimenti dei nostri titoli stanno esplodendo e gli investitori esteri chiedono un segnale immediato entro stasera.".into(),
        context: "Uno spread prolungato sopra 280 pb brucia miliardi in interessi ogni mese e apre la strada al commissariamento.".into(),
        chokepoint: None,
        choices: vec![
            RedPhoneChoice {
                id: "fiscal_shield".into(),
                label: "Decreto Rigore & Garanzia Tesoro".into(),
                description: "Taglio immediato delle spese non essenziali e impegno pubblico alla riduzione del deficit.".into(),
                preview: format!(
                    "-45 pb Spread · +{} cassa · -3.5% Consenso",
                    crate::economy::format_billions(fiscal_shield_cash_b(player.gdp_b))
                ),
            },
            {
                let in_eu = player.in_eu();
                RedPhoneChoice {
                    id: "ecb_talks".into(),
                    label: if in_eu {
                        "Linea Diretta con Bruxelles & Partner UE".into()
                    } else {
                        "Vertice con FMI & Banche Centrali Partner".into()
                    },
                    description: if in_eu {
                        "Negozia uno scudo anti-spread impegnando capitale politico e disciplina di bilancio.".into()
                    } else {
                        "Negozia una linea di stabilità con il FMI e i creditori internazionali.".into()
                    },
                    preview: if in_eu {
                        "-32 pb Spread · -8 CP · +8 Fiducia Francia/Germania".into()
                    } else {
                        "-32 pb Spread · -8 CP · +Fiducia mercati internazionali".into()
                    },
                }
            },
            RedPhoneChoice {
                id: "defy_markets".into(),
                label: "Sfida la Speculazione: Difesa della Sovranità".into(),
                description: "Respingi le richieste dei mercati rivendicando piena autonomia fiscale davanti al Paese.".into(),
                preview: "+3.5% Consenso · +20 pb Spread · -6 Fiducia mercati".into(),
            },
        ],
    }
}

/// On-demand Council / Red Phone call with a key Minister or Foreign Leader so
/// the player can proactively trigger a portrait briefing at any time.
pub fn open_council_red_phone(
    nexus: &mut NexusState,
    player: &NationEconomy,
    foreign_iso: Option<&str>,
    foreign_name: Option<&str>,
    government: bool,
    day: u32,
) -> Result<(), String> {
    if let Some(refusal) = council_call_refusal(nexus, government, day) {
        return Err(refusal);
    }
    nexus.last_council_call_day = Some(day);
    if let (Some(iso), Some(name)) = (foreign_iso, foreign_name) {
        let mem = nexus.memory_for(iso);
        let (_, pact_b) = red_phone_cost(nexus, player, "foreign_energy_pact");
        nexus.pending_call = Some(RedPhoneCall {
            id: format!("call_foreign_{iso}"),
            kicker: format!("Telefono rosso · Linea diretta con {name}"),
            title: format!("Colloquio Riservato con {name}"),
            speaker_iso: iso.to_string(),
            speaker_ministry: None,
            quote: if mem.trust >= 20.0 {
                format!("Buongiorno Presidente. Le relazioni tra {} e {name} sono solide: su cosa vuole coordinare la nostra agenda?", player.name)
            } else if mem.trust <= -15.0 {
                format!("Presidente, a {name} non abbiamo dimenticato gli attriti recenti. Se vuole ricucire il rapporto servono fatti concreti.")
            } else {
                format!("Linea sicura attiva con {name}. Siamo pronti a discutere energia, commercio o sicurezza regionale.")
            },
            context: format!(
                "Memoria diplomatica di {name}: {} (Fiducia {:+.0} · {} · Accordi onorati: {} · Tradimenti: {}).{}",
                mem.stance_label(),
                mem.trust,
                trust_effects(mem.trust),
                mem.treaties_honored,
                mem.betrayals,
                if mem.last_note.is_empty() {
                    String::new()
                } else {
                    format!(" Ultima nota: {}.", mem.last_note)
                }
            ),
            chokepoint: None,
            choices: vec![
                RedPhoneChoice {
                    id: "foreign_energy_pact".into(),
                    label: "Proponi Corridoio Energetico & AI Congiunto".into(),
                    description: "Investimento bilaterale su forniture sicure e ricerca condivisa.".into(),
                    preview: format!("-${pact_b:.1}B · -4 CP · +14 Fiducia · +3% Riserva elettrica per {FOREIGN_PACT_DAYS} giorni"),
                },
                RedPhoneChoice {
                    id: "foreign_reassure".into(),
                    label: "Garanzie Diplomatiche & Distensione".into(),
                    description: "Rassicura la cancelleria straniera sulla stabilità degli accordi vigenti.".into(),
                    preview: "-3 CP · +10 Fiducia · +6 Relazioni".into(),
                },
                RedPhoneChoice {
                    id: "foreign_pressure".into(),
                    label: "Linea Dura: Difendi gli Interessi Nazionali".into(),
                    description: "Alza i toni davanti ai media: guadagni consenso interno ma raffreddi il rapporto.".into(),
                    preview: "+2.5% Consenso interno · -12 Fiducia · -10 Relazioni".into(),
                },
            ],
        });
        return Ok(());
    }

    // Default: Urgent Domestic War-Room briefing tailored to the biggest current threat.
    let ai_gw = nexus.active_ai_power_gw();
    if let Some(cp) = nexus
        .chokepoints
        .iter()
        .find(|c| c.status != ChokepointStatus::Open)
    {
        nexus.pending_call = Some(build_chokepoint_call(
            nexus,
            cp.id,
            player,
            "La crisi sullo stretto sta pesando sull'economia nazionale. Il Consiglio di Sicurezza attende il suo ordine.",
        ));
    } else if player.energy_reserve_ratio < 0.99 {
        nexus.pending_call = Some(build_grid_blackout_call(player, ai_gw));
    } else {
        nexus.pending_call = Some(build_spread_emergency_call(player));
    }
    Ok(())
}

pub fn resolve_red_phone_choice(
    player_iso: &str,
    nexus: &mut NexusState,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    government: bool,
    day: u32,
    choice_id: &str,
) -> Result<(String, NewsDraft), String> {
    if !government {
        return Err("Sei all’opposizione: decide il Governo in carica.".into());
    }
    let player = nations
        .iter_mut()
        .find(|n| n.iso_num == player_iso)
        .ok_or("Nazione giocatore assente.")?;
    let call = nexus.pending_call.clone().ok_or("Nessuna linea aperta.")?;
    if !call.choices.iter().any(|choice| choice.id == choice_id) {
        return Err("Scelta non disponibile in questa chiamata.".into());
    }
    if let Some(refusal) = red_phone_refusal(nexus, player, choice_id) {
        return Err(refusal);
    }
    if choice_id == "escort" {
        let id = call.chokepoint.ok_or("Nessuno stretto indicato.")?;
        let done = escort_chokepoint(nexus, player, government, day, id)?;
        nexus.pending_call = None;
        return Ok(done);
    }
    nexus.pending_call = None;
    let before_approval = player.approval_pct;
    let before_cash = player.treasury_b;
    let before_spread = player.spread_bps;
    let (_cp_cost, cash_b) = red_phone_cost(nexus, player, choice_id);
    if cash_b > 0.0 {
        charge_nexus_investment(player, cash_b);
    }

    let (msg, headline, cat): (String, String, &'static str) = match choice_id {
        "reserves" => {
            player.add_energy_effect("Scorte strategiche", 0.0, -12.0, STOCK_RELEASE_DAYS);
            player.shift_approval(2.0);
            (
                format!(
                    "Scorte strategiche sbloccate: bollette -12 per {STOCK_RELEASE_DAYS} giorni."
                ),
                format!(
                    "{}: sbloccate scorte strategiche contro il caro energia",
                    player.name
                ),
                "energy",
            )
        }
        "diplomacy" => {
            if let Some(cp_id) = call.chokepoint {
                if let Some(cp) = nexus.chokepoints.iter_mut().find(|c| c.id == cp_id) {
                    // Mediation turns a frozen crisis into one with an end date.
                    cp.persistent = false;
                    cp.days_left = cp.days_left.saturating_sub(35);
                    if cp.days_left == 0 {
                        cp.status = ChokepointStatus::Open;
                    }
                }
            }
            nexus.record_leader_memory("840", 5.0, true, false, "Mediazione crisi stretti");
            nexus.record_leader_memory("250", 5.0, true, false, "Mediazione crisi stretti");
            (
                "Mediazione diplomatica avviata: tempi della crisi ridotti e fiducia alleati +5."
                    .into(),
                format!(
                    "{}: vertice d'emergenza per la sicurezza delle rotte",
                    player.name
                ),
                "diplomacy",
            )
        }
        "spot_import" => {
            player.add_energy_effect("Import spot", 0.07, 0.0, SPOT_IMPORT_DAYS);
            (
                format!("Acquisto spot completato: riserva +7% per {SPOT_IMPORT_DAYS} giorni."),
                format!(
                    "{}: acquisto straordinario di gas ed elettricità evita il blackout",
                    player.name
                ),
                "energy",
            )
        }
        "throttle_ai" => {
            for dc in &mut nexus.ai_datacenters {
                if dc.build_days_left == 0 {
                    dc.active = false;
                }
            }
            player.gdp_growth_pct = (player.gdp_growth_pct - 0.2).max(-9.5);
            (
                "Data Center AI in standby: il loro consumo torna alla rete finché non li riattivi.".into(),
                format!(
                    "{}: Data Center AI in standby d'emergenza per salvare la rete",
                    player.name
                ),
                "ai",
            )
        }
        "coal_overdrive" => {
            player.add_energy_effect(
                "Centrali termiche al massimo",
                0.06,
                0.0,
                COAL_OVERDRIVE_DAYS,
            );
            nudge_social_group(player, "environmentalists", -5.0);
            player.shift_approval(-1.5);
            (
                format!("Centrali termiche al massimo: riserva +6% per {COAL_OVERDRIVE_DAYS} giorni, proteste ambientaliste."),
                format!(
                    "{}: centrali termiche riattivate a pieno regime per emergenza",
                    player.name
                ),
                "energy",
            )
        }
        "fiscal_shield" => {
            player.spread_bps = (player.spread_bps - 45.0).max(25.0);
            nexus.shift_red_phone_spread(-45.0);
            let cash_b = fiscal_shield_cash_b(player.gdp_b);
            player.move_treasury(cash_b);
            player.shift_approval(-3.5);
            (
                format!(
                    "Decreto Rigore varato: Spread -45 pb, cassa +{}, consenso -3.5%.",
                    crate::economy::format_billions(cash_b)
                ),
                format!(
                    "{}: decreto rigore calma i mercati, spread in netto calo",
                    player.name
                ),
                "economy",
            )
        }
        "ecb_talks" => {
            player.spread_bps = (player.spread_bps - 32.0).max(25.0);
            nexus.shift_red_phone_spread(-32.0);
            if player.in_eu() {
                nexus.record_leader_memory("250", 8.0, true, false, "Accordo stabilità UE");
                nexus.record_leader_memory("276", 8.0, true, false, "Accordo stabilità UE");
                (
                    "Intesa europea raggiunta: Spread -32 pb (-8 CP), fiducia UE rafforzata."
                        .into(),
                    format!(
                        "{}: linea diretta con i partner europei frena lo spread",
                        player.name
                    ),
                    "economy",
                )
            } else {
                (
                    "Accordo di stabilità con FMI e creditori internazionali: Spread -32 pb (-8 CP)."
                        .into(),
                    format!(
                        "{}: intesa con il FMI frena la pressione sullo spread",
                        player.name
                    ),
                    "economy",
                )
            }
        }
        "defy_markets" => {
            player.shift_approval(3.5);
            player.spread_bps = (player.spread_bps + 20.0).min(650.0);
            nexus.shift_red_phone_spread(20.0);
            (
                "Linea sovranista: consenso +3.5%, ma lo Spread sale di +20 pb.".into(),
                format!(
                    "{}: il governo sfida i mercati rivendicando autonomia fiscale",
                    player.name
                ),
                "politics",
            )
        }
        "foreign_energy_pact" => {
            player.add_energy_effect("Patto energetico estero", 0.03, 0.0, FOREIGN_PACT_DAYS);
            intel.shift_relation(player_iso, &call.speaker_iso, 6.0);
            nexus.record_leader_memory(
                &call.speaker_iso,
                14.0,
                true,
                false,
                "Corridoio energia & AI concordato",
            );
            (
                format!("Intesa energetica e AI firmata al Telefono Rosso (+14 fiducia, +3% riserva per {FOREIGN_PACT_DAYS} giorni)."),
                format!(
                    "{}: patto energetico e AI siglato sulla linea diretta",
                    player.name
                ),
                "diplomacy",
            )
        }
        "foreign_reassure" => {
            intel.shift_relation(player_iso, &call.speaker_iso, 6.0);
            nexus.record_leader_memory(
                &call.speaker_iso,
                10.0,
                true,
                false,
                "Garanzie diplomatiche mantenute",
            );
            (
                "Colloquio distensivo riuscito (+10 fiducia, +6 relazioni).".into(),
                format!(
                    "{}: distensione bilaterale dopo colloquio sul Telefono Rosso",
                    player.name
                ),
                "diplomacy",
            )
        }
        "wait_out" => {
            player.shift_approval(-1.5);
            (
                "Nessun intervento: la crisi segue il suo corso (-1.5% consenso).".into(),
                format!(
                    "{}: il governo attende l'evoluzione della crisi",
                    player.name
                ),
                "politics",
            )
        }
        _ => {
            player.shift_approval(2.5);
            intel.shift_relation(player_iso, &call.speaker_iso, -10.0);
            nexus.record_leader_memory(
                &call.speaker_iso,
                -12.0,
                false,
                false,
                "Toni duri al Telefono Rosso",
            );
            (
                "Linea dura rivendicata (+2.5% consenso interno, -12 fiducia, -10 relazioni)."
                    .into(),
                format!(
                    "{}: scontro diplomatico sulla linea diretta tra governi",
                    player.name
                ),
                "diplomacy",
            )
        }
    };

    nexus.sync_player_factors(player);
    // Record shared emergency cooldown & note so crisis alerts never double-fire (#205).
    if call.id == "call_grid_blackout" {
        nexus.last_energy_decision_day = day;
        nexus.last_energy_decision_note = msg.clone();
    } else if call.id == "call_spread_emergency" {
        nexus.last_spread_decision_day = day;
        nexus.last_spread_decision_note = msg.clone();
    }
    player.record_major_event(
        day,
        "red_phone",
        format!("Telefono rosso: {headline}"),
        player.approval_pct - before_approval,
        player.treasury_b - before_cash,
        0.0,
        player.spread_bps - before_spread,
    );

    Ok((
        msg.clone(),
        make_news(day, cat, "info", player_iso, headline, msg),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::economy_for;
    use crate::sim::harness::Run;

    #[test]
    fn doctrine_tree_enforces_exclusive_path_and_tier_order() {
        let mut nexus = NexusState::default();
        let mut italy = economy_for("380").expect("italy");
        italy.treasury_b = 40.0;

        // Cannot skip directly to Tier 2.
        assert!(unlock_doctrine(&mut nexus, &mut italy, true, 1, "nuc_t2").is_err());
        // Unlock Tier 1 of Nuclear Renaissance.
        unlock_doctrine(&mut nexus, &mut italy, true, 1, "nuc_t1").expect("t1");
        assert_eq!(
            nexus.active_doctrine,
            Some(DoctrinePath::NuclearRenaissance)
        );
        // Exclusive lock blocks switching to another path.
        assert!(unlock_doctrine(&mut nexus, &mut italy, true, 2, "ai_t1").is_err());
        // Tier 2 -> Tier 3 succeed in order.
        unlock_doctrine(&mut nexus, &mut italy, true, 3, "nuc_t2").expect("t2");
        unlock_doctrine(&mut nexus, &mut italy, true, 4, "nuc_t3").expect("t3");
        let mods = nexus.doctrine_modifiers();
        assert!(mods.energy_reserve_bonus >= 0.13);
        assert!(mods.lasting.growth >= 0.44);
    }

    #[test]
    fn nexus_never_erases_a_deficit_nor_breaks_the_oil_range() {
        let mut nations = vec![economy_for("380").expect("italy")];
        let mut market = GlobalMarket::default();
        let (mut nexus, _) = initialize_for_scenario(
            ScenarioId::EnergyCrisis2026,
            &mut nations,
            &mut market,
            "380",
        );
        assert!(market.oil_shock <= OIL_SHOCK_MAX);
        nations[0].treasury_b = -60.0;
        tick_nexus_daily(
            "380",
            &mut nexus,
            &mut nations,
            &mut market,
            &ActiveWars::default(),
            30,
            true,
            true,
        );
        assert_eq!(nations[0].treasury_b, -60.0);
        assert!(market.oil_shock <= OIL_SHOCK_MAX);

        let groups_before = nations[0].approval_pct;
        assert!(nexus.pending_call.is_some());
        let mut intel = IntelState::default();
        // An empty treasury pays for nothing: the choice is refused and the line stays open.
        assert!(resolve_red_phone_choice(
            "380",
            &mut nexus,
            &mut nations,
            &mut intel,
            true,
            30,
            "reserves"
        )
        .is_err());
        assert!(nexus.pending_call.is_some());
        assert_eq!(nations[0].treasury_b, -60.0);
        resolve_red_phone_choice(
            "380",
            &mut nexus,
            &mut nations,
            &mut intel,
            true,
            30,
            "wait_out",
        )
        .expect("a free choice is always there");
        assert_eq!(nations[0].treasury_b, -60.0);
        assert!(nations[0].approval_pct < groups_before);
        // The gain lives in the social groups, so the next recompute keeps it.
        let after = nations[0].approval_pct;
        nations[0].shift_approval(0.0);
        assert_eq!(nations[0].approval_pct, after);
    }

    #[test]
    fn ai_datacenter_builds_draws_real_gw_and_toggles() {
        let shapes = crate::countries::load_countries().expect("countries");
        let land = CountryLandIndex::from_shapes(&shapes);
        let mut nexus = NexusState::default();
        let mut italy = economy_for("380").expect("italy");
        italy.treasury_b = 30.0;

        // Offshore site rejected.
        assert!(build_ai_datacenter(
            &mut nexus,
            &mut italy,
            true,
            0,
            "Tirreno".into(),
            40.2,
            11.2,
            Some(&land),
        )
        .is_err());

        // Land site in Lombardia succeeds.
        build_ai_datacenter(
            &mut nexus,
            &mut italy,
            true,
            0,
            "Lombardia".into(),
            45.6,
            9.7,
            Some(&land),
        )
        .expect("build ai dc");
        assert_eq!(nexus.building_ai_count(), 1);
        assert_eq!(nexus.active_ai_power_gw(), 0.0);

        // Advance construction to completion.
        let mut nations = vec![italy];
        let mut market = GlobalMarket::default();
        let wars = ActiveWars::default();
        for d in 1..=AI_DATACENTER_BUILD_DAYS {
            tick_nexus_daily(
                "380",
                &mut nexus,
                &mut nations,
                &mut market,
                &wars,
                d,
                false,
                true,
            );
        }
        assert_eq!(nexus.active_ai_count(), 1);
        assert!((nexus.active_ai_power_gw() - AI_DATACENTER_POWER_GW).abs() < 1e-6);

        // Toggling standby frees GW immediately.
        toggle_ai_datacenter(&mut nexus, true, 0).expect("toggle");
        assert_eq!(nexus.active_ai_power_gw(), 0.0);
    }

    #[test]
    fn scenarios_initialize_chokepoints_and_track_progress() {
        let mut nations = vec![economy_for("380").expect("italy")];
        let mut market = GlobalMarket::default();
        let (mut nexus, drafts) = initialize_for_scenario(
            ScenarioId::EnergyCrisis2026,
            &mut nations,
            &mut market,
            "380",
        );
        assert!(!drafts.is_empty());
        assert!(nexus.pending_call.is_some());
        assert_eq!(nexus.active_chokepoint_alerts(), 2);

        let before = evaluate_scenario_progress(&nexus, &CouncilState::default(), &nations[0], 0);
        assert!(!before.completed);

        // Escorting Hormuz and Suez clears alerts.
        nations[0].treasury_b = 50.0;
        nations[0].military_strength = 70.0;
        escort_chokepoint(&mut nexus, &mut nations[0], true, 1, ChokepointId::Hormuz)
            .expect("hormuz");
        escort_chokepoint(&mut nexus, &mut nations[0], true, 2, ChokepointId::Suez).expect("suez");
        nations[0].energy_reserve_ratio = 1.06;
        let after = evaluate_scenario_progress(&nexus, &CouncilState::default(), &nations[0], 2);
        assert!(after.completed);
    }

    #[test]
    fn red_phone_choice_updates_leader_memory_and_clears_call() {
        let mut nexus = NexusState::default();
        let mut nations = vec![economy_for("380").expect("italy")];
        nations[0].treasury_b = 20.0;
        open_council_red_phone(
            &mut nexus,
            &nations[0],
            Some("250"),
            Some("Francia"),
            true,
            10,
        )
        .expect("line open");
        let mut intel = IntelState::default();
        assert!(nexus.pending_call.is_some());

        let (msg, _) = resolve_red_phone_choice(
            "380",
            &mut nexus,
            &mut nations,
            &mut intel,
            true,
            10,
            "foreign_energy_pact",
        )
        .expect("resolved");
        assert!(msg.contains("Intesa energetica"));
        assert!(nexus.pending_call.is_none());
        assert!(nexus.memory_for("250").trust >= 14.0);
        assert_eq!(nexus.memory_for("250").treaties_honored, 1);
    }

    #[test]
    fn tactical_war_op_damages_enemy_grid_and_records_memory() {
        let mut nexus = NexusState::default();
        let mut nations = vec![
            economy_for("380").expect("italy"),
            economy_for("643").expect("russia"),
        ];
        nations[0].treasury_b = 30.0;
        let before_reserve = nations[1].energy_reserve_ratio;
        let mut wars = ActiveWars::default();
        wars.fronts.push(crate::war::WarFront {
            attacker: "380".into(),
            defender: "643".into(),
            start_day: 1,
            phase: crate::war::WarPhase::Fighting,
            intensity: 0.6,
            attacker_progress: 0.0,
            attacker_commit: crate::war::ForceCommit {
                land: 40.0,
                air: 40.0,
                sea: 20.0,
            },
            defender_commit: crate::war::ForceCommit {
                land: 40.0,
                air: 40.0,
                sea: 20.0,
            },
            attacker_directive: crate::war::CampaignDirective::default(),
            defender_directive: crate::war::CampaignDirective::default(),
            attacker_priority: crate::war::ReinforcementPriority::default(),
            defender_priority: crate::war::ReinforcementPriority::default(),
            capitulated: false,
            winner: String::new(),
            loser: String::new(),
            allies: Vec::new(),
            capitulated_day: None,
            log: Default::default(),
        });
        execute_tactical_war_op(
            "380",
            &mut nexus,
            &mut nations,
            &mut wars,
            10,
            "643",
            TacticalWarOp::CyberGridAttack,
            true,
        )
        .expect("cyber op");
        assert!(nations[1].energy_reserve_ratio < before_reserve);
        assert!(nexus.memory_for("643").trust < 0.0);
        // Cooldown prevents spamming on day 12.
        assert!(execute_tactical_war_op(
            "380",
            &mut nexus,
            &mut nations,
            &mut wars,
            12,
            "643",
            TacticalWarOp::DronePlantStrike,
            true,
        )
        .is_err());
    }

    #[test]
    fn ai_datacenters_and_nexus_factors_persist_daily_and_drop_on_standby() {
        use crate::campaign::CampaignState;
        use crate::diplomacy::DiplomacyState;
        use crate::economy::{advance_world, ClimateState};
        use crate::events::EventState;
        use crate::game::GameClock;
        use crate::intel::IntelState;

        let step_pair = |nexus: &mut NexusState,
                         nations: &mut Vec<NationEconomy>,
                         clock: &mut GameClock,
                         market: &mut GlobalMarket,
                         climate: &mut ClimateState,
                         wars: &mut ActiveWars,
                         intel: &mut IntelState,
                         diplomacy: &mut DiplomacyState,
                         campaign: &mut CampaignState,
                         events: &mut EventState| {
            let mut roll = || 0.5;
            advance_world(
                "380", clock, market, climate, wars, nations, intel, diplomacy, campaign, events,
                &mut roll,
            );
            tick_nexus_daily(
                "380",
                nexus,
                nations,
                market,
                wars,
                clock.day,
                clock.is_month_end(),
                true,
            );
        };

        let run_baseline = |with_ai: bool| {
            let mut nations = vec![economy_for("380").expect("italy")];
            let mut nexus = NexusState::default();
            if with_ai {
                for i in 0..3 {
                    nexus.ai_datacenters.push(AiDataCenter {
                        region: format!("Regione {i}"),
                        lat: 44.0 + i as f32 * 0.5,
                        lon: 11.0,
                        power_gw: AI_DATACENTER_POWER_GW,
                        build_days_left: 0,
                        active: true,
                    });
                }
            }
            let mut clock = GameClock::default();
            let mut market = GlobalMarket::default();
            let mut climate = ClimateState::default();
            let mut wars = ActiveWars::default();
            let mut intel = IntelState::default();
            let mut diplomacy = DiplomacyState::default();
            let mut campaign = CampaignState::default();
            let mut events = EventState::default();

            let mut samples = Vec::new();
            for _ in 0..33 {
                step_pair(
                    &mut nexus,
                    &mut nations,
                    &mut clock,
                    &mut market,
                    &mut climate,
                    &mut wars,
                    &mut intel,
                    &mut diplomacy,
                    &mut campaign,
                    &mut events,
                );
                if matches!(clock.day, 2 | 15 | 30 | 31 | 32) {
                    samples.push((
                        clock.day,
                        nations[0].energy_demand_gw(),
                        nations[0].energy_reserve_ratio,
                        nations[0].electricity_price_idx,
                    ));
                }
            }
            (
                samples, nexus, nations, clock, market, climate, wars, intel, diplomacy, campaign,
                events,
            )
        };

        let (base_samples, ..) = run_baseline(false);
        let (
            ai_samples,
            mut nexus,
            mut nations,
            mut clock,
            mut market,
            mut climate,
            mut wars,
            mut intel,
            mut diplomacy,
            mut campaign,
            mut events,
        ) = run_baseline(true);

        // Across the ENTIRE month (including day 31 right after month end!)
        // 3 active AI data centers (4.2 GW) MUST increase demand and lower reserve!
        for (base, ai) in base_samples.iter().zip(ai_samples.iter()) {
            assert_eq!(base.0, ai.0);
            assert!(
                ai.1 > base.1 + 3.5,
                "day {}: AI demand ({}) must include ~4.2 GW above base ({})",
                ai.0,
                ai.1,
                base.1
            );
            assert!(
                ai.2 < base.2 - 0.03,
                "day {}: AI reserve ({}) must stay lower than base ({})",
                ai.0,
                ai.2,
                base.2
            );
            assert!(
                ai.3 >= base.3,
                "day {}: AI electricity price ({}) must not be lower than base ({})",
                ai.0,
                ai.3,
                base.3
            );
        }

        // Switching all 3 data centers to standby frees the 4.2 GW and restores reserve!
        for i in 0..3 {
            toggle_ai_datacenter(&mut nexus, true, i).expect("toggle standby");
        }
        assert_eq!(nexus.active_ai_power_gw(), 0.0);
        let loaded_demand = nations[0].energy_demand_gw();
        let loaded_reserve = nations[0].energy_reserve_ratio;
        for _ in 0..2 {
            step_pair(
                &mut nexus,
                &mut nations,
                &mut clock,
                &mut market,
                &mut climate,
                &mut wars,
                &mut intel,
                &mut diplomacy,
                &mut campaign,
                &mut events,
            );
        }
        assert!(
            nations[0].energy_demand_gw() < loaded_demand - 3.5,
            "standby must drop demand by ~4.2 GW: {} -> {}",
            loaded_demand,
            nations[0].energy_demand_gw()
        );
        assert!(
            nations[0].energy_reserve_ratio > loaded_reserve + 0.03,
            "standby must restore reserve ratio: {} -> {}",
            loaded_reserve,
            nations[0].energy_reserve_ratio
        );
    }

    #[test]
    fn issue84_negative_treasury_survives_month_end_nexus_tick() {
        let mut nations = vec![economy_for("380").expect("italy")];
        nations[0].treasury_b = -42.5;
        let mut nexus = NexusState::default();
        let mut market = GlobalMarket::default();
        let wars = ActiveWars::default();
        tick_nexus_daily(
            "380",
            &mut nexus,
            &mut nations,
            &mut market,
            &wars,
            30,
            true,
            true,
        );
        assert!(
            nations[0].treasury_b < -40.0,
            "negative treasury must remain negative after month-end nexus tick, got {}",
            nations[0].treasury_b
        );
    }

    #[test]
    fn issue85_every_scenario_persists_through_day_1_day_30_and_save_roundtrip() {
        use crate::campaign::CampaignState;
        use crate::diplomacy::DiplomacyState;
        use crate::economy::{advance_world, ClimateState};
        use crate::events::EventState;
        use crate::game::GameClock;
        use crate::intel::IntelState;

        let baseline_it = economy_for("380").expect("italy");
        let base_reserve = baseline_it.energy_reserve_ratio;
        let base_spread = baseline_it.spread_bps;

        for scenario in ScenarioId::ALL {
            let mut nations = vec![economy_for("380").expect("italy")];
            let mut market = GlobalMarket::default();
            let (mut nexus, _) =
                initialize_for_scenario(scenario, &mut nations, &mut market, "380");

            // Verify JSON save/load roundtrip preserves all scenario shock fields!
            let nation_json = serde_json::to_string(&nations[0]).expect("serialize nation");
            nations[0] = serde_json::from_str(&nation_json).expect("deserialize nation");
            let market_json = serde_json::to_string(&market).expect("serialize market");
            market = serde_json::from_str(&market_json).expect("deserialize market");

            let mut clock = GameClock::default();
            let mut climate = ClimateState::default();
            let mut wars = ActiveWars::default();
            let mut intel = IntelState::default();
            let mut diplomacy = DiplomacyState::default();
            let mut campaign = CampaignState::default();
            let mut events = EventState::default();
            let mut roll = || 0.5;

            for target_day in [1u32, 30u32] {
                while clock.day < target_day {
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
                    tick_nexus_daily(
                        "380",
                        &mut nexus,
                        &mut nations,
                        &mut market,
                        &wars,
                        clock.day,
                        clock.is_month_end(),
                        true,
                    );
                }
                let prog = evaluate_scenario_progress(
                    &nexus,
                    &CouncilState::default(),
                    &nations[0],
                    clock.day,
                );
                if target_day == 1 {
                    assert!(
                        !prog.completed,
                        "scenario {scenario:?} must not auto-complete on Day 1 without player actions"
                    );
                }
                match scenario {
                    ScenarioId::EnergyCrisis2026 => {
                        assert!(
                            market.oil_shock >= 3.4,
                            "EnergyCrisis day {target_day}: oil_shock dropped to {}",
                            market.oil_shock
                        );
                        assert!(
                            nations[0].energy_reserve_ratio < base_reserve - 0.04,
                            "EnergyCrisis day {target_day}: reserve ({}) must stay depressed below {base_reserve}",
                            nations[0].energy_reserve_ratio
                        );
                        assert_eq!(nexus.active_chokepoint_alerts(), 2);
                    }
                    ScenarioId::DebtRescue => {
                        assert!(
                            nations[0].spread_bps > base_spread + 60.0,
                            "DebtRescue day {target_day}: spread ({}) vanished back toward {base_spread}",
                            nations[0].spread_bps
                        );
                        assert!(
                            nations[0].spread_bps > 135.0,
                            "DebtRescue day {target_day}: spread goal must NOT auto-complete ({})",
                            nations[0].spread_bps
                        );
                    }
                    ScenarioId::GlobalStorm => {
                        assert!(
                            market.oil_shock >= 3.1,
                            "GlobalStorm day {target_day}: oil_shock dropped to {}",
                            market.oil_shock
                        );
                        assert!(nexus.active_chokepoint_alerts() >= 2);
                    }
                    ScenarioId::AiSovereigntyRace => {
                        assert!(nexus.ai_compute_index >= 26.0);
                    }
                    ScenarioId::Sandbox2026 => {
                        assert!(nexus.active_chokepoint_alerts() >= 1);
                    }
                }
            }
        }
    }

    /// Two copies of the same game, equal in cash and CP, one without `node_id`.
    fn doctrine_twins(iso: &str, node: &DoctrineNode) -> (Run, Run) {
        let level = |top: u8| {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 5);
            for step in DOCTRINE_NODES
                .iter()
                .filter(|n| n.path == node.path && n.tier <= top)
            {
                let player = run
                    .nations
                    .iter_mut()
                    .find(|n| n.iso_num == iso)
                    .expect("nation");
                player.treasury_b = 500.0;
                unlock_doctrine(&mut run.nexus, player, true, 0, step.id).expect("unlock");
            }
            run
        };
        let mut twins = (level(node.tier - 1), level(node.tier));
        for run in [&mut twins.0, &mut twins.1] {
            equalise(run);
            // Nervous markets: a spread already at its floor would hide the discount.
            for nation in run.nations.iter_mut().filter(|n| n.iso_num == iso) {
                nation.default_spread_bps = 300.0;
            }
            run.advance(180);
        }
        twins
    }

    fn equalise(run: &mut Run) {
        let iso = run.iso.clone();
        for nation in run.nations.iter_mut().filter(|n| n.iso_num == iso) {
            nation.treasury_b = 100.0;
        }
    }

    /// Price surcharge of a blockaded strait, without the doctrine's own discount.
    fn blockade_surcharge(run: &Run) -> f64 {
        let mut nexus = run.nexus.clone();
        let mut player = run.player().clone();
        for id in ChokepointId::ALL {
            nexus.set_chokepoint(id, ChokepointStatus::Blockaded, 30, "test");
        }
        nexus.sync_player_factors(&mut player);
        player.nexus_elec_price_surcharge - nexus.doctrine_modifiers().electricity_price_delta
    }

    /// Cyber attack on Russia: `(CP spent, billions spent, stability lost by the target)`.
    fn cyber_attack(run: &Run) -> (f64, f64, f64) {
        let mut nations = run.nations.clone();
        let mut nexus = run.nexus.clone();
        let mut wars = run.wars.clone();
        let day = run.clock.day;
        crate::foreign::open_front(
            &run.iso,
            &run.iso,
            "643",
            &mut nations,
            &mut wars,
            &mut run.intel.clone(),
            &mut run.diplomacy.clone(),
            day,
        );
        let at = |nations: &[NationEconomy], iso: &str| {
            let nation = nations.iter().find(|n| n.iso_num == iso).expect("nation");
            (nation.treasury_b, nation.stability_pct)
        };
        for nation in nations.iter_mut() {
            nation.treasury_b = 500.0;
            nation.stability_pct = 70.0;
        }
        // Same computing capacity in both games: only the doctrine differs.
        nexus.ai_compute_index = 50.0;
        execute_tactical_war_op(
            &run.iso,
            &mut nexus,
            &mut nations,
            &mut wars,
            day,
            "643",
            TacticalWarOp::CyberGridAttack,
            true,
        )
        .expect("cyber attack");
        let (cash, _) = at(&nations, &run.iso);
        (0.0, 500.0 - cash, 70.0 - at(&nations, "643").1)
    }

    /// What an entry of `effects_summary` announces and what the game measures.
    fn measure_entry(entry: &str, without: &Run, with: &Run) -> (f64, f64) {
        use crate::economy::SocialGroupId::{Greens, MiddleClass, Workers};
        let number_end = entry
            .find(|c: char| !(c.is_ascii_digit() || "+-.$".contains(c)))
            .expect("number");
        let announced: f64 = entry[..number_end].replace('$', "").parse().expect("value");
        let label = entry[number_end..].trim_start_matches(['%', ' ']);
        let (a, b) = (without.player(), with.player());
        let group = |id| {
            let of = |n: &NationEconomy| {
                n.social_groups
                    .iter()
                    .find(|g| g.id == id)
                    .expect("group")
                    .approval
            };
            of(b) - of(a)
        };
        let change = |x: f64, y: f64| (y / x - 1.0) * 100.0;
        // A month later, from the same cash.
        let next_month = || {
            let gain = |run: &Run| {
                let mut run2 = Run::new(&run.iso, ScenarioId::Sandbox2026, 5);
                run2.clone_world(run);
                equalise(&mut run2);
                run2.advance(31);
                (0.0, run2.player().treasury_b)
            };
            let (x, y) = (gain(without), gain(with));
            (y.0 - x.0, y.1 - x.1)
        };
        let measured = match label {
            "Riserva elettrica" => (b.energy_reserve_ratio - a.energy_reserve_ratio) * 100.0,
            "Indice bollette" => b.electricity_price_idx - a.electricity_price_idx,
            "Ambientalisti" => group(Greens),
            "Lavoratori" => group(Workers),
            "Ceto Medio" => group(MiddleClass),
            "effetti blocchi sugli stretti" => {
                change(blockade_surcharge(without), blockade_surcharge(with))
            }
            "Stabilità" => b.stability_pct - a.stability_pct,
            "Forza Militare" => b.military_strength - a.military_strength,
            "Crescita PIL" => b.gdp_growth_pct - a.gdp_growth_pct,
            "Inflazione" => b.inflation_pct - a.inflation_pct,
            "pb Spread" => b.spread_bps - a.spread_bps,
            "costo Data Center AI" => change(
                ai_datacenter_cost_b(&without.nexus, a.gdp_b),
                ai_datacenter_cost_b(&with.nexus, a.gdp_b),
            ),
            "Indice AI" => with.nexus.ai_compute_index - without.nexus.ai_compute_index,
            "punti Ricerca/mese" => change(
                a.research.iter().sum::<f64>(),
                b.research.iter().sum::<f64>(),
            ),
            "costo Scorta Stretti" => change(
                escort_cost(&without.nexus, a).1,
                escort_cost(&with.nexus, b).1,
            ),
            "costo Cyber/Raid" => change(cyber_attack(without).1, cyber_attack(with).1),
            "potenza Cyber/Raid" => change(cyber_attack(without).2, cyber_attack(with).2),
            "CP/mese" => next_month().0,
            "B/mese export" | "B/mese commercio" | "B/mese efficienza" | "B/mese dividendi" => {
                next_month().1
            }
            other => panic!("nobody measures \"{other}\": add it here"),
        };
        (announced, measured)
    }

    #[test]
    fn issue142_every_announced_effect_is_still_there_after_180_days() {
        let mut wrong = Vec::new();
        for node in &DOCTRINE_NODES {
            let (without, with) = doctrine_twins("642", node);
            for entry in node.effects_summary.split(" · ") {
                let (announced, measured) = measure_entry(entry, &without, &with);
                let line = format!("{} {entry}: {measured:.2}", node.id);
                println!("{line}");
                if measured / announced < 0.7 {
                    wrong.push(line);
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    fn ai_race_with_three_centers() -> Run {
        let mut run = Run::new("840", ScenarioId::AiSovereigntyRace, 5);
        for region in ["A", "B", "C"] {
            run.nexus.ai_datacenters.push(AiDataCenter {
                region: region.into(),
                lat: 40.0,
                lon: -100.0,
                power_gw: AI_DATACENTER_POWER_GW,
                build_days_left: 1,
                active: true,
            });
        }
        run.advance(1);
        run
    }

    #[test]
    fn issue150_standby_undoes_the_ai_scenario_and_the_index_falls_slowly() {
        let mut run = ai_race_with_three_centers();
        let done = |run: &Run| {
            evaluate_scenario_progress(
                &run.nexus,
                &run.mandate.council,
                run.player(),
                run.clock.day,
            )
            .completed
        };
        assert!(
            done(&run),
            "three centers on: {}",
            run.nexus.ai_compute_index
        );
        let mut kept_on = Run::new("840", ScenarioId::AiSovereigntyRace, 5);
        kept_on.clone_world(&run);

        for index in 0..3 {
            toggle_ai_datacenter(&mut run.nexus, true, index).expect("standby");
        }
        assert!(!done(&run), "standby counts no center");

        let mut last = run.nexus.ai_compute_index;
        let start = last;
        for _ in 0..6 {
            run.advance(31);
            let now = run.nexus.ai_compute_index;
            assert!(now < last, "the index falls every month: {last} -> {now}");
            assert!(last - now <= 2.0 * AI_INDEX_STEP_PER_MONTH + 1e-9);
            last = now;
        }
        assert!(start - last < 20.0, "no sudden drop: {start} -> {last}");
        assert!(!done(&run));

        kept_on.advance(186);
        assert!(kept_on.nexus.ai_compute_index >= start);
        run.advance(3600);
        assert!((run.nexus.ai_compute_index - run.nexus.ai_index_target()).abs() < 1e-6);
    }

    #[test]
    fn issue150_only_the_government_switches_data_centers() {
        let mut run = ai_race_with_three_centers();
        assert!(toggle_ai_datacenter(&mut run.nexus, false, 0).is_err());
        assert_eq!(run.nexus.active_ai_count(), 3);
        toggle_ai_datacenter(&mut run.nexus, true, 0).expect("standby");
        assert_eq!(run.nexus.active_ai_count(), 2);
        assert!(toggle_ai_datacenter(&mut run.nexus, false, 0).is_err());
        assert_eq!(run.nexus.active_ai_count(), 2);
    }

    #[test]
    fn old_save_without_doctrine_effects_gets_them_from_the_adopted_doctrines() {
        let node = doctrine_node("mil_t1").expect("node");
        let (_, mut run) = doctrine_twins("380", node);
        let mut nexus = serde_json::to_value(&run.nexus).expect("nexus");
        nexus
            .as_object_mut()
            .expect("object")
            .remove("ai_base_index")
            .expect("base index");
        run.nexus = serde_json::from_value(nexus).expect("old nexus");
        for nation in &mut run.nations {
            let mut value = serde_json::to_value(&*nation).expect("nation");
            value
                .as_object_mut()
                .expect("object")
                .remove("doctrine")
                .expect("doctrine");
            *nation = serde_json::from_value(value).expect("old nation");
        }
        assert_eq!(run.player().doctrine, DoctrineEffects::default());
        run.advance(1);
        assert_eq!(run.player().doctrine.military, 6.0);
        assert_eq!(run.nexus.ai_base_index, 0.0);
    }

    #[test]
    fn trust_bounds_the_relations_month_after_month() {
        let mut nexus = NexusState::default();
        let mut intel = IntelState::default();
        intel.set_relation_pair("380", "250", 70.0);
        align_relations_with_trust("380", &nexus, &mut intel);
        assert_eq!(intel.relation("380", "250"), 70.0);
        // The example of issue #145: a leader at -100 does not stay a friend.
        nexus.record_leader_memory("250", -100.0, false, false, "");
        align_relations_with_trust("380", &nexus, &mut intel);
        assert_eq!(intel.relation("380", "250"), 60.0);
        for _ in 0..12 {
            align_relations_with_trust("380", &nexus, &mut intel);
        }
        assert_eq!(intel.relation("380", "250"), -20.0);
        // Trust works the other way as well.
        intel.set_relation_pair("380", "250", -60.0);
        nexus.record_leader_memory("250", 200.0, true, false, "");
        for _ in 0..12 {
            align_relations_with_trust("380", &nexus, &mut intel);
        }
        assert_eq!(intel.relation("380", "250"), 20.0);
        assert_eq!(
            trust_effects(-50.0),
            "Trattati -13 punti · svolta nei vertici -8 · rischio di crisi +25%"
        );
    }

    #[test]
    fn issue191_spread_call_adapts_for_eu_and_non_eu_nations() {
        let it = economy_for("380").expect("Italy");
        let eg = economy_for("818").expect("Egypt");
        let it_call = build_spread_emergency_call(&it);
        let eg_call = build_spread_emergency_call(&eg);
        assert!(it_call
            .choices
            .iter()
            .any(|c| c.label.contains("Bruxelles")));
        assert!(!eg_call
            .choices
            .iter()
            .any(|c| c.label.contains("Bruxelles") || c.label.contains("UE")));
        assert!(eg_call.choices.iter().any(|c| c.label.contains("FMI")));
    }

    #[test]
    fn issue190_chokepoint_wording_and_domestic_ownership() {
        let mut nexus = NexusState::default();
        let eg = economy_for("818").expect("Egypt");
        nexus.set_chokepoint(ChokepointId::Suez, ChokepointStatus::Tension, 60, "test");
        let call_tense = build_chokepoint_call(&nexus, ChokepointId::Suez, &eg, "test");
        assert!(call_tense.kicker.contains("Sovranità"));
        assert!(!call_tense
            .choices
            .iter()
            .any(|c| c.description.to_lowercase().contains("riaprire")));

        nexus.set_chokepoint(ChokepointId::Suez, ChokepointStatus::Blockaded, 60, "test");
        let call_blocked = build_chokepoint_call(&nexus, ChokepointId::Suez, &eg, "test");
        assert!(call_blocked
            .choices
            .iter()
            .any(|c| c.preview.contains("Riapre")));
        assert!(is_domestic_chokepoint(ChokepointId::Suez, "818"));
        assert!(!is_domestic_chokepoint(ChokepointId::Suez, "380"));
    }
}
