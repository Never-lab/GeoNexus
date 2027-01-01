use std::sync::OnceLock;

use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    countries::{CountryLandIndex, Nation},
    diplomacy::{self, DiplomacyState, Treaty, TreatyKind},
    game::GameClock,
    intel::{self, IntelState},
    war::{
        advance_wars, recover_forces, ActiveWars, CampaignDirective, DefensePosture,
        DefensePriority, Forces, OccupationKind, ReinforcementPriority, WarPhase,
    },
};

mod hubs;
mod report;
mod sectors;
mod welfare;

pub(crate) use hubs::partner_name;
pub use hubs::{build_player_hub, hub_site_problem, port_site_near, Hub, HubKind};
use report::GroupContext;
pub use report::{expected_effects, MetricReport, MonthTerms};
pub(crate) use sectors::SECTOR_RESOURCES;
pub use sectors::{set_sector_plan, SectorPlan, MAX_BOOST, PLAN_MONTHS, SECTOR_NAMES};
#[cfg(test)]
use welfare::WELFARE_FIELDS;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerNation>()
            .init_resource::<GlobalMarket>()
            .init_resource::<ClimateState>()
            .init_resource::<ActiveWars>()
            .init_resource::<IntelState>()
            .init_resource::<DiplomacyState>()
            .init_resource::<crate::campaign::CampaignState>()
            .init_resource::<crate::events::EventState>()
            .init_resource::<crate::mandate::MandateState>()
            .add_systems(
                Update,
                (attach_world_economies, review_opening_blocs).chain(),
            );
    }
}

/// Daily and monthly economy for every nation in the 2026 world.
/// Daily and monthly books for the 2026 world.
///
/// `Default` is only the empty shell left in an entity while the clock works on
/// the real value (`ui::actions::take_nations`): it is not a playable nation.
#[derive(Component, Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NationEconomy {
    pub iso_num: String,
    #[serde(default)]
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) capital: String,
    #[serde(default)]
    pub(crate) continent: String,
    #[serde(default)]
    pub(crate) leader_title: String,
    pub is_major: bool,
    pub(crate) nuclear_law: bool,
    #[serde(default)]
    pub(crate) law_ids: Vec<String>,
    pub population_m: f64,
    pub gdp_b: f64,
    pub gdp_growth_pct: f64,
    pub debt_to_gdp_pct: f64,
    pub spread_bps: f64,
    pub inflation_pct: f64,
    pub unemployment_pct: f64,
    pub treasury_b: f64,
    pub monthly_balance_b: f64,
    #[serde(default)]
    pub monthly_revenue_b: f64,
    #[serde(default)]
    pub monthly_expense_b: f64,
    #[serde(default)]
    pub monthly_interest_b: f64,
    pub stability_pct: f64,
    pub unrest_pct: f64,
    pub approval_pct: f64,
    pub energy_reserve_ratio: f64,
    pub electricity_price_idx: f64,
    pub war_exhaustion: f64,
    pub trade_balance_b: f64,
    pub lon: f64,
    pub forces: Forces,
    pub controller_iso: String,
    pub occupied: bool,
    /// Explicit occupation kind (`occupied` / `annexed`). Older saves only
    /// carry `occupied` / `annexed` booleans; `occupation_kind()` falls back.
    #[serde(default)]
    pub occupation: Option<OccupationKind>,
    pub research: [f64; 3],
    pub research_done: [bool; 3],
    /// Selected active research program index (`0..=2`), issue #10.
    #[serde(default)]
    pub active_research: usize,
    #[serde(default)]
    pub(crate) annexed: bool,
    #[serde(default)]
    pub(crate) intel_grid_sabotage_days: u32,
    #[serde(default)]
    pub(crate) intel_cyber_sabotage_days: u32,
    income_tax: f64,
    corporate_tax: f64,
    vat_tax: f64,
    energy_excise: f64,
    tariffs: f64,
    wealth_tax: f64,
    pub(crate) education_quality: f64,
    pub(crate) healthcare_quality: f64,
    pub(crate) military_strength: f64,
    in_eu: bool,
    in_g7: bool,
    #[serde(default)]
    pub(crate) alliances: Vec<String>,
    #[serde(default)]
    pub(crate) bloc: Option<crate::blocs::BlocId>,
    budget_healthcare: f64,
    budget_education: f64,
    budget_infrastructure: f64,
    budget_defense: f64,
    budget_welfare: f64,
    /// Shares of `budget_welfare`: see `welfare.rs` (#241).
    #[serde(default = "welfare::default_welfare_mix")]
    welfare_mix: [f64; 4],
    budget_research: f64,
    pub(crate) budget_security: f64,
    pub(crate) budget_pct: f64,
    plant_maint_b: f64,
    pub(crate) lat: f64,
    pub(crate) infrastructure_quality: f64,
    base_gdp_b: f64,
    base_energy_demand_gw: f64,
    energy_demand_gw: f64,
    energy_supply_gw: f64,
    co2_emissions_mt: f64,
    pub(crate) endowment: [f64; 8],
    trade_partners: f64,
    #[serde(default)]
    partner_isos: Vec<String>,
    energy_partners: f64,
    #[serde(default)]
    energy_partner_isos: Vec<String>,
    #[serde(default)]
    pub(crate) grid_shock: bool,
    /// Persistent daily grid draw (GW) from active, completed AI Data Centers
    /// (Issue #86), synced every day by `nexus::tick_nexus_daily`.
    #[serde(default)]
    pub(crate) ai_datacenter_load_gw: f64,
    /// Persistent energy reserve bonus from active GeoNexus doctrines (Issue #86).
    #[serde(default)]
    pub(crate) nexus_reserve_bonus: f64,
    /// Persistent spread modifier (bps) from active GeoNexus doctrines (Issue #86).
    #[serde(default)]
    pub(crate) nexus_spread_bps_delta: f64,
    /// Lasting effects of the adopted doctrines on the monthly targets (#142).
    #[serde(default)]
    pub(crate) doctrine: DoctrineEffects,
    /// Persistent electricity price change from chokepoint stress and doctrines (Issue #86).
    #[serde(default)]
    pub(crate) nexus_elec_price_surcharge: f64,
    /// Persistent scenario spread panic shock (bps) for DebtRescue (Issue #85).
    #[serde(default)]
    pub(crate) scenario_spread_shock_bps: f64,
    /// Market penalty (bps) left by sovereign defaults: it fades every month (Issue #117).
    #[serde(default)]
    pub(crate) default_spread_bps: f64,
    /// Defaults still remembered: the length of `default_memory_until` (Issue #117).
    #[serde(default)]
    pub(crate) recent_defaults: u32,
    /// Day each remembered default is forgotten, oldest first (Issue #210).
    #[serde(default)]
    pub(crate) default_memory_until: Vec<u32>,
    /// Persistent scenario energy reserve shock for EnergyCrisis2026 (Issue #85).
    #[serde(default)]
    pub(crate) scenario_reserve_shock: f64,
    /// Persistent scenario electricity price shock for EnergyCrisis2026 (Issue #85).
    #[serde(default)]
    pub(crate) scenario_elec_price_shock: f64,
    /// Temporary changes to reserve and bills, each with its own expiry (#115).
    #[serde(default)]
    pub(crate) energy_effects: Vec<EnergyEffect>,
    /// Emergency supplies bought in a crisis: they expire and are not plants (#126).
    #[serde(default)]
    pub(crate) emergency_power: Vec<EmergencyPower>,
    /// Share of `energy_supply_gw` that comes from treaty corridors (#222).
    #[serde(default)]
    treaty_import_gw: f64,
    sanctioned_by: f64,
    sanction_trade: f64,
    sanction_finance: f64,
    sanction_energy: f64,
    pub(crate) war_count: f64,
    /// Legacy opening snapshot of the ally defense bonus. Kept only so old
    /// saves keep deserializing; war logic now recomputes the bonus from live
    /// alliances and bilateral relations.
    #[serde(default)]
    pub(crate) ally_defense_bonus: f64,
    pub(crate) drought_severity: f64,
    crop_yield: f64,
    pub(crate) cab_energy_build_speed: f64,
    pub(crate) cab_energy_efficiency: f64,
    pub(crate) cab_revenue_mult: f64,
    pub(crate) cab_spread_bps: f64,
    pub(crate) cab_growth: f64,
    pub(crate) cab_healthcare: f64,
    pub(crate) cab_stability: f64,
    pub(crate) cab_unrest: f64,
    pub(crate) cab_approval: f64,
    pub(crate) cab_military: f64,
    #[serde(default)]
    pub(crate) defense_posture: DefensePosture,
    /// Posture change under way: the current one holds until it is ready (#139).
    #[serde(default)]
    pub(crate) pending_posture: Option<crate::war::PostureChange>,
    #[serde(default)]
    pub(crate) defense_priority: DefensePriority,
    resources: [ResourceBalance; 8],
    pub(crate) social_groups: Vec<SocialGroup>,
    plants: Vec<PlantSeed>,
    #[serde(default)]
    strikes: Vec<ActiveStrike>,
    #[serde(default)]
    pub(crate) total_seats: u32,
    #[serde(default)]
    pub(crate) election_cycle_days: u32,
    #[serde(default)]
    pub(crate) next_election_day: u32,
    #[serde(default)]
    pub(crate) parties: Vec<crate::cabinet::Party>,
    #[serde(default)]
    pub(crate) politicians: Vec<crate::cabinet::Politician>,
    #[serde(default)]
    pub(crate) last_cabinet_action_day: std::collections::HashMap<String, u32>,
    /// Web `Nation.history`: seed 6 points + monthly detailed points (cap 48).
    #[serde(default)]
    pub history: Vec<HistoryPoint>,
    /// Web `Nation.causalLog`: seeded or rebuilt monthly (cap 6).
    #[serde(default)]
    pub causal_log: Vec<CausalInsight>,
    /// Extra energy-plant slot upgrades unlocked per admin-1 region (capped at
    /// `MAX_REGION_SLOTS = 10` total slots per region).
    #[serde(default)]
    pub region_slot_upgrades: std::collections::BTreeMap<String, u8>,
    /// Optional region assignment (`plant_index -> region_name`) for player-built plants.
    #[serde(default)]
    pub plant_regions: std::collections::BTreeMap<usize, String>,
    /// Coalition cohesion (0..=100, Issue #37 / #38): eroded by hostile bills,
    /// low values risk minister resignations and government collapse.
    #[serde(default = "default_coalition_cohesion")]
    pub coalition_cohesion: f64,
    /// Active parliamentary bill currently in debate (15–30 day iter, Issue #37).
    #[serde(default)]
    pub active_bill: Option<crate::laws::ActiveBill>,
    /// Monthly instalments of recovered tax evasion still to come (#206).
    #[serde(default)]
    pub evasion_months_left: u32,
    /// Points added to each tax and not yet absorbed by the country (#189).
    #[serde(default)]
    recent_tax_hikes: [f64; 6],
    /// Days of the latest reforms: they make the next one dearer (#240).
    #[serde(default)]
    pub(crate) reform_days: Vec<u32>,
    /// Income from the surplus energy sold this month (#241).
    #[serde(default)]
    pub monthly_energy_sales_b: f64,
    /// Extra production of agriculture, industry and energy from investments (#243).
    #[serde(default)]
    pub sector_boost: [f64; 3],
    #[serde(default)]
    pub sector_plans: Vec<SectorPlan>,
    /// Ports and airports built by the player (#242, #244).
    #[serde(default)]
    pub hubs: Vec<Hub>,
    /// Terms of the last month close and what changed against the one before.
    #[serde(default)]
    month_terms: Option<MonthTerms>,
    #[serde(default)]
    pub month_report: Vec<MetricReport>,
    /// Share of non-tax revenue of the last recalculation, for the report.
    #[serde(default)]
    non_tax_share: f64,
    /// Monthly money from the treaties of finished wars: reparations, levies and
    /// garrisons (#213). Rewritten every day by `peace::refresh_flows`.
    #[serde(default)]
    pub(crate) treaty_flow_b: f64,
    /// Power plants inherited through annexation, so "Perché è cambiato" never
    /// reports them as newly built (#203).
    #[serde(default)]
    pub(crate) annexed_plants: u32,
    /// Number of operational AI data centers, used to avoid announcing
    /// sovereign supercomputers when the nation owns none (#191).
    #[serde(default)]
    pub(crate) ai_datacenter_count: u32,
    /// Major turning points (crisis choices, red phone, wars, annexations, defaults)
    /// surfaced by "Perché è cambiato", quarterly reports and closing balances (#203).
    #[serde(default)]
    pub(crate) major_events: Vec<MajorEvent>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MajorEvent {
    #[serde(default)]
    pub day: u32,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub impact_summary: String,
    #[serde(default)]
    pub approval_delta: f64,
    #[serde(default)]
    pub cash_delta_b: f64,
    #[serde(default)]
    pub gdp_delta_b: f64,
    #[serde(default)]
    pub spread_delta_bps: f64,
}

impl MajorEvent {
    pub fn display_text(&self) -> String {
        if self.impact_summary.is_empty() {
            self.label.clone()
        } else {
            format!("{} ({})", self.label, self.impact_summary)
        }
    }

    pub fn format_deltas(
        approval_delta: f64,
        cash_delta_b: f64,
        gdp_delta_b: f64,
        spread_delta_bps: f64,
    ) -> String {
        let mut parts = Vec::new();
        if approval_delta.abs() >= 0.05 {
            parts.push(format!("consenso {:+.1}%", approval_delta));
        }
        if cash_delta_b.abs() >= 0.05 {
            parts.push(format!("cassa {}", format_signed_billions(cash_delta_b)));
        }
        if gdp_delta_b.abs() >= 0.5 {
            parts.push(format!("PIL {}", format_signed_billions(gdp_delta_b)));
        }
        if spread_delta_bps.abs() >= 1.0 {
            parts.push(format!("spread {:+.0} pb", spread_delta_bps));
        }
        parts.join(", ")
    }
}

impl NationEconomy {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_major_event(
        &mut self,
        day: u32,
        kind: &str,
        label: impl Into<String>,
        approval_delta: f64,
        cash_delta_b: f64,
        gdp_delta_b: f64,
        spread_delta_bps: f64,
    ) {
        self.record_major_event_with_summary(
            day,
            kind,
            label,
            MajorEvent::format_deltas(approval_delta, cash_delta_b, gdp_delta_b, spread_delta_bps),
            approval_delta,
            cash_delta_b,
            gdp_delta_b,
            spread_delta_bps,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_major_event_with_summary(
        &mut self,
        day: u32,
        kind: &str,
        label: impl Into<String>,
        impact_summary: String,
        approval_delta: f64,
        cash_delta_b: f64,
        gdp_delta_b: f64,
        spread_delta_bps: f64,
    ) {
        const MAX_MAJOR_EVENTS: usize = 40;
        self.major_events.push(MajorEvent {
            day,
            kind: kind.to_string(),
            label: label.into(),
            impact_summary,
            approval_delta,
            cash_delta_b,
            gdp_delta_b,
            spread_delta_bps,
        });
        if self.major_events.len() > MAX_MAJOR_EVENTS {
            let drop = self.major_events.len() - MAX_MAJOR_EVENTS;
            self.major_events.drain(0..drop);
        }
    }
}

/// Ordinary monthly cost of a front, as a share of the monthly GDP.
pub(crate) const WAR_MONTHLY_GDP_SHARE: f64 = 0.035;

pub(crate) fn default_coalition_cohesion() -> f64 {
    78.0
}

/// Web `HistoryPoint` (`types.ts:333-344`). `day` is signed because the
/// seeded points sit at -155..=0.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HistoryPoint {
    #[serde(default)]
    pub day: i32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub gdp_b: f64,
    #[serde(default)]
    pub gdp_growth_pct: f64,
    #[serde(default)]
    pub approval_pct: f64,
    #[serde(default)]
    pub energy_ratio_pct: f64,
    #[serde(default)]
    pub inflation_pct: f64,
    #[serde(default)]
    pub debt_to_gdp_pct: f64,
    #[serde(default)]
    pub monthly_balance_b: f64,
    #[serde(default)]
    pub unemployment_pct: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CausalCategory {
    #[default]
    Energy,
    Economy,
    Politics,
    Diplomacy,
    Social,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CausalImpact {
    Positive,
    Negative,
    #[default]
    Neutral,
}

/// Web `CausalInsight` (`types.ts:325-331`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CausalInsight {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub category: CausalCategory,
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub impact: CausalImpact,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ActiveStrike {
    pub(crate) group: SocialGroupId,
    pub(crate) days_left: u32,
    pub(crate) intensity: f64,
    /// Web `ActiveStrike.sector` derived from the striking group.
    #[serde(default)]
    pub(crate) sector: String,
}

#[derive(Resource, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GlobalMarket {
    pub prices: [f64; 8],
    pub oil_shock: f64,
    /// Persistent scenario floor on `oil_shock` while crisis chokepoints remain blocked (Issue #85).
    #[serde(default)]
    pub scenario_oil_shock_floor: f64,
}

impl Default for GlobalMarket {
    fn default() -> Self {
        Self {
            prices: [106.0, 108.0, 104.0, 103.0, 100.0, 105.0, 100.0, 112.0],
            oil_shock: 5.0,
            scenario_oil_shock_floor: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KpiTone {
    Positive,
    Negative,
    Neutral,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KpiFactor {
    pub label: String,
    pub delta: f64,
    pub formatted: String,
    pub tone: KpiTone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KpiBreakdown {
    pub title: String,
    pub summary_value: String,
    pub subtitle: String,
    pub factors: Vec<KpiFactor>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NationKpiBreakdowns {
    pub gdp: KpiBreakdown,
    pub treasury: KpiBreakdown,
    pub debt_spread: KpiBreakdown,
    pub energy: KpiBreakdown,
    pub approval: KpiBreakdown,
}

#[derive(Resource, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClimateState {
    pub co2_ppm: f64,
    pub warming_c: f64,
    pub reference_emission_mt: f64,
}

impl Default for ClimateState {
    fn default() -> Self {
        Self {
            co2_ppm: 427.2,
            warming_c: 0.0,
            reference_emission_mt: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ResourceBalance {
    pub(crate) production: f64,
    pub(crate) demand: f64,
    pub(crate) net_export: f64,
    pub(crate) shortage_pct: f64,
    pub(crate) local_price_idx: f64,
}

/// Web `RESOURCE_META` (`constants.ts:3-77`) in `RESOURCE_ORDER`.
pub(crate) struct ResourceMeta {
    pub(crate) name: &'static str,
    pub(crate) unit: &'static str,
    pub(crate) color: &'static str,
    pub(crate) description: &'static str,
    pub(crate) inputs: &'static [(usize, f64)],
}

pub(crate) const RESOURCE_ORDER: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

pub(crate) const RESOURCE_META: [ResourceMeta; 8] = [
    ResourceMeta {
        name: "Energia Elettrica",
        unit: "GW",
        color: "#fbbf24",
        description: "Alimenta industrie, case, trasporti e data center. Un deficit blocca l’intera economia.",
        inputs: &[(1, 0.35)],
    },
    ResourceMeta {
        name: "Gas & Petrolio",
        unit: "Mtoe",
        color: "#f97316",
        description: "Idrocarburi per centrali termoelettriche, riscaldamento e logistica pesante.",
        inputs: &[],
    },
    ResourceMeta {
        name: "Minerali & Acciaio",
        unit: "Mt",
        color: "#94a3b8",
        description: "Materie prime critiche, terre rare, acciaio e rame per industria ed edilizia.",
        inputs: &[(0, 0.25)],
    },
    ResourceMeta {
        name: "Agricoltura & Alimentari",
        unit: "Mt",
        color: "#4ade80",
        description: "Sicurezza alimentare e filiera agroindustriale; impatta direttamente l’inflazione.",
        inputs: &[(0, 0.12), (1, 0.12)],
    },
    ResourceMeta {
        name: "Manifattura & Industria",
        unit: "Idx",
        color: "#38bdf8",
        description: "Automobili, macchinari, chimica e beni strumentali. Motore dell’occupazione.",
        inputs: &[(0, 0.35), (2, 0.35)],
    },
    ResourceMeta {
        name: "Alta Tecnologia & Chip",
        unit: "Idx",
        color: "#a78bfa",
        description: "Semiconduttori, AI, software e telecomunicazioni. Moltiplica la crescita del PIL.",
        inputs: &[(0, 0.3), (2, 0.25), (4, 0.2)],
    },
    ResourceMeta {
        name: "Servizi & Finanza",
        unit: "Idx",
        color: "#2dd4bf",
        description: "Banche, turismo, logistica, commercio e sanità privata.",
        inputs: &[(0, 0.15), (5, 0.2)],
    },
    ResourceMeta {
        name: "Difesa & Aerospazio",
        unit: "Idx",
        color: "#f43f5e",
        description: "Sistemi militari, difesa aerea, droni e industria aerospaziale.",
        inputs: &[(2, 0.3), (4, 0.3), (5, 0.25)],
    },
];

/// Web `SOCIAL_GROUP_META` (`constants.ts:178-217`).
pub(crate) struct SocialGroupMeta {
    pub(crate) name: &'static str,
    pub(crate) priority_label: &'static str,
}

pub(crate) fn social_group_meta(id: SocialGroupId) -> SocialGroupMeta {
    match id {
        SocialGroupId::Workers => SocialGroupMeta {
            name: "Operai e Sindacati",
            priority_label: "Occupazione, salari, prezzi energia",
        },
        SocialGroupId::MiddleClass => SocialGroupMeta {
            name: "Ceto Medio e Famiglie",
            priority_label: "IRPEF, IVA, inflazione, sanità",
        },
        SocialGroupId::Business => SocialGroupMeta {
            name: "Imprenditori e Finanza",
            priority_label: "Tasse imprese, energia stabile, spread basso",
        },
        SocialGroupId::Retirees => SocialGroupMeta {
            name: "Pensionati",
            priority_label: "Welfare, pensioni, sanità pubblica",
        },
        SocialGroupId::Youth => SocialGroupMeta {
            name: "Giovani e Studenti",
            priority_label: "Istruzione, lavoro, transizione verde",
        },
        SocialGroupId::Farmers => SocialGroupMeta {
            name: "Agricoltori",
            priority_label: "Dazi mirati, carburanti, filiera alimentare",
        },
        SocialGroupId::Greens => SocialGroupMeta {
            name: "Ambientalisti",
            priority_label: "Rinnovabili, tagli CO2, ricerca verde",
        },
    }
}

pub(crate) const MONTHS_IT: [&str; 12] = [
    "Gen", "Feb", "Mar", "Apr", "Mag", "Giu", "Lug", "Ago", "Set", "Ott", "Nov", "Dic",
];

/// Metadata for the 3 selectable national research programs (issue #10).
pub const RESEARCH_PROGRAM_NAMES: [&str; 3] = [
    "Smart Grid & Efficienza Rete",
    "Semiconduttori & AI",
    "Industria Verde & Ricerca",
];
pub const RESEARCH_PROGRAM_EFFECTS: [&str; 3] = [
    "-3% domanda elettrica strutturale",
    "+6% produzione Alta Tecnologia & Chip",
    "+0.12% crescita PIL · +3 consenso Ambientalisti",
];
pub const RESEARCH_THRESHOLDS: [f64; 3] = [100.0, 120.0, 90.0];

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SocialGroupId {
    Workers,
    MiddleClass,
    Business,
    Retirees,
    Youth,
    Farmers,
    Greens,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, Deserialize)]
pub(crate) struct SocialGroup {
    pub(crate) id: SocialGroupId,
    pub(crate) share_pct: f64,
    pub(crate) approval: f64,
    pub(crate) disposable_income_idx: f64,
    pub(crate) strike_risk: f64,
}

const ENERGY: usize = 0;
const OIL: usize = 1;
const MINERALS: usize = 2;
const AGRICULTURE: usize = 3;
const MANUFACTURING: usize = 4;
const TECH: usize = 5;
const SERVICES: usize = 6;
const DEFENSE: usize = 7;
const TRADE_WEIGHT: [f64; 8] = [0.7, 1.35, 0.95, 0.85, 1.5, 1.75, 1.25, 0.9];

pub fn world_isos() -> impl Iterator<Item = &'static str> {
    world().nations.iter().map(|seed| seed.iso_num.as_str())
}

pub fn economy_for(iso_num: &str) -> Option<NationEconomy> {
    world()
        .nations
        .iter()
        .find(|seed| seed.iso_num == iso_num)
        .map(economy_from_seed)
}

#[derive(Clone)]
pub(crate) struct NationBrief {
    pub(crate) iso_num: String,
    pub(crate) name: String,
    pub(crate) capital: String,
    pub(crate) continent: String,
    pub(crate) gdp_b: f64,
}

/// Lightweight seed list for StartScreen search and dossier selection.
pub(crate) fn world_briefs() -> Vec<NationBrief> {
    world()
        .nations
        .iter()
        .map(|seed| NationBrief {
            iso_num: seed.iso_num.clone(),
            name: seed.name.clone(),
            capital: seed.capital.clone(),
            continent: seed.continent.clone(),
            gdp_b: seed.gdp_b,
        })
        .collect()
}

/// Upper bound of `GlobalMarket::oil_shock`: every writer must stay inside it,
/// saves outside the model range are rejected by `save::validate`.
pub(crate) const OIL_SHOCK_MAX: f64 = 5.0;
/// Lowest cap of `NationEconomy::treasury_b`: read it through `treasury_bounds_for_gdp`.
const TREASURY_MAX_B: f64 = 2500.0;

/// GDP-proportional `(floor, cap)` bounds for `NationEconomy::treasury_b` (Bug #1).
/// Prevents giant economies (USA, China) from hitting a flat `-$250B` wall before
/// reaching their GDP-scaled default thresholds, while preserving classic bounds for
/// small and medium nations.
pub(crate) fn treasury_bounds_for_gdp(gdp_b: f64) -> (f64, f64) {
    let floor = -(gdp_b * 0.25).max(250.0);
    let cap = (gdp_b * 0.50).max(TREASURY_MAX_B);
    (floor, cap)
}

/// Monthly fade of `NationEconomy::default_spread_bps` (Issue #117).
pub(crate) const DEFAULT_SPREAD_FADE_BPS_PER_MONTH: f64 = 10.0;

/// Ten years: how long a sovereign default counts against the next one. The spread
/// penalty fades sooner (Issue #210).
pub(crate) const DEFAULT_MEMORY_DAYS: u32 = 3653;

/// Net general-government flows the slider model cannot see (payroll contributions,
/// state and local budgets, property income), as a share of GDP. They bring the
/// opening balance of the large economies onto the IMF figure for 2026: sources and
/// method in `docs/research/2026-12-30-opening-budgets.md`. Keyed by nation and not
/// saved, so running games pick it up as well.
fn off_model_revenue_share(iso_num: &str) -> f64 {
    match iso_num {
        // Less the energy the grid sells at the opening (#241): 0.12% of GDP.
        "840" => 0.0528,
        "392" => 0.085,
        "643" => 0.085,
        "410" => 0.075,
        "250" => 0.021,
        "276" => -0.035,
        "356" => -0.073,
        "076" => -0.062,
        _ => 0.0,
    }
}

/// A day without any memory of the leaders.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn advance_world(
    player_iso: &str,
    clock: &mut GameClock,
    market: &mut GlobalMarket,
    climate: &mut ClimateState,
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    campaign: &mut crate::campaign::CampaignState,
    events: &mut crate::events::EventState,
    rng: &mut impl FnMut() -> f64,
) -> Vec<crate::news::NewsDraft> {
    advance_world_with_leaders(
        player_iso,
        clock,
        market,
        climate,
        wars,
        nations,
        intel,
        diplomacy,
        campaign,
        events,
        rng,
        &Default::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn advance_world_with_leaders(
    player_iso: &str,
    clock: &mut GameClock,
    market: &mut GlobalMarket,
    climate: &mut ClimateState,
    // --- Section 1: Clock & init ---
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    campaign: &mut crate::campaign::CampaignState,
    events: &mut crate::events::EventState,
    rng: &mut impl FnMut() -> f64,
    leaders: &crate::nexus::LeaderMemories,
) -> Vec<crate::news::NewsDraft> {
    clock.advance_day();
    let day = clock.day;
    let month = clock.month_index();
    let prev_player_energy = nations
        .iter()
        .find(|nation| nation.iso_num == player_iso)
        .map(|nation| nation.energy_reserve_ratio);
    if nations.iter().any(|nation| nation.bloc.is_none()) {
        crate::blocs::review(nations, intel, wars);
    }
    intel::ensure_player_agency(player_iso, intel, nations);
    let shocked = events.solar_storm_days > 0;
    for nation in nations.iter_mut() {
        nation.grid_shock = shocked;
    }
    for nation in nations.iter_mut() {
        let (trade, finance, energy) = intel.sanction_pressure(&nation.iso_num);
        nation.sanction_trade = trade;
        nation.sanction_finance = finance;
        nation.sanction_energy = energy;
    }
    let mut war_news = advance_wars(
        player_iso,
        wars,
        nations,
        intel,
        campaign.player_government,
        day,
    );
    let war_count = wars.fronts.len() as f64;
    let decayed_oil =
        (market.oil_shock * 0.996 + war_count * 0.004).max(market.scenario_oil_shock_floor);
    market.oil_shock = round2(clamp(decayed_oil, 0.0, OIL_SHOCK_MAX));
    advance_climate(climate, nations);
    let daily_grid = grid_snapshot(nations);
    for nation in nations.iter_mut() {
        if nation.annexed {
            // Vanished/annexed territories have been absorbed into their sovereign
            // owner and no longer run independent economic/political simulation ticks.
            continue;
        }
        let (crop_yield, drought) = crop_conditions(nation, climate, month);
        nation.crop_yield = crop_yield;
        nation.drought_severity = drought;
        let detailed = nation.is_major || nation.iso_num == player_iso;
        nation.advance_plants(day, detailed);
        for hub in nation.advance_hubs() {
            if nation.iso_num == player_iso {
                let partner = hub
                    .partner_iso
                    .as_deref()
                    .map_or_else(|| "-".into(), hubs::partner_name);
                war_news.push(crate::news::NewsDraft {
                    day,
                    category: "economy",
                    severity: "info",
                    title: format!("{}: {} operativo", nation.name, hub.kind.label_it()),
                    body: format!("Aperta la rotta verso {partner}."),
                    nation_iso: nation.iso_num.clone(),
                });
            }
        }
        nation.tick_energy_effects();
        let ended_gw = nation.tick_emergency_power();
        if ended_gw > 0.0 && nation.iso_num == player_iso {
            war_news.push(crate::news::NewsDraft {
                day,
                category: "energy",
                severity: "warning",
                title: format!("{}: finisce la fornitura d’emergenza", nation.name),
                body: format!(
                    "Escono dalla rete {ended_gw:.2} GW temporanei: da oggi contano solo le centrali e i trattati."
                ),
                nation_iso: nation.iso_num.clone(),
            });
        }
        if nation.intel_grid_sabotage_days > 0 {
            nation.intel_grid_sabotage_days -= 1;
        }
        if nation.intel_cyber_sabotage_days > 0 {
            nation.intel_cyber_sabotage_days -= 1;
        }
        for strike in &mut nation.strikes {
            strike.days_left = strike.days_left.saturating_sub(1);
        }
        nation.strikes.retain(|strike| strike.days_left > 0);
        if detailed {
            // Issue #85: DebtRescue spread panic fades noticeably only when the
            // player puts the budget in surplus, and very slowly while passive.
            if nation.scenario_spread_shock_bps > 0.0 {
                let decay = if nation.monthly_balance_b >= 0.0 {
                    0.65
                } else {
                    0.08
                };
                nation.scenario_spread_shock_bps =
                    (nation.scenario_spread_shock_bps - decay).max(0.0);
            }
            let mods = treaty_mods(&nation.iso_num, &daily_grid, wars, diplomacy);
            nation.recalculate(market, day, month, mods);
            // Long-term structural pressures starting in Year 3 (day >= 730, #224):
            // aging/pensions, aging grid maintenance and approval fatigue,
            // softened for nations already under fiscal stress so they do not collapse faster.
            if day >= 730 && nation.iso_num == player_iso && clock.is_month_end() {
                let years = ((day - 730) as f64 / 365.0).min(8.0);
                let fragile = nation.debt_to_gdp_pct > 130.0 || nation.spread_bps > 280.0;
                let mult = if fragile { 0.30 } else { 1.0 };
                let pension_cost_b = round2(nation.gdp_b * 0.00018 * (1.0 + years * 0.25) * mult);
                if pension_cost_b > 0.0 {
                    nation.treasury_b = round2(nation.treasury_b - pension_cost_b);
                }
                let fatigue = round2(0.08 * (1.0 + years * 0.12) * mult);
                nation.approval_pct = round2(clamp(nation.approval_pct - fatigue, 5.0, 95.0));
                if !fragile && nation.infrastructure_quality > 35.0 {
                    nation.infrastructure_quality =
                        round2((nation.infrastructure_quality - 0.10).max(35.0));
                }
                if !campaign.player_government && nation.monthly_balance_b < 0.0 {
                    // Caretaker government applies modest fiscal consolidation (#225).
                    let cut_b = round2(
                        (-nation.monthly_balance_b * 0.15).clamp(0.05, nation.gdp_b * 0.002),
                    );
                    nation.treasury_b = round2(nation.treasury_b + cut_b);
                    nation.stability_pct = round2(clamp(nation.stability_pct + 0.35, 0.0, 100.0));
                    war_news.push(crate::news::NewsDraft {
                        day,
                        category: "economy",
                        severity: "info",
                        title: format!("{}: il governo in carica taglia il deficit", nation.name),
                        body: format!(
                            "L’esecutivo sostitutivo applica un correttivo mensile da {}.",
                            format_billions(cut_b)
                        ),
                        nation_iso: nation.iso_num.clone(),
                    });
                }
            }
            if nation.energy_reserve_ratio < 1.0 {
                let deficit = 1.0 - nation.energy_reserve_ratio;
                nation.unrest_pct = round2(clamp(nation.unrest_pct + deficit * 0.45, 0.0, 100.0));
                nation.approval_pct =
                    round2(clamp(nation.approval_pct - deficit * 0.25, 0.0, 100.0));
                nation.inflation_pct =
                    round2(clamp(nation.inflation_pct + deficit * 0.04, -1.5, 35.0));
            }
        }
    }
    if let (Some(prev), Some(next)) = (
        prev_player_energy,
        nations.iter().find(|nation| nation.iso_num == player_iso),
    ) {
        if let Some(draft) = player_energy_news(prev, next, day) {
            war_news.push(draft);
        }
    }
    if let Some(bill_outcome) = crate::laws::tick_active_bill(
        player_iso,
        nations,
        campaign.player_government,
        diplomacy,
        day,
    ) {
        war_news.extend(bill_outcome.news);
    }
    // Deactivate any treaties or diplomatic proposals referencing states that
    // have ceased to exist via full annexation.
    let annexed_isos: std::collections::HashSet<&str> = nations
        .iter()
        .filter(|n| n.annexed)
        .map(|n| n.iso_num.as_str())
        .collect();
    if !annexed_isos.is_empty() {
        for treaty in &mut diplomacy.treaties {
            if annexed_isos.contains(treaty.a.as_str()) || annexed_isos.contains(treaty.b.as_str())
            {
                treaty.active = false;
            }
        }
        diplomacy.proposals.retain(|p| {
            !annexed_isos.contains(p.from_iso.as_str()) && !annexed_isos.contains(p.to_iso.as_str())
        });
    }
    // New games and older saves get their agendas on the first day played.
    if diplomacy.initiative.agendas.is_empty() {
        crate::initiative::refresh(&mut diplomacy.initiative, nations, wars, intel, day);
    }
    let mutated = intel::advance_day(player_iso, intel, nations, wars, day);
    if !mutated.is_empty() {
        recalc_nations(nations, market, wars, diplomacy, day, month, &mutated);
    }
    if events.solar_storm_days > 0 {
        events.solar_storm_days -= 1;
        if events.solar_storm_days == 0 {
            for nation in nations.iter_mut() {
                nation.grid_shock = false;
            }
        }
    }
    if day > 30 {
        if let Some(player) = nations.iter().find(|nation| nation.iso_num == player_iso) {
            let alert_news = crate::events::update_crisis_alerts(
                events,
                player,
                day,
                campaign.player_government,
            );
            war_news.extend(alert_news);
        }
    }
    if clock.is_month_end() {
        let month_grid = grid_snapshot(nations);
        let mut cabinet_news = Vec::new();
        let federated = diplomacy.eu_federated;
        for nation in nations.iter_mut() {
            if nation.annexed {
                // Same rule as the daily loop: settling a vanished state would
                // hand it back a GDP, a cabinet and strikes.
                continue;
            }
            let mods = treaty_mods(&nation.iso_num, &month_grid, wars, diplomacy);
            let detailed = nation.is_major || nation.iso_num == player_iso;
            let eu_dividend = federated && nation.has_alliance("UE");
            nation.settle_month(market, day, month, mods, detailed, eu_dividend, rng);
            cabinet_news.extend(crate::cabinet::settle_month(
                nation,
                day,
                nation.iso_num == player_iso,
                campaign.player_government,
            ));
            nation.advance_research(mods.research, nation.intel_cyber_sabotage_days > 0);
        }
        war_news.extend(cabinet_news);
        update_market(market, nations, war_count);
        crate::blocs::review(nations, intel, wars);
        war_news.extend(crate::initiative::lift_old_sanctions(
            &mut diplomacy.initiative,
            nations,
            intel,
            player_iso,
            day,
        ));
        crate::initiative::refresh(&mut diplomacy.initiative, nations, wars, intel, day);
        let ai_news = run_major_ai(
            player_iso, nations, market, wars, diplomacy, intel, day, month, rng, leaders,
        );
        war_news.extend(ai_news);
        if let Some(tech_news) = monthly_ai_tech_news(player_iso, nations, day, month) {
            war_news.push(tech_news);
        }
        diplomacy::settle_month(
            player_iso,
            diplomacy,
            intel,
            wars,
            nations,
            day,
            campaign.player_government,
        );
        intel::settle_month(player_iso, intel, nations, day);
        for nation in nations.iter_mut() {
            crate::laws::settle_evasion_recovery(nation);
        }
        intel::run_ai(player_iso, intel, nations, wars, day);
        if let Some(player) = nations
            .iter_mut()
            .find(|nation| nation.iso_num == player_iso)
        {
            // Issue #137: when the player is in opposition, the AI incumbent
            // reacts to falling approval or unrest so it can recover support.
            if !campaign.player_government {
                if player.approval_pct < 48.0 || player.unrest_pct > 28.0 {
                    let boost = if player.monthly_balance_b >= -player.gdp_b * 0.005 {
                        1.8
                    } else {
                        0.9
                    };
                    player.shift_all_groups(boost, &[]);
                    player.unrest_pct = round2(clamp(player.unrest_pct - 2.0, 0.0, 100.0));
                    player.stability_pct = round2(clamp(player.stability_pct + 1.2, 0.0, 100.0));
                }
                if player.monthly_balance_b < -player.gdp_b * 0.008
                    && player.debt_to_gdp_pct > 110.0
                {
                    player.budget_welfare = round2(clamp(player.budget_welfare - 0.15, 2.0, 20.0));
                    player.income_tax = round2(clamp(player.income_tax + 0.25, 10.0, 55.0));
                }
            }
            crate::campaign::settle_month(campaign, player, day);
        }
        crate::politics::run_due_elections(
            player_iso,
            nations,
            &world().nation_order,
            day,
            false,
            campaign,
            rng,
        );
        crate::events::maybe_trigger(player_iso, events, nations, campaign, day, rng);
    } else {
        crate::politics::run_due_elections(
            player_iso,
            nations,
            &world().nation_order,
            day,
            true,
            campaign,
            rng,
        );
    }
    war_news
}

/// Web `publishPlayerEnergyNews`: daily headline when the player grid crosses
/// the 96%/100% thresholds (used by the Day-1 preview integration test).
fn player_energy_news(
    prev_ratio: f64,
    next: &NationEconomy,
    day: u32,
) -> Option<crate::news::NewsDraft> {
    let next_ratio = next.energy_reserve_ratio;
    let pct = js_round(next_ratio * 100.0);
    let supply = format!("{:.1}", next.energy_available_gw());
    let demand = format!("{:.1}", next.energy_demand_gw);
    let (severity, title, body) = if prev_ratio >= 0.96 && next_ratio < 0.96 {
        (
            "critical",
            format!("{}: rete elettrica al {}%", next.name, pct),
            format!(
                "La copertura è scesa sotto la soglia critica del 96%. Disponibili {supply} GW, domanda {demand} GW."
            ),
        )
    } else if prev_ratio >= 1.0 && next_ratio < 1.0 {
        (
            "warning",
            format!("{}: margine elettrico sotto il 100%", next.name),
            format!(
                "La rete è in tensione al {pct}%. Disponibili {supply} GW, domanda {demand} GW."
            ),
        )
    } else if prev_ratio < 0.96 && next_ratio >= 0.96 {
        (
            "info",
            format!("{}: rete elettrica di nuovo sopra il 96%", next.name),
            format!(
                "La copertura è risalita al {pct}%. Disponibili {supply} GW, domanda {demand} GW."
            ),
        )
    } else {
        return None;
    };
    Some(crate::news::NewsDraft {
        day,
        category: "energy",
        severity,
        title,
        body,
        nation_iso: next.iso_num.clone(),
    })
}

impl NationEconomy {
    fn strike_intensity(&self) -> f64 {
        clamp(
            self.strikes.iter().map(|strike| strike.intensity).sum(),
            0.0,
            1.5,
        )
    }

    fn recalculate(&mut self, market: &GlobalMarket, day: u32, month: u8, treaty: TreatyMods) {
        self.plant_maint_b = self
            .plants
            .iter()
            .filter(|plant| plant.build_days_left == 0)
            .map(plant_upkeep)
            .sum();
        let hemi = if self.lat >= 0.0 { 1.0 } else { -1.0 };
        let abs_lat = self.lat.abs();
        let season_cos = (2.0 * std::f64::consts::PI * f64::from(month) / 12.0).cos();
        let winter_load = (season_cos * hemi).max(0.0) * 0.048;
        let summer_cooling = if abs_lat < 50.0 {
            (-season_cos * hemi).max(0.0) * 0.064
        } else {
            0.0
        };
        let season_wave = 1.0 + winter_load + summer_cooling - 0.008;
        let electrification = 1.0 + (f64::from(day) / 365.0 * 0.022).min(0.14);
        let gdp_scale = (self.gdp_b / self.base_gdp_b.max(0.2)).max(0.2).powf(0.78);
        let cab_energy = clamp(1.0 - self.cab_energy_efficiency, 0.9, 1.08);
        let grid = clamp(
            1.0 + (58.0 - self.infrastructure_quality) * 0.001,
            0.94,
            1.06,
        );
        let demand = round2(
            (self.base_energy_demand_gw
                * gdp_scale
                * cab_energy
                * grid
                * season_wave
                * electrification
                * clamp(1.0 + self.law_effects().energy_demand, 0.72, 1.25)
                * if self.research_done[0] { 0.97 } else { 1.0 }
                + self.ai_datacenter_load_gw.max(0.0))
            .max(0.3),
        );

        let mut raw_gw = 0.0;
        let mut fossil_gw = 0.0;
        let mut plant_co2 = 0.0;
        for plant in &self.plants {
            if plant.build_days_left > 0 {
                continue;
            }
            raw_gw += plant.capacity_gw;
            if plant.kind.needs_fuel() {
                fossil_gw += plant.capacity_gw;
            }
            plant_co2 += plant.capacity_gw * plant.co2_per_gw() * 1.4;
        }
        let fossil_share = if raw_gw > 0.0 {
            fossil_gw / raw_gw
        } else {
            0.4
        };

        let base_scale = sector_base_scale(self.gdp_b);
        let war_prod = if self.war_count > 0.0 {
            (self.war_count * 0.08 + self.war_exhaustion * 0.002).min(0.28)
        } else {
            0.0
        };
        let oil_demand = round2(base_scale * (0.95 + fossil_share * 0.55));
        let strike = self.strike_intensity();
        let strike_prod = (strike * 0.15).min(0.24);
        let oil_prod = round2(
            (base_scale
                * self.endowment[OIL]
                * (1.0 - strike_prod * 0.8)
                * (1.0 - war_prod * 0.85))
                .max(0.1),
        );
        let oil_net = round2(oil_prod - oil_demand);
        let mut oil_shortage = 0.0;
        if oil_net < 0.0 {
            let reliability = if treaty.partner_energy_reliability > 0.0 {
                treaty.partner_energy_reliability
            } else {
                1.0
            };
            let effective_energy_partners = self.energy_partners * reliability;
            let partner_disruption = (1.0 - reliability).max(0.0) * 0.34;
            let coverage = clamp(
                0.92 + self.trade_partners * 0.02 + effective_energy_partners * 0.045
                    - partner_disruption
                    - self.sanction_energy * 0.17
                    - self.war_count * 0.16
                    - self.tariffs * 0.004
                    - (market.prices[OIL] - 110.0).max(0.0) * 0.0032
                    - market.oil_shock * 0.11,
                0.15,
                0.99,
            );
            let coverage = if treaty.energy_bonus_gw > 0.0 {
                clamp(coverage + 0.03, 0.15, 0.99)
            } else {
                coverage
            };
            oil_shortage = round2(clamp(
                ((-oil_net) * (1.0 - coverage) / oil_demand.max(0.1)) * 100.0,
                0.0,
                100.0,
            ));
        }
        let oil_price = round2(clamp(
            market.prices[OIL]
                * (1.0
                    + (oil_shortage / 100.0) * 1.5
                    + if oil_net < 0.0 {
                        self.tariffs * 0.004
                    } else {
                        0.0
                    }),
            65.0,
            360.0,
        ));
        self.resources[OIL] = ResourceBalance {
            production: oil_prod,
            demand: oil_demand,
            net_export: oil_net,
            shortage_pct: oil_shortage,
            local_price_idx: oil_price,
        };

        let fuel_derate = 1.0 - ((oil_shortage / 100.0) * 0.5).min(0.25);
        let war_energy = 1.0 - (self.war_count * 0.06 + self.war_exhaustion * 0.0008).min(0.16);
        let mut supply_raw = 0.0;
        let mut intermittent_raw = 0.0;
        for plant in &self.plants {
            if plant.build_days_left > 0 {
                continue;
            }
            let mut output = plant.capacity_gw;
            if plant.kind.needs_fuel() {
                output *= fuel_derate;
            } else if plant.kind == PlantKind::Solar {
                output *= 1.0 - 0.06 * season_cos * hemi;
            } else if plant.kind == PlantKind::Wind {
                output *= 1.0 + 0.04 * season_cos * hemi;
            } else if plant.kind == PlantKind::Hydro {
                output *= 1.0 - self.drought_severity * 0.16;
            }
            if self.grid_shock && matches!(plant.kind, PlantKind::Solar | PlantKind::Wind) {
                output *= 0.78;
            }
            if matches!(plant.kind, PlantKind::Solar | PlantKind::Wind) {
                intermittent_raw += output;
            }
            supply_raw += output;
        }
        let intermittent_share = if supply_raw > 0.0 {
            intermittent_raw / supply_raw
        } else {
            0.0
        };
        let has_storage_tech = self.has_law("green_grid_act") || self.research_done[0];
        let (intermittency_derate, balancing_surcharge) =
            intermittent_grid_penalty(intermittent_share, has_storage_tech);
        supply_raw *= intermittency_derate;
        supply_raw *= self.sector_factor(ENERGY);
        if self.intel_grid_sabotage_days > 0 {
            supply_raw *= 0.84;
        }
        let strike_energy = 1.0 - (strike * 0.1).min(0.15);
        let supply =
            round2((supply_raw * strike_energy * war_energy + treaty.energy_bonus_gw).max(0.0))
                + self.emergency_gw();
        let supply = round2(supply);
        let base_ratio = if demand > 0.0 { supply / demand } else { 1.2 };
        let ratio = round2(clamp(base_ratio + self.reserve_modifiers(), 0.30, 2.0));
        let deficit = ((demand - supply) / demand.max(0.1)).max(0.0);
        let surplus = ((supply - demand) / demand.max(0.1)).max(0.0);
        let raw_price = 100.0
            + if deficit > 0.0 {
                deficit * 280.0
            } else {
                -(surplus * 24.0).min(18.0)
            }
            + (self.energy_excise - 15.0) * 0.42
            + fossil_share * ((oil_price - 100.0) * 0.35)
            + balancing_surcharge
            + self.nexus_elec_price_surcharge
            + self.scenario_elec_price_shock.max(0.0)
            + self.energy_effects.iter().map(|e| e.price).sum::<f64>();
        let raw_price = if self.intel_grid_sabotage_days > 0 {
            raw_price + 12.0
        } else {
            raw_price
        };
        let mut raw_price = raw_price;
        if raw_price > 105.0 {
            if self.has_law("energy_price_cap") {
                raw_price = 105.0 + (raw_price - 105.0) * 0.65;
            }
            if self.has_law("nationalize_grid") {
                raw_price = 105.0 + (raw_price - 105.0) * 0.8;
            }
        }
        let electricity = round2(clamp(raw_price, 65.0, 420.0));
        self.energy_demand_gw = demand;
        self.energy_supply_gw = supply;
        self.treaty_import_gw = treaty.energy_bonus_gw;
        self.energy_reserve_ratio = ratio;
        self.electricity_price_idx = electricity;
        self.resources[ENERGY] = ResourceBalance {
            production: supply,
            demand,
            net_export: round2(supply - demand),
            shortage_pct: round2(clamp(deficit * 100.0, 0.0, 100.0)),
            local_price_idx: electricity,
        };

        for res in [
            MINERALS,
            AGRICULTURE,
            MANUFACTURING,
            TECH,
            SERVICES,
            DEFENSE,
        ] {
            let demand_weight = match res {
                MINERALS => 0.92 + self.endowment[MANUFACTURING] * 0.14,
                AGRICULTURE => {
                    let pop_ratio =
                        self.population_m / (self.gdp_b * 0.08 + self.population_m).max(10.0);
                    0.85 + pop_ratio * 0.45
                }
                TECH => 0.9 + self.budget_research * 0.04,
                SERVICES => 1.05,
                DEFENSE => {
                    0.65 + self.budget_defense * 0.13
                        + if self.war_count > 0.0 { 0.55 } else { 0.0 }
                }
                _ => 1.0,
            };
            let sector_demand = round2(base_scale * demand_weight);
            let mut input_factor = 1.0;
            for (input, weight) in resource_inputs(res) {
                let balance = self.resources[*input];
                let shortage = balance.shortage_pct / 100.0;
                let price_drag = ((balance.local_price_idx - 115.0) / 300.0).max(0.0);
                input_factor -= weight * (shortage * 0.95 + price_drag * 0.3);
            }
            input_factor = clamp(input_factor, 0.35, 1.05);
            let infra_bonus = (self.infrastructure_quality - 55.0) * 0.0018;
            let edu_bonus = if res == TECH || res == SERVICES {
                (self.education_quality - 55.0) * 0.0028
            } else {
                0.0
            };
            let corp_tax_mod = if res == MANUFACTURING || res == TECH || res == SERVICES {
                (24.0 - self.corporate_tax) * 0.0035
            } else {
                0.0
            };
            let mut law_bonus = 0.0;
            if res == TECH && self.has_law("semiconductor_chips_act") {
                law_bonus += 0.15;
            }
            if res == TECH && self.research_done[1] {
                law_bonus += 0.06;
            }
            if res == AGRICULTURE && self.has_law("agro_protection") {
                law_bonus += 0.12;
            }
            if res == DEFENSE && self.has_law("defense_modernization") {
                law_bonus += 0.18;
            }
            if (res == SERVICES || res == MANUFACTURING) && self.has_law("deregulation_market") {
                law_bonus += 0.06;
            }
            let sector_war = if res == DEFENSE && self.war_count > 0.0 {
                1.15
            } else {
                1.0 - war_prod
            };
            let crop = if res == AGRICULTURE {
                clamp(self.crop_yield, 0.5, 1.15)
            } else {
                1.0
            };
            let cyber =
                if self.intel_cyber_sabotage_days > 0 && (res == MANUFACTURING || res == TECH) {
                    0.94
                } else {
                    1.0
                };
            let sector_prod = round2(
                (base_scale
                    * self.endowment[res]
                    * input_factor
                    * (1.0 - strike_prod)
                    * sector_war
                    * crop
                    * cyber
                    * self.sector_factor(res)
                    * clamp(
                        1.0 + infra_bonus + edu_bonus + corp_tax_mod + law_bonus,
                        0.65,
                        1.45,
                    ))
                .max(0.1),
            );
            let net = round2(sector_prod - sector_demand);
            let mut shortage = 0.0;
            if net < 0.0 {
                let coverage = clamp(
                    0.9 + self.trade_partners * 0.025 + treaty.trade_bonus * 0.25
                        - self.sanction_trade * 0.16
                        - self.war_count * 0.15
                        - self.tariffs * 0.0045
                        - (market.prices[res] - 110.0).max(0.0) * 0.003,
                    0.18,
                    0.99,
                );
                shortage = round2(clamp(
                    ((-net) * (1.0 - coverage) / sector_demand.max(0.1)) * 100.0,
                    0.0,
                    100.0,
                ));
            }
            let local_price = round2(clamp(
                market.prices[res]
                    * (1.0
                        + (shortage / 100.0) * 1.45
                        + if net < 0.0 { self.tariffs * 0.005 } else { 0.0 }),
                65.0,
                350.0,
            ));
            self.resources[res] = ResourceBalance {
                production: sector_prod,
                demand: sector_demand,
                net_export: net,
                shortage_pct: shortage,
                local_price_idx: local_price,
            };
        }

        let monthly_gdp = self.gdp_b / 12.0;
        let mut weighted_net = 0.0;
        for (res, weight) in TRADE_WEIGHT.iter().enumerate() {
            let denom = if res == ENERGY {
                demand.max(1.0)
            } else {
                base_scale
            };
            weighted_net +=
                (self.resources[res].net_export / denom) * (market.prices[res] / 100.0) * weight;
        }
        let partner_boost = 1.0 + (self.trade_partners * 0.025).min(0.22) + treaty.trade_bonus;
        let sanction_penalty = (1.0 - self.sanction_trade * 0.14).max(0.4);
        let tariff_drag = (1.0 - (self.tariffs - 12.0).max(0.0) * 0.006).max(0.78);
        let trade_multiplier = if weighted_net >= 0.0 {
            partner_boost * sanction_penalty * tariff_drag
        } else {
            1.0 / sanction_penalty
        };
        self.trade_balance_b = round2(clamp(
            monthly_gdp * weighted_net * 0.032 * trade_multiplier,
            -monthly_gdp * 0.18,
            monthly_gdp * 0.18,
        ));

        let non_power_co2 = self.gdp_b * 0.032 + self.population_m * 1.05;
        let green = clamp(1.0 - self.budget_research * 0.015, 0.78, 1.0);
        let law_co2 = clamp(1.0 + self.law_effects().co2, 0.55, 1.2);
        self.co2_emissions_mt = round2(((plant_co2 + non_power_co2) * green * law_co2).max(0.5));

        let compliance = tax_compliance(self.stability_pct);
        // Bug #4: Sovereign hydrocarbon royalties for major peacetime oil exporters
        // (UAE, Qatar, Saudi Arabia, Norway, Kuwait, Algeria, Iran, Oman) and sovereign
        // financial/cantonal non-tax revenue for ultra-high-income hubs (Switzerland).
        let base_tax_share = tax_share_values(self);
        let hydrocarbon_royalty_share = if self.endowment[OIL] >= 1.90 && self.war_count == 0.0 {
            let low_tax_offset = (0.30 - base_tax_share).max(0.0);
            let oil_factor = ((self.endowment[OIL] - 1.65) * 0.16).clamp(0.0, 0.22);
            let price_factor = (market.prices[OIL] / 100.0).clamp(0.65, 1.65);
            (oil_factor + low_tax_offset * 0.55) * price_factor * sanction_penalty
        } else {
            0.0
        };
        // An exporter at war (Russia) earns its oil income off model: once peace turns
        // the royalties on, the larger of the two counts, never the sum.
        let off_model_share = off_model_revenue_share(&self.iso_num);
        let non_tax_share = if hydrocarbon_royalty_share > 0.0 && off_model_share > 0.0 {
            hydrocarbon_royalty_share.max(off_model_share)
        } else {
            hydrocarbon_royalty_share + off_model_share
        };
        let gdp_per_cap_k = self.gdp_b / self.population_m.max(0.2);
        let financial_hub_share =
            if self.endowment[SERVICES] >= 1.75 && gdp_per_cap_k >= 75.0 && self.war_count == 0.0 {
                0.13
            } else {
                0.0
            };
        self.non_tax_share = financial_hub_share + non_tax_share;
        let tax_revenue = round2(
            (monthly_gdp
                * (base_tax_share + financial_hub_share + non_tax_share)
                * compliance
                * clamp(self.cab_revenue_mult, 0.9, 1.12)
                * if self.has_law("anti_corruption_digital") {
                    1.045
                } else {
                    1.0
                }
                * (1.0 - (strike * 0.07).min(0.12)))
            .max(0.01),
        );
        self.monthly_energy_sales_b = self.energy_sales(market, demand, ratio);
        let revenue = round2(tax_revenue + self.monthly_energy_sales_b + self.hub_income_b());
        let war_expense = self.war_count * monthly_gdp * WAR_MONTHLY_GDP_SHARE;
        let expense = round2(
            monthly_gdp * ((self.budget_pct + 8.95) / 100.0)
                + self.plant_maint_b
                + war_expense
                + self.investment_cost_b(),
        );
        let primary_deficit = if monthly_gdp > 0.0 {
            ((expense - revenue) / monthly_gdp) * 100.0
        } else {
            0.0
        };
        let overdraft = self.overdraft_spread_bps();
        let mut spread = 34.0
            + (self.debt_to_gdp_pct - 55.0).max(0.0) * 1.18
            + (self.debt_to_gdp_pct - 120.0).max(0.0) * 1.28
            + (primary_deficit - 0.5).max(0.0) * 14.0
            + overdraft
            + social_spread_bps(self.stability_pct, self.unrest_pct)
            + self.war_count * 90.0
            + self.sanction_finance * 32.0
            + deficit * 180.0
            - clamp(self.gdp_growth_pct, -2.0, 4.0) * 9.0;
        if self.in_eu {
            spread -= 22.0;
        }
        if self.in_g7 {
            spread -= 12.0;
        }
        if self.has_law("austerity_debt_brake") {
            spread -= 35.0;
        }
        if self.has_law("eu_fiscal_union") {
            spread -= 30.0;
        }
        spread += self.cab_spread_bps;
        spread += self.nexus_spread_bps_delta;
        spread += self.scenario_spread_shock_bps;
        spread += self.default_spread_bps;
        if treaty.spread_reduction_bps > 0.0 {
            spread -= treaty.spread_reduction_bps;
        }
        // Bug #4: Domestic reserve-currency debt relief (e.g. Japan: G7 issuer with >180%
        // domestic Yen-denominated debt does not pay 800 bps panic spreads in peacetime).
        let domestic_reserve_debt = self.in_g7
            && self.debt_to_gdp_pct >= 180.0
            && self.stability_pct >= 55.0
            && self.war_count == 0.0;
        if domestic_reserve_debt {
            spread -= ((self.debt_to_gdp_pct - 100.0) * 2.55).min(420.0);
        }
        self.spread_bps = round2(clamp(spread, 15.0, 1200.0));
        let debt_stock = self.gdp_b * (self.debt_to_gdp_pct / 100.0);
        let base_yield = clamp(
            (2.5 + self.inflation_pct * 0.25 + self.spread_bps / 100.0) / 100.0,
            0.014,
            0.16,
        );
        let yield_rate = if domestic_reserve_debt {
            (base_yield * 0.35).max(0.012)
        } else {
            base_yield
        };
        let interest = round2((debt_stock * yield_rate * 0.88) / 12.0);
        self.monthly_revenue_b = revenue;
        self.monthly_expense_b = expense;
        self.monthly_interest_b = interest;
        self.monthly_balance_b = round2(revenue - expense - interest + self.treaty_flow_b);
    }

    #[allow(clippy::too_many_arguments)]
    fn settle_month(
        &mut self,
        market: &GlobalMarket,
        day: u32,
        month: u8,
        treaty: TreatyMods,
        detailed: bool,
        eu_dividend: bool,
        rng: &mut impl FnMut() -> f64,
    ) {
        self.recalculate(market, day, month, treaty);
        let paid_plans = self.running_sector_plans();
        let deficit = (1.0 - self.energy_reserve_ratio).max(0.0);
        let balance_terms = self.balance_terms();
        let growth_terms = self.growth_terms(treaty, eu_dividend);
        let target_growth = clamp(report::total(&growth_terms), -9.5, 11.0);
        let balance = self.monthly_balance_b;
        let next_growth = round2(self.gdp_growth_pct * 0.55 + target_growth * 0.45);
        let prev_gdp = self.gdp_b;
        let next_gdp = round2((prev_gdp * (1.0 + next_growth / 1200.0)).max(0.5));
        let monthly_gdp = (next_gdp / 12.0).max(0.1);
        let fiscal_deficit = ((-balance / monthly_gdp) * 100.0).max(0.0);
        let inflation_terms = self.inflation_terms(next_growth, fiscal_deficit);
        let target_inflation = clamp(report::total(&inflation_terms), -1.0, 35.0);
        let next_inflation = round2(self.inflation_pct * 0.62 + target_inflation * 0.38);
        let raw_treasury = self.treasury_b + balance;
        // Scale treasury floor/cap with `next_gdp` (Bug #1) and clamp after rounding so
        // recessionary GDP ticks never leave `treasury_b` slightly outside `save::validate`.
        let (treasury_floor, treasury_cap) = treasury_bounds_for_gdp(next_gdp);
        let safe_floor = (treasury_floor * 100.0).ceil() / 100.0;
        let safe_cap = (treasury_cap * 100.0).floor() / 100.0;
        let next_treasury = clamp(round2(raw_treasury), safe_floor, safe_cap);
        let prev_debt_b = prev_gdp * (self.debt_to_gdp_pct / 100.0);
        let mut debt_delta_b = 0.0;
        if balance < 0.0 && raw_treasury < 0.0 {
            debt_delta_b = (-balance).min(-raw_treasury);
        } else if balance > 0.0 && self.treasury_b < 0.0 {
            debt_delta_b = -balance.min(-self.treasury_b);
        }
        let next_debt_b = (prev_debt_b + debt_delta_b).max(0.0);
        // After the 120-day opening parity window, cap passive inflation erosion
        // of Debt/GDP to 50% of CPI (sovereign refinancing reprices with inflation),
        // keeping Debt/GDP consistent with large persistent cash deficits (Bug #9).
        let infl_divisor = if day > 120 { 2400.0 } else { 1200.0 };
        let nominal_gdp_b = next_gdp * (1.0 + (-0.02_f64).max(next_inflation / infl_divisor));
        let next_debt = round2(clamp(
            (next_debt_b / nominal_gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
        let income_excess = (self.income_tax - LAFFER_PEAKS.income).max(0.0);
        let corp_excess = (self.corporate_tax - LAFFER_PEAKS.corporate).max(0.0);
        let vat_excess = (self.vat_tax - LAFFER_PEAKS.vat).max(0.0);
        let wealth_excess = (self.wealth_tax - LAFFER_PEAKS.wealth).max(0.0);
        let over_laffer_stress =
            income_excess + corp_excess + vat_excess * 1.4 + wealth_excess * 1.2;
        let growth_neutral = if day > 120 { 0.85 } else { 1.35 };
        let natural_unemp = clamp(
            6.2 + self.war_count * 4.5 + (60.0 - self.education_quality).max(0.0) * 0.08,
            4.5,
            16.0,
        );
        // Gentle labor-market equilibrium recovery after wars/shocks (Bug #6)
        // so unemployment doesn't stick permanently at the 35% ceiling or drift
        // endlessly upward during flat peacetime years.
        let labor_recovery = if day > 120 && self.unemployment_pct > natural_unemp {
            -(self.unemployment_pct - natural_unemp) * 0.055
        } else {
            0.0
        };
        let delta_unemp = -(next_growth - growth_neutral) * 0.14
            + deficit * 2.2
            + (self.resources[MANUFACTURING].shortage_pct / 100.0) * 0.85
            + (self.corporate_tax - 24.0) * 0.015
            + income_excess * 0.035
            + corp_excess * 0.04
            - self.welfare_tilt(2) * 0.02
            - self.sector_growth(1) * 0.15
            - (self.education_quality - 55.0) * 0.004
            + self.law_effects().unemployment * 0.12
            + labor_recovery;
        let next_unemployment = round2(clamp(self.unemployment_pct + delta_unemp, 1.8, 35.0));

        let target_health = clamp(
            32.0 + self.budget_healthcare * 6.2
                + self.law_effects().healthcare * 0.8
                + self.cab_healthcare * 0.7
                + if self.research_done[2] { 3.0 } else { 0.0 },
            15.0,
            99.0,
        );
        let target_edu = clamp(
            30.0 + self.budget_education * 8.2 + self.law_effects().research * 0.5,
            15.0,
            99.0,
        );
        let target_infra = clamp(
            32.0 + self.budget_infrastructure * 9.0
                + if self.energy_reserve_ratio >= 1.0 {
                    4.0
                } else {
                    -10.0
                },
            15.0,
            99.0,
        );
        self.healthcare_quality = round2(self.healthcare_quality * 0.88 + target_health * 0.12);
        self.education_quality = round2(self.education_quality * 0.88 + target_edu * 0.12);
        self.infrastructure_quality =
            round2(self.infrastructure_quality * 0.88 + target_infra * 0.12);
        // Political Capital removed in v1.14 (#267).

        let (renewable_share, coal_plants) = self.plant_mix();
        let mut triggered = None;
        let base_disposable = clamp(
            100.0 + (next_growth - 1.2) * 1.4
                - (next_inflation - 2.2).max(0.0) * 2.2
                - (self.electricity_price_idx - 102.0).max(0.0) * 0.16
                - (self.income_tax - 28.0) * 0.35
                - income_excess * 0.85
                - (self.vat_tax - 19.0) * 0.45
                - vat_excess * 0.7
                - (next_unemployment - 6.5).max(0.0) * 0.8
                + (self.welfare_felt(None) - 12.0) * 0.4,
            55.0,
            130.0,
        );
        let fiscal_anxiety = (fiscal_deficit - 2.5).max(0.0) * 0.75
            + (self.spread_bps - 140.0).max(0.0) * 0.028
            + if self.treasury_b < 0.0 {
                (-self.treasury_b * 0.12).min(6.0)
            } else {
                0.0
            };
        let stagnation = if day > 60 && next_growth < 1.2 {
            (1.2 - next_growth) * 2.0
        } else {
            0.0
        };
        let context = GroupContext {
            growth: next_growth,
            inflation: next_inflation,
            unemployment: next_unemployment,
            fiscal_anxiety,
            stagnation,
            renewable_share,
            coal_plants,
        };
        let group_terms: Vec<report::Terms> = self
            .social_groups
            .iter()
            .map(|group| self.group_terms(group.id, &context))
            .collect();
        let group_weight: f64 = self
            .social_groups
            .iter()
            .map(|group| group.share_pct.max(0.1))
            .sum();
        let approval_terms: report::Terms = self
            .social_groups
            .iter()
            .zip(&group_terms)
            .flat_map(|(group, terms)| {
                let weight = group.share_pct.max(0.1) / group_weight.max(0.1);
                terms
                    .iter()
                    .map(move |(label, value)| (*label, value * weight))
            })
            .collect();
        let approval_blend = 0.18 + (over_laffer_stress * 0.012).min(0.22);
        let welfare_felt_retirees = self.welfare_felt(Some(SocialGroupId::Retirees));
        for (group, terms) in self.social_groups.iter_mut().zip(&group_terms) {
            let mut disposable = base_disposable;
            match group.id {
                SocialGroupId::Workers => {
                    disposable -= (next_unemployment - 6.0).max(0.0) * 0.6;
                }
                SocialGroupId::Business => {
                    disposable += (24.0 - self.corporate_tax) * 0.4;
                }
                SocialGroupId::Retirees => {
                    disposable += (welfare_felt_retirees - 12.0) * 0.6;
                }
                _ => {}
            }
            let target = clamp(report::total(terms), 5.0, 96.0);
            group.approval = round2(clamp(
                group.approval * (1.0 - approval_blend) + target * approval_blend,
                5.0,
                98.0,
            ));
            group.disposable_income_idx = round2(clamp(
                group.disposable_income_idx * 0.75 + disposable * 0.25,
                50.0,
                135.0,
            ));
            group.strike_risk = round2(clamp(
                (52.0 - group.approval) * 1.45
                    + (96.0 - group.disposable_income_idx).max(0.0) * 1.15
                    + (self.electricity_price_idx - 122.0).max(0.0) * 0.32
                    + income_excess * 1.4
                    + vat_excess * 1.1
                    - self.budget_security * 2.0,
                0.0,
                100.0,
            ));
            if detailed
                && triggered.is_none()
                && group.strike_risk > 65.0
                && !self.strikes.iter().any(|strike| strike.group == group.id)
            {
                let chance = clamp((group.strike_risk - 60.0) / 110.0, 0.08, 0.48);
                if rng() < chance {
                    triggered = Some(ActiveStrike {
                        group: group.id,
                        days_left: 18 + (rng() * 16.0).floor() as u32,
                        intensity: round2(clamp(group.strike_risk / 120.0, 0.35, 0.85)),
                        sector: strike_sector(group.id).to_string(),
                    });
                }
            }
        }
        if let Some(strike) = triggered {
            self.strikes.push(strike);
        }
        // Extreme over-Laffer taxation erodes governing coalition polling and fuels opposition (#42).
        if over_laffer_stress > 0.0 && !self.parties.is_empty() {
            let poll_shift = clamp(over_laffer_stress * 0.12, 0.15, 2.4);
            self.shift_polls_against_coalition(poll_shift);
        }
        let next_approval = weighted_approval(&self.social_groups);
        let target_unrest = clamp(
            (54.0 - next_approval) * 1.15
                + (next_inflation - 3.5).max(0.0) * 2.5
                + (next_unemployment - 8.0).max(0.0) * 1.8
                + deficit * 95.0
                + over_laffer_stress * 0.9
                + self.strikes.len() as f64 * 10.0
                - self.budget_security * 2.8
                - self.welfare_calm() * 0.65
                + self.cab_unrest * 0.55,
            0.0,
            100.0,
        );
        let next_unrest = round2(self.unrest_pct * 0.68 + target_unrest * 0.32);
        let target_stability = clamp(
            56.0 + (next_approval - 50.0) * 0.45 - next_unrest * 0.5 + self.budget_security * 2.2
                - self.war_count * 14.0
                - (self.spread_bps - 220.0).max(0.0) * 0.04
                + self.law_effects().stability * 0.6
                + self.cab_stability * 0.55
                + self.doctrine.stability
                + treaty.stability,
            5.0,
            99.0,
        );
        let next_stability = round2(self.stability_pct * 0.78 + target_stability * 0.22);
        let defense_coverage =
            self.resources[DEFENSE].production / self.resources[DEFENSE].demand.max(5.0);
        let target_mil = clamp(
            24.0 + self.budget_defense * 9.5
                + if self.has_law("defense_modernization") {
                    10.0
                } else {
                    0.0
                }
                + (defense_coverage * 12.0).min(18.0)
                + self.cab_military * 0.5
                + self.doctrine.military
                + treaty.military,
            10.0,
            100.0,
        );
        self.military_strength = round2(self.military_strength * 0.9 + target_mil * 0.1);
        if self.war_count == 0.0 {
            self.war_exhaustion = round2((self.war_exhaustion - 4.0).max(0.0));
        }
        recover_forces(self);

        self.gdp_b = next_gdp;
        self.gdp_growth_pct = next_growth;
        self.inflation_pct = next_inflation;
        self.unemployment_pct = next_unemployment;
        self.treasury_b = next_treasury;
        self.debt_to_gdp_pct = next_debt;
        self.approval_pct = next_approval;
        self.unrest_pct = next_unrest;
        self.stability_pct = next_stability;
        self.recent_tax_hikes = absorb_tax_hikes(self.recent_tax_hikes);
        self.default_spread_bps =
            (self.default_spread_bps - DEFAULT_SPREAD_FADE_BPS_PER_MONTH).max(0.0);
        self.refresh_default_memory(day);
        self.advance_sector_plans();
        self.reroute_hubs();
        self.recalculate(market, day, month, treaty);
        self.log_sector_plans(&paid_plans);
        if detailed {
            // The balance just booked, not the forecast for next month.
            let terms = MonthTerms::new(
                [balance, next_inflation, next_growth, next_approval],
                &inflation_terms,
                &growth_terms,
                &approval_terms,
                &balance_terms,
            );
            self.month_report = self
                .month_terms
                .as_ref()
                .map(|before| report::month_report(before, &terms, approval_blend))
                .unwrap_or_default();
            self.month_terms = Some(terms);
            let year = crate::game::GameClock { day }.date_parts().0;
            let point = HistoryPoint {
                day: day as i32,
                label: format!("{} {:02}", MONTHS_IT[month as usize % 12], year % 100),
                gdp_b: self.gdp_b,
                gdp_growth_pct: self.gdp_growth_pct,
                approval_pct: self.approval_pct,
                energy_ratio_pct: round2(self.energy_reserve_ratio * 100.0),
                inflation_pct: self.inflation_pct,
                debt_to_gdp_pct: self.debt_to_gdp_pct,
                monthly_balance_b: self.monthly_balance_b,
                unemployment_pct: self.unemployment_pct,
            };
            self.history.push(point);
            if self.history.len() > 48 {
                let excess = self.history.len() - 48;
                self.history.drain(0..excess);
            }
            self.causal_log = build_causal_log(self, eu_dividend, day);
        } else {
            self.causal_log = build_causal_log(self, eu_dividend, day);
        }
    }
}

pub(crate) fn strike_sector(group: SocialGroupId) -> &'static str {
    match group {
        SocialGroupId::Workers => "Industria & Trasporti",
        SocialGroupId::Farmers => "Agricoltura & Logistica",
        SocialGroupId::Business => "Serrata Imprese & Servizi",
        _ => "Servizi Pubblici",
    }
}

pub(crate) fn strike_sector_for(strike: &ActiveStrike) -> &str {
    if strike.sector.is_empty() {
        strike_sector(strike.group)
    } else {
        &strike.sector
    }
}

type FreshGlobeNation = (Added<Nation>, With<crate::countries::GlobeSurface>);

fn attach_world_economies(
    mut commands: Commands,
    nations: Query<(Entity, &Nation), FreshGlobeNation>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    let snapshot = crate::economy::opening_snapshot(player_iso, true);
    for (entity, nation) in &nations {
        if let Some(economy) = snapshot
            .nations
            .iter()
            .find(|economy| economy.iso_num == nation.iso_num)
        {
            commands.entity(entity).insert(economy.clone());
        }
    }
}

fn hash_iso_js(iso: &str) -> u32 {
    // Web `hashIso` (world2026.ts:2893): FNV over UTF-16 code units with
    // JS int32 bitwise semantics, then Math.abs of the signed result.
    let mut hash = 2_166_136_261u32 as i32;
    for unit in iso.encode_utf16() {
        hash ^= i32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash.unsigned_abs()
}

fn seeded_unit(iso: &str, salt: u32) -> f64 {
    (hash_iso_js(&format!("{iso}:{salt}")) % 10_000) as f64 / 10_000.0
}

#[allow(clippy::too_many_arguments)]
fn seed_initial_history(
    iso: &str,
    gdp_b: f64,
    gdp_growth_pct: f64,
    approval_pct: f64,
    energy_reserve_ratio: f64,
    inflation_pct: f64,
    debt_to_gdp_pct: f64,
    monthly_balance_b: f64,
    unemployment_pct: f64,
) -> Vec<HistoryPoint> {
    let labels = ["Lug 25", "Ago 25", "Set 25", "Ott 25", "Nov 25", "Dic 25"];
    let days = [-155, -124, -93, -62, -31, 0];
    let monthly_growth = gdp_growth_pct / 100.0 / 12.0;
    let phase = seeded_unit(iso, 77) * std::f64::consts::PI * 2.0;
    labels
        .iter()
        .enumerate()
        .map(|(idx, label)| {
            let steps_back = (labels.len() - 1 - idx) as f64;
            let wave = if steps_back == 0.0 {
                0.0
            } else {
                (phase + idx as f64 * 1.15).sin()
            };
            HistoryPoint {
                day: days[idx],
                label: (*label).to_string(),
                gdp_b: round1(gdp_b / (1.0 + monthly_growth).powf(steps_back)),
                gdp_growth_pct: round2(
                    gdp_growth_pct + if steps_back == 0.0 { 0.0 } else { wave * 0.18 },
                ),
                approval_pct: round1(clamp(
                    approval_pct
                        + if steps_back == 0.0 {
                            0.0
                        } else {
                            wave * 1.9 - steps_back * 0.15
                        },
                    15.0,
                    92.0,
                )),
                energy_ratio_pct: round1(clamp(
                    energy_reserve_ratio * 100.0
                        + if steps_back == 0.0 {
                            0.0
                        } else {
                            steps_back * 0.45 + wave * 1.1
                        },
                    65.0,
                    165.0,
                )),
                inflation_pct: round2(
                    (inflation_pct
                        + if steps_back == 0.0 {
                            0.0
                        } else {
                            steps_back * 0.08 + wave * 0.15
                        })
                    .max(0.2),
                ),
                debt_to_gdp_pct: round1(
                    (debt_to_gdp_pct - steps_back * 0.15
                        + if steps_back == 0.0 { 0.0 } else { wave * 0.3 })
                    .max(5.0),
                ),
                monthly_balance_b: round2(
                    monthly_balance_b
                        * if steps_back == 0.0 {
                            1.0
                        } else {
                            0.96 + wave * 0.06
                        },
                ),
                unemployment_pct: round1(
                    (unemployment_pct + if steps_back == 0.0 { 0.0 } else { wave * 0.18 }).max(0.4),
                ),
            }
        })
        .collect()
}

fn custom_causal_log(iso: &str) -> Option<Vec<CausalInsight>> {
    let make =
        |id: &str, category: CausalCategory, headline: &str, detail: &str, impact: CausalImpact| {
            CausalInsight {
                id: id.to_string(),
                category,
                headline: headline.to_string(),
                detail: detail.to_string(),
                impact,
            }
        };
    match iso {
        "380" => Some(vec![
            make(
                "it_init_energy",
                CausalCategory::Energy,
                "Margine elettrico stretto (104%): forte esposizione al gas",
                "Oltre metà della generazione stabile dipende dal gas importato (Algeria, Norvegia, Qatar). Senza nuovi impianti rinnovabili o la legge sul nucleare SMR, i picchi di domanda rischiano di alzare le bollette.",
                CausalImpact::Negative,
            ),
            make(
                "it_init_debt",
                CausalCategory::Economy,
                "Debito al 137% del PIL e Spread BTP-Bund a 128 punti",
                "Il servizio del debito assorbe circa $9B al mese. Crescita industriale e disciplina fiscale sono decisive per evitare tensioni sui titoli di Stato.",
                CausalImpact::Neutral,
            ),
            make(
                "it_init_mfg",
                CausalCategory::Economy,
                "Export manifatturiero e agroalimentare trainano la bilancia commerciale",
                "Meccanica, farmaceutica, difesa e Made in Italy mantengono l’Italia seconda potenza manifatturiera europea, sostenendo l’occupazione al Nord e al Centro.",
                CausalImpact::Positive,
            ),
        ]),
        "643" => Some(vec![
            make(
                "ru_init_war",
                CausalCategory::Diplomacy,
                "Economia di guerra e sanzioni occidentali al quarto anno",
                "La spesa militare al 6.8% del PIL sostiene l’industria bellica ma alimenta l’inflazione al 7.8% e l’isolamento dai mercati tecnologici occidentali.",
                CausalImpact::Negative,
            ),
            make(
                "ru_init_energy",
                CausalCategory::Energy,
                "Export energetico riorientato verso Cina, India e Turchia",
                "Gasdotti e petrolio asiatico garantiscono valuta estera ma a prezzi scontati rispetto ai vecchi contratti europei.",
                CausalImpact::Neutral,
            ),
            make(
                "ru_init_labor",
                CausalCategory::Economy,
                "Carenza di manodopera industriale e tassi elevati",
                "La disoccupazione ai minimi storici (2.9%) nasconde un deficit di lavoratori qualificati nei settori civili.",
                CausalImpact::Negative,
            ),
        ]),
        "804" => Some(vec![
            make(
                "ua_init_grid",
                CausalCategory::Energy,
                "Rete elettrica sotto deficit critico (88%) per i danni bellici",
                "Gli attacchi alle infrastrutture termoelettriche costringono a importazioni di emergenza dall’UE e rendono prioritaria la generazione distribuita.",
                CausalImpact::Negative,
            ),
            make(
                "ua_init_war",
                CausalCategory::Diplomacy,
                "Conflitto aperto sul fronte orientale e mobilitazione totale",
                "La spesa per la difesa supera l’11% del PIL; il sostegno finanziario e militare di UE e Stati Uniti resta vitale per la tenuta dello Stato.",
                CausalImpact::Negative,
            ),
            make(
                "ua_init_agro",
                CausalCategory::Economy,
                "Corridoio cerealicolo del Mar Nero operativo",
                "L’export agricolo e la rapida crescita dell’industria droni/difesa sostengono la ripresa produttiva.",
                CausalImpact::Positive,
            ),
        ]),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn default_causal_log(
    iso: &str,
    name: &str,
    energy_reserve_ratio: f64,
    debt_to_gdp_pct: f64,
    spread_bps: f64,
    inflation_pct: f64,
    gdp_growth_pct: f64,
    trade_balance_b: f64,
    unemployment_pct: f64,
    alliances: &[String],
) -> Vec<CausalInsight> {
    let mut insights = Vec::new();
    if energy_reserve_ratio < 0.98 {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_en"),
            category: CausalCategory::Energy,
            headline: format!(
                "Deficit energetico ({}%): rete vulnerabile",
                js_round(energy_reserve_ratio * 100.0)
            ),
            detail: format!("La capacità elettrica di {name} è inferiore alla domanda di picco. Investire subito in nuove centrali evita blackout e frenate industriali."),
            impact: CausalImpact::Negative,
        });
    } else if energy_reserve_ratio < 1.07 {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_en"),
            category: CausalCategory::Energy,
            headline: format!(
                "Margine elettrico contenuto ({}%)",
                js_round(energy_reserve_ratio * 100.0)
            ),
            detail: format!("La rete di {name} copre i consumi ma con scarsa riserva. La crescita economica richiederà nuova potenza installata entro l’anno."),
            impact: CausalImpact::Neutral,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_en"),
            category: CausalCategory::Energy,
            headline: format!(
                "Rete elettrica solida ({}% riserva)",
                js_round(energy_reserve_ratio * 100.0)
            ),
            detail: format!("{name} dispone di margine energetico adeguato per sostenere l’espansione industriale e contenere i costi in bolletta."),
            impact: CausalImpact::Positive,
        });
    }
    if inflation_pct >= 8.0 {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_macro"),
            category: CausalCategory::Economy,
            headline: format!(
                "Inflazione elevata al {:.1}% erode il potere d’acquisto",
                inflation_pct
            ),
            detail: "Il carovita pesa su famiglie e lavoratori, aumentando il rischio di tensioni sociali e scioperi se non compensato da misure mirate.".into(),
            impact: CausalImpact::Negative,
        });
    } else if debt_to_gdp_pct >= 100.0 {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_macro"),
            category: CausalCategory::Economy,
            headline: format!(
                "Debito pubblico al {}% del PIL (Spread {} pb)",
                js_round(debt_to_gdp_pct),
                format_number(spread_bps)
            ),
            detail: format!("Gli interessi sul debito restringono lo spazio fiscale di {name}: mantenere la fiducia dei mercati resta decisivo."),
            impact: CausalImpact::Neutral,
        });
    } else if gdp_growth_pct >= 3.0 {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_macro"),
            category: CausalCategory::Economy,
            headline: format!(
                "Espansione economica vivace (+{:.1}%/anno)",
                gdp_growth_pct
            ),
            detail: format!("Domanda interna e investimenti spingono il PIL di {name}, generando entrate fiscali aggiuntive ma maggiore richiesta di energia."),
            impact: CausalImpact::Positive,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_macro"),
            category: CausalCategory::Economy,
            headline: format!(
                "Crescita moderata (+{:.1}%) e inflazione al {:.1}%",
                gdp_growth_pct, inflation_pct
            ),
            detail: format!("Il quadro macroeconomico di {name} è stabile, con margini di riforma su fiscalità, produttività e infrastrutture."),
            impact: CausalImpact::Neutral,
        });
    }
    if trade_balance_b >= 0.0 {
        let alliance_part = if alliances.is_empty() {
            String::new()
        } else {
            format!(" nell’ambito di {}", alliances.join(", "))
        };
        insights.push(CausalInsight {
            id: format!("cl_{iso}_trade"),
            category: CausalCategory::Diplomacy,
            headline: "Surplus commerciale e integrazione nelle filiere globali".into(),
            detail: format!(
                "Le esportazioni sostengono la valuta e le imprese nazionali{alliance_part}."
            ),
            impact: CausalImpact::Positive,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("cl_{iso}_trade"),
            category: CausalCategory::Social,
            headline: format!(
                "Disoccupazione al {:.1}% e dipendenza da importazioni",
                unemployment_pct
            ),
            detail: "Rafforzare filiere locali, istruzione e accordi commerciali può ridurre la vulnerabilità agli shock esteri.".into(),
            impact: CausalImpact::Neutral,
        });
    }
    insights
}

/// "Perché sta cambiando", from the same figures the panel shows: the log stored in
/// the nation is only written at month end (#183).
pub(crate) fn live_causal_log(
    nation: &NationEconomy,
    diplomacy: &DiplomacyState,
    day: u32,
) -> Vec<CausalInsight> {
    build_causal_log(
        nation,
        diplomacy.eu_federated && nation.has_alliance("UE"),
        day,
    )
}

fn build_causal_log(
    nation: &NationEconomy,
    eu_federated_with_ue: bool,
    day: u32,
) -> Vec<CausalInsight> {
    let mut insights = Vec::new();
    // 1. Energy
    if nation.energy_reserve_ratio < 0.98 {
        insights.push(CausalInsight {
            id: format!("causal_energy_{day}"),
            category: CausalCategory::Energy,
            headline: format!(
                "Deficit elettrico del {}% (prezzo indice {})",
                js_round((1.0 - nation.energy_reserve_ratio) * 100.0),
                js_round(nation.electricity_price_idx)
            ),
            detail: format!(
                "La domanda ({:.1} GW) supera la fornitura ({:.1} GW): l’elettricità cara frena manifattura e tech, spinge l’inflazione e aumenta le proteste.",
                nation.energy_demand_gw,
                nation.energy_available_gw()
            ),
            impact: CausalImpact::Negative,
        });
    } else if nation.energy_reserve_ratio >= 1.08 {
        insights.push(CausalInsight {
            id: format!("causal_energy_{day}"),
            category: CausalCategory::Energy,
            headline: format!(
                "Rete elettrica in surplus (+{}%)",
                js_round((nation.energy_reserve_ratio - 1.0) * 100.0)
            ),
            detail: format!(
                "Energia abbondante ({:.1} GW vs {:.1} GW) mantiene le bollette basse (indice {}) e sostiene l’industria.",
                nation.energy_available_gw(),
                nation.energy_demand_gw,
                js_round(nation.electricity_price_idx)
            ),
            impact: CausalImpact::Positive,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("causal_energy_{day}"),
            category: CausalCategory::Energy,
            headline: format!(
                "Equilibrio energetico sottile ({}%)",
                js_round(nation.energy_reserve_ratio * 100.0)
            ),
            detail: format!(
                "La capacità copre appena i picchi stagionali ({:.1} / {:.1} GW). Nuove centrali eviterebbero rincari improvvisi.",
                nation.energy_available_gw(),
                nation.energy_demand_gw
            ),
            impact: CausalImpact::Neutral,
        });
    }
    // 2. GDP
    if nation.gdp_growth_pct >= 2.0 {
        insights.push(CausalInsight {
            id: format!("causal_gdp_{day}"),
            category: CausalCategory::Economy,
            headline: format!("PIL in espansione (+{:.2}%/anno)", nation.gdp_growth_pct),
            detail: format!(
                "Investimenti pubblici, filiere produttive attive e {} partner commerciali sostengono occupazione e gettito fiscale.",
                nation.partner_isos.len()
            ),
            impact: CausalImpact::Positive,
        });
    } else if nation.gdp_growth_pct < 0.4 {
        insights.push(CausalInsight {
            id: format!("causal_gdp_{day}"),
            category: CausalCategory::Economy,
            headline: format!("Economia in frenata ({:.2}%/anno)", nation.gdp_growth_pct),
            detail: format!(
                "La combinazione tra costi energetici (indice {}), spread ({} pb) e pressione fiscale rallenta gli investimenti delle imprese.",
                js_round(nation.electricity_price_idx),
                js_round(nation.spread_bps)
            ),
            impact: CausalImpact::Negative,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("causal_gdp_{day}"),
            category: CausalCategory::Economy,
            headline: format!(
                "Crescita moderata del PIL (+{:.2}%/anno)",
                nation.gdp_growth_pct
            ),
            detail: format!(
                "Disoccupazione al {:.1}% e bilancia commerciale mensile di {}.",
                nation.unemployment_pct,
                format_billions(nation.trade_balance_b)
            ),
            impact: CausalImpact::Neutral,
        });
    }
    // 3. Spread / fiscal
    if nation.spread_bps > 200.0 || nation.monthly_balance_b < -nation.gdp_b * 0.004 {
        insights.push(CausalInsight {
            id: format!("causal_spread_{day}"),
            category: CausalCategory::Economy,
            headline: format!(
                "Pressione sui conti: Spread a {} pb",
                js_round(nation.spread_bps)
            ),
            detail: format!(
                "Debito al {:.1}% del PIL e interessi di {}/mese pesano sul saldo mensile ({}).",
                nation.debt_to_gdp_pct,
                format_billions(nation.monthly_interest_b),
                format_billions(nation.monthly_balance_b)
            ),
            impact: CausalImpact::Negative,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("causal_spread_{day}"),
            category: CausalCategory::Economy,
            headline: format!(
                "Mercati fiduciosi: Spread contenuto ({} pb)",
                js_round(nation.spread_bps)
            ),
            detail: format!(
                "Il costo del debito resta gestibile ({}/mese) con saldo mensile di {}.",
                format_billions(nation.monthly_interest_b),
                format_billions(nation.monthly_balance_b)
            ),
            impact: CausalImpact::Positive,
        });
    }
    // 4. Inflation
    if nation.inflation_pct > 4.2 {
        insights.push(CausalInsight {
            id: format!("causal_infl_{day}"),
            category: CausalCategory::Economy,
            headline: format!("Inflazione elevata al {:.1}%", nation.inflation_pct),
            detail: format!(
                "I rincari su energia, IVA ({:.1}%) e filiera alimentare erodono il potere d’acquisto di famiglie e pensionati.",
                nation.vat_tax
            ),
            impact: CausalImpact::Negative,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("causal_infl_{day}"),
            category: CausalCategory::Economy,
            headline: format!("Prezzi sotto controllo (inflazione {:.1}%)", nation.inflation_pct),
            detail: "La stabilità dei prezzi protegge il reddito disponibile del ceto medio e contiene le tensioni salariali.".into(),
            impact: CausalImpact::Positive,
        });
    }
    // 5. Social
    let mut weakest = nation.social_groups.first();
    let mut strongest = nation.social_groups.first();
    for group in &nation.social_groups {
        if weakest.is_none_or(|current| group.approval < current.approval) {
            weakest = Some(group);
        }
        if strongest.is_none_or(|current| group.approval > current.approval) {
            strongest = Some(group);
        }
    }
    let weak_name = weakest
        .map(|group| social_group_meta(group.id).name)
        .unwrap_or("lavoratori");
    let strongest_name = strongest
        .map(|group| social_group_meta(group.id).name)
        .unwrap_or("cittadini");
    let weak_approval = weakest
        .map(|group| js_round(group.approval))
        .unwrap_or(40.0);
    let strongest_approval = strongest
        .map(|group| js_round(group.approval))
        .unwrap_or(60.0);
    if nation.unrest_pct > 40.0 || !nation.strikes.is_empty() {
        insights.push(CausalInsight {
            id: format!("causal_social_{day}"),
            category: CausalCategory::Social,
            headline: format!(
                "Tensioni sociali al {}% ({} scioperi attivi)",
                js_round(nation.unrest_pct),
                nation.strikes.len()
            ),
            detail: format!(
                "Malcontento concentrato tra {weak_name} ({weak_approval}%). Consenso medio al {:.1}%.",
                nation.approval_pct
            ),
            impact: CausalImpact::Negative,
        });
    } else {
        insights.push(CausalInsight {
            id: format!("causal_social_{day}"),
            category: CausalCategory::Social,
            headline: format!("Clima sociale stabile (consenso {:.1}%)", nation.approval_pct),
            detail: format!(
                "Forte sostegno da {strongest_name} ({strongest_approval}%), mentre {weak_name} restano da monitorare ({weak_approval}%)."
            ),
            impact: if nation.approval_pct >= 52.0 {
                CausalImpact::Positive
            } else {
                CausalImpact::Neutral
            },
        });
    }
    // 6. Cabinet
    if !nation.politicians.is_empty() {
        let cabinet = crate::cabinet::compute_modifiers(nation);
        if cabinet.active_scandals > 0 {
            insights.push(CausalInsight {
                id: format!("causal_cab_scandal_{day}"),
                category: CausalCategory::Politics,
                headline: format!(
                    "Scandalo nel Consiglio dei Ministri ({} caso attivo)",
                    cabinet.active_scandals
                ),
                detail: "Le polemiche su un membro del Governo erodono consenso e stabilità: intervieni dalla scheda Governo per chiudere la crisi.".into(),
                impact: CausalImpact::Negative,
            });
        } else if cabinet.filled_ministries < cabinet.total_ministries {
            let vacancies = cabinet.total_ministries - cabinet.filled_ministries;
            insights.push(CausalInsight {
                id: format!("causal_cab_vacant_{day}"),
                category: CausalCategory::Politics,
                headline: format!(
                    "{vacancies} {} nel Governo",
                    if vacancies == 1 {
                        "ministero vacante"
                    } else {
                        "ministeri vacanti"
                    }
                ),
                detail: "I dicasteri scoperti riducono l’efficacia amministrativa e rallentano l’azione dell’Esecutivo.".into(),
                impact: CausalImpact::Negative,
            });
        } else if cabinet.avg_competence >= 78.0 {
            let gdp_delta = format!("{:.2}", cabinet.gdp_growth_delta);
            insights.push(CausalInsight {
                id: format!("causal_cab_strong_{day}"),
                category: CausalCategory::Politics,
                headline: format!(
                    "Esecutivo ad alta competenza ({}/100)",
                    js_round(cabinet.avg_competence)
                ),
                detail: format!(
                    "La squadra di governo contribuisce con {}{}% crescita PIL e {}{} pb sullo spread.",
                    if cabinet.gdp_growth_delta >= 0.0 {
                        "+"
                    } else {
                        ""
                    },
                    gdp_delta,
                    if cabinet.spread_delta_bps <= 0.0 {
                        ""
                    } else {
                        "+"
                    },
                    js_round(cabinet.spread_delta_bps)
                ),
                impact: CausalImpact::Positive,
            });
        }
    }
    // 7. War / EU dividend
    if nation.war_count > 0.0 {
        insights.push(CausalInsight {
            id: format!("causal_war_{day}"),
            category: CausalCategory::Diplomacy,
            headline: format!("Economia di guerra attiva ({} fronti)", nation.war_count),
            detail: format!(
                "Spese militari straordinarie, sanzioni e logoramento bellico ({}%) penalizzano crescita e stabilità.",
                js_round(nation.war_exhaustion)
            ),
            impact: CausalImpact::Negative,
        });
    } else if eu_federated_with_ue {
        insights.push(CausalInsight {
            id: format!("causal_eu_{day}"),
            category: CausalCategory::Diplomacy,
            headline: "Dividendo degli Stati Uniti d’Europa".into(),
            detail: "L’integrazione federale abbatte lo spread e aggiunge slancio strutturale al PIL e agli scambi continentali.".into(),
            impact: CausalImpact::Positive,
        });
    }
    insights.truncate(6);
    insights
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

pub(crate) fn format_billions(value: f64) -> String {
    let abs = value.abs();
    let sign = if value < 0.0 { "-" } else { "" };
    if (0.0005..0.1).contains(&abs) {
        // Scaled amounts of a small economy (#219): "$0.00B" would hide the price.
        format!("{sign}${:.0}M", abs * 1000.0)
    } else if abs >= 1000.0 {
        format!("{sign}${:.2}T", abs / 1000.0)
    } else if abs >= 10.0 {
        format!("{sign}${:.1}B", abs)
    } else {
        format!("{sign}${:.2}B", abs)
    }
}

pub(crate) fn format_signed_billions(value: f64) -> String {
    let prefix = if value > 0.0 { "+" } else { "" };
    format!("{prefix}{}", format_billions(value))
}

/// Laffer curve peaks per tax instrument (web `LAFFER_PEAKS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LafferPeaks {
    pub income: f64,
    pub corporate: f64,
    pub vat: f64,
    pub tariffs: f64,
    pub wealth: f64,
}

pub const LAFFER_PEAKS: LafferPeaks = LafferPeaks {
    income: 40.0,
    corporate: 32.0,
    vat: 24.0,
    tariffs: 22.0,
    wealth: 8.0,
};

impl LafferPeaks {
    /// Peak for a UI tax key (`income`/`incomeTax`, `corporate`/`corporateTax`, ...).
    pub fn for_key(&self, key: &str) -> Option<f64> {
        match key {
            "income" | "incomeTax" => Some(self.income),
            "corporate" | "corporateTax" => Some(self.corporate),
            "vat" | "vatTax" => Some(self.vat),
            "tariffs" => Some(self.tariffs),
            "wealth" | "wealthTax" => Some(self.wealth),
            _ => None,
        }
    }

    pub fn over_count(
        &self,
        income: f64,
        corporate: f64,
        vat: f64,
        tariffs: f64,
        wealth: f64,
    ) -> u32 {
        [
            (income, self.income),
            (corporate, self.corporate),
            (vat, self.vat),
            (tariffs, self.tariffs),
            (wealth, self.wealth),
        ]
        .into_iter()
        .filter(|(rate, peak)| *rate > *peak)
        .count() as u32
    }
}

/// True bell-shaped Laffer curve (#42): monotonic up to `peak`, then
/// non-linear tax evasion and shadow-economy erosion reduce effective revenue
/// below `peak` when rates exceed the optimal threshold.
pub fn laffer_rate(rate: f64, peak: f64) -> f64 {
    if rate <= peak || peak <= 0.0 {
        return rate;
    }
    let rel = (rate - peak) / peak;
    let compliance = (1.0 / (1.0 + rel + 2.4 * rel * rel)).max(0.28);
    round2(rate * compliance)
}

impl NationEconomy {
    /// Non-linear GDP growth contraction when taxes exceed Laffer peaks (#42):
    /// captures domestic consumption collapse, disincentive to work/invest and
    /// capital flight beyond optimal rates. Zero when all rates are <= peak.
    pub(crate) fn extreme_tax_growth_drag(&self) -> f64 {
        let income_ex = (self.income_tax - LAFFER_PEAKS.income).max(0.0);
        let corp_ex = (self.corporate_tax - LAFFER_PEAKS.corporate).max(0.0);
        let vat_ex = (self.vat_tax - LAFFER_PEAKS.vat).max(0.0);
        let wealth_ex = (self.wealth_tax - LAFFER_PEAKS.wealth).max(0.0);
        -(income_ex * 0.14
            + income_ex * income_ex * 0.008
            + corp_ex * 0.16
            + vat_ex * 0.12
            + wealth_ex * 0.12)
    }

    /// Growth lost while the country absorbs a very large tax rise (#189).
    fn tax_shock_growth(&self) -> f64 {
        tax_shock_growth(&self.recent_tax_hikes)
    }

    fn tax_shock_approval(&self) -> f64 {
        tax_shock_approval(&self.recent_tax_hikes)
    }

    /// Shifts coalition party polling toward opposition parties, keeping total = 100%.
    pub(crate) fn shift_polls_against_coalition(&mut self, swing_pct: f64) {
        if swing_pct <= 0.0 || self.parties.len() < 2 {
            return;
        }
        let gov_count = self.parties.iter().filter(|p| p.in_coalition).count();
        let opp_count = self.parties.len().saturating_sub(gov_count);
        if gov_count == 0 || opp_count == 0 {
            return;
        }
        let gov_drop = swing_pct / gov_count as f64;
        let opp_gain = swing_pct / opp_count as f64;
        for party in &mut self.parties {
            if party.in_coalition {
                party.support_pct = clamp(party.support_pct - gov_drop, 3.0, 64.0);
            } else {
                party.support_pct = clamp(party.support_pct + opp_gain, 3.0, 64.0);
            }
        }
        let total: f64 = self.parties.iter().map(|p| p.support_pct).sum();
        if total > 0.0 {
            for party in &mut self.parties {
                party.support_pct = round2((party.support_pct / total) * 100.0);
            }
            let drift = round2(100.0 - self.parties.iter().map(|p| p.support_pct).sum::<f64>());
            if let Some(first) = self.parties.first_mut() {
                first.support_pct = round2(first.support_pct + drift);
            }
        }
    }
}

/// Web `makeFactor`: rounds the delta and classifies the tone, optionally
/// inverting good/bad (higher spread/debt deltas are negative).
pub fn make_factor(label: &str, delta: f64, formatted: String, invert_good: bool) -> KpiFactor {
    let is_pos = delta > 0.0;
    let is_neg = delta < 0.0;
    let tone = if !is_pos && !is_neg {
        KpiTone::Neutral
    } else if invert_good {
        if is_pos {
            KpiTone::Negative
        } else {
            KpiTone::Positive
        }
    } else if is_pos {
        KpiTone::Positive
    } else {
        KpiTone::Negative
    };
    KpiFactor {
        label: label.to_string(),
        delta: round2(delta),
        formatted,
        tone,
    }
}

fn sort_by_magnitude(mut factors: Vec<KpiFactor>) -> Vec<KpiFactor> {
    factors.sort_by(|left, right| {
        right
            .delta
            .abs()
            .partial_cmp(&left.delta.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    factors.truncate(6);
    factors
}

/// Web `computeNationBreakdowns`: transparent KPI factors for the HUD surfaces
/// (GDP, treasury, debt/spread, energy grid, approval). Pure over the passed
/// nation slice/diplomacy/wars so it works for any nation and never reads the
/// global player for sanctions.
pub fn compute_nation_breakdowns(
    nation: &NationEconomy,
    nations: &[NationEconomy],
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
) -> NationKpiBreakdowns {
    let owned_grid;
    let grid = if nations.iter().any(|entry| entry.iso_num == nation.iso_num) {
        grid_snapshot(nations)
    } else {
        owned_grid = grid_snapshot(std::slice::from_ref(nation));
        owned_grid
    };
    let treaty_mods = treaty_mods_with(&nation.iso_num, &grid, wars, &diplomacy.treaties);
    let law_effects = nation.law_effects();
    let cab = (!nation.politicians.is_empty()).then(|| crate::cabinet::compute_modifiers(nation));
    let strike_intensity = nation.strike_intensity();
    let war_count = nation.war_count;
    let sanction_trade = nation.sanction_trade;
    let sanction_finance = nation.sanction_finance;
    let deficit_pct = (1.0 - nation.energy_reserve_ratio).max(0.0);
    let eu_federated = diplomacy.eu_federated;

    // 1. GDP Growth Breakdown
    let mut gdp_factors: Vec<KpiFactor> = Vec::new();
    let gdp_per_capita_k = nation.gdp_b / nation.population_m.max(0.2);
    let convergence_base = round2(0.72 + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5));
    gdp_factors.push(make_factor(
        "Base strutturale economia",
        convergence_base,
        format!("+{convergence_base:.2}%"),
        false,
    ));

    let energy_growth_impact = round2(if deficit_pct > 0.0 {
        -(deficit_pct * 14.5 + ((nation.electricity_price_idx - 110.0).max(0.0) / 100.0) * 1.2)
    } else if nation.energy_reserve_ratio >= 1.07 {
        0.18
    } else {
        -(nation.electricity_price_idx - 108.0).max(0.0) * 0.011
    });
    if energy_growth_impact.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            if deficit_pct > 0.0 {
                "Deficit e caro energia"
            } else {
                "Sicurezza rete elettrica"
            },
            energy_growth_impact,
            format!("{:+.2}%", energy_growth_impact),
            false,
        ));
    }

    let avg_industrial_shortage = (nation.resources[MANUFACTURING].shortage_pct
        + nation.resources[TECH].shortage_pct
        + nation.resources[MINERALS].shortage_pct
        + nation.resources[SERVICES].shortage_pct)
        / 4.0;
    let supply_chain_drag = round2(-avg_industrial_shortage * 0.055);
    if supply_chain_drag.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            "Carenze filiere industriali",
            supply_chain_drag,
            format!("{supply_chain_drag:.2}%"),
            false,
        ));
    }

    let tax_stimulus = round2(
        (24.0 - nation.corporate_tax) * 0.045
            + (30.0 - nation.income_tax) * 0.025
            + nation.extreme_tax_growth_drag(),
    );
    if tax_stimulus.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            if tax_stimulus >= 0.0 {
                "Fisco favorevole a imprese/redditi"
            } else {
                "Pressione fiscale su imprese/redditi"
            },
            tax_stimulus,
            format!("{:+.2}%", tax_stimulus),
            false,
        ));
    }

    let public_inv_stimulus = round2(
        (nation.budget_infrastructure - 3.0) * 0.14
            + (nation.budget_education - 4.5) * 0.09
            + (nation.budget_research - 1.8) * 0.18
            + if nation.research_done[2] { 0.12 } else { 0.0 }
            + ((nation.infrastructure_quality - 55.0) + (nation.education_quality - 55.0)) * 0.0065,
    );
    if public_inv_stimulus.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            "Infrastrutture, istruzione & ricerca",
            public_inv_stimulus,
            format!("{:+.2}%", public_inv_stimulus),
            false,
        ));
    }

    let debt_spread_drag = round2(
        -(nation.debt_to_gdp_pct - 95.0).max(0.0) * 0.0085
            - (nation.spread_bps - 115.0).max(0.0) * 0.005,
    );
    if debt_spread_drag.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            "Peso debito & spread",
            debt_spread_drag,
            format!("{debt_spread_drag:.2}%"),
            false,
        ));
    }

    let trade_geo_boost = round2(
        ((nation.partner_isos.len() as f64) * 0.045).min(0.42)
            + if eu_federated && nation.has_alliance("UE") {
                0.85
            } else {
                0.0
            }
            + treaty_mods.gdp_growth,
    );
    if trade_geo_boost >= 0.03 {
        gdp_factors.push(make_factor(
            "Export, partner & trattati",
            trade_geo_boost,
            format!("+{trade_geo_boost:.2}%"),
            false,
        ));
    }

    let geo_shock_drag =
        round2(-(sanction_trade * 0.55 + war_count * 1.65 + strike_intensity * 1.45));
    if geo_shock_drag <= -0.03 {
        gdp_factors.push(make_factor(
            "Sanzioni, scioperi o conflitti",
            geo_shock_drag,
            format!("{geo_shock_drag:.2}%"),
            false,
        ));
    }

    if law_effects.gdp_growth.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            "Riforme e leggi attive",
            law_effects.gdp_growth,
            format!("{:+.2}%", law_effects.gdp_growth),
            false,
        ));
    }
    let tax_shock_growth = round2(nation.tax_shock_growth());
    if tax_shock_growth <= -0.03 {
        gdp_factors.push(make_factor(
            "Stangata fiscale recente",
            tax_shock_growth,
            format!("{tax_shock_growth:.2}%"),
            false,
        ));
    }
    if nation.doctrine.growth.abs() >= 0.03 {
        gdp_factors.push(make_factor(
            "Dottrina Nazionale",
            nation.doctrine.growth,
            format!("{:+.2}%", nation.doctrine.growth),
            false,
        ));
    }
    if let Some(cab) = cab {
        if cab.gdp_growth_delta.abs() >= 0.03 {
            gdp_factors.push(make_factor(
                "Efficacia Consiglio dei Ministri",
                cab.gdp_growth_delta,
                format!("{:+.2}%", cab.gdp_growth_delta),
                false,
            ));
        }
    }

    let target_growth = clamp(
        convergence_base
            + energy_growth_impact
            + supply_chain_drag
            + tax_stimulus
            + public_inv_stimulus
            + debt_spread_drag
            + trade_geo_boost
            + geo_shock_drag
            + law_effects.gdp_growth
            + nation.doctrine.growth
            + tax_shock_growth
            + cab.map_or(0.0, |cabinet| cabinet.gdp_growth_delta),
        -9.5,
        11.0,
    );

    // 2. Treasury & Monthly Balance Breakdown
    let mut treasury_factors: Vec<KpiFactor> = vec![
        make_factor(
            "Entrate fiscali mensili",
            nation.monthly_revenue_b,
            format!("+{}", format_billions(nation.monthly_revenue_b)),
            false,
        ),
        make_factor(
            "Spesa pubblica & centrali",
            -nation.monthly_expense_b,
            format!("-{}", format_billions(nation.monthly_expense_b)),
            false,
        ),
        make_factor(
            "Interessi sul debito",
            -nation.monthly_interest_b,
            format!("-{}", format_billions(nation.monthly_interest_b)),
            false,
        ),
    ];
    if nation.treaty_flow_b != 0.0 {
        treasury_factors.push(make_factor(
            "Trattati di guerra e presìdi",
            nation.treaty_flow_b,
            format_signed_billions(nation.treaty_flow_b),
            false,
        ));
    }
    let over_laffer_count = LAFFER_PEAKS.over_count(
        nation.income_tax,
        nation.corporate_tax,
        nation.vat_tax,
        nation.tariffs,
        nation.wealth_tax,
    );
    if over_laffer_count > 0 {
        treasury_factors.push(KpiFactor {
            label: format!(
                "{over_laffer_count} {} soglia Laffer",
                if over_laffer_count == 1 {
                    "aliquota oltre"
                } else {
                    "aliquote oltre"
                }
            ),
            delta: -f64::from(over_laffer_count),
            formatted: "Evasione ↑".into(),
            tone: KpiTone::Negative,
        });
    }
    if nation.treasury_b < 0.0 {
        treasury_factors.push(KpiFactor {
            label: "Scoperto di cassa (emissione titoli)".into(),
            delta: nation.treasury_b,
            formatted: format_billions(nation.treasury_b),
            tone: KpiTone::Negative,
        });
    }
    treasury_factors.truncate(5);

    // 3. Sovereign Spread & Debt Breakdown
    let mut spread_factors: Vec<KpiFactor> = Vec::new();
    let monthly_gdp_b = (nation.gdp_b / 12.0).max(0.1);
    let primary_deficit_pct_gdp =
        ((nation.monthly_expense_b - nation.monthly_revenue_b) / monthly_gdp_b) * 100.0;
    let debt_bps = round2(
        (nation.debt_to_gdp_pct - 55.0).max(0.0) * 1.18
            + (nation.debt_to_gdp_pct - 120.0).max(0.0) * 1.28,
    );
    if debt_bps >= 2.0 {
        spread_factors.push(make_factor(
            &format!("Debito/PIL ({:.0}%)", nation.debt_to_gdp_pct),
            debt_bps,
            format!("+{} pb", js_round(debt_bps)),
            true,
        ));
    }
    let primary_def_bps = round2((primary_deficit_pct_gdp - 0.5).max(0.0) * 14.0);
    if primary_def_bps >= 2.0 {
        spread_factors.push(make_factor(
            "Deficit primario mensile",
            primary_def_bps,
            format!("+{} pb", js_round(primary_def_bps)),
            true,
        ));
    }
    let overdraft_bps = if nation.treasury_b < 0.0 {
        round2((-nation.treasury_b * 1.25).min(180.0))
    } else {
        0.0
    };
    if overdraft_bps >= 2.0 {
        spread_factors.push(make_factor(
            "Scoperto di cassa",
            overdraft_bps,
            format!("+{} pb", js_round(overdraft_bps)),
            true,
        ));
    }
    let social_risk_bps = round2(
        (68.0 - nation.stability_pct).max(0.0) * 1.65 + (nation.unrest_pct - 25.0).max(0.0) * 1.2,
    );
    if social_risk_bps >= 2.0 {
        spread_factors.push(make_factor(
            "Rischio stabilità / tensioni",
            social_risk_bps,
            format!("+{} pb", js_round(social_risk_bps)),
            true,
        ));
    }
    let energy_spread_bps = round2(deficit_pct * 180.0);
    if energy_spread_bps >= 2.0 {
        spread_factors.push(make_factor(
            "Deficit rete elettrica",
            energy_spread_bps,
            format!("+{} pb", js_round(energy_spread_bps)),
            true,
        ));
    }
    let geo_spread_bps = round2(war_count * 90.0 + sanction_finance * 32.0);
    if geo_spread_bps >= 2.0 {
        spread_factors.push(make_factor(
            "Guerra / sanzioni finanziarie",
            geo_spread_bps,
            format!("+{} pb", js_round(geo_spread_bps)),
            true,
        ));
    }
    let growth_spread_bps = round2(-clamp(nation.gdp_growth_pct, -2.0, 4.0) * 9.0);
    if growth_spread_bps.abs() >= 2.0 {
        spread_factors.push(make_factor(
            "Dinamica crescita PIL",
            growth_spread_bps,
            format!(
                "{}{} pb",
                if growth_spread_bps > 0.0 { "+" } else { "" },
                js_round(growth_spread_bps)
            ),
            true,
        ));
    }
    let shield_bps = -(if nation.has_alliance("UE") { 22.0 } else { 0.0 })
        - (if nation.has_alliance("G7") { 12.0 } else { 0.0 })
        - (if nation.has_law("austerity_debt_brake") {
            35.0
        } else {
            0.0
        })
        - (if nation.has_law("eu_fiscal_union") {
            30.0
        } else {
            0.0
        })
        - js_round(treaty_mods.spread_reduction_bps);
    if shield_bps <= -2.0 {
        spread_factors.push(make_factor(
            "Scudo alleanze, leggi & trattati",
            shield_bps,
            format!("{} pb", js_round(shield_bps)),
            true,
        ));
    }
    if let Some(cab) = cab {
        if cab.spread_delta_bps.abs() >= 2.0 {
            spread_factors.push(make_factor(
                "Credibilità Ministero Economia",
                cab.spread_delta_bps,
                format!(
                    "{}{} pb",
                    if cab.spread_delta_bps > 0.0 { "+" } else { "" },
                    js_round(cab.spread_delta_bps)
                ),
                true,
            ));
        }
    }
    for (label, bps) in [
        (
            "Shock di mercato (scenario)",
            nation.scenario_spread_shock_bps,
        ),
        ("Dottrina & Telefono Rosso", nation.nexus_spread_bps_delta),
        ("Memoria del default", nation.default_spread_bps),
    ] {
        if bps.abs() >= 2.0 {
            spread_factors.push(make_factor(label, bps, format!("{bps:+.0} pb"), true));
        }
    }

    // 4. Energy Grid Breakdown
    let month = crate::game::GameClock { day }.month_index();
    let hemi_sign = if nation.lat >= 0.0 { 1.0 } else { -1.0 };
    let abs_lat = nation.lat.abs();
    let season_cos = (2.0 * std::f64::consts::PI * f64::from(month) / 12.0).cos();
    let winter_load = (season_cos * hemi_sign).max(0.0) * 0.048;
    let summer_cooling_load = if abs_lat < 50.0 {
        (-season_cos * hemi_sign).max(0.0) * 0.064
    } else {
        0.0
    };
    let season_pct = js_round((winter_load + summer_cooling_load - 0.008) * 100.0);

    let raw_op_gw: f64 = nation
        .plants
        .iter()
        .filter(|plant| plant.build_days_left == 0)
        .map(|plant| plant.capacity_gw)
        .sum();
    let mut energy_factors: Vec<KpiFactor> = vec![make_factor(
        "Centrali operative",
        raw_op_gw,
        format!("+{raw_op_gw:.1} GW"),
        false,
    )];
    for power in &nation.emergency_power {
        energy_factors.push(make_factor(
            &format!("{} (ancora {}g)", power.source, power.days_left),
            power.gw,
            format!("+{:.2} GW", power.gw),
            false,
        ));
    }
    let derate_gw = round2(
        nation.energy_supply_gw - treaty_mods.energy_bonus_gw - nation.emergency_gw() - raw_op_gw,
    );
    if derate_gw.abs() >= 0.2 {
        energy_factors.push(make_factor(
            if derate_gw < 0.0 {
                "Resa stagionale / gas / siccità"
            } else {
                "Surplus resa eolica/stagionale"
            },
            derate_gw,
            format!("{:+.1} GW", derate_gw),
            false,
        ));
    }
    if treaty_mods.energy_bonus_gw >= 0.1 {
        energy_factors.push(make_factor(
            "Corridoi energetici (trattati)",
            treaty_mods.energy_bonus_gw,
            format!("+{:.1} GW", treaty_mods.energy_bonus_gw),
            false,
        ));
    }
    let demand_label = if season_pct > 1.0 {
        format!(
            "Domanda rete (picco {} +{}%)",
            if winter_load > summer_cooling_load {
                "invernale"
            } else {
                "estivo"
            },
            season_pct
        )
    } else {
        "Domanda elettrica nazionale".into()
    };
    energy_factors.push(make_factor(
        &demand_label,
        nation.ai_datacenter_load_gw - nation.energy_demand_gw,
        format!(
            "-{:.1} GW",
            nation.energy_demand_gw - nation.ai_datacenter_load_gw
        ),
        false,
    ));
    if nation.ai_datacenter_load_gw > 0.0 {
        energy_factors.push(make_factor(
            "Data center AI attivi",
            -nation.ai_datacenter_load_gw,
            format!("-{:.1} GW", nation.ai_datacenter_load_gw),
            false,
        ));
    }
    let strategic_reserve = nation.nexus_reserve_bonus + nation.scenario_reserve_shock;
    if strategic_reserve.abs() >= 0.005 {
        energy_factors.push(make_factor(
            "Dottrina & crisi degli stretti",
            strategic_reserve * nation.energy_demand_gw,
            format!("{:+.0}% riserva", strategic_reserve * 100.0),
            false,
        ));
    }
    for effect in &nation.energy_effects {
        if effect.reserve.abs() >= 0.005 {
            energy_factors.push(make_factor(
                &format!("{} (ancora {}g)", effect.source, effect.days_left),
                effect.reserve * nation.energy_demand_gw,
                format!("{:+.0}% riserva", effect.reserve * 100.0),
                false,
            ));
        }
    }
    if nation.intel_grid_sabotage_days > 0 {
        energy_factors.push(make_factor(
            "Sabotaggio rete attivo",
            -16.0,
            "-16% resa".into(),
            false,
        ));
    }
    if nation.grid_shock {
        energy_factors.push(make_factor(
            "Tempesta solare (rinnovabili)",
            -22.0,
            "-22% solare/eolico".into(),
            false,
        ));
    }
    energy_factors.truncate(6);

    // 5. Public Approval Breakdown
    let mut approval_factors: Vec<KpiFactor> = Vec::new();
    let infl_impact = round2(-(nation.inflation_pct - 2.3).max(0.0) * 2.4);
    if infl_impact <= -0.4 {
        approval_factors.push(make_factor(
            &format!("Inflazione ({:.1}%)", nation.inflation_pct),
            infl_impact,
            format!("{infl_impact:.1} pt"),
            false,
        ));
    } else {
        approval_factors.push(make_factor(
            &format!("Prezzi stabili ({:.1}%)", nation.inflation_pct),
            1.2,
            "+1.2 pt".into(),
            false,
        ));
    }
    let bill_impact = round2(-(nation.electricity_price_idx - 103.0).max(0.0) * 0.22);
    if bill_impact <= -0.4 {
        approval_factors.push(make_factor(
            &format!(
                "Bollette elettriche (idx {})",
                js_round(nation.electricity_price_idx)
            ),
            bill_impact,
            format!("{bill_impact:.1} pt"),
            false,
        ));
    }
    let unemp_impact = round2(-(nation.unemployment_pct - 6.0).max(0.0) * 1.4);
    if unemp_impact <= -0.4 {
        approval_factors.push(make_factor(
            &format!("Disoccupazione ({:.1}%)", nation.unemployment_pct),
            unemp_impact,
            format!("{unemp_impact:.1} pt"),
            false,
        ));
    }
    let tax_approval = round2(-(nation.income_tax - 28.0) * 0.4 - (nation.vat_tax - 19.0) * 0.5);
    if tax_approval.abs() >= 0.5 {
        approval_factors.push(make_factor(
            if tax_approval >= 0.0 {
                "Carico fiscale contenuto"
            } else {
                "Pressione fiscale su famiglie"
            },
            tax_approval,
            format!("{:+.1} pt", tax_approval),
            false,
        ));
    }
    let tax_shock = round2(nation.tax_shock_approval());
    if tax_shock <= -0.4 {
        approval_factors.push(make_factor(
            "Stangata fiscale recente",
            tax_shock,
            format!("{tax_shock:.1} pt"),
            false,
        ));
    }
    let welfare_approval = round2(
        (nation.welfare_felt(None) - 12.0) * 0.8 + (nation.healthcare_quality - 60.0) * 0.16,
    );
    if welfare_approval.abs() >= 0.5 {
        approval_factors.push(make_factor(
            "Welfare & qualità sanità",
            welfare_approval,
            format!("{:+.1} pt", welfare_approval),
            false,
        ));
    }
    let growth_approval = round2(nation.gdp_growth_pct * 1.6);
    if growth_approval.abs() >= 0.5 {
        approval_factors.push(make_factor(
            "Slancio economia (PIL)",
            growth_approval,
            format!("{:+.1} pt", growth_approval),
            false,
        ));
    }
    if let Some(cab) = cab {
        if (cab.approval_delta * 0.45).abs() >= 0.4 || cab.active_scandals > 0 {
            let scandal_raw = -4.2 * f64::from(cab.active_scandals);
            let team_raw = cab.approval_delta - scandal_raw;
            if cab.active_scandals > 0 {
                let scandal_app = round2(scandal_raw * 0.45);
                approval_factors.push(make_factor(
                    "Scandali nel Governo",
                    scandal_app,
                    format!("{:+.1} pt", scandal_app),
                    false,
                ));
            }
            if (team_raw * 0.45).abs() >= 0.4 {
                let team_app = round2(team_raw * 0.45);
                approval_factors.push(make_factor(
                    "Consenso squadra di Governo",
                    team_app,
                    format!("{:+.1} pt", team_app),
                    false,
                ));
            }
        }
    }

    NationKpiBreakdowns {
        gdp: KpiBreakdown {
            title: "Crescita PIL — Fattori".into(),
            summary_value: format!("{:+.2}%/a", nation.gdp_growth_pct),
            subtitle: format!("Tendenza mensile stimata: {:+.2}%/anno", target_growth),
            factors: sort_by_magnitude(gdp_factors),
        },
        treasury: KpiBreakdown {
            title: "Cassa & Bilancio Mensile".into(),
            summary_value: format!("{}/m", format_signed_billions(nation.monthly_balance_b)),
            subtitle: format!(
                "Riserve liquide: {} · Commercio: {}/m",
                format_billions(nation.treasury_b),
                format_signed_billions(nation.trade_balance_b)
            ),
            factors: treasury_factors,
        },
        debt_spread: KpiBreakdown {
            title: "Debito & Spread Sovrano".into(),
            summary_value: format!("{} pb", js_round(nation.spread_bps)),
            subtitle: format!(
                "Debito/PIL {:.1}% · Interessi {}/m",
                nation.debt_to_gdp_pct,
                format_billions(nation.monthly_interest_b)
            ),
            factors: sort_by_magnitude(spread_factors),
        },
        energy: KpiBreakdown {
            title: "Copertura Rete Elettrica".into(),
            summary_value: format!("{}%", js_round(nation.energy_reserve_ratio * 100.0)),
            subtitle: format!(
                "{:.1} / {:.1} GW · Prezzo idx {}",
                nation.energy_supply_gw,
                nation.energy_demand_gw,
                js_round(nation.electricity_price_idx)
            ),
            factors: energy_factors,
        },
        approval: KpiBreakdown {
            title: "Consenso Popolare — Fattori".into(),
            summary_value: format!("{:.1}%", nation.approval_pct),
            subtitle: format!(
                "Stabilità {}% · Tensioni {}%",
                js_round(nation.stability_pct),
                js_round(nation.unrest_pct)
            ),
            factors: sort_by_magnitude(approval_factors),
        },
    }
}

fn seed_trade_balance(seed: &WorldSeed) -> f64 {
    let endowment = [
        seed.endowment_energy,
        seed.endowment_oil,
        seed.endowment_minerals,
        seed.endowment_agriculture,
        seed.endowment_manufacturing,
        seed.endowment_tech,
        seed.endowment_services,
        seed.endowment_defense,
    ];
    let weights = [0.0, 1.25, 0.85, 0.85, 1.25, 1.25, 0.85, 0.85];
    let mut weighted_net = 0.0;
    for (idx, weight) in weights.iter().enumerate() {
        if idx == ENERGY {
            continue;
        }
        weighted_net += ((endowment[idx] - 1.0) * weight) / 7.0;
    }
    round2(clamp(weighted_net * 0.095, -0.04, 0.085) * (seed.gdp_b / 12.0))
}

fn seed_fiscal_flow(seed: &WorldSeed, plant_maint_b: f64) -> (f64, f64, f64) {
    let tax_share = laffer_rate(seed.income_tax, LAFFER_PEAKS.income) * 0.0042
        + laffer_rate(seed.corporate_tax, LAFFER_PEAKS.corporate) * 0.0028
        + laffer_rate(seed.vat_tax, LAFFER_PEAKS.vat) * 0.0052
        + seed.energy_excise * 0.0012
        + laffer_rate(seed.tariffs, LAFFER_PEAKS.tariffs) * 0.001
        + laffer_rate(seed.wealth_tax, LAFFER_PEAKS.wealth) * 0.0022
        + 0.068;
    let revenue = round2(((seed.gdp_b * tax_share) / 12.0) * 1.02);
    let expense = round2((seed.gdp_b * ((seed.budget_pct + 8.95) / 100.0)) / 12.0 + plant_maint_b);
    let debt_b = seed.gdp_b * (seed.debt_to_gdp_pct / 100.0);
    let effective_rate = clamp((2.5 + seed.spread_bps / 100.0) / 100.0, 0.014, 0.16) * 0.88;
    let interest = round2((debt_b * effective_rate) / 12.0);
    (revenue, expense, interest)
}

fn seed_resources(seed: &WorldSeed) -> [ResourceBalance; 8] {
    let mut resources = [ResourceBalance::default(); 8];
    let energy_demand = seed.energy_demand_gw;
    let energy_supply = seed.energy_supply_gw;
    let energy_shortage = if energy_demand > energy_supply {
        round1(clamp(
            ((energy_demand - energy_supply) / energy_demand.max(0.1)) * 100.0,
            0.0,
            100.0,
        ))
    } else {
        0.0
    };
    resources[ENERGY] = ResourceBalance {
        production: round2(energy_supply),
        demand: round2(energy_demand),
        net_export: round2(energy_supply - energy_demand),
        shortage_pct: energy_shortage,
        local_price_idx: round1(seed.electricity_price_idx),
    };
    let gdp_scale = seed.gdp_b.max(4.0).powf(0.76);
    let sector_weights = [0.0, 0.42, 0.36, 0.32, 0.54, 0.46, 0.68, 0.24];
    let endowment = [
        seed.endowment_energy,
        seed.endowment_oil,
        seed.endowment_minerals,
        seed.endowment_agriculture,
        seed.endowment_manufacturing,
        seed.endowment_tech,
        seed.endowment_services,
        seed.endowment_defense,
    ];
    let war_or_sanctioned = matches!(
        seed.iso_num.as_str(),
        "643" | "804" | "364" | "112" | "408" | "760"
    );
    for (idx, weight) in sector_weights.iter().enumerate() {
        if idx == ENERGY {
            continue;
        }
        let demand = round2(gdp_scale * weight);
        let production = round2(demand * endowment[idx]);
        let net_export = round2(production - demand);
        let deficit_ratio = if demand > production {
            (demand - production) / demand.max(0.1)
        } else {
            0.0
        };
        let shortage = if war_or_sanctioned {
            round1(clamp(deficit_ratio * 34.0, 0.0, 55.0))
        } else {
            round1(clamp(deficit_ratio * 8.0, 0.0, 18.0))
        };
        let local_price = round1(clamp(
            100.0
                + (1.0 - endowment[idx]) * 14.0
                + if war_or_sanctioned && deficit_ratio > 0.15 {
                    16.0
                } else {
                    0.0
                },
            78.0,
            155.0,
        ));
        resources[idx] = ResourceBalance {
            production,
            demand,
            net_export,
            shortage_pct: shortage,
            local_price_idx: local_price,
        };
    }
    resources
}

fn economy_from_seed(seed: &WorldSeed) -> NationEconomy {
    let plants = seed.plants.clone();
    let plant_maint_b: f64 = plants
        .iter()
        .map(|plant| plant_maintenance(plant.kind, plant.capacity_gw))
        .sum();
    let (monthly_revenue_b, monthly_expense_b, monthly_interest_b) =
        seed_fiscal_flow(seed, plant_maint_b);
    let trade_balance_b = seed_trade_balance(seed);
    let history = seed_initial_history(
        &seed.iso_num,
        seed.gdp_b,
        seed.gdp_growth_pct,
        seed.approval_pct,
        seed.energy_reserve_ratio,
        seed.inflation_pct,
        seed.debt_to_gdp_pct,
        seed.monthly_balance_b,
        seed.unemployment_pct,
    );
    let causal_log = custom_causal_log(&seed.iso_num).unwrap_or_else(|| {
        default_causal_log(
            &seed.iso_num,
            &seed.name,
            seed.energy_reserve_ratio,
            seed.debt_to_gdp_pct,
            seed.spread_bps,
            seed.inflation_pct,
            seed.gdp_growth_pct,
            trade_balance_b,
            seed.unemployment_pct,
            &seed.alliances,
        )
    });
    let resources = seed_resources(seed);
    let mut economy = NationEconomy {
        iso_num: seed.iso_num.clone(),
        name: seed.name.clone(),
        capital: seed.capital.clone(),
        continent: seed.continent.clone(),
        leader_title: seed.leader_title.clone(),
        is_major: seed.is_major,
        nuclear_law: seed.nuclear_law,
        law_ids: if seed.law_ids.is_empty() && seed.nuclear_law {
            vec!["nuclear_revival".into()]
        } else {
            seed.law_ids.clone()
        },
        population_m: seed.population_m,
        gdp_b: seed.gdp_b,
        gdp_growth_pct: seed.gdp_growth_pct,
        debt_to_gdp_pct: seed.debt_to_gdp_pct,
        spread_bps: seed.spread_bps,
        inflation_pct: seed.inflation_pct,
        unemployment_pct: seed.unemployment_pct,
        treasury_b: seed.treasury_b,
        monthly_balance_b: seed.monthly_balance_b,
        monthly_revenue_b,
        monthly_expense_b,
        monthly_interest_b,
        stability_pct: seed.stability_pct,
        unrest_pct: seed.unrest_pct,
        approval_pct: seed.approval_pct,
        energy_reserve_ratio: seed.energy_reserve_ratio,
        electricity_price_idx: seed.electricity_price_idx,
        war_exhaustion: seed.war_exhaustion,
        lon: seed.lon,
        forces: seed.forces,
        controller_iso: String::new(),
        occupied: false,
        occupation: None,
        research: [0.0; 3],
        research_done: [false; 3],
        active_research: 0,
        annexed: false,
        intel_grid_sabotage_days: 0,
        intel_cyber_sabotage_days: 0,
        income_tax: seed.income_tax,
        corporate_tax: seed.corporate_tax,
        vat_tax: seed.vat_tax,
        energy_excise: seed.energy_excise,
        tariffs: seed.tariffs,
        wealth_tax: seed.wealth_tax,
        education_quality: seed.education_quality,
        healthcare_quality: seed.healthcare_quality,
        military_strength: seed.military_strength,
        in_eu: seed.in_eu,
        in_g7: seed.in_g7,
        alliances: seed.alliances.clone(),
        budget_healthcare: seed.budget_healthcare,
        budget_education: seed.budget_education,
        budget_infrastructure: seed.budget_infrastructure,
        budget_defense: seed.budget_defense,
        budget_welfare: seed.budget_welfare,
        budget_research: seed.budget_research,
        budget_security: seed.budget_security,
        budget_pct: seed.budget_pct,
        plant_maint_b,
        lat: seed.lat,
        infrastructure_quality: seed.infrastructure_quality,
        base_gdp_b: seed.gdp_b,
        base_energy_demand_gw: seed.base_energy_demand_gw,
        energy_demand_gw: seed.energy_demand_gw,
        energy_supply_gw: seed.energy_supply_gw,
        trade_balance_b,
        co2_emissions_mt: seed.co2_emissions_mt,
        endowment: [
            seed.endowment_energy,
            seed.endowment_oil,
            seed.endowment_minerals,
            seed.endowment_agriculture,
            seed.endowment_manufacturing,
            seed.endowment_tech,
            seed.endowment_services,
            seed.endowment_defense,
        ],
        trade_partners: seed.trade_partner_isos.len() as f64,
        partner_isos: seed.trade_partner_isos.clone(),
        energy_partners: seed.energy_partners,
        energy_partner_isos: seed.energy_partner_isos.clone(),
        grid_shock: false,
        ai_datacenter_load_gw: 0.0,
        nexus_reserve_bonus: 0.0,
        nexus_spread_bps_delta: 0.0,
        doctrine: DoctrineEffects::default(),
        default_spread_bps: 0.0,
        recent_defaults: 0,
        default_memory_until: Vec::new(),
        nexus_elec_price_surcharge: 0.0,
        scenario_spread_shock_bps: 0.0,
        scenario_reserve_shock: 0.0,
        energy_effects: Vec::new(),
        emergency_power: Vec::new(),
        treaty_import_gw: 0.0,
        scenario_elec_price_shock: 0.0,
        treaty_flow_b: 0.0,
        annexed_plants: 0,
        ai_datacenter_count: 0,
        major_events: Vec::new(),
        sanctioned_by: seed.sanctioned_by,
        sanction_trade: seed.sanctioned_by,
        sanction_finance: seed.sanctioned_by,
        sanction_energy: seed.sanctioned_by,
        war_count: seed.war_count,
        ally_defense_bonus: seed.ally_defense_bonus,
        drought_severity: 0.0,
        crop_yield: 1.0,
        cab_energy_build_speed: seed.cab_energy_build_speed,
        cab_energy_efficiency: seed.cab_energy_efficiency,
        cab_revenue_mult: seed.cab_revenue_mult,
        cab_spread_bps: seed.cab_spread_bps,
        cab_growth: seed.cab_growth,
        cab_healthcare: seed.cab_healthcare,
        cab_stability: seed.cab_stability,
        cab_unrest: seed.cab_unrest,
        cab_approval: seed.cab_approval,
        cab_military: seed.cab_military,
        defense_posture: DefensePosture::default(),
        pending_posture: None,
        defense_priority: DefensePriority::default(),
        resources,
        social_groups: seed.social_groups.clone(),
        plants,
        strikes: Vec::new(),
        total_seats: seed.total_seats,
        election_cycle_days: seed.election_cycle_days,
        next_election_day: seed.next_election_day,
        parties: seed.parties.clone(),
        politicians: seed.politicians.clone(),
        last_cabinet_action_day: std::collections::HashMap::new(),
        history,
        causal_log,
        region_slot_upgrades: std::collections::BTreeMap::new(),
        plant_regions: std::collections::BTreeMap::new(),
        coalition_cohesion: default_coalition_cohesion(),
        active_bill: None,
        evasion_months_left: 0,
        recent_tax_hikes: [0.0; 6],
        reform_days: Vec::new(),
        welfare_mix: welfare::WELFARE_SHARES,
        monthly_energy_sales_b: 0.0,
        sector_boost: [0.0; 3],
        sector_plans: Vec::new(),
        hubs: Vec::new(),
        month_terms: None,
        month_report: Vec::new(),
        non_tax_share: 0.0,
        bloc: None,
    };
    // Ensure seeded party support always sums cleanly to 100.0% (Bug #4: Italy seed summed to 96.0%).
    if !economy.parties.is_empty() {
        let party_sum: f64 = economy.parties.iter().map(|p| p.support_pct).sum();
        if party_sum > 0.0 && (party_sum - 100.0).abs() > 0.05 {
            for p in &mut economy.parties {
                p.support_pct = round2((p.support_pct / party_sum) * 100.0);
            }
            let drift = round2(100.0 - economy.parties.iter().map(|p| p.support_pct).sum::<f64>());
            if let Some(first) = economy.parties.first_mut() {
                first.support_pct = round2(first.support_pct + drift);
            }
        }
    }
    let identity = crate::politicians::NationIdentity {
        iso_num: seed.iso_num.clone(),
        name: seed.name.clone(),
        capital: seed.capital.clone(),
        continent: seed.continent.clone(),
        leader_title: seed.leader_title.clone(),
        is_major: seed.is_major,
    };
    crate::politicians::ensure_nation_politicians(
        &mut economy,
        Some(&seed.politicians),
        Some(identity),
    );
    economy
}

/// Deterministic Day-0 opening snapshot mirroring web `createInitialWorldState`:
/// the JSON seed stays pre-sync and every live/reset path evaluates it with the
/// same Day-0 pipeline as the web (sanction pressure -> crop month 0 -> recalc
/// with opening treaty modifiers -> history last point -> causal log ->
/// initial market/news).
#[derive(Clone, Debug, PartialEq)]
pub struct OpeningSnapshot {
    pub nations: Vec<NationEconomy>,
    pub market: GlobalMarket,
    pub news: Vec<crate::news::NewsDraft>,
}

pub fn opening_snapshot(player_iso: &str, role_government: bool) -> OpeningSnapshot {
    let intel = IntelState::default();
    let wars = ActiveWars::default();
    let climate = ClimateState::default();
    let market = GlobalMarket::default();
    let treaties = diplomacy::opening_treaties();

    let mut pressured: Vec<NationEconomy> = world()
        .nations
        .iter()
        .map(economy_from_seed)
        .map(|mut nation| {
            let (trade, finance, energy) = intel.sanction_pressure(&nation.iso_num);
            nation.set_sanction_pressure(trade, finance, energy);
            nation
        })
        .collect();
    let grid = grid_snapshot(&pressured);
    let mut evaluated = Vec::with_capacity(pressured.len());
    for mut nation in pressured.drain(..) {
        let (crop_yield, drought) = crop_conditions(&nation, &climate, 0);
        nation.crop_yield = crop_yield;
        nation.drought_severity = drought;
        let mods = treaty_mods_with(&nation.iso_num, &grid, &wars, treaties);
        nation.recalculate(&market, 0, 0, mods);
        if let Some(last) = nation.history.last_mut() {
            last.gdp_b = nation.gdp_b;
            last.gdp_growth_pct = nation.gdp_growth_pct;
            last.approval_pct = nation.approval_pct;
            last.energy_ratio_pct = round2(nation.energy_reserve_ratio * 100.0);
            last.inflation_pct = nation.inflation_pct;
            last.debt_to_gdp_pct = nation.debt_to_gdp_pct;
            last.monthly_balance_b = nation.monthly_balance_b;
            last.unemployment_pct = nation.unemployment_pct;
        }
        // Issue #138: keep causal_log aligned with recalculated Day-0 metrics for
        // every nation (including non-majors like Belarus) so overview and causal
        // insights never report conflicting energy reserve figures.
        nation.causal_log = build_causal_log(&nation, false, 0);
        reseat_player_party_for_role(&mut nation, player_iso, role_government);
        evaluated.push(nation);
    }
    let news = opening_news(&evaluated);
    OpeningSnapshot {
        nations: evaluated,
        market,
        news,
    }
}

/// Synced Day-0 nation for menu/dossier fallbacks (web StartScreen preview).
pub fn opening_nation_for(player_iso: &str, iso_num: &str) -> Option<NationEconomy> {
    opening_snapshot(player_iso, true)
        .nations
        .into_iter()
        .find(|nation| nation.iso_num == iso_num)
}

/// Web `buildInitialNews(evaluatedNations)`: 5 opening headlines, first three
/// driven by the live Day-0 Italy/Ukraine values, the last two static.
pub fn opening_news(nations: &[NationEconomy]) -> Vec<crate::news::NewsDraft> {
    use crate::news::NewsDraft;
    let find = |iso: &str| nations.iter().find(|nation| nation.iso_num == iso);
    let italy = find("380");
    let ukraine = find("804");
    let it_energy_pct = js_round(italy.map(|n| n.energy_reserve_ratio).unwrap_or(0.98) * 100.0);
    let it_spread_bps = js_round(italy.map(|n| n.spread_bps).unwrap_or(128.0));
    let it_debt_pct = js_round(italy.map(|n| n.debt_to_gdp_pct).unwrap_or(137.0));
    let ua_energy_pct = js_round(ukraine.map(|n| n.energy_reserve_ratio).unwrap_or(0.88) * 100.0);
    let it_supply = italy
        .map(|n| format!("{:.1}", n.energy_supply_gw))
        .unwrap_or_else(|| "48.0".into());
    let it_demand = italy
        .map(|n| format!("{:.1}", n.energy_demand_gw))
        .unwrap_or_else(|| "49.0".into());
    vec![
        NewsDraft {
            day: 0,
            category: "energy",
            severity: if it_energy_pct < 100.0 { "warning" } else { "info" },
            title: format!(
                "Italia: rete elettrica al {it_energy_pct}% nei picchi invernali, aperto il dossier nucleare e rinnovabili"
            ),
            body: format!(
                "Con oltre metà della generazione stabile legata al gas estero ({it_supply} GW su {it_demand} GW richiesti), il Parlamento italiano valuta nuovi parchi solari/eolici e la legge sul nucleare SMR per mettere in sicurezza industria e bollette."
            ),
            nation_iso: "380".into(),
        },
        NewsDraft {
            day: 0,
            category: "economy",
            severity: if it_spread_bps >= 180.0 { "warning" } else { "info" },
            title: format!(
                "Legge di Bilancio 2026: mercati vigili su debito pubblico e Spread BTP-Bund a {it_spread_bps} punti"
            ),
            body: format!(
                "Gli investitori internazionali osservano la traiettoria dei conti pubblici italiani ed europei tra stimoli alla crescita manifatturiera e sostenibilità del debito al {it_debt_pct}% del PIL."
            ),
            nation_iso: "380".into(),
        },
        NewsDraft {
            day: 0,
            category: "war",
            severity: "critical",
            title: "Fronte orientale 2026: rete ucraina sotto pressione e regime di sanzioni alla Russia confermato".into(),
            body: format!(
                "Prosegue il conflitto ad alta intensità tra Mosca e Kiev. Le infrastrutture energetiche ucraine operano con copertura al {ua_energy_pct}% mentre l’economia russa affronta inflazione e isolamento tecnologico."
            ),
            nation_iso: "804".into(),
        },
        NewsDraft {
            day: 0,
            category: "ai",
            severity: "warning",
            title: "Corsa globale a semiconduttori, AI e dazi: Washington e Pechino alzano la competizione".into(),
            body: "Stati Uniti e Cina rilanciano investimenti miliardari in chip, supercomputer ed energia per data center, ridisegnando le catene globali di fornitura e la domanda di minerali critici.".into(),
            nation_iso: "840".into(),
        },
        NewsDraft {
            day: 0,
            category: "diplomacy",
            severity: "info",
            title: "Vertice UE di Capodanno: rilanciati difesa comune, interconnessioni elettriche e unione fiscale".into(),
            body: "Le capitali europee discutono una più stretta integrazione strategica per ridurre lo spread sovrano e rafforzare l’autonomia energetica del continente nel decennio 2026–2035.".into(),
            nation_iso: "276".into(),
        },
    ]
}

/// Ensure a nation roster exists and its politicians carry full identity data,
/// hydrating legacy saves from the deterministic seed roster.
pub(crate) fn ensure_politicians(nation: &mut NationEconomy) {
    let needs_meta =
        nation.capital.is_empty() || nation.continent.is_empty() || nation.leader_title.is_empty();
    let needs_roster = nation.politicians.is_empty();
    let needs_identity = nation.politicians.iter().any(|person| {
        person.first_name.is_empty()
            || person.last_name.is_empty()
            || person.portrait.is_empty()
            || person.role_title.is_empty()
    });
    if !needs_meta && !needs_roster && !needs_identity {
        return;
    }
    let meta = nation_identity(&nation.iso_num);
    if let Some(meta) = &meta {
        if nation.capital.is_empty() {
            nation.capital = meta.capital.clone();
        }
        if nation.continent.is_empty() {
            nation.continent = meta.continent.clone();
        }
        if nation.leader_title.is_empty() {
            nation.leader_title = meta.leader_title.clone();
        }
        if nation.name.is_empty() {
            nation.name = meta.name.clone();
        }
    }
    let seed = seed_roster(&nation.iso_num);
    crate::politicians::ensure_nation_politicians(nation, seed.as_deref(), meta);
}

pub(crate) fn nation_identity(iso: &str) -> Option<crate::politicians::NationIdentity> {
    world()
        .nations
        .iter()
        .find(|seed| seed.iso_num == iso)
        .map(|seed| crate::politicians::NationIdentity {
            iso_num: seed.iso_num.clone(),
            name: seed.name.clone(),
            capital: seed.capital.clone(),
            continent: seed.continent.clone(),
            leader_title: seed.leader_title.clone(),
            is_major: seed.is_major,
        })
}

fn seed_roster(iso: &str) -> Option<Vec<crate::cabinet::Politician>> {
    world()
        .nations
        .iter()
        .find(|seed| seed.iso_num == iso)
        .map(|seed| seed.politicians.clone())
}

fn review_opening_blocs(
    intel: Res<IntelState>,
    wars: Res<ActiveWars>,
    mut nations: Query<&mut NationEconomy>,
) {
    if nations.iter().count() != 173 || nations.iter().all(|nation| nation.bloc.is_some()) {
        return;
    }
    let mut snapshot: Vec<NationEconomy> = nations.iter().cloned().collect();
    crate::blocs::review(&mut snapshot, &intel, &wars);
    for mut nation in &mut nations {
        if let Some(next) = snapshot
            .iter()
            .find(|entry| entry.iso_num == nation.iso_num)
        {
            nation.bloc = next.bloc;
        }
    }
}

/// GDP-driven scale of every resource sector (production = scale * endowment).
fn sector_base_scale(gdp_b: f64) -> f64 {
    (gdp_b.max(1.0).sqrt() * 4.5).max(10.0)
}

/// A temporary change to the electricity reserve and price of a nation. The daily
/// recalculation reads it until it expires.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EnergyEffect {
    pub source: String,
    pub reserve: f64,
    pub price: f64,
    pub days_left: u32,
}

/// What the doctrines add to the values a month tends to. The month closes part of
/// the gap to the target, so a bonus given at once and added here stays whole.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct DoctrineEffects {
    pub growth: f64,
    pub inflation: f64,
    pub military: f64,
    pub stability: f64,
    /// Share added to the research points of the month (`0.25` = +25%).
    pub research: f64,
    pub workers: f64,
    pub middle_class: f64,
    pub greens: f64,
}

impl DoctrineEffects {
    fn approval_of(&self, group: SocialGroupId) -> f64 {
        match group {
            SocialGroupId::Workers => self.workers,
            SocialGroupId::MiddleClass => self.middle_class,
            SocialGroupId::Greens => self.greens,
            _ => 0.0,
        }
    }
}

/// Capacity rented or imported during a crisis. It adds its GW to the grid until it
/// expires; it is not a plant, so goals and promises never count it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct EmergencyPower {
    pub source: String,
    pub gw: f64,
    pub days_left: u32,
}

impl NationEconomy {
    /// Total GW of the emergency supplies still running.
    pub(crate) fn emergency_gw(&self) -> f64 {
        self.emergency_power.iter().map(|power| power.gw).sum()
    }

    /// Start an emergency supply. The same source is renewed, not stacked.
    pub(crate) fn add_emergency_power(&mut self, source: &str, gw: f64, days: u32) {
        self.emergency_power.retain(|power| power.source != source);
        self.emergency_power.push(EmergencyPower {
            source: source.to_string(),
            gw,
            days_left: days,
        });
    }

    /// One day less for every emergency supply. Returns the GW that ended today.
    fn tick_emergency_power(&mut self) -> f64 {
        let before = self.emergency_gw();
        for power in &mut self.emergency_power {
            power.days_left = power.days_left.saturating_sub(1);
        }
        self.emergency_power.retain(|power| power.days_left > 0);
        before - self.emergency_gw()
    }

    /// Start a temporary energy effect. The same source is renewed, not stacked.
    pub(crate) fn add_energy_effect(&mut self, source: &str, reserve: f64, price: f64, days: u32) {
        if let Some(index) = self.energy_effects.iter().position(|e| e.source == source) {
            let old = self.energy_effects.remove(index);
            self.shift_energy_readings(-old.reserve, -old.price);
        }
        self.shift_energy_readings(reserve, price);
        self.energy_effects.push(EnergyEffect {
            source: source.to_string(),
            reserve,
            price,
            days_left: days,
        });
    }

    /// Minor nations are recalculated once a month only, so an effect that starts
    /// or ends also moves the current readings.
    fn shift_energy_readings(&mut self, reserve: f64, price: f64) {
        self.energy_reserve_ratio = round2(clamp(self.energy_reserve_ratio + reserve, 0.30, 2.0));
        self.electricity_price_idx = round2(clamp(self.electricity_price_idx + price, 65.0, 420.0));
    }

    fn tick_energy_effects(&mut self) {
        for index in (0..self.energy_effects.len()).rev() {
            let effect = &mut self.energy_effects[index];
            effect.days_left = effect.days_left.saturating_sub(1);
            if effect.days_left == 0 {
                let ended = self.energy_effects.remove(index);
                self.shift_energy_readings(-ended.reserve, -ended.price);
            }
        }
    }

    pub fn occupation_kind(&self) -> Option<OccupationKind> {
        match self.occupation {
            Some(kind) => Some(kind),
            None if self.annexed => Some(OccupationKind::Annexed),
            None if self.occupied => Some(OccupationKind::Occupied),
            None => None,
        }
    }

    pub fn is_annexed(&self) -> bool {
        self.occupation_kind() == Some(OccupationKind::Annexed)
    }

    pub fn under_foreign_control(&self) -> bool {
        !self.controller_iso.is_empty() && self.controller_iso != self.iso_num
    }

    /// Why a nation under foreign control cannot take a sovereign decision.
    pub fn occupation_refusal(&self) -> Option<String> {
        if !self.under_foreign_control() {
            return None;
        }
        let holder = nation_name(&self.controller_iso).unwrap_or(&self.controller_iso);
        Some(if self.is_annexed() {
            format!(
                "{} è un territorio annesso da {holder}: non ha più poteri sovrani.",
                self.name
            )
        } else {
            format!(
                "{} è sotto occupazione di {holder}: guerra, leggi e dottrine sono sospese fino alla liberazione.",
                self.name
            )
        })
    }

    /// End of a foreign occupation: the nation governs itself again.
    pub(crate) fn liberate(&mut self) {
        self.controller_iso.clear();
        self.occupied = false;
        self.occupation = None;
        self.stability_pct = round2(clamp(self.stability_pct + 10.0, 0.0, 100.0));
        self.unrest_pct = round2(clamp(self.unrest_pct - 10.0, 0.0, 100.0));
    }

    pub(crate) fn oil_shortage_pct(&self) -> f64 {
        self.resources[OIL].shortage_pct
    }

    pub(crate) fn oil_net_export(&self) -> f64 {
        self.resources[OIL].net_export
    }

    pub(crate) fn drought(&self) -> f64 {
        self.drought_severity
    }

    /// Active sanction instruments against this nation (issue #14 adapted
    /// to native: the opening 2026 sanctions set all three fractions, so a
    /// nation sanctioned at day 0 reports the full package).
    pub fn sanction_labels(&self) -> Vec<&'static str> {
        let mut labels = Vec::new();
        if self.sanction_trade > 0.0 {
            labels.push("Comm.");
        }
        if self.sanction_finance > 0.0 {
            labels.push("Finanza");
        }
        if self.sanction_energy > 0.0 {
            labels.push("Energia");
        }
        labels
    }

    pub(crate) fn in_eu(&self) -> bool {
        self.in_eu
    }

    pub(crate) fn energy_demand_gw(&self) -> f64 {
        self.energy_demand_gw
    }

    pub(crate) fn energy_supply_gw(&self) -> f64 {
        self.energy_supply_gw
    }

    /// Reserve added or removed by doctrines, scenarios and decrees.
    fn reserve_modifiers(&self) -> f64 {
        self.nexus_reserve_bonus
            + self.scenario_reserve_shock
            + self.energy_effects.iter().map(|e| e.reserve).sum::<f64>()
    }

    /// GW already counted in the supply that come from treaties and emergencies.
    pub(crate) fn energy_import_gw(&self) -> f64 {
        round2((self.treaty_import_gw + self.emergency_gw()).min(self.energy_supply_gw))
    }

    /// The reserve modifiers in GW, so supply, bonus and coverage tell one story (#222).
    pub(crate) fn energy_bonus_gw(&self) -> f64 {
        let demand = self.energy_demand_gw;
        if demand <= 0.0 {
            return 0.0;
        }
        let physical = self.energy_supply_gw / demand;
        let modifiers = self.reserve_modifiers();
        let expected = clamp(physical + modifiers, 0.30, 2.0);
        round2(if (self.energy_reserve_ratio - expected).abs() <= 0.0051 {
            modifiers * demand
        } else {
            // The coverage moved after the last recalculation (doctrine just bought).
            (self.energy_reserve_ratio - physical) * demand
        })
    }

    /// What the grid can count on: supply plus reserve modifiers.
    pub(crate) fn energy_available_gw(&self) -> f64 {
        round2(self.energy_supply_gw + self.energy_bonus_gw())
    }

    pub(crate) fn partner_isos(&self) -> &[String] {
        &self.partner_isos
    }

    pub(crate) fn trades_with(&self, iso: &str) -> bool {
        self.partner_isos.iter().any(|partner| partner == iso)
    }

    pub(crate) fn has_alliance(&self, id: &str) -> bool {
        self.alliances.iter().any(|alliance| alliance == id)
    }

    pub(crate) fn energy_partner_isos(&self) -> &[String] {
        &self.energy_partner_isos
    }

    /// Expiry day of every default still remembered on `day`. Saves older than #210
    /// only have the counter: those defaults are dated from now.
    pub(crate) fn remembered_defaults(&self, day: u32) -> Vec<u32> {
        let undated =
            (self.recent_defaults as usize).saturating_sub(self.default_memory_until.len());
        self.default_memory_until
            .iter()
            .copied()
            .chain(std::iter::repeat_n(day + DEFAULT_MEMORY_DAYS, undated))
            .filter(|until| *until > day)
            .collect()
    }

    pub(crate) fn refresh_default_memory(&mut self, day: u32) {
        self.default_memory_until = self.remembered_defaults(day);
        self.recent_defaults = self.default_memory_until.len() as u32;
    }

    /// Adds an income or takes a cost. An income stops at the cap for this GDP
    /// and never lowers a treasury that is already above it.
    pub(crate) fn move_treasury(&mut self, delta_b: f64) {
        // Three decimals: a scaled amount can be a few millions (#219).
        let next = ((self.treasury_b + delta_b) * 1000.0).round() / 1000.0;
        self.treasury_b = if delta_b > 0.0 {
            let (_, cap) = treasury_bounds_for_gdp(self.gdp_b);
            next.min((cap * 100.0).floor() / 100.0).max(self.treasury_b)
        } else {
            next
        };
    }

    /// First day of an annexation: the treasury, a share of the arsenals and the end of
    /// the state. Economy, people, resources and plants stay in `loser` and arrive
    /// month by month through [`Self::absorb_share`]. Returns the cash seized.
    pub(crate) fn seize_state(&mut self, loser: &mut NationEconomy) -> f64 {
        let cash = round2(loser.treasury_b.max(0.0));
        self.move_treasury(cash);
        loser.treasury_b = 0.0;
        self.forces.land = round2(clamp(
            self.forces.land + loser.forces.land * 0.22,
            0.0,
            100.0,
        ));
        self.forces.air = round2(clamp(self.forces.air + loser.forces.air * 0.22, 0.0, 100.0));
        self.forces.sea = round2(clamp(self.forces.sea + loser.forces.sea * 0.22, 0.0, 100.0));
        self.military_strength = round2(clamp(
            self.military_strength + loser.military_strength * 0.18,
            0.0,
            100.0,
        ));
        if loser.infrastructure_quality > self.infrastructure_quality {
            self.infrastructure_quality = round2(clamp(
                self.infrastructure_quality
                    + (loser.infrastructure_quality - self.infrastructure_quality) * 0.20,
                0.0,
                100.0,
            ));
        }
        loser.forces = Forces {
            land: 0.0,
            air: 0.0,
            sea: 0.0,
        };
        loser.military_strength = 0.0;
        loser.politicians.clear();
        loser.parties.clear();
        loser.leader_title.clear();
        loser.alliances.clear();
        loser.partner_isos.clear();
        loser.energy_partner_isos.clear();
        loser.trade_partners = 0.0;
        loser.energy_partners = 0.0;
        loser.war_count = 0.0;
        loser.strikes.clear();
        loser.active_bill = None;
        loser.evasion_months_left = 0;
        loser.is_major = false;
        loser.in_eu = false;
        loser.in_g7 = false;
        loser.bloc = None;
        loser.plant_regions.clear();
        cash
    }

    /// Moves `share` (`0..=1`) of what is left of an annexed economy into this one.
    pub(crate) fn absorb_share(&mut self, loser: &mut NationEconomy, share: f64) {
        let all = share >= 1.0;
        let part = |value: f64| {
            if all {
                value.max(0.0)
            } else {
                round2(value.max(0.0) * share)
            }
        };
        let gdp = part(loser.gdp_b);
        let base_gdp = part(loser.base_gdp_b);
        let people = part(loser.population_m);

        // Endowments are multipliers around 1.0 over a GDP-driven sector scale, so they
        // merge weighted by that scale. Each instalment weighs what the loser's scale
        // loses with it: the sum over the months is the scale of the whole economy.
        let scale = |gdp_b: f64| {
            if gdp_b > 0.0 {
                sector_base_scale(gdp_b)
            } else {
                0.0
            }
        };
        let own_scale = scale(self.gdp_b);
        let moved_scale = scale(loser.gdp_b) - scale(round2(loser.gdp_b - gdp));
        let merged_scale = scale(self.gdp_b + gdp).max(1.0);
        for i in 0..self.endowment.len() {
            self.endowment[i] = round4(clamp(
                (self.endowment[i] * own_scale + loser.endowment[i] * moved_scale) / merged_scale,
                0.0,
                100.0,
            ));
            let (own, left) = (&mut self.resources[i], &mut loser.resources[i]);
            let (production, demand) = (part(left.production), part(left.demand));
            own.production = round2(own.production + production);
            own.demand = round2(own.demand + demand);
            own.net_export = round2(own.production - own.demand);
            left.production = round2(left.production - production);
            left.demand = round2(left.demand - demand);
            left.net_export = round2(left.production - left.demand);
            if all {
                loser.endowment[i] = 0.0;
            }
        }
        self.gdp_b = round2(self.gdp_b + gdp);
        self.base_gdp_b = round2(self.base_gdp_b + base_gdp);
        self.population_m = round2(self.population_m + people);
        loser.gdp_b = round2(loser.gdp_b - gdp);
        loser.base_gdp_b = round2(loser.base_gdp_b - base_gdp);
        loser.population_m = round2(loser.population_m - people);

        let (lat, lon) = (loser.lat as f32, loser.lon as f32);
        let plants = if all {
            loser.plants.len()
        } else {
            (loser.plants.len() as f64 * share).round() as usize
        };
        for mut plant in loser.plants.drain(..plants) {
            if plant.lat.is_none() || plant.lon.is_none() {
                plant.lat = Some(lat);
                plant.lon = Some(lon);
            }
            self.plants.push(plant);
        }
        self.annexed_plants = self.annexed_plants.saturating_add(plants as u32);
        self.take_hubs(loser, share);
        let supply = part(loser.energy_supply_gw);
        let demand = part(loser.energy_demand_gw);
        let base_demand = part(loser.base_energy_demand_gw);
        self.energy_supply_gw = round2(self.energy_supply_gw + supply);
        self.energy_demand_gw = round2(self.energy_demand_gw + demand);
        self.base_energy_demand_gw = round2(self.base_energy_demand_gw + base_demand);
        loser.energy_supply_gw = round2(loser.energy_supply_gw - supply);
        loser.energy_demand_gw = round2(loser.energy_demand_gw - demand);
        loser.base_energy_demand_gw = round2(loser.base_energy_demand_gw - base_demand);
        if self.energy_demand_gw > 0.0 {
            self.energy_reserve_ratio = round2(clamp(
                self.energy_supply_gw / self.energy_demand_gw,
                0.0,
                2.5,
            ));
        }
    }

    pub(crate) fn plant_count(&self) -> u32 {
        self.plants.len() as u32
    }

    /// Plants already producing, construction sites excluded.
    pub(crate) fn operational_plant_count(&self) -> u32 {
        self.plants
            .iter()
            .filter(|plant| plant.build_days_left == 0)
            .count() as u32
    }

    /// Read-only snapshot of the nation's power plants for map/globe markers.
    pub(crate) fn plant_infos(&self) -> Vec<PlantInfo> {
        self.plants
            .iter()
            .map(|plant| PlantInfo {
                kind: plant.kind,
                capacity_gw: plant.capacity_gw,
                build_days_left: plant.build_days_left,
                lat: plant.lat,
                lon: plant.lon,
            })
            .collect()
    }

    /// Everything `plant_infos` returns, hashed without the snapshot.
    pub(crate) fn hash_plants(&self, hasher: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        self.plants.len().hash(hasher);
        for plant in &self.plants {
            (
                plant.kind.index(),
                plant.capacity_gw.to_bits(),
                plant.build_days_left,
                plant.lat.map(f32::to_bits),
                plant.lon.map(f32::to_bits),
            )
                .hash(hasher);
        }
    }

    pub(crate) fn income_tax(&self) -> f64 {
        self.income_tax
    }

    pub(crate) fn vat_tax(&self) -> f64 {
        self.vat_tax
    }

    pub(crate) fn budget_healthcare(&self) -> f64 {
        self.budget_healthcare
    }

    pub(crate) fn corporate_tax(&self) -> f64 {
        self.corporate_tax
    }

    pub(crate) fn energy_excise(&self) -> f64 {
        self.energy_excise
    }

    pub(crate) fn tariffs(&self) -> f64 {
        self.tariffs
    }

    pub(crate) fn wealth_tax(&self) -> f64 {
        self.wealth_tax
    }

    #[cfg(test)]
    pub(crate) fn budget_education(&self) -> f64 {
        self.budget_education
    }

    pub(crate) fn budget_infrastructure(&self) -> f64 {
        self.budget_infrastructure
    }

    pub(crate) fn budget_defense(&self) -> f64 {
        self.budget_defense
    }

    pub(crate) fn budget_welfare(&self) -> f64 {
        self.budget_welfare
    }

    pub(crate) fn budget_research(&self) -> f64 {
        self.budget_research
    }

    #[cfg(test)]
    pub(crate) fn budget_security_value(&self) -> f64 {
        self.budget_security
    }

    pub(crate) fn resource(&self, index: usize) -> ResourceBalance {
        self.resources[index]
    }

    pub(crate) fn active_strikes(&self) -> &[ActiveStrike] {
        &self.strikes
    }

    pub(crate) fn set_sanction_pressure(&mut self, trade: f64, finance: f64, energy: f64) {
        self.sanction_trade = trade;
        self.sanction_finance = finance;
        self.sanction_energy = energy;
    }

    #[cfg(test)]
    pub(crate) fn sanction_pressure_values(&self) -> (f64, f64, f64) {
        (
            self.sanction_trade,
            self.sanction_finance,
            self.sanction_energy,
        )
    }

    pub(crate) fn plant_lines(&self) -> Vec<String> {
        self.plants
            .iter()
            .enumerate()
            .map(|(index, plant)| {
                if plant.build_days_left > 0 {
                    format!(
                        "{} {} {:.1} GW cantiere {}g",
                        index,
                        plant.kind.label(),
                        plant.capacity_gw,
                        plant.build_days_left
                    )
                } else {
                    format!(
                        "{} {} {:.1} GW",
                        index,
                        plant.kind.label(),
                        plant.capacity_gw
                    )
                }
            })
            .collect()
    }

    pub(crate) fn has_law(&self, id: &str) -> bool {
        self.law_ids.iter().any(|law| law == id)
    }

    pub(crate) fn law_effects(&self) -> crate::laws::LawEffects {
        crate::laws::effects(&self.law_ids)
    }

    /// Building site of a gas plant decided in a crisis: same time and running cost
    /// per GW as one ordered from the Energy panel.
    pub(crate) fn open_gas_site(&mut self, capacity_gw: f64) {
        let (blueprint_gw, _, build_days_left) = plant_blueprint(PlantKind::Gas);
        self.plants.push(PlantSeed {
            kind: PlantKind::Gas,
            capacity_gw,
            build_days_left,
            maintenance_b: plant_blueprint_maintenance(PlantKind::Gas) * capacity_gw / blueprint_gw,
            co2_per_gw: 0.0,
            lat: None,
            lon: None,
        });
    }

    pub(crate) fn shift_approval(&mut self, delta: f64) {
        if self.social_groups.is_empty() {
            self.approval_pct = round2(clamp(self.approval_pct + delta, 0.0, 100.0));
            return;
        }
        for group in &mut self.social_groups {
            group.approval = round2(clamp(group.approval + delta, 0.0, 100.0));
        }
        self.approval_pct = weighted_approval(&self.social_groups);
    }

    /// Spread paid on a negative treasury.
    pub(crate) fn overdraft_spread_bps(&self) -> f64 {
        (-self.treasury_b * 1.25).clamp(0.0, 180.0)
    }

    #[cfg(test)]
    pub(crate) fn apply_default_bailout(&mut self) {
        self.treasury_b = 6.0;
        self.debt_to_gdp_pct = round2((self.debt_to_gdp_pct - 12.0).max(45.0));
        self.spread_bps = round2(self.spread_bps.min(210.0));
        self.stability_pct = round2(clamp(self.stability_pct - 10.0, 22.0, 95.0));
        self.unrest_pct = round2(clamp(self.unrest_pct + 12.0, 0.0, 95.0));
        self.budget_welfare = round2((self.budget_welfare - 2.0).max(6.0));
        self.budget_infrastructure = round2((self.budget_infrastructure - 0.8).max(1.2));
        for group in &mut self.social_groups {
            group.approval = round2(clamp(group.approval - 9.0, 8.0, 95.0));
        }
        if !self.social_groups.is_empty() {
            self.approval_pct = weighted_approval(&self.social_groups);
        }
    }

    pub(crate) fn apply_regime_stabilize(&mut self) {
        self.stability_pct = self.stability_pct.max(36.0);
        self.unrest_pct = self.unrest_pct.min(58.0);
    }

    /// Welfare, healthcare and infrastructure spending (% of GDP) after the troika cuts.
    /// A budget already under its floor is left alone.
    pub(crate) fn troika_budgets(&self) -> [f64; 3] {
        let cut = |value: f64, by: f64, floor: f64| round2((value - by).max(floor.min(value)));
        [
            cut(self.budget_welfare, 2.5, 5.0),
            cut(self.budget_healthcare, 1.0, 2.0),
            cut(self.budget_infrastructure, 1.0, 1.0),
        ]
    }

    pub(crate) fn set_social_budgets(&mut self, [welfare, healthcare, infrastructure]: [f64; 3]) {
        self.budget_welfare = welfare;
        self.budget_healthcare = healthcare;
        self.budget_infrastructure = infrastructure;
        self.budget_pct = round2(
            self.budget_healthcare
                + self.budget_education
                + self.budget_infrastructure
                + self.budget_defense
                + self.budget_welfare
                + self.budget_research
                + self.budget_security,
        );
    }

    pub(crate) fn set_wealth_tax(&mut self, rate: f64) {
        self.wealth_tax = rate;
    }

    pub(crate) fn nudge_tariffs_by(&mut self, delta: f64) {
        self.tariffs = round2(clamp(self.tariffs + delta, 0.0, 40.0));
    }

    pub(crate) fn nudge_defense_budget(&mut self, delta: f64) {
        self.budget_defense = round2(clamp(self.budget_defense + delta, 0.4, 10.0));
    }

    pub(crate) fn add_trade_partner(&mut self, iso: &str) {
        if !self.partner_isos.iter().any(|item| item == iso) {
            self.partner_isos.push(iso.to_string());
            self.trade_partners += 1.0;
        }
    }

    pub(crate) fn add_energy_partner(&mut self, iso: &str) {
        if !self.energy_partner_isos.iter().any(|item| item == iso) {
            self.energy_partner_isos.push(iso.to_string());
            self.energy_partners += 1.0;
        }
    }

    pub(crate) fn remove_trade_partner(&mut self, iso: &str) {
        let before = self.partner_isos.len();
        self.partner_isos.retain(|item| item != iso);
        if self.partner_isos.len() != before {
            self.trade_partners = self.partner_isos.len() as f64;
        }
    }

    pub(crate) fn remove_energy_partner(&mut self, iso: &str) {
        let before = self.energy_partner_isos.len();
        self.energy_partner_isos.retain(|item| item != iso);
        if self.energy_partner_isos.len() != before {
            self.energy_partners = self.energy_partner_isos.len() as f64;
        }
    }

    pub(crate) fn add_sanctioned_by(&mut self) {
        self.sanctioned_by += 1.0;
    }

    pub(crate) fn remove_sanctioned_by(&mut self) {
        self.sanctioned_by = (self.sanctioned_by - 1.0).max(0.0);
    }

    pub(crate) fn add_alliance(&mut self, id: &str) {
        if !self.alliances.iter().any(|item| item == id) {
            self.alliances.push(id.to_string());
        }
        if id == "UE" {
            self.in_eu = true;
        }
        if id == "G7" {
            self.in_g7 = true;
        }
    }

    pub(crate) fn leave_alliance(&mut self, id: &str) {
        self.alliances.retain(|item| item != id);
        if id == "UE" {
            self.in_eu = false;
        }
        if id == "G7" {
            self.in_g7 = false;
        }
    }

    pub(crate) fn has_any_alliance(&self) -> bool {
        !self.alliances.is_empty()
    }

    pub(crate) fn shared_alliances(&self, other: &NationEconomy) -> Vec<String> {
        self.alliances
            .iter()
            .filter(|id| other.has_alliance(id))
            .cloned()
            .collect()
    }

    pub(crate) fn shares_alliance(&self, other: &NationEconomy) -> bool {
        self.alliances
            .iter()
            .any(|alliance| other.alliances.iter().any(|item| item == alliance))
    }

    pub(crate) fn shift_groups(&mut self, deltas: &[(SocialGroupId, f64)]) {
        if self.social_groups.is_empty() {
            self.approval_pct = weighted_approval(&self.social_groups);
            return;
        }
        for group in &mut self.social_groups {
            let delta = deltas
                .iter()
                .find(|(id, _)| *id == group.id)
                .map(|(_, value)| *value)
                .unwrap_or(0.0);
            group.approval = round2(clamp(group.approval + delta, 0.0, 100.0));
        }
        self.approval_pct = weighted_approval(&self.social_groups);
    }

    /// Web `shiftAllSocialGroups`: empty groups still yield approval 50.
    pub(crate) fn shift_all_groups(&mut self, delta_all: f64, specific: &[(SocialGroupId, f64)]) {
        for group in &mut self.social_groups {
            let extra = specific
                .iter()
                .find(|(id, _)| *id == group.id)
                .map(|(_, value)| *value)
                .unwrap_or(0.0);
            group.approval = round2(clamp(group.approval + delta_all + extra, 0.0, 100.0));
        }
        self.approval_pct = weighted_approval(&self.social_groups);
    }

    pub(crate) fn add_research_points(&mut self, index: usize, points: f64) {
        const THRESHOLD: [f64; 3] = [100.0, 120.0, 90.0];
        if index >= 3 || self.research_done[index] {
            return;
        }
        let next = round1(self.research[index] + points);
        if next >= THRESHOLD[index] {
            self.research[index] = THRESHOLD[index];
            self.research_done[index] = true;
        } else {
            self.research[index] = next;
        }
    }

    pub(crate) fn delay_building(&mut self, days: u32) {
        for plant in &mut self.plants {
            if plant.build_days_left > 0 {
                plant.build_days_left += days;
            }
        }
    }

    pub(crate) fn cut_research(&mut self, amount: f64) {
        for index in 0..3 {
            if !self.research_done[index] && self.research[index] > 0.0 {
                self.research[index] = round1((self.research[index] - amount).max(0.0));
            }
        }
    }

    pub(crate) fn accelerate_plants(&mut self, days: u32) -> u32 {
        let mut accelerated = 0;
        for plant in &mut self.plants {
            if plant.build_days_left > 0 {
                accelerated += 1;
                plant.build_days_left = plant.build_days_left.saturating_sub(days).max(1);
            }
        }
        accelerated
    }

    #[cfg(test)]
    pub(crate) fn plant_build_days(&self) -> Vec<u32> {
        self.plants
            .iter()
            .map(|plant| plant.build_days_left)
            .collect()
    }

    pub(crate) fn building_plants(&self) -> usize {
        self.plants
            .iter()
            .filter(|plant| plant.build_days_left > 0)
            .count()
    }

    fn advance_plants(&mut self, day: u32, detailed: bool) {
        let extra = if detailed && self.cab_energy_build_speed > 0.05 {
            let period = (1.0 / self.cab_energy_build_speed).round().max(3.0) as u32;
            u32::from(day.is_multiple_of(period))
        } else {
            0
        };
        for plant in &mut self.plants {
            if plant.build_days_left > 0 {
                plant.build_days_left = plant.build_days_left.saturating_sub(1 + extra);
            }
        }
    }

    /// Pays a building site; what the treasury lacks becomes debt.
    fn pay_for_site(&mut self, cost_b: f64) {
        let next_treasury = round2(self.treasury_b - cost_b);
        if next_treasury < 0.0 {
            let borrowed = cost_b.min(-next_treasury);
            self.debt_to_gdp_pct = round2(clamp(
                self.debt_to_gdp_pct + (borrowed / self.gdp_b.max(1.0)) * 100.0,
                0.0,
                320.0,
            ));
        }
        self.treasury_b = next_treasury;
    }

    #[allow(clippy::too_many_arguments)]
    fn start_plant(
        &mut self,
        kind: PlantKind,
        market: &GlobalMarket,
        day: u32,
        month: u8,
        treaty: TreatyMods,
        lat: Option<f32>,
        lon: Option<f32>,
    ) {
        let (capacity_gw, cost_b, build_days) = plant_blueprint(kind);
        self.pay_for_site(cost_b);
        self.plants.push(PlantSeed {
            kind,
            capacity_gw,
            build_days_left: build_days,
            maintenance_b: plant_blueprint_maintenance(kind),
            co2_per_gw: 0.0,
            lat,
            lon,
        });
        for group in &mut self.social_groups {
            let delta = match kind {
                PlantKind::Solar | PlantKind::Wind | PlantKind::Hydro => match group.id {
                    SocialGroupId::Greens => 2.0,
                    SocialGroupId::Youth => 1.0,
                    _ => 0.0,
                },
                PlantKind::Coal => match group.id {
                    SocialGroupId::Greens => -5.0,
                    SocialGroupId::Youth => -2.0,
                    _ => 0.0,
                },
                PlantKind::Nuclear => match group.id {
                    SocialGroupId::Business => 2.0,
                    SocialGroupId::Greens => -3.0,
                    _ => 0.0,
                },
                PlantKind::Gas => match group.id {
                    SocialGroupId::Business => 1.0,
                    SocialGroupId::Greens => -1.0,
                    _ => 0.0,
                },
            };
            if delta != 0.0 {
                group.approval = round2(clamp(group.approval + delta, 0.0, 100.0));
            }
        }
        self.approval_pct = weighted_approval(&self.social_groups);
        self.recalculate(market, day, month, treaty);
    }

    /// Effective active research program (`0..=2`), falling back to the first
    /// incomplete program if `active_research` is completed or out of bounds (#10).
    pub fn effective_active_research(&self) -> Option<usize> {
        if self.active_research < 3 && !self.research_done[self.active_research] {
            return Some(self.active_research);
        }
        (0..3).find(|&idx| !self.research_done[idx])
    }

    /// Issue #10: only the active research program advances each month;
    /// completing it automatically selects the next incomplete program.
    fn advance_research(&mut self, treaty_bonus: f64, cyber: bool) {
        let Some(index) = self.effective_active_research() else {
            return;
        };
        self.active_research = index;
        let mult = if cyber { 0.5 } else { 1.0 };
        let points = self.budget_research.max(0.5) * 3.4 * mult * (1.0 + self.doctrine.research);
        let bonus = treaty_bonus.max(0.0) * mult;
        let base_next = round1(self.research[index] + points);
        let next = if bonus > 0.0 {
            round1(base_next + bonus)
        } else {
            base_next
        };
        if next >= RESEARCH_THRESHOLDS[index] {
            self.research[index] = RESEARCH_THRESHOLDS[index];
            self.research_done[index] = true;
            if let Some(next_idx) = (0..3).find(|&i| !self.research_done[i]) {
                self.active_research = next_idx;
            }
        } else {
            self.research[index] = next;
        }
    }
}

fn advance_climate(climate: &mut ClimateState, nations: &[NationEconomy]) {
    let emissions: f64 = nations
        .iter()
        .map(|nation| nation.co2_emissions_mt.max(0.0))
        .sum();
    let reference = if climate.reference_emission_mt > 0.0 {
        climate.reference_emission_mt
    } else {
        emissions.max(1.0)
    };
    let ratio = clamp(emissions / reference, 0.35, 2.2);
    climate.co2_ppm = ((climate.co2_ppm + 0.0066 * ratio) * 1000.0).round() / 1000.0;
    climate.warming_c =
        ((climate.warming_c + 0.00035 * ratio + (climate.co2_ppm - 427.2).max(0.0) * 0.00004)
            * 100000.0)
            .round()
            / 100000.0;
    climate.reference_emission_mt = reference;
}

fn crop_conditions(nation: &NationEconomy, climate: &ClimateState, month: u8) -> (f64, f64) {
    let abs_lat = nation.lat.abs();
    let southern = nation.lat < 0.0;
    let summer = if southern {
        month == 11 || month <= 1
    } else {
        (5..=7).contains(&month)
    };
    let winter = if southern {
        (5..=7).contains(&month)
    } else {
        month == 11 || month <= 1
    };
    let dry_belt = (12.0..=36.0).contains(&abs_lat);
    let iso = nation.iso_num.parse::<u32>().unwrap_or(0);
    let wobble = f64::from(iso % 17) / 100.0;
    let drought = round2(clamp(
        0.06 + climate.warming_c * 0.4
            + if dry_belt { 0.16 } else { 0.0 }
            + if summer { 0.1 } else { 0.0 }
            - if winter { 0.04 } else { 0.0 }
            + wobble * 0.15,
        0.0,
        1.0,
    ));
    let winter_penalty = if winter && abs_lat > 48.0 { 0.07 } else { 0.0 };
    let crop_yield = round2(clamp(1.03 - drought * 0.42 - winter_penalty, 0.55, 1.06));
    (crop_yield, drought)
}

fn update_market(market: &mut GlobalMarket, nations: &[NationEconomy], war_count: f64) {
    let mut production = [0.0; 8];
    let mut demand = [0.0; 8];
    for nation in nations {
        for res in 0..8 {
            production[res] += nation.resources[res].production;
            demand[res] += nation.resources[res].demand;
        }
    }
    market.oil_shock = round2(clamp(
        market.oil_shock * 0.92 + war_count * 0.08,
        0.0,
        OIL_SHOCK_MAX,
    ));
    for res in 0..8 {
        let ratio = if demand[res] > 0.0 {
            production[res] / demand[res]
        } else {
            1.0
        };
        let mut target = 100.0 + (1.0 - ratio) * 75.0;
        if res == OIL {
            target += market.oil_shock * 14.0 + war_count * 4.0;
        }
        if res == DEFENSE {
            target += war_count * 8.0;
        }
        target = clamp(target, 72.0, 220.0);
        market.prices[res] = round2(market.prices[res] * 0.78 + target * 0.22);
    }
}

fn resource_inputs(res: usize) -> &'static [(usize, f64)] {
    match res {
        MINERALS => &[(ENERGY, 0.25)],
        AGRICULTURE => &[(ENERGY, 0.12), (OIL, 0.12)],
        MANUFACTURING => &[(ENERGY, 0.35), (MINERALS, 0.35)],
        TECH => &[(ENERGY, 0.3), (MINERALS, 0.25), (MANUFACTURING, 0.2)],
        SERVICES => &[(ENERGY, 0.15), (TECH, 0.2)],
        DEFENSE => &[(MINERALS, 0.3), (MANUFACTURING, 0.3), (TECH, 0.25)],
        _ => &[],
    }
}

fn tax_share_values(nation: &NationEconomy) -> f64 {
    laffer_rate(nation.income_tax, LAFFER_PEAKS.income) * 0.0042
        + laffer_rate(nation.corporate_tax, LAFFER_PEAKS.corporate) * 0.0028
        + laffer_rate(nation.vat_tax, LAFFER_PEAKS.vat) * 0.0052
        + nation.energy_excise * 0.0012
        + laffer_rate(nation.tariffs, LAFFER_PEAKS.tariffs) * 0.001
        + laffer_rate(nation.wealth_tax, LAFFER_PEAKS.wealth) * 0.0022
        + 0.068
}

pub(crate) fn weighted_approval(groups: &[SocialGroup]) -> f64 {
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

#[derive(Debug, Deserialize)]
struct WorldFile {
    player: String,
    nation_order: Vec<String>,
    major_order: Vec<String>,
    wars: Vec<WarSeed>,
    nations: Vec<WorldSeed>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TreatyMods {
    trade_bonus: f64,
    energy_bonus_gw: f64,
    spread_reduction_bps: f64,
    gdp_growth: f64,
    stability: f64,
    military: f64,
    research: f64,
    partner_energy_reliability: f64,
}

impl Default for TreatyMods {
    fn default() -> Self {
        Self {
            trade_bonus: 0.0,
            energy_bonus_gw: 0.0,
            spread_reduction_bps: 0.0,
            gdp_growth: 0.0,
            stability: 0.0,
            military: 0.0,
            research: 0.0,
            partner_energy_reliability: 1.0,
        }
    }
}

struct GridPoint {
    demand: f64,
    supply: f64,
    stability_pct: f64,
    sanction_energy: f64,
    war_count: f64,
    energy_partner_isos: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct WarSeed {
    attacker: String,
    defender: String,
    intensity: f64,
    attacker_progress: f64,
    attacker_commit: crate::war::ForceCommit,
    defender_commit: crate::war::ForceCommit,
}

#[derive(Debug, Deserialize)]
struct WorldSeed {
    iso_num: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    capital: String,
    #[serde(default)]
    continent: String,
    #[serde(default)]
    leader_title: String,
    is_major: bool,
    nuclear_law: bool,
    #[serde(default)]
    law_ids: Vec<String>,
    population_m: f64,
    gdp_b: f64,
    gdp_growth_pct: f64,
    debt_to_gdp_pct: f64,
    spread_bps: f64,
    inflation_pct: f64,
    unemployment_pct: f64,
    treasury_b: f64,
    monthly_balance_b: f64,
    education_quality: f64,
    healthcare_quality: f64,
    stability_pct: f64,
    unrest_pct: f64,
    approval_pct: f64,
    military_strength: f64,
    in_eu: bool,
    in_g7: bool,
    #[serde(default)]
    alliances: Vec<String>,
    income_tax: f64,
    corporate_tax: f64,
    vat_tax: f64,
    energy_excise: f64,
    tariffs: f64,
    wealth_tax: f64,
    budget_healthcare: f64,
    budget_education: f64,
    budget_infrastructure: f64,
    budget_defense: f64,
    budget_welfare: f64,
    budget_research: f64,
    budget_security: f64,
    budget_pct: f64,
    lat: f64,
    lon: f64,
    infrastructure_quality: f64,
    base_energy_demand_gw: f64,
    energy_demand_gw: f64,
    energy_supply_gw: f64,
    energy_reserve_ratio: f64,
    electricity_price_idx: f64,
    co2_emissions_mt: f64,
    endowment_energy: f64,
    endowment_oil: f64,
    endowment_minerals: f64,
    endowment_agriculture: f64,
    endowment_manufacturing: f64,
    endowment_tech: f64,
    endowment_services: f64,
    endowment_defense: f64,
    trade_partner_isos: Vec<String>,
    energy_partners: f64,
    #[serde(default)]
    energy_partner_isos: Vec<String>,
    sanctioned_by: f64,
    war_count: f64,
    war_exhaustion: f64,
    ally_defense_bonus: f64,
    forces: Forces,
    cab_energy_build_speed: f64,
    cab_energy_efficiency: f64,
    cab_revenue_mult: f64,
    cab_spread_bps: f64,
    cab_growth: f64,
    cab_healthcare: f64,
    cab_stability: f64,
    cab_unrest: f64,
    cab_approval: f64,
    cab_military: f64,
    social_groups: Vec<SocialGroup>,
    plants: Vec<PlantSeed>,
    total_seats: u32,
    election_cycle_days: u32,
    next_election_day: u32,
    parties: Vec<crate::cabinet::Party>,
    politicians: Vec<crate::cabinet::Politician>,
}

fn world() -> &'static WorldFile {
    static WORLD: OnceLock<WorldFile> = OnceLock::new();
    WORLD.get_or_init(|| load_world().unwrap_or_else(|err| panic!("world_2026.json: {err}")))
}

/// Seats won per point of support in the opening parliament, relative to a
/// proportional split (1.0). It captures the electoral system behind the seeded
/// seats; parties without a usable seed count as proportional.
pub fn opening_seat_weight(iso: &str, party_id: &str) -> f64 {
    let Some(seed) = world().nations.iter().find(|nation| nation.iso_num == iso) else {
        return 1.0;
    };
    let seats: u32 = seed.parties.iter().map(|party| party.seats).sum();
    let support: f64 = seed.parties.iter().map(|party| party.support_pct).sum();
    match seed.parties.iter().find(|party| party.id == party_id) {
        Some(party) if party.seats > 0 && party.support_pct > 0.0 => {
            (f64::from(party.seats) / f64::from(seats)) / (party.support_pct / support)
        }
        _ => 1.0,
    }
}

fn load_world() -> Result<WorldFile, String> {
    let text = include_str!("../assets/world_2026.json");
    let world: WorldFile = serde_json::from_str(text).map_err(|err| err.to_string())?;
    if world.nations.len() != 173 {
        return Err(format!("expected 173 nations, got {}", world.nations.len()));
    }
    Ok(world)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PlantKind {
    Gas,
    Coal,
    Solar,
    Wind,
    Hydro,
    Nuclear,
}

impl PlantKind {
    pub(crate) const ALL: [Self; 6] = [
        Self::Gas,
        Self::Coal,
        Self::Solar,
        Self::Wind,
        Self::Hydro,
        Self::Nuclear,
    ];

    pub(crate) fn index(self) -> usize {
        Self::ALL.iter().position(|kind| *kind == self).unwrap_or(0)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Gas => "gas",
            Self::Coal => "carbone",
            Self::Solar => "solare",
            Self::Wind => "eolico",
            Self::Hydro => "idro",
            Self::Nuclear => "nucleare",
        }
    }

    /// Stable lowercase key shared with UI plant blueprints.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Gas => "gas",
            Self::Coal => "coal",
            Self::Solar => "solar",
            Self::Wind => "wind",
            Self::Hydro => "hydro",
            Self::Nuclear => "nuclear",
        }
    }

    /// Italian display name for globe tooltips and legend.
    pub(crate) fn label_it(self) -> &'static str {
        match self {
            Self::Gas => "Gas",
            Self::Coal => "Carbone",
            Self::Solar => "Solare",
            Self::Wind => "Eolico",
            Self::Hydro => "Idroelettrico",
            Self::Nuclear => "Nucleare",
        }
    }

    /// Marker color matching `PLANT_BUILD_OPTIONS` in `ui.rs`.
    pub(crate) fn marker_color(self) -> Color {
        match self {
            Self::Gas => Color::srgb_u8(0xfb, 0x92, 0x3c),
            Self::Coal => Color::srgb_u8(0x94, 0xa3, 0xb8),
            Self::Solar => Color::srgb_u8(0xfa, 0xcc, 0x15),
            Self::Wind => Color::srgb_u8(0x34, 0xd3, 0x99),
            Self::Hydro => Color::srgb_u8(0x60, 0xa5, 0xfa),
            Self::Nuclear => Color::srgb_u8(0x38, 0xbd, 0xf8),
        }
    }

    fn needs_fuel(self) -> bool {
        matches!(self, Self::Gas | Self::Coal)
    }

    fn co2_per_gw(self) -> f64 {
        match self {
            Self::Nuclear => 0.1,
            Self::Gas => 3.4,
            Self::Solar => 0.15,
            Self::Wind => 0.12,
            Self::Hydro => 0.08,
            Self::Coal => 7.8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, Deserialize)]
pub(crate) struct PlantInfo {
    pub kind: PlantKind,
    pub capacity_gw: f64,
    pub build_days_left: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lat: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lon: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, Deserialize)]
pub(crate) struct PlantSeed {
    kind: PlantKind,
    capacity_gw: f64,
    #[serde(default)]
    build_days_left: u32,
    #[serde(default)]
    maintenance_b: f64,
    #[serde(default)]
    co2_per_gw: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lat: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lon: Option<f32>,
}

impl PlantSeed {
    fn co2_per_gw(&self) -> f64 {
        if self.co2_per_gw > 0.0 {
            self.co2_per_gw
        } else {
            self.kind.co2_per_gw()
        }
    }
}

fn plant_blueprint(kind: PlantKind) -> (f64, f64, u32) {
    match kind {
        PlantKind::Nuclear => (3.2, 11.5, 420),
        PlantKind::Gas => (1.8, 2.8, 140),
        PlantKind::Solar => (1.2, 2.2, 90),
        PlantKind::Wind => (1.6, 3.4, 150),
        PlantKind::Hydro => (2.0, 5.5, 240),
        PlantKind::Coal => (2.2, 2.0, 120),
    }
}

/// Building time of a gas plant, in days.
pub(crate) fn gas_site_days() -> u32 {
    plant_blueprint(PlantKind::Gas).2
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn recalc_nations(
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    month: u8,
    isos: &[String],
) {
    let grid = grid_snapshot(nations);
    for iso in isos {
        if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == *iso) {
            let mods = treaty_mods(iso, &grid, wars, diplomacy);
            nation.recalculate(market, day, month, mods);
        }
    }
}

/// Select the active national research program for the player nation (issue #10).
pub fn set_player_active_research(
    player_iso: &str,
    nations: &mut [NationEconomy],
    index: usize,
    government: bool,
) -> Result<String, String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo può cambiare il programma di ricerca attivo."
                .into(),
        );
    }
    if index >= 3 {
        return Err("Programma di ricerca non valido.".into());
    }
    let Some(player) = nations.iter_mut().find(|n| n.iso_num == player_iso) else {
        return Err("Nazione giocatore assente.".into());
    };
    if player.research_done[index] {
        return Err(format!(
            "Il programma \"{}\" è già completato.",
            RESEARCH_PROGRAM_NAMES[index]
        ));
    }
    player.active_research = index;
    Ok(format!(
        "Ricerca indirizzata su: {}.",
        RESEARCH_PROGRAM_NAMES[index]
    ))
}

#[allow(clippy::too_many_arguments)]
fn run_major_ai(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    day: u32,
    month: u8,
    rng: &mut impl FnMut() -> f64,
    leaders: &crate::nexus::LeaderMemories,
) -> Vec<crate::news::NewsDraft> {
    let mut ai_news: Vec<crate::news::NewsDraft> = Vec::new();
    let recent_player_sanctions: Vec<String> = intel.pending_retaliation_targets().to_vec();
    for iso in world().major_order.clone() {
        if iso == player {
            continue;
        }
        let Some(index) = nations
            .iter()
            .position(|nation| nation.iso_num == iso && !nation.annexed)
        else {
            continue;
        };
        // Issue #6: deterministic retaliation when the player imposes new sanctions on a major.
        if intel.take_pending_retaliation(&iso) && intel.sanctions_against(player, &iso) {
            let mut ret_instruments = intel.instruments_from(player, &iso);
            if ret_instruments.is_empty() {
                ret_instruments.push(crate::intel::SanctionInstrument::Trade);
            }
            let already_sanctioning = intel.sanctions_against(&iso, player);
            intel.add_sanction(&iso, player);
            intel.set_sanction_instruments(player, &iso, player, &ret_instruments);
            intel.shift_relation(&iso, player, -15.0);
            let cut_trade = ret_instruments.contains(&crate::intel::SanctionInstrument::Trade);
            let cut_energy = ret_instruments.contains(&crate::intel::SanctionInstrument::Energy);
            if cut_trade {
                nations[index].remove_trade_partner(player);
            }
            if cut_energy {
                nations[index].remove_energy_partner(player);
            }
            let major_name = nations[index].name.clone();
            let mut player_name = player.to_string();
            if let Some(p_nation) = nations.iter_mut().find(|n| n.iso_num == player) {
                if cut_trade {
                    p_nation.remove_trade_partner(&iso);
                }
                if cut_energy {
                    p_nation.remove_energy_partner(&iso);
                }
                if !already_sanctioning {
                    p_nation.add_sanctioned_by();
                }
                let (t, f, e) = intel.sanction_pressure(player);
                p_nation.set_sanction_pressure(t, f, e);
                player_name = p_nation.name.clone();
            }
            let labels = ret_instruments
                .iter()
                .map(|item| item.plural_label())
                .collect::<Vec<_>>()
                .join(", ");
            ai_news.push(crate::news::NewsDraft {
                day,
                category: "diplomacy",
                severity: "warning",
                title: format!("{major_name} reagisce con controsanzioni contro {player_name}"),
                body: format!(
                    "In risposta alle nostre sanzioni, {major_name} impone misure reciproche ({labels}) e riduce le relazioni bilaterali (-15)."
                ),
                nation_iso: iso.clone(),
            });
        }
        let under = nations[index].building_plants();
        if nations[index].energy_reserve_ratio < 1.02
            && under < 2
            && nations[index].treasury_b > -22.0
        {
            let pick = if nations[index].gdp_b > 2500.0 && nations[index].treasury_b > 15.0 {
                if rng() < 0.4 {
                    PlantKind::Nuclear
                } else {
                    PlantKind::Wind
                }
            } else if nations[index].energy_reserve_ratio < 0.92 {
                PlantKind::Gas
            } else if rng() < 0.55 {
                PlantKind::Solar
            } else {
                PlantKind::Wind
            };
            let grid = grid_snapshot(nations);
            let mods = treaty_mods(&iso, &grid, wars, diplomacy);
            nations[index].start_plant(pick, market, day, month, mods, None, None);
        }
        if nations[index].debt_to_gdp_pct > 150.0 && nations[index].monthly_balance_b < 0.0 {
            let nation = &mut nations[index];
            nation.budget_welfare = round2(clamp(nation.budget_welfare - 0.3, 2.0, 20.0));
            nation.budget_infrastructure =
                round2(clamp(nation.budget_infrastructure - 0.15, 0.5, 10.0));
            nation.income_tax = round2(clamp(nation.income_tax + 0.4, 10.0, 55.0));
            nation.corporate_tax = round2(clamp(nation.corporate_tax + 0.3, 8.0, 45.0));
            nation.budget_pct = round2(
                nation.budget_healthcare
                    + nation.budget_education
                    + nation.budget_infrastructure
                    + nation.budget_defense
                    + nation.budget_welfare
                    + nation.budget_research
                    + nation.budget_security,
            );
            let grid = grid_snapshot(nations);
            let mods = treaty_mods(&iso, &grid, wars, diplomacy);
            nations[index].recalculate(market, day, month, mods);
        }
    }
    let majors: Vec<String> = world()
        .major_order
        .iter()
        .filter(|iso| {
            !nations
                .iter()
                .any(|nation| nation.annexed && nation.iso_num == **iso)
        })
        .cloned()
        .collect();
    if majors.len() >= 2 && rng() < 0.25 {
        let pick = ((rng() * majors.len() as f64).floor() as usize).min(majors.len() - 1);
        let iso_a = majors[pick].clone();
        // Issue #6: a major on good terms (>= 35) with a player-sanctioned target
        // will not sign a fresh AI trade deal with the player in the same month.
        let friendly_to_sanctioned_target = |major_iso: &str| -> bool {
            recent_player_sanctions
                .iter()
                .any(|target| target != major_iso && intel.relation(major_iso, target) >= 35.0)
        };
        let partner = majors.iter().find(|iso_b| {
            let involves_player = iso_a == player || iso_b.as_str() == player;
            let other_major = if iso_a == player {
                iso_b.as_str()
            } else {
                iso_a.as_str()
            };
            iso_b.as_str() != iso_a
                && nations.iter().any(|nation| {
                    nation.iso_num == iso_a
                        && !nation.partner_isos.iter().any(|have| have == *iso_b)
                })
                && !wars.at_war(&iso_a, iso_b)
                && !intel.sanctions_against(&iso_a, iso_b)
                && !intel.sanctions_against(iso_b, &iso_a)
                && !(involves_player && friendly_to_sanctioned_target(other_major))
                && intel.relation(&iso_a, iso_b) >= 25.0
        });
        if let Some(iso_b) = partner.cloned() {
            for nation in nations.iter_mut() {
                if nation.iso_num == iso_a && !nation.partner_isos.iter().any(|have| have == &iso_b)
                {
                    nation.partner_isos.push(iso_b.clone());
                    nation.trade_partners = nation.partner_isos.len() as f64;
                } else if nation.iso_num == iso_b
                    && !nation.partner_isos.iter().any(|have| have == &iso_a)
                {
                    nation.partner_isos.push(iso_a.clone());
                    nation.trade_partners = nation.partner_isos.len() as f64;
                }
            }
        }
    }
    // The "same month" window closes here: only majors consume their own entry,
    // so sanctions on minor states would otherwise block AI deals forever.
    intel.clear_pending_retaliation();

    // Issue #88: living AI geopolitics — rare regional friction, diplomatic
    // alignment shifts, and bounded AI war declarations with explicit causes.
    // Starts from the fourth month end AFTER existing RNG draws so the opening
    // quarter and deterministic parity fixtures stay untouched.
    if day >= AI_GEOPOLITICS_START_DAY {
        ai_news.extend(run_ai_geopolitics_step(
            player, nations, wars, diplomacy, intel, &majors, day, rng, leaders,
        ));
    }

    ai_news
}

/// 30 April 2026, the fourth month end.
const AI_GEOPOLITICS_START_DAY: u32 = 119;

/// Great-circle distance in kilometers between two `(lat, lon)` points in degrees.
pub(crate) fn geo_distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat * 0.5).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon * 0.5).sin().powi(2);
    6371.0 * 2.0 * a.clamp(0.0, 1.0).sqrt().asin()
}

pub(crate) fn shares_defensive_bloc(a: &NationEconomy, b: &NationEconomy) -> bool {
    const DEFENSIVE: [&str; 4] = ["NATO", "UE", "BRICS+", "G7"];
    a.alliances
        .iter()
        .any(|al| DEFENSIVE.contains(&al.as_str()) && b.has_alliance(al))
}

/// Evaluates monthly AI diplomatic friction, rare alliance shifts, and bounded
/// AI war declarations (Issue #88) so the world stays alive without turning into
/// perpetual total war.
#[allow(clippy::too_many_arguments)]
fn run_ai_geopolitics_step(
    player: &str,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    majors: &[String],
    day: u32,
    rng: &mut impl FnMut() -> f64,
    leaders: &crate::nexus::LeaderMemories,
) -> Vec<crate::news::NewsDraft> {
    let mut drafts = Vec::new();

    // 1. Gradual geopolitical friction between regional non-allied major rivals
    //    so latent tensions can occasionally escalate into a real diplomatic crisis.
    let mut rival_pairs: Vec<(String, String, f64, f64)> = Vec::new();
    for i in 0..majors.len() {
        let iso_a = &majors[i];
        let Some(na) = nations.iter().find(|n| n.iso_num == *iso_a && !n.annexed) else {
            continue;
        };
        for iso_b in majors.iter().skip(i + 1) {
            let Some(nb) = nations.iter().find(|n| n.iso_num == *iso_b && !n.annexed) else {
                continue;
            };
            if shares_defensive_bloc(na, nb) || wars.at_war(iso_a, iso_b) {
                continue;
            }
            let dist = geo_distance_km(na.lat, na.lon, nb.lat, nb.lon);
            if dist <= 3200.0 {
                let rel = intel.relation(iso_a, iso_b);
                if rel < 10.0 {
                    rival_pairs.push((iso_a.clone(), iso_b.clone(), rel, dist));
                }
            }
        }
    }
    if !rival_pairs.is_empty() && rng() < 0.35 {
        let idx = ((rng() * rival_pairs.len() as f64).floor() as usize).min(rival_pairs.len() - 1);
        let (ref a, ref b, rel, _) = rival_pairs[idx];
        let drop = if rel < -20.0 { -10.0 } else { -7.0 };
        intel.shift_relation(a, b, drop);
    }

    // 2. Rare AI alliance/alignment shifts (Bug #8):
    //    (a) A major in BRICS+/MERCOSUR/ASEAN strained by sanctions/war or hostile
    //        internal relations can leave the bloc.
    //    (b) An unaligned major on warm terms (>= 38) with a bloc anchor can join
    //        BRICS+, ASEAN, or MERCOSUR so the alliance map genuinely evolves!
    if let Some(strain) = diplomacy.initiative.strain.take() {
        let name = nation_label(nations, &strain.iso);
        let pact = &strain.pact;
        let leaves = nations
            .iter()
            .find(|n| n.iso_num == strain.iso && !n.annexed)
            .is_some_and(|n| bloc_strained(n, pact, nations, intel));
        if leaves {
            if let Some(n) = nations.iter_mut().find(|n| n.iso_num == strain.iso) {
                n.leave_alliance(pact);
            }
        }
        drafts.push(crate::news::NewsDraft {
            day,
            category: "diplomacy",
            severity: if leaves { "warning" } else { "info" },
            title: if leaves {
                format!("{name} lascia il blocco {pact}")
            } else {
                format!("{name} resta in {pact}")
            },
            body: if leaves {
                format!("Dopo forti contrasti diplomatici ed economici con altri membri, {name} formalizza l'uscita da {pact}.")
            } else {
                format!("I contrasti con gli altri membri rientrano: {name} conferma l'adesione a {pact}.")
            },
            nation_iso: strain.iso.clone(),
        });
    } else if day >= AI_GEOPOLITICS_START_DAY && rng() < 0.10 {
        let mut shifted = false;
        let strained = nations
            .iter()
            .filter(|n| n.is_major && !n.annexed && n.iso_num != player)
            .find_map(|n| {
                ["BRICS+", "MERCOSUR", "ASEAN"]
                    .into_iter()
                    .find(|pact| bloc_strained(n, pact, nations, intel))
                    .map(|pact| (n.iso_num.clone(), n.name.clone(), pact))
            });
        if let Some((iso, name, pact)) = strained {
            drafts.push(crate::news::NewsDraft {
                day,
                category: "diplomacy",
                severity: "warning",
                title: format!("{pact} si incrina: {name} minaccia l'uscita"),
                body: format!("{name} è in contrasto con altri membri di {pact}. Decide entro un mese se restare."),
                nation_iso: iso.clone(),
            });
            diplomacy.initiative.strain = Some(crate::initiative::BlocStrain {
                iso,
                pact: pact.to_string(),
            });
            shifted = true;
        }
        if !shifted {
            let join_candidate = nations
                .iter()
                .filter(|n| {
                    n.is_major
                        && !n.annexed
                        && n.iso_num != player
                        && n.alliances.is_empty()
                        && n.war_count < 1.0
                })
                .find_map(|n| {
                    let anchors = [
                        ("BRICS+", "156"),
                        ("ASEAN", "360"),
                        ("MERCOSUR", "076"),
                        ("NATO", "840"),
                    ];
                    anchors.into_iter().find_map(|(pact, anchor_iso)| {
                        let anchor = nations
                            .iter()
                            .find(|a| a.iso_num == anchor_iso && !a.annexed)?;
                        let dist = geo_distance_km(n.lat, n.lon, anchor.lat, anchor.lon);
                        let rel = intel.relation(&n.iso_num, anchor_iso);
                        let close_ok = pact == "BRICS+" || dist <= 4500.0;
                        if close_ok && rel >= 35.0 {
                            Some((n.iso_num.clone(), pact))
                        } else {
                            None
                        }
                    })
                });
            if let Some((iso_join, pact)) = join_candidate {
                if let Some(n) = nations.iter_mut().find(|x| x.iso_num == iso_join) {
                    n.alliances.push(pact.to_string());
                    drafts.push(crate::news::NewsDraft {
                        day,
                        category: "diplomacy",
                        severity: "info",
                        title: format!("{} aderisce al blocco {pact}", n.name),
                        body: format!(
                            "Dopo un progressivo riavvicinamento strategico e commerciale, {} entra ufficialmente in {pact}.",
                            n.name
                        ),
                        nation_iso: iso_join,
                    });
                }
            }
        }
    }

    // 3. Bounded AI war declarations (Issue #88):
    //    Requires AI_GEOPOLITICS_START_DAY, < 3 active fighting fronts worldwide, and explicit
    //    hostility + proximity + force balance + low exhaustion gates.
    let active_fronts = wars
        .fronts
        .iter()
        .filter(|f| f.phase == WarPhase::Fighting)
        .count();
    let crisis = wars.crisis.take();
    if day < AI_GEOPOLITICS_START_DAY || (active_fronts >= 3 && crisis.is_none()) {
        return drafts;
    }

    // Collect qualified (attacker, defender, relation, dist, sanctions) candidates
    let mut candidates: Vec<(String, String, f64, f64, bool)> = Vec::new();
    for att_iso in majors {
        if att_iso == player {
            continue;
        }
        let Some(att) = nations.iter().find(|n| n.iso_num == *att_iso && !n.annexed) else {
            continue;
        };
        if att.war_count >= 1.0
            || att.under_foreign_control()
            || att.war_exhaustion >= 35.0
            || att.stability_pct < 42.0
            || att.military_strength < 46.0
            || att.treasury_b <= -15.0
        {
            continue;
        }
        for def in nations.iter() {
            if def.annexed
                || def.under_foreign_control()
                || def.iso_num == *att_iso
                || def.war_count >= 2.0
                || wars.at_war(att_iso, &def.iso_num)
                || att.shares_alliance(def)
                || has_peace_pact(diplomacy, att_iso, &def.iso_num)
            {
                continue;
            }
            // Limit AI targets to major powers or nearby regional states with real stakes
            let dist = geo_distance_km(att.lat, att.lon, def.lat, def.lon);
            if dist > 3000.0 || (!def.is_major && dist > 1400.0) {
                continue;
            }
            if att.military_strength < crate::war::deterrent_strength(def) * 0.78 {
                continue;
            }
            let rel = intel.relation(att_iso, &def.iso_num);
            let sanctioned = intel.sanctions_against(att_iso, &def.iso_num)
                || intel.sanctions_against(&def.iso_num, att_iso);
            let hostile_enough = rel <= -35.0 || (sanctioned && rel <= -22.0);
            if hostile_enough {
                candidates.push((att_iso.clone(), def.iso_num.clone(), rel, dist, sanctioned));
            }
        }
    }

    // Rivalries of the agendas can become disputes too, even where no attack is
    // possible: those end with sanctions or a settlement.
    let mut disputes: Vec<(crate::initiative::Grounds, f64, f64)> = candidates
        .into_iter()
        .map(|(attacker, defender, rel, distance_km, sanctioned)| {
            (
                crate::initiative::Grounds {
                    attacker,
                    defender,
                    war: Some(crate::initiative::WarGrounds {
                        distance_km,
                        sanctioned,
                    }),
                },
                rel,
                distance_km,
            )
        })
        .collect();
    // Against the player a grudge is enough, even when the main rival is another.
    let player_iso_num = player.to_string();
    let targets = diplomacy
        .initiative
        .agendas
        .iter()
        .flat_map(|(iso, agenda)| {
            let grudge = diplomacy
                .initiative
                .resents(iso, player, intel, day)
                .then_some(&player_iso_num);
            let rival = agenda.rival.as_ref().filter(|rival| Some(*rival) != grudge);
            rival
                .into_iter()
                .chain(grudge)
                .map(move |target| (iso, target))
        });
    for (iso, rival) in targets.filter(|(iso, _)| *iso != player) {
        let rel = intel.relation(iso, rival);
        let find = |wanted: &str| nations.iter().find(|n| n.iso_num == wanted);
        let (Some(att), Some(def)) = (find(iso), find(rival)) else {
            continue;
        };
        if rel > crate::initiative::DISPUTE_RELATION
            || !majors.contains(iso)
            || att.annexed
            || def.annexed
            || att.under_foreign_control()
            || def.under_foreign_control()
            || shares_defensive_bloc(att, def)
            || wars.at_war(iso, rival)
            || disputes
                .iter()
                .any(|(g, ..)| g.attacker == *iso && g.defender == *rival)
            || has_peace_pact(diplomacy, iso, rival)
        {
            continue;
        }
        disputes.push((
            crate::initiative::Grounds {
                attacker: iso.clone(),
                defender: rival.clone(),
                war: None,
            },
            rel,
            geo_distance_km(att.lat, att.lon, def.lat, def.lon),
        ));
    }

    if let Some(crisis) = crisis {
        let grounds = disputes
            .into_iter()
            .map(|(grounds, ..)| grounds)
            .find(|g| g.attacker == crisis.attacker && g.defender == crisis.defender);
        drafts.push(crate::initiative::advance_dispute(
            crisis,
            grounds,
            active_fronts < 3,
            nations,
            wars,
            diplomacy,
            intel,
            player,
            day,
            rng,
        ));
        return drafts;
    }
    disputes.retain(|(g, ..)| !diplomacy.initiative.in_truce(&g.attacker, &g.defender, day));
    // Most severe hostility first, deterministically.
    disputes.sort_by(|a, b| {
        b.0.war
            .is_some()
            .cmp(&a.0.war.is_some())
            .then_with(|| a.1.total_cmp(&b.1))
            .then_with(|| a.2.total_cmp(&b.2))
            .then_with(|| a.0.attacker.cmp(&b.0.attacker))
    });
    if disputes.is_empty() {
        return drafts;
    }
    // Mostly the pair closest to a war, otherwise any open grudge; one in four
    // goes to the player when somebody has a reason for it.
    let wars_first = disputes
        .iter()
        .take_while(|(g, ..)| g.war.is_some())
        .count();
    let at_player = disputes.iter().position(|(g, ..)| g.defender == player);
    let lot = rng();
    let pick = match at_player {
        Some(index) if lot < 0.25 => index,
        _ if lot < 0.85 && wars_first > 0 => 0,
        _ => ((rng() * disputes.len() as f64) as usize).min(disputes.len() - 1),
    };
    let (grounds, rel, _) = disputes.swap_remove(pick);
    let severity = ((-rel - 22.0) / 78.0).clamp(0.0, 1.0);
    let chance = if active_fronts == 0 {
        0.24 + severity * 0.20
    } else {
        0.14 + severity * 0.14
    };
    // A dispute takes months and there is one at a time: without this weight the
    // quarrels that cannot become a war would crowd out those that can.
    let weight = if grounds.war.is_some() { 2.0 } else { 0.6 };
    let posture = nations
        .iter()
        .find(|nation| nation.iso_num == grounds.defender)
        .map_or(1.0, |nation| nation.defense_posture.dispute_mult());
    // Against the player, what that leader thinks of us counts too (#145).
    let trust = if grounds.defender == player {
        leaders
            .get(&grounds.attacker)
            .map_or(1.0, |memory| crate::nexus::trust_dispute_mult(memory.trust))
    } else {
        1.0
    };
    if rng() < chance * weight * posture * trust {
        drafts.push(crate::initiative::open_dispute(
            grounds, wars, nations, intel, player, day,
        ));
    }
    drafts
}

/// A member at odds with its bloc: a hostile fellow member, or heavy sanctions at
/// a time of internal weakness.
fn bloc_strained(
    nation: &NationEconomy,
    pact: &str,
    nations: &[NationEconomy],
    intel: &IntelState,
) -> bool {
    nation.has_alliance(pact)
        && (nations.iter().any(|other| {
            !other.annexed
                && other.iso_num != nation.iso_num
                && other.has_alliance(pact)
                && intel.relation(&nation.iso_num, &other.iso_num) <= -25.0
        }) || (nation.sanction_trade >= 2.0 && nation.stability_pct < 45.0))
}

fn has_peace_pact(diplomacy: &DiplomacyState, a: &str, b: &str) -> bool {
    crate::diplomacy::get_treaties_between(diplomacy, a, b)
        .iter()
        .any(|treaty| {
            treaty.active
                && matches!(
                    treaty.kind,
                    TreatyKind::NonAggression | TreatyKind::DefensePact | TreatyKind::Alliance
                )
        })
}

pub(crate) fn nation_label(nations: &[NationEconomy], iso: &str) -> String {
    nations
        .iter()
        .find(|nation| nation.iso_num == iso)
        .map_or_else(|| iso.to_string(), |nation| nation.name.clone())
}

fn plant_blueprint_maintenance(kind: PlantKind) -> f64 {
    match kind {
        PlantKind::Nuclear => 0.16,
        PlantKind::Gas => 0.22,
        PlantKind::Solar => 0.05,
        PlantKind::Wind => 0.07,
        PlantKind::Hydro => 0.06,
        PlantKind::Coal => 0.20,
    }
}

fn plant_maintenance(kind: PlantKind, capacity_gw: f64) -> f64 {
    let blueprint_gw = match kind {
        PlantKind::Nuclear => 3.2,
        PlantKind::Gas => 1.8,
        PlantKind::Solar => 1.2,
        PlantKind::Wind => 1.6,
        PlantKind::Hydro => 2.0,
        PlantKind::Coal => 2.2,
    };
    round2((plant_blueprint_maintenance(kind) * (capacity_gw / blueprint_gw) * 0.34).max(0.01))
}

fn plant_upkeep(plant: &PlantSeed) -> f64 {
    if plant.maintenance_b > 0.0 {
        plant.maintenance_b
    } else {
        plant_maintenance(plant.kind, plant.capacity_gw)
    }
}

fn grid_snapshot(nations: &[NationEconomy]) -> std::collections::BTreeMap<String, GridPoint> {
    nations
        .iter()
        .map(|nation| {
            (
                nation.iso_num.clone(),
                GridPoint {
                    demand: nation.energy_demand_gw,
                    supply: nation.energy_supply_gw,
                    stability_pct: nation.stability_pct,
                    sanction_energy: nation.sanction_energy,
                    war_count: nation.war_count,
                    energy_partner_isos: nation.energy_partner_isos.clone(),
                },
            )
        })
        .collect()
}

fn partner_energy_reliability_from_grid(
    iso: &str,
    nation: &GridPoint,
    grid: &std::collections::BTreeMap<String, GridPoint>,
    wars: &ActiveWars,
) -> (f64, u32) {
    if nation.energy_partner_isos.is_empty() {
        return (0.72, 0);
    }
    let mut sum = 0.0;
    let mut distressed = 0u32;
    let mut counted = 0u32;
    for partner_iso in &nation.energy_partner_isos {
        let Some(partner) = grid.get(partner_iso) else {
            continue;
        };
        counted += 1;
        let rel = if wars.at_war(iso, partner_iso) {
            0.0
        } else {
            let mut penalty = 0.0;
            if partner.war_count > 0.0 {
                penalty += 0.42;
            }
            if partner.sanction_energy >= 2.0 {
                penalty += 0.45;
            }
            if partner.stability_pct < 45.0 {
                penalty += ((45.0 - partner.stability_pct) / 45.0) * 0.35;
            }
            clamp(1.0 - penalty, 0.12, 1.0)
        };
        if rel < 0.85 {
            distressed += 1;
        }
        sum += rel;
    }
    if counted == 0 {
        return (0.72, 0);
    }
    (
        round2(clamp(sum / f64::from(counted), 0.10, 1.0)),
        distressed,
    )
}

/// Public helper for Energy UI and tests: average supply reliability (0.10..=1.0)
/// across real energy partners and how many are currently distressed (war, heavy
/// energy sanctions, or instability < 45%).
pub fn compute_partner_energy_reliability(
    nation: &NationEconomy,
    all_nations: &[NationEconomy],
    wars: &ActiveWars,
) -> (f64, u32) {
    let grid = grid_snapshot(all_nations);
    let Some(point) = grid.get(&nation.iso_num) else {
        return (1.0, 0);
    };
    partner_energy_reliability_from_grid(&nation.iso_num, point, &grid, wars)
}

fn treaty_mods(
    iso: &str,
    grid: &std::collections::BTreeMap<String, GridPoint>,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
) -> TreatyMods {
    treaty_mods_with(iso, grid, wars, &diplomacy.treaties)
}

fn treaty_mods_with(
    iso: &str,
    grid: &std::collections::BTreeMap<String, GridPoint>,
    wars: &ActiveWars,
    treaties: &[Treaty],
) -> TreatyMods {
    let Some(nation) = grid.get(iso) else {
        return TreatyMods::default();
    };
    let mut trade_bonus = 0.0;
    let mut energy_bonus_gw = 0.0;
    let mut spread = 0.0;
    let mut gdp_growth = 0.0;
    let mut stability = 0.0;
    let mut military = 0.0;
    let mut research = 0.0;
    let mut active = 0;
    for treaty in treaties {
        if !treaty.active {
            continue;
        }
        let partner = if treaty.a == iso {
            treaty.b.as_str()
        } else if treaty.b == iso {
            treaty.a.as_str()
        } else {
            continue;
        };
        if wars.at_war(iso, partner) {
            continue;
        }
        active += 1;
        let level = f64::from(treaty.level);
        let level_scale = 0.8 + level * 0.2;
        match treaty.kind {
            TreatyKind::PreferentialTrade => {
                trade_bonus += 0.04 * level_scale;
                gdp_growth += 0.08 * level_scale;
                spread += 5.0 * level_scale;
            }
            TreatyKind::EnergyCorridor => {
                energy_bonus_gw += corridor_gw(nation, grid.get(partner), treaty.level);
                spread += 4.0 * level_scale;
            }
            TreatyKind::DefensePact => {
                military += 2.5 * level_scale;
                stability += 1.2 * level_scale;
                spread += 5.0 * level_scale;
            }
            TreatyKind::Alliance => {
                military += 2.0 * level_scale;
                stability += level_scale;
            }
            TreatyKind::TechExchange => {
                research += 2.2 * level_scale;
                gdp_growth += 0.06 * level_scale;
                trade_bonus += 0.015 * level_scale;
            }
            TreatyKind::IntelSharing => {
                stability += 0.8 * level_scale;
            }
            TreatyKind::NonAggression => {
                spread += 8.0 * level_scale;
                stability += 1.5 * level_scale;
            }
        }
    }
    let (partner_energy_reliability, _) =
        partner_energy_reliability_from_grid(iso, nation, grid, wars);
    if active == 0 {
        return TreatyMods {
            partner_energy_reliability,
            ..TreatyMods::default()
        };
    }
    let max_corridor = (nation.demand * 0.25).max(1.0);
    TreatyMods {
        trade_bonus: round2(clamp(trade_bonus, 0.0, 0.25)),
        energy_bonus_gw: round2(clamp(energy_bonus_gw, 0.0, max_corridor)),
        spread_reduction_bps: round1(clamp(spread, 0.0, 36.0)),
        gdp_growth: round2(clamp(gdp_growth, 0.0, 0.55)),
        stability: round2(clamp(stability, 0.0, 6.0)),
        military: round2(clamp(military, 0.0, 10.0)),
        research: round2(clamp(research, 0.0, 10.0)),
        partner_energy_reliability,
    }
}

fn corridor_gw(nation: &GridPoint, partner: Option<&GridPoint>, level: u8) -> f64 {
    let level_scale = 0.85 + f64::from(level) * 0.15;
    let demand_share = clamp(nation.demand * 0.035, 0.25, 16.0);
    let partner_cap = partner
        .map(|point| point.supply * 0.08)
        .unwrap_or(16.0)
        .max(0.25);
    round2(demand_share.min(partner_cap) * level_scale)
}

/// ISO code of a nation of the 2026 world: copying it costs nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IsoCode(&'static str);

impl IsoCode {
    /// `None` when the world has no such nation.
    pub fn known(iso: &str) -> Option<Self> {
        world_isos().find(|known| *known == iso).map(Self)
    }
}

/// The nation in play. A new game, a load and the return to the menu change it;
/// the simulation never reads it: it receives the code as a parameter.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerNation(pub IsoCode);

impl PlayerNation {
    pub fn iso(self) -> &'static str {
        self.0 .0
    }
}

/// The nation shown behind the menu before a game starts.
impl Default for PlayerNation {
    fn default() -> Self {
        Self(IsoCode(world().player.as_str()))
    }
}

pub fn reseat_player_party(nation: &mut NationEconomy, player: &str) {
    reseat_player_party_for_role(nation, player, true);
}

/// Web `finalizeParties`: the player party is chosen from the coalition pool
/// when governing, from the opposition pool otherwise (largest seats).
pub fn reseat_player_party_for_role(nation: &mut NationEconomy, player: &str, government: bool) {
    let chosen = if nation.iso_num == player {
        let mut pool: Vec<usize> = nation
            .parties
            .iter()
            .enumerate()
            .filter(|(_, party)| party.in_coalition == government)
            .map(|(index, _)| index)
            .collect();
        if pool.is_empty() {
            pool = (0..nation.parties.len()).collect();
        }
        pool.into_iter().max_by(|&left, &right| {
            nation.parties[left]
                .seats
                .cmp(&nation.parties[right].seats)
                .then_with(|| {
                    nation.parties[left]
                        .support_pct
                        .total_cmp(&nation.parties[right].support_pct)
                })
        })
    } else {
        None
    };
    for (index, party) in nation.parties.iter_mut().enumerate() {
        party.is_player_party = chosen == Some(index);
    }
}

pub fn nation_name(iso: &str) -> Option<&'static str> {
    world()
        .nations
        .iter()
        .find(|nation| nation.iso_num == iso)
        .map(|nation| nation.name.as_str())
}

pub(crate) fn refresh_nation(
    nations: &mut [NationEconomy],
    iso: &str,
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
) {
    let month = crate::game::GameClock { day }.month_index();
    let grid = grid_snapshot(nations);
    let mods = treaty_mods(iso, &grid, wars, diplomacy);
    if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == iso) {
        nation.recalculate(market, day, month, mods);
    }
}

/// What decommissioning a plant (or cancelling its site) would change (#208).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecommissionPreview {
    pub capacity_gw: f64,
    pub building: bool,
    pub refund_b: f64,
    pub coverage_before: f64,
    pub coverage_after: f64,
}

/// Runs the real decommission on a copy, so the preview cannot disagree with it.
#[allow(clippy::too_many_arguments)]
pub fn preview_decommission(
    player: &str,
    nations: &[NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    index: usize,
    government: bool,
) -> Result<DecommissionPreview, String> {
    let mut after = nations.to_vec();
    decommission_player_plant(
        player, &mut after, market, wars, diplomacy, day, index, government,
    )?;
    let position = nations
        .iter()
        .position(|nation| nation.iso_num == player)
        .ok_or("Nazione giocatore assente")?;
    let before = &nations[position];
    let plant = &before.plants[index];
    Ok(DecommissionPreview {
        capacity_gw: plant.capacity_gw,
        building: plant.build_days_left > 0,
        refund_b: cancelled_site_refund(plant),
        coverage_before: before.energy_reserve_ratio,
        coverage_after: after[position].energy_reserve_ratio,
    })
}

/// 40% of the cost for a site still being built, nothing for a finished plant.
fn cancelled_site_refund(plant: &PlantSeed) -> f64 {
    if plant.build_days_left == 0 {
        return 0.0;
    }
    let (blueprint_gw, cost_b, _) = plant_blueprint(plant.kind);
    round2(cost_b * 0.4 * plant.capacity_gw / blueprint_gw)
}

#[allow(clippy::too_many_arguments)]
pub fn decommission_player_plant(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    index: usize,
    government: bool,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo dismette le centrali".into());
    }
    let Some(nation_index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if index >= nations[nation_index].plants.len() {
        return Err("Centrale assente".into());
    }
    let plant = nations[nation_index].plants[index];
    if plant.build_days_left == 0 {
        let operational_plants = nations[nation_index]
            .plants
            .iter()
            .filter(|p| p.build_days_left == 0)
            .count();
        if operational_plants <= 1 {
            return Err("Impossibile dismettere l'unica centrale operativa della nazione.".into());
        }
        let current_ratio = nations[nation_index].energy_reserve_ratio;
        let current_supply = nations[nation_index].energy_supply_gw;
        let current_demand = nations[nation_index].energy_demand_gw.max(0.1);
        // Emergency supplies are about to end: they cannot replace a plant.
        let remaining_supply =
            (current_supply - nations[nation_index].emergency_gw() - plant.capacity_gw).max(0.0);
        if current_ratio >= 0.85 && remaining_supply / current_demand < 0.85 {
            return Err(
                "Dismissione bloccata: la riserva elettrica scenderebbe sotto l'85% causando blackout. Costruisci prima capacità sostitutiva."
                    .into(),
            );
        }
    }
    let refund = cancelled_site_refund(&plant);
    nations[nation_index].plants.remove(index);
    let shifted_regions: std::collections::BTreeMap<usize, String> = nations[nation_index]
        .plant_regions
        .iter()
        .filter_map(|(&k, v)| {
            if k == index {
                None
            } else if k > index {
                Some((k - 1, v.clone()))
            } else {
                Some((k, v.clone()))
            }
        })
        .collect();
    nations[nation_index].plant_regions = shifted_regions;
    nations[nation_index].move_treasury(refund);
    if plant.kind == PlantKind::Coal {
        nations[nation_index]
            .shift_groups(&[(SocialGroupId::Greens, 3.0), (SocialGroupId::Youth, 1.0)]);
    }
    refresh_nation(nations, player, market, wars, diplomacy, day);
    Ok(if refund > 0.0 {
        format!("Cantiere annullato, recupero {refund:.2}")
    } else {
        "Centrale dismessa".into()
    })
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn build_player_plant(
    player_iso: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    kind: &str,
    government: bool,
    land_index: Option<&CountryLandIndex>,
) -> Result<String, String> {
    build_player_plant_at(
        player_iso, nations, market, wars, diplomacy, day, kind, None, None, government, land_index,
    )
}

pub const MAX_REGION_SLOTS: u8 = 10;
pub const REGION_EXPAND_COST_B: f64 = 1.8;

/// Deterministic baseline energy-plant slot capacity (`1..=8`) for an admin-1
/// region based on geographic area & industrial prominence, expandable up to
/// `MAX_REGION_SLOTS` (10).
pub fn base_region_slots(region_name: &str, area_deg2: f64) -> u8 {
    let lower = region_name.to_lowercase();
    let industrial_boost: u8 = if lower.contains("lombard")
        || lower.contains("california")
        || lower.contains("texas")
        || lower.contains("île-de-france")
        || lower.contains("ile-de-france")
        || lower.contains("bayern")
        || lower.contains("nordrhein")
        || lower.contains("guangdong")
        || lower.contains("tokyo")
        || lower.contains("catal")
        || lower.contains("madrid")
        || lower.contains("lazio")
        || lower.contains("piemonte")
        || lower.contains("veneto")
        || lower.contains("emilia")
    {
        2
    } else if lower.contains("sicilia")
        || lower.contains("campania")
        || lower.contains("puglia")
        || lower.contains("toscana")
        || lower.contains("sardegna")
        || lower.contains("andaluc")
        || lower.contains("valenc")
        || lower.contains("auvergne")
        || lower.contains("nouvelle-aquitaine")
    {
        1
    } else {
        0
    };
    let area_base: u8 = if area_deg2 >= 18.0 {
        7
    } else if area_deg2 >= 7.0 {
        6
    } else if area_deg2 >= 3.0 {
        5
    } else if area_deg2 >= 1.5 {
        4
    } else if area_deg2 >= 0.65 {
        3
    } else if area_deg2 >= 0.25 {
        2
    } else {
        1
    };
    (area_base + industrial_boost).clamp(1, 8)
}

impl NationEconomy {
    pub fn region_max_slots(&self, region_name: &str, base_slots: u8) -> u8 {
        let extra = self
            .region_slot_upgrades
            .get(region_name)
            .copied()
            .unwrap_or(0);
        base_slots.saturating_add(extra).min(MAX_REGION_SLOTS)
    }

    pub fn region_used_slots(&self, region_name: &str) -> usize {
        self.plant_regions
            .values()
            .filter(|r| r.as_str() == region_name)
            .count()
    }

    pub fn plant_region(&self, index: usize) -> Option<&str> {
        self.plant_regions.get(&index).map(String::as_str)
    }

    /// Restituisce la centrale già presente alle coordinate `(lat, lon)` (con
    /// tolleranza di 0,01° ≈ 1 km), se presente nella nazione. Usato per
    /// impedire sovrapposizioni durante il posizionamento interattivo (#69).
    pub fn plant_at(&self, lat: f32, lon: f32) -> Option<&PlantSeed> {
        const TOL: f32 = 0.01;
        self.plants.iter().find(|p| {
            p.lat.is_some_and(|la| (la - lat).abs() <= TOL)
                && p.lon.is_some_and(|lo| (lo - lon).abs() <= TOL)
        })
    }
}

/// Invest treasury & political capital to unlock +1 regional energy slot
/// (up to `MAX_REGION_SLOTS = 10`) in a specific admin-1 region.
pub fn expand_player_region_slot(
    player: &str,
    nations: &mut [NationEconomy],
    region_name: &str,
    base_slots: u8,
    government: bool,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo può espandere la rete energetica regionale".into());
    }
    let Some(nation) = nations.iter_mut().find(|n| n.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let current = nation.region_max_slots(region_name, base_slots);
    if current >= MAX_REGION_SLOTS {
        return Err(format!(
            "{region_name} ha già raggiunto il massimo di {MAX_REGION_SLOTS} slot energetici"
        ));
    }
    if nation.treasury_b <= -30.0 {
        return Err("Cassa oltre il limite di debito (-30 mld $)".into());
    }
    nation.treasury_b = round2(nation.treasury_b - REGION_EXPAND_COST_B);
    let entry = nation
        .region_slot_upgrades
        .entry(region_name.to_string())
        .or_insert(0);
    *entry = entry.saturating_add(1);
    let updated = nation.region_max_slots(region_name, base_slots);
    Ok(format!(
        "Rete potenziata in {region_name}: ora {updated}/{MAX_REGION_SLOTS} slot disponibili (-${REGION_EXPAND_COST_B:.1}B)"
    ))
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn build_player_plant_at(
    player_iso: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    kind: &str,
    lat: Option<f32>,
    lon: Option<f32>,
    government: bool,
    land_index: Option<&CountryLandIndex>,
) -> Result<String, String> {
    build_player_plant_in_region(
        player_iso, nations, market, wars, diplomacy, day, kind, None, None, lat, lon, government,
        land_index,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_player_plant_in_region(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    kind: &str,
    region_name: Option<String>,
    region_max_slots: Option<u8>,
    lat: Option<f32>,
    lon: Option<f32>,
    government: bool,
    land_index: Option<&CountryLandIndex>,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo autorizza le centrali".into());
    }
    let kind = match kind {
        "solar" => PlantKind::Solar,
        "wind" => PlantKind::Wind,
        "gas" => PlantKind::Gas,
        "hydro" => PlantKind::Hydro,
        "coal" => PlantKind::Coal,
        "nuclear" => PlantKind::Nuclear,
        _ => return Err("Centrale sconosciuta".into()),
    };
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if kind == PlantKind::Nuclear && player == "380" && !nations[index].has_law("nuclear_revival") {
        return Err("Serve prima la legge sul nucleare".into());
    }
    if nations[index].treasury_b <= -30.0 {
        return Err("Cassa oltre il limite di debito".into());
    }
    if let (Some(region), Some(max_slots)) = (region_name.as_deref(), region_max_slots) {
        let used = nations[index].region_used_slots(region);
        if used >= max_slots as usize {
            return Err(format!(
                "Regione {region} piena ({used}/{max_slots} slot): espandi la rete regionale (+1 Slot) o scegli un'altra regione"
            ));
        }
    }
    let coords = match (lat, lon) {
        (Some(la), Some(lo)) if la.is_finite() && lo.is_finite() => {
            let norm_lon = if (-180.0..=180.0).contains(&lo) {
                lo
            } else {
                (lo + 180.0).rem_euclid(360.0) - 180.0
            };
            (Some(la.clamp(-84.0, 84.0)), Some(norm_lon))
        }
        _ => (None, None),
    };
    // Blocca la sovrapposizione: non si possono costruire due centrali nello
    // stesso sito geografico.
    if let (Some(la), Some(lo)) = coords {
        if let Some(existing) = nations[index].plant_at(la, lo) {
            return Err(format!(
                "Sito già occupato da una centrale {} ({:.1} GW)",
                existing.kind.label_it(),
                existing.capacity_gw
            ));
        }
    }
    // Blocca il posizionamento fuori dalla terraferma nazionale (inclusi
    // eventuali territori annessi sotto il controllo del giocatore, #69).
    let on_owned_land = |la: f32, lo: f32| {
        land_index.is_none_or(|land| {
            land.contains_point(player, lo as f64, la as f64)
                || nations.iter().any(|n| {
                    n.annexed
                        && n.controller_iso == player
                        && land.contains_point(&n.iso_num, lo as f64, la as f64)
                })
        })
    };
    if let (Some(la), Some(lo)) = coords {
        if !on_owned_land(la, lo) {
            return Err(
                "Sito fuori dalla terraferma nazionale: scegli un punto sul tuo territorio.".into(),
            );
        }
    }
    // A dam needs a river (#244): the site moves onto the closest one. Plants
    // of older saves are never checked again.
    let coords = if kind == PlantKind::Hydro {
        let nation = &nations[index];
        let usable = |la: f32, lo: f32| nation.plant_at(la, lo).is_none() && on_owned_land(la, lo);
        let (la, lo) = hydro_site(coords, (nation.lat as f32, nation.lon as f32), usable)?;
        (Some(la), Some(lo))
    } else {
        coords
    };
    let month = crate::game::GameClock { day }.month_index();
    let grid = grid_snapshot(nations);
    let mods = treaty_mods(player, &grid, wars, diplomacy);
    let new_plant_idx = nations[index].plants.len();
    nations[index].start_plant(kind, market, day, month, mods, coords.0, coords.1);
    if let Some(ref region) = region_name {
        nations[index]
            .plant_regions
            .insert(new_plant_idx, region.clone());
    }
    Ok(if let Some(region) = region_name {
        format!("Cantiere {} avviato in {region}", kind.label_it())
    } else if coords.0.is_some() {
        format!("Cantiere {} avviato nel sito selezionato", kind.label_it())
    } else {
        "Cantiere avviato".into()
    })
}

/// River point for a new dam: near `wanted`, or the closest to the capital when
/// the choice is automatic.
fn hydro_site(
    wanted: (Option<f32>, Option<f32>),
    capital: (f32, f32),
    usable: impl FnMut(f32, f32) -> bool,
) -> Result<(f32, f32), String> {
    use crate::rivers::{nearest_river, HYDRO_RANGE_KM, HYDRO_SEARCH_KM};
    match wanted {
        (Some(la), Some(lo)) => nearest_river(la, lo, HYDRO_RANGE_KM, usable).ok_or_else(|| {
            format!(
                "Nessun fiume entro {HYDRO_RANGE_KM:.0} km: una centrale idroelettrica va costruita lungo un corso d'acqua."
            )
        }),
        _ => nearest_river(capital.0, capital.1, HYDRO_SEARCH_KM, usable).ok_or_else(|| {
            "Nessun fiume adatto a una diga sul territorio nazionale: scegli un altro tipo di centrale."
                .into()
        }),
    }
}

/// Periodic 2026 geopolitical & economic Artificial Intelligence news bulletins
/// emitted every other month during simulation.
fn monthly_ai_tech_news(
    player_iso: &str,
    nations: &[NationEconomy],
    day: u32,
    month: u8,
) -> Option<crate::news::NewsDraft> {
    if !month.is_multiple_of(2) {
        return None;
    }
    let player = nations
        .iter()
        .find(|n| n.iso_num == player_iso)
        .or_else(|| nations.first())?;
    let slot = ((day / 60) as usize) % 6;
    let (severity, title, body, iso) = match slot {
        0 if player.ai_datacenter_count > 0 => (
            "info",
            format!(
                "{}: supercomputer sovrani per l'Intelligenza Artificiale, boom di richiesta elettrica",
                player.name
            ),
            "I nuovi data center dedicati all'addestramento di modelli IA spingono produttività industriale e domanda elettrica ad alta affidabilità 24/7.".to_string(),
            player.iso_num.clone(),
        ),
        0 => return None,
        1 => (
            "warning",
            "G7 e UE: nuove regole sull'Intelligenza Artificiale e controllo esportazioni di chip avanzati".to_string(),
            "Le grandi potenze serrano la competizione sui semiconduttori litografici e sui modelli fondazionali strategici per industria e cyber-difesa.".to_string(),
            "840".to_string(),
        ),
        2 => (
            "info",
            "Difesa & Intelligenza Artificiale: droni autonomi e analisi satellitare in tempo reale".to_string(),
            "Gli stati maggiori investono in sistemi IA di supporto tattico, sorveglianza orbitale e guerra elettronica per ridurre i tempi di risposta.".to_string(),
            "250".to_string(),
        ),
        3 => (
            "warning",
            "Mercato del lavoro e automazione IA: i sindacati chiedono piani di riqualificazione".to_string(),
            "L'adozione rapida dell'Intelligenza Artificiale nei servizi finanziari e nella manifattura aumenta i margini ma apre tensioni sulla transizione occupazionale.".to_string(),
            player.iso_num.clone(),
        ),
        4 => (
            "info",
            "Corsa Asia-Occidente nei modelli IA open-weight: Pechino annuncia nuovi poli GPU".to_string(),
            "La competizione tecnologica globale accelera gli investimenti in reti elettriche dedicate, calcolo quantistico e sovranità digitale nazionale.".to_string(),
            "156".to_string(),
        ),
        _ => (
            "info",
            format!(
                "{}: l'Intelligenza Artificiale entra nella diagnostica sanitaria e nelle smart grid",
                player.name
            ),
            "I programmi di digitalizzazione pubblica sfruttano modelli predittivi per bilanciare i picchi di rete elettrica e ridurre le liste d'attesa.".to_string(),
            player.iso_num.clone(),
        ),
    };
    Some(crate::news::NewsDraft {
        day,
        category: "ai",
        severity,
        title,
        body,
        nation_iso: iso,
    })
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn nudge_player_tax(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    field: &str,
    delta: f64,
    government: bool,
) -> Result<(), String> {
    if !government {
        return Err("Solo il governo tocca le tasse".into());
    }
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let (prev_val, next_val, peak_opt) = match field {
        "income" => {
            let prev = nation.income_tax;
            nation.income_tax = round2(clamp(prev + delta, 10.0, 55.0));
            (prev, nation.income_tax, Some(LAFFER_PEAKS.income))
        }
        "corporate" => {
            let prev = nation.corporate_tax;
            nation.corporate_tax = round2(clamp(prev + delta, 8.0, 45.0));
            (prev, nation.corporate_tax, Some(LAFFER_PEAKS.corporate))
        }
        "vat" => {
            let prev = nation.vat_tax;
            nation.vat_tax = round2(clamp(prev + delta, 5.0, 30.0));
            (prev, nation.vat_tax, Some(LAFFER_PEAKS.vat))
        }
        "excise" => {
            let prev = nation.energy_excise;
            nation.energy_excise = round2(clamp(prev + delta, 0.0, 45.0));
            (prev, nation.energy_excise, None)
        }
        "tariffs" => {
            let prev = nation.tariffs;
            nation.tariffs = round2(clamp(prev + delta, 0.0, 40.0));
            (prev, nation.tariffs, Some(LAFFER_PEAKS.tariffs))
        }
        "wealth" => {
            let prev = nation.wealth_tax;
            nation.wealth_tax = round2(clamp(prev + delta, 0.0, 15.0));
            (prev, nation.wealth_tax, Some(LAFFER_PEAKS.wealth))
        }
        _ => return Err("Imposta sconosciuta".into()),
    };
    // Immediate political & social backlash for steep tax hikes or pushing beyond Laffer peak (#42).
    let applied_hike = (next_val - prev_val).max(0.0);
    if applied_hike > 0.0 {
        let over_gain = peak_opt
            .map(|peak| (next_val - peak).max(0.0) - (prev_val - peak).max(0.0))
            .unwrap_or(0.0)
            .max(0.0);
        let steep_hike = if applied_hike >= 2.0 {
            applied_hike
        } else {
            0.0
        };
        if over_gain > 0.0 || steep_hike > 0.0 {
            let severity = over_gain * 0.55 + steep_hike * 0.25;
            let approval_hit = clamp(severity, 0.4, 9.5);
            let unrest_hit = clamp(severity * 1.25, 0.5, 14.0);
            let stability_hit = clamp(severity * 0.6, 0.25, 7.5);
            nation.shift_all_groups(-approval_hit, &[]);
            nation.unrest_pct = round2(clamp(nation.unrest_pct + unrest_hit, 0.0, 100.0));
            nation.stability_pct = round2(clamp(nation.stability_pct - stability_hit, 0.0, 100.0));
            nation.shift_polls_against_coalition(clamp(severity * 0.45, 0.2, 5.5));
        }
    }
    refresh_nation(nations, player, market, wars, diplomacy, day);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn nudge_player_budget(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    field: &str,
    delta: f64,
    government: bool,
) -> Result<(), String> {
    if !government {
        return Err("Solo il governo tocca il bilancio".into());
    }
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    match field {
        "healthcare" => {
            nation.budget_healthcare = round2(clamp(nation.budget_healthcare + delta, 1.0, 14.0));
        }
        "education" => {
            nation.budget_education = round2(clamp(nation.budget_education + delta, 1.0, 10.0));
        }
        "infrastructure" => {
            nation.budget_infrastructure =
                round2(clamp(nation.budget_infrastructure + delta, 0.5, 10.0));
        }
        "defense" => {
            nation.budget_defense = round2(clamp(nation.budget_defense + delta, 0.5, 12.0))
        }
        "welfare" => {
            nation.budget_welfare = round2(clamp(nation.budget_welfare + delta, 2.0, 20.0))
        }
        "research" => {
            nation.budget_research = round2(clamp(nation.budget_research + delta, 0.5, 8.0));
        }
        "security" => {
            nation.budget_security = round2(clamp(nation.budget_security + delta, 0.5, 6.0));
        }
        _ => return Err("Voce di bilancio sconosciuta".into()),
    }
    nation.budget_pct = round2(
        nation.budget_healthcare
            + nation.budget_education
            + nation.budget_infrastructure
            + nation.budget_defense
            + nation.budget_welfare
            + nation.budget_research
            + nation.budget_security,
    );
    refresh_nation(nations, player, market, wars, diplomacy, day);
    Ok(())
}

/// Recalibrated monthly Political Capital regeneration (Issue #36):
/// Baseload / intermittency balancing rule: above 60% solar+wind share (72% with
/// `green_grid_act` or Smart Grid `research_done[0]`), unbacked intermittent capacity
/// suffers curtailment and grid-balancing surcharges, giving Nuclear/Hydro/Gas real
/// strategic value against pure Solar spam.
pub fn intermittent_grid_penalty(intermittent_share: f64, has_storage_tech: bool) -> (f64, f64) {
    let threshold = if has_storage_tech { 0.72 } else { 0.60 };
    let excess = (intermittent_share - threshold).max(0.0);
    if excess <= 0.0 {
        return (1.0, 0.0);
    }
    let derate = clamp(1.0 - excess * 0.55, 0.65, 1.0);
    let surcharge = round2(excess * 45.0);
    (derate, surcharge)
}

pub const TAX_FIELDS: [&str; 6] = ["income", "corporate", "vat", "excise", "tariffs", "wealth"];
pub const BUDGET_FIELDS: [&str; 10] = [
    "healthcare",
    "pensions",
    "family_welfare",
    "business_aid",
    "worker_welfare",
    "education",
    "infrastructure",
    "defense",
    "research",
    "security",
];

fn tax_field_index(field: &str) -> Option<usize> {
    TAX_FIELDS.iter().position(|key| *key == field)
}

fn budget_field_index(field: &str) -> Option<usize> {
    BUDGET_FIELDS.iter().position(|key| *key == field)
}

pub fn tax_field_label(field: &str) -> &'static str {
    match field {
        "income" => "IRPEF / Redditi",
        "corporate" => "Imposte sugli utili d’impresa",
        "vat" => "IVA / Consumi",
        "excise" => "Accise su carburanti ed elettricità",
        "tariffs" => "Dazi Doganali",
        "wealth" => "Patrimoniale Grandi Capitali",
        "healthcare" => "Sanità Pubblica",
        "welfare" => "Welfare e pensioni",
        "pensions" => "Pensioni (anziani)",
        "family_welfare" => "Welfare famiglie",
        "business_aid" => "Sussidi alle imprese",
        "worker_welfare" => "Welfare dipendenti",
        "education" => "Istruzione & Università",
        "infrastructure" => "Infrastrutture & Trasporti",
        "defense" => "Difesa & Sicurezza Nazionale",
        "research" => "Ricerca, Chip & Transizione Verde",
        "security" => "Ordine Pubblico & Giustizia",
        _ => "Misura fiscale",
    }
}

pub fn budget_rate_of(nation: &NationEconomy, field: &str) -> Option<f64> {
    match field {
        "healthcare" => Some(nation.budget_healthcare),
        "welfare" => Some(nation.budget_welfare),
        "education" => Some(nation.budget_education),
        "infrastructure" => Some(nation.budget_infrastructure),
        "defense" => Some(nation.budget_defense),
        "research" => Some(nation.budget_research),
        "security" => Some(nation.budget_security),
        _ => nation.welfare_item(field),
    }
}

pub fn budget_bounds_of(field: &str) -> Option<(f64, f64)> {
    match field {
        "healthcare" => Some((2.0, 13.0)),
        "welfare" => Some((3.0, 19.0)),
        "pensions" => Some((1.0, 16.0)),
        "family_welfare" => Some((0.2, 8.0)),
        "business_aid" => Some((0.0, 6.0)),
        "worker_welfare" => Some((0.2, 6.0)),
        "education" => Some((1.5, 9.0)),
        "infrastructure" => Some((1.0, 9.0)),
        "defense" => Some((0.5, 10.0)),
        "research" => Some((0.5, 7.0)),
        "security" => Some((0.5, 5.0)),
        _ => None,
    }
}

fn budget_approval_per_pp(field: &str) -> f64 {
    match field {
        "healthcare" => 0.75,
        "welfare" => 0.85,
        "pensions" => 0.9,
        "family_welfare" => 0.8,
        "business_aid" => 0.4,
        "worker_welfare" => 0.8,
        "education" => 0.45,
        "infrastructure" => 0.25,
        "defense" => 0.10,
        "research" => 0.25,
        "security" => 0.30,
        _ => 0.0,
    }
}

/// Preview for moving one public spending slider inside the unified Economic Maneuver:
/// `revenue_b` holds the monthly spending cost at `new_rate`, `balance_delta_b` is the
/// monthly fiscal balance impact (positive when cutting spend, negative when raising it).
pub fn preview_budget_change(
    nation: &NationEconomy,
    field: &str,
    new_rate: f64,
) -> Option<TaxChangePreview> {
    let current = budget_rate_of(nation, field)?;
    let (min, max) = budget_bounds_of(field)?;
    let next = round2(clamp(new_rate, min, max));
    let current_cost = round2((nation.gdp_b * (current / 100.0)) / 12.0);
    let next_cost = round2((nation.gdp_b * (next / 100.0)) / 12.0);
    let delta = next - current;
    Some(TaxChangePreview {
        revenue_b: next_cost,
        balance_delta_b: round2(current_cost - next_cost),
        approval_delta_pt: round2(delta * budget_approval_per_pp(field)),
        inflation_delta_pt: 0.0,
        over_laffer: false,
    })
}

pub fn tax_rate_of(nation: &NationEconomy, field: &str) -> Option<f64> {
    match field {
        "income" => Some(nation.income_tax),
        "corporate" => Some(nation.corporate_tax),
        "vat" => Some(nation.vat_tax),
        "excise" => Some(nation.energy_excise),
        "tariffs" => Some(nation.tariffs),
        "wealth" => Some(nation.wealth_tax),
        _ => None,
    }
}

pub fn tax_bounds_of(field: &str) -> Option<(f64, f64)> {
    match field {
        "income" => Some((10.0, 55.0)),
        "corporate" => Some((8.0, 45.0)),
        "vat" => Some((5.0, 30.0)),
        "excise" => Some((0.0, 45.0)),
        "tariffs" => Some((0.0, 40.0)),
        "wealth" => Some((0.0, 15.0)),
        _ => None,
    }
}

fn tax_component(field: &str, rate: f64) -> f64 {
    match field {
        "income" => laffer_rate(rate, LAFFER_PEAKS.income) * 0.0042,
        "corporate" => laffer_rate(rate, LAFFER_PEAKS.corporate) * 0.0028,
        "vat" => laffer_rate(rate, LAFFER_PEAKS.vat) * 0.0052,
        "excise" => rate * 0.0012,
        "tariffs" => laffer_rate(rate, LAFFER_PEAKS.tariffs) * 0.001,
        "wealth" => laffer_rate(rate, LAFFER_PEAKS.wealth) * 0.0022,
        _ => 0.0,
    }
}

fn tax_revenue_at(nation: &NationEconomy, field: &str, rate: f64) -> f64 {
    let monthly_gdp = (nation.gdp_b / 12.0).max(0.1);
    let compliance = tax_compliance(nation.stability_pct);
    let cab_mult = clamp(nation.cab_revenue_mult, 0.9, 1.12);
    let law_mult = if nation.has_law("anti_corruption_digital") {
        1.045
    } else {
        1.0
    };
    let strike_factor = 1.0 - (nation.strike_intensity() * 0.07).min(0.12);
    round2(
        (monthly_gdp
            * tax_component(field, rate)
            * compliance
            * cab_mult
            * law_mult
            * strike_factor)
            .max(0.0),
    )
}

/// Estimated monthly revenue of a single tax instrument at its current rate.
#[cfg(test)]
pub fn estimated_tax_revenue_b(nation: &NationEconomy, field: &str) -> Option<f64> {
    let rate = tax_rate_of(nation, field)?;
    Some(tax_revenue_at(nation, field, rate))
}

fn tax_approval_per_pp(field: &str) -> f64 {
    match field {
        "income" => -0.4,
        "corporate" => -0.2,
        "vat" => -0.5,
        "excise" => -0.25,
        "tariffs" => -0.15,
        "wealth" => 0.12,
        _ => 0.0,
    }
}

fn tax_inflation_per_pp(field: &str) -> f64 {
    match field {
        "vat" => 0.07,
        "excise" => 0.03,
        "tariffs" => 0.05,
        _ => 0.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaxChangePreview {
    pub revenue_b: f64,
    pub balance_delta_b: f64,
    pub approval_delta_pt: f64,
    pub inflation_delta_pt: f64,
    pub over_laffer: bool,
}

/// Pure preview for moving one tax slider from its current rate to
/// `new_rate`: per-tax estimated revenue, monthly balance delta, expected
/// approval and inflation reaction. Values are clamped to the slider range.
pub fn preview_tax_change(
    nation: &NationEconomy,
    field: &str,
    new_rate: f64,
) -> Option<TaxChangePreview> {
    let current = tax_rate_of(nation, field)?;
    let (min, max) = tax_bounds_of(field)?;
    let next = round2(clamp(new_rate, min, max));
    let revenue_b = tax_revenue_at(nation, field, next);
    let current_revenue = tax_revenue_at(nation, field, current);
    let delta = next - current;
    let over_laffer = LAFFER_PEAKS.for_key(field).is_some_and(|peak| next > peak);
    Some(TaxChangePreview {
        revenue_b,
        balance_delta_b: round2(revenue_b - current_revenue),
        approval_delta_pt: round2(delta * tax_approval_per_pp(field)),
        inflation_delta_pt: round2(delta * tax_inflation_per_pp(field)),
        over_laffer,
    })
}

/// Pending fiscal draft (taxes + public spending) for the unified Economic
/// Maneuver (UI state only, not persisted: canceling simply drops it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxManeuverDraft {
    targets: [Option<f64>; 6],
    budget_targets: [Option<f64>; 10],
}

impl TaxManeuverDraft {
    pub fn set(&mut self, field: &str, rate: f64) {
        if let Some(index) = tax_field_index(field) {
            self.targets[index] = Some(rate);
        } else if let Some(index) = budget_field_index(field) {
            self.budget_targets[index] = Some(rate);
        }
    }

    pub fn clear(&mut self) {
        self.targets = [None; 6];
        self.budget_targets = [None; 10];
    }

    pub fn is_empty(&self) -> bool {
        self.targets.iter().all(Option::is_none) && self.budget_targets.iter().all(Option::is_none)
    }

    pub fn target(&self, field: &str) -> Option<f64> {
        if let Some(index) = tax_field_index(field) {
            self.targets[index]
        } else if let Some(index) = budget_field_index(field) {
            self.budget_targets[index]
        } else {
            None
        }
    }

    pub fn changes(&self, nation: &NationEconomy) -> Vec<TaxManeuverChange> {
        let mut changes = Vec::new();
        for (index, field) in TAX_FIELDS.into_iter().enumerate() {
            let Some(value) = self.targets[index] else {
                continue;
            };
            let Some(current) = tax_rate_of(nation, field) else {
                continue;
            };
            let Some((min, max)) = tax_bounds_of(field) else {
                continue;
            };
            let next = round2(clamp(value, min, max));
            if (next - current).abs() < 0.005 {
                continue;
            }
            let Some(preview) = preview_tax_change(nation, field, next) else {
                continue;
            };
            changes.push(TaxManeuverChange {
                field,
                label: tax_field_label(field),
                from: current,
                to: next,
                preview,
            });
        }
        for (index, field) in BUDGET_FIELDS.into_iter().enumerate() {
            let Some(value) = self.budget_targets[index] else {
                continue;
            };
            let Some(current) = budget_rate_of(nation, field) else {
                continue;
            };
            let Some((min, max)) = budget_bounds_of(field) else {
                continue;
            };
            let next = round2(clamp(value, min, max));
            if (next - current).abs() < 0.005 {
                continue;
            }
            let Some(preview) = preview_budget_change(nation, field, next) else {
                continue;
            };
            changes.push(TaxManeuverChange {
                field,
                label: tax_field_label(field),
                from: current,
                to: next,
                preview,
            });
        }
        changes
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaxManeuverChange {
    pub field: &'static str,
    pub label: &'static str,
    pub from: f64,
    pub to: f64,
    pub preview: TaxChangePreview,
}

/// Points of recent tax rises the country takes in its stride.
const TAX_SHOCK_FREE_PP: f64 = 4.0;

/// Recent rises beyond the free points, all taxes together: splitting a rise
/// over more maneuvers changes nothing.
fn tax_shock_pp(hikes: &[f64; 6]) -> f64 {
    (hikes.iter().sum::<f64>() - TAX_SHOCK_FREE_PP).max(0.0)
}

fn tax_shock_growth(hikes: &[f64; 6]) -> f64 {
    -(tax_shock_pp(hikes) * 0.06).min(2.5)
}

fn tax_shock_approval(hikes: &[f64; 6]) -> f64 {
    -(tax_shock_pp(hikes) * 0.6).min(12.0)
}

/// Each month the country gets used to a fifth of the recent rises.
fn absorb_tax_hikes(hikes: [f64; 6]) -> [f64; 6] {
    hikes.map(|points| if points < 0.1 { 0.0 } else { points * 0.8 })
}

/// Recent rises once `changes` are confirmed: lowering a tax undoes its own.
fn hikes_after(nation: &NationEconomy, changes: &[TaxManeuverChange]) -> [f64; 6] {
    let mut hikes = nation.recent_tax_hikes;
    for change in changes {
        if let Some(index) = tax_field_index(change.field) {
            hikes[index] = (hikes[index] + change.to - change.from).max(0.0);
        }
    }
    hikes
}

fn tax_compliance(stability_pct: f64) -> f64 {
    0.88 + (stability_pct / 100.0) * 0.16
}

/// Extra spread investors ask of an unstable country.
fn social_spread_bps(stability_pct: f64, unrest_pct: f64) -> f64 {
    (68.0 - stability_pct).max(0.0) * 1.65 + (unrest_pct - 25.0).max(0.0) * 1.2
}

/// Everything a maneuver does the day it is confirmed. The draft dock shows it
/// and `confirm_tax_maneuver` applies it, so the two can never disagree.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ManeuverForecast {
    pub balance_delta_b: f64,
    /// Reached once prices settle: taxes move the monthly inflation target.
    pub inflation_delta_pt: f64,
    pub approval_delta_pt: f64,
    pub unrest_delta_pt: f64,
    pub stability_delta_pt: f64,
    /// Drag of large tax rises on the monthly targets, fading in `shock_months`.
    pub lasting_growth_pt: f64,
    pub lasting_approval_pt: f64,
    pub shock_months: u32,
    /// Part of the totals that belongs to no single line of the draft (#223).
    pub shock_balance_b: f64,
    pub shock_approval_pt: f64,
    /// Approval taken off the sum of the lines by `MANEUVER_APPROVAL_CAP`.
    pub approval_cap_cut_pt: f64,
    polls_hit_pt: f64,
}

/// The lines of one maneuver cannot move approval by more than this.
pub const MANEUVER_APPROVAL_CAP: f64 = 5.0;
/// Most approval the shock of one maneuver can cost.
pub const MANEUVER_SHOCK_APPROVAL_CAP: f64 = 7.5;

impl ManeuverForecast {
    pub fn is_shock(&self) -> bool {
        self.unrest_delta_pt > 0.0
    }
}

pub fn forecast_maneuver(
    nation: &NationEconomy,
    changes: &[TaxManeuverChange],
) -> ManeuverForecast {
    let total = |value: fn(&TaxChangePreview) -> f64| -> f64 {
        changes.iter().map(|change| value(&change.preview)).sum()
    };
    let mut over_laffer_gain = 0.0;
    let mut steep_tax_hike = 0.0;
    let mut social_spend_cut = 0.0;
    for change in changes {
        if let Some(peak) = LAFFER_PEAKS.for_key(change.field) {
            let over = ((change.to - peak).max(0.0) - (change.from - peak).max(0.0)).max(0.0);
            over_laffer_gain += over;
        }
        if tax_field_index(change.field).is_some() {
            let hike = (change.to - change.from).max(0.0);
            if hike >= 4.0 {
                steep_tax_hike += hike;
            }
        }
        if matches!(
            change.field,
            "healthcare" | "pensions" | "family_welfare" | "worker_welfare" | "education"
        ) && change.to < change.from
        {
            social_spend_cut += change.from - change.to;
        }
    }
    let shock = over_laffer_gain * 0.55
        + steep_tax_hike * 0.20
        + if social_spend_cut >= 2.0 {
            social_spend_cut * 0.85
        } else {
            0.0
        };
    let lines_approval = round2(total(|preview| preview.approval_delta_pt));
    let capped_approval = lines_approval.clamp(-MANEUVER_APPROVAL_CAP, MANEUVER_APPROVAL_CAP);
    let mut forecast = ManeuverForecast {
        balance_delta_b: round2(total(|preview| preview.balance_delta_b)),
        inflation_delta_pt: round2(total(|preview| preview.inflation_delta_pt)),
        approval_delta_pt: capped_approval,
        approval_cap_cut_pt: round2(capped_approval - lines_approval),
        ..Default::default()
    };
    let mut hikes = hikes_after(nation, changes);
    forecast.lasting_growth_pt = round2(tax_shock_growth(&hikes));
    forecast.lasting_approval_pt = round2(tax_shock_approval(&hikes));
    while tax_shock_pp(&hikes) > 0.0 {
        hikes = absorb_tax_hikes(hikes);
        forecast.shock_months += 1;
    }
    if shock > 0.0 {
        forecast.shock_approval_pt = -round2(clamp(shock, 0.5, MANEUVER_SHOCK_APPROVAL_CAP));
        forecast.approval_delta_pt =
            round2(forecast.approval_delta_pt + forecast.shock_approval_pt);
        forecast.unrest_delta_pt = clamp(shock * 1.25, 0.8, 15.0);
        forecast.stability_delta_pt = -clamp(shock * 0.65, 0.4, 8.5);
        forecast.polls_hit_pt = clamp(shock * 0.45, 0.3, 5.5);
        // Protests also cost money: weaker tax compliance and dearer debt.
        let stability = clamp(
            nation.stability_pct + forecast.stability_delta_pt,
            0.0,
            100.0,
        );
        let unrest = clamp(nation.unrest_pct + forecast.unrest_delta_pt, 0.0, 100.0);
        let new_taxes: f64 = changes
            .iter()
            .filter(|change| tax_field_index(change.field).is_some())
            .map(|change| change.preview.balance_delta_b)
            .sum();
        let revenue_loss = (nation.monthly_revenue_b + new_taxes)
            * (1.0 - tax_compliance(stability) / tax_compliance(nation.stability_pct));
        let spread_bps = social_spread_bps(stability, unrest)
            - social_spread_bps(nation.stability_pct, nation.unrest_pct);
        let debt_b = nation.gdp_b * nation.debt_to_gdp_pct / 100.0;
        let interest = debt_b * (spread_bps / 10_000.0) * 0.88 / 12.0;
        forecast.shock_balance_b = round2(-revenue_loss - interest);
        forecast.balance_delta_b = round2(forecast.balance_delta_b + forecast.shock_balance_b);
    }
    forecast
}

#[derive(Clone, Debug, PartialEq)]
pub struct ManeuverOutcome {
    pub message: String,
    pub news: crate::news::NewsDraft,
    pub changes: Vec<TaxManeuverChange>,
    pub balance_delta_b: f64,
    pub approval_delta_pt: f64,
    pub inflation_delta_pt: f64,
}

fn apply_fiscal_rate(nation: &mut NationEconomy, field: &str, rate: f64) -> bool {
    if let Some((min, max)) = tax_bounds_of(field) {
        let next = round2(clamp(rate, min, max));
        match field {
            "income" => nation.income_tax = next,
            "corporate" => nation.corporate_tax = next,
            "vat" => nation.vat_tax = next,
            "excise" => nation.energy_excise = next,
            "tariffs" => nation.tariffs = next,
            "wealth" => nation.wealth_tax = next,
            _ => return false,
        }
        return true;
    }
    if let Some((min, max)) = budget_bounds_of(field) {
        let next = round2(clamp(rate, min, max));
        match field {
            "healthcare" => nation.budget_healthcare = next,
            "welfare" => nation.budget_welfare = next,
            "education" => nation.budget_education = next,
            "infrastructure" => nation.budget_infrastructure = next,
            "defense" => nation.budget_defense = next,
            "research" => nation.budget_research = next,
            "security" => nation.budget_security = next,
            _ => {
                if !nation.set_welfare_item(field, next) {
                    return false;
                }
            }
        }
        nation.budget_pct = round2(
            nation.budget_healthcare
                + nation.budget_education
                + nation.budget_infrastructure
                + nation.budget_defense
                + nation.budget_welfare
                + nation.budget_research
                + nation.budget_security,
        );
        return true;
    }
    false
}

/// Confirm a drafted economic maneuver (taxes + public spending): it costs no
/// political capital (#240), applies all changes, persists approval through `social_groups` (so month-end
/// recalculation never wipes it out), and enforces immediate `#42`/austerity
/// backlash when pushing taxes past Laffer peaks or slashing social spending.
#[allow(clippy::too_many_arguments)]
pub fn confirm_tax_maneuver(
    player: &str,
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    draft: &TaxManeuverDraft,
    government: bool,
) -> Result<ManeuverOutcome, String> {
    if !government {
        return Err("Solo il Governo può varare la Manovra economica.".into());
    }
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let changes = draft.changes(&nations[index]);
    if changes.is_empty() {
        return Err("Nessuna modifica fiscale in bozza.".into());
    }
    let forecast = forecast_maneuver(&nations[index], &changes);
    let ManeuverForecast {
        balance_delta_b,
        inflation_delta_pt,
        ..
    } = forecast;
    nations[index].recent_tax_hikes = hikes_after(&nations[index], &changes);
    for change in &changes {
        apply_fiscal_rate(&mut nations[index], change.field, change.to);
    }
    let approval_before = nations[index].approval_pct;
    // Persist approval change through social_groups so settle_month keeps it.
    nations[index].shift_all_groups(forecast.approval_delta_pt, &[]);
    if forecast.is_shock() {
        nations[index].unrest_pct = round2(clamp(
            nations[index].unrest_pct + forecast.unrest_delta_pt,
            0.0,
            100.0,
        ));
        nations[index].stability_pct = round2(clamp(
            nations[index].stability_pct + forecast.stability_delta_pt,
            0.0,
            100.0,
        ));
        nations[index].shift_polls_against_coalition(forecast.polls_hit_pt);
    }
    let actual_approval_delta = round2(nations[index].approval_pct - approval_before);
    refresh_nation(nations, player, market, wars, diplomacy, day);
    let summary = changes
        .iter()
        .map(|change| format!("{} {:.1}% -> {:.1}%", change.label, change.from, change.to))
        .collect::<Vec<_>>()
        .join(", ");
    let reaction = if actual_approval_delta >= 0.0 {
        format!("Reazione favorevole: consenso {actual_approval_delta:+.1} pt.")
    } else if forecast.is_shock() {
        format!(
            "Forte protesta sociale per stangata fiscale o tagli: consenso {actual_approval_delta:+.1} pt, tensioni in aumento."
        )
    } else {
        format!("Reazione ostile: consenso {actual_approval_delta:+.1} pt.")
    };
    let message = format!(
        "Manovra economica varata: {summary}. Saldo atteso {:+.2} mld $/mese, inflazione {:+.2} pt. {reaction}",
        balance_delta_b, inflation_delta_pt
    );
    let news = crate::news::NewsDraft {
        day,
        category: "politics",
        severity: if forecast.is_shock() {
            "warning"
        } else {
            "info"
        },
        // Nobody votes on a maneuver: it is an act of the government (#189).
        title: "Manovra economica varata dal Governo".into(),
        body: message.clone(),
        nation_iso: player.to_string(),
    };
    Ok(ManeuverOutcome {
        message,
        news,
        changes,
        balance_delta_b,
        approval_delta_pt: actual_approval_delta,
        inflation_delta_pt,
    })
}

pub fn opening_fronts() -> Vec<crate::war::WarFront> {
    world()
        .wars
        .iter()
        .map(|war| crate::war::WarFront {
            attacker: war.attacker.clone(),
            defender: war.defender.clone(),
            // Web world seed: Russia-Ukraine started on day -1407.
            start_day: if war.attacker == "643" && war.defender == "804" {
                -1407
            } else {
                0
            },
            intensity: war.intensity,
            attacker_progress: war.attacker_progress,
            attacker_commit: war.attacker_commit,
            defender_commit: war.defender_commit,
            attacker_directive: CampaignDirective::Limited,
            defender_directive: CampaignDirective::Limited,
            attacker_priority: ReinforcementPriority::Auto,
            defender_priority: ReinforcementPriority::Auto,
            phase: WarPhase::Fighting,
            capitulated: false,
            winner: String::new(),
            loser: String::new(),
            allies: Vec::new(),
            capitulated_day: None,
            log: Default::default(),
        })
        .collect()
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

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

#[cfg(test)]
#[path = "economy/tests.rs"]
mod v1120_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn run_days(
        days: u32,
    ) -> (
        GameClock,
        GlobalMarket,
        ClimateState,
        ActiveWars,
        Vec<NationEconomy>,
        IntelState,
        DiplomacyState,
    ) {
        run_days_with(days, 0.99)
    }

    /// Raw `economy_for` seed tests preserve the pre-#26 trajectory baseline
    /// (oil shock 8 clamped to 5 on Day 1); the live Day-0 synced pipeline uses
    /// `GlobalMarket::default()` (oil shock 5) and is covered by the opening
    /// snapshot tests.
    fn legacy_raw_market() -> GlobalMarket {
        GlobalMarket {
            oil_shock: 8.0,
            ..GlobalMarket::default()
        }
    }

    fn run_days_with(
        days: u32,
        roll: f64,
    ) -> (
        GameClock,
        GlobalMarket,
        ClimateState,
        ActiveWars,
        Vec<NationEconomy>,
        IntelState,
        DiplomacyState,
    ) {
        let _web = crate::game::WebCalendar::start();
        let mut clock = GameClock::default();
        let mut market = legacy_raw_market();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect::<Vec<_>>();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        for _ in 0..days {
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
                &mut crate::events::EventState::default(),
                &mut || roll,
            );
        }
        (clock, market, climate, wars, nations, intel, diplomacy)
    }

    fn nation<'a>(nations: &'a [NationEconomy], iso: &str) -> &'a NationEconomy {
        nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    #[test]
    fn world_file_covers_every_simulated_nation() {
        assert_eq!(world_isos().count(), 173);
        let peru = economy_for("604").expect("Peru");
        assert_eq!(peru.gdp_b, 290.0);
        assert!(!peru.is_major);
    }

    #[test]
    fn sanction_labels_follow_active_instruments() {
        let mut nation = economy_for("643").expect("Russia");
        nation.sanction_trade = 0.4;
        nation.sanction_finance = 0.0;
        nation.sanction_energy = 0.2;
        assert_eq!(nation.sanction_labels(), vec!["Comm.", "Energia"]);
        nation.sanction_finance = 0.1;
        assert_eq!(
            nation.sanction_labels(),
            vec!["Comm.", "Finanza", "Energia"]
        );
        let mut clean = economy_for("380").expect("Italy");
        clean.sanction_trade = 0.0;
        clean.sanction_finance = 0.0;
        clean.sanction_energy = 0.0;
        assert!(clean.sanction_labels().is_empty());
    }

    #[test]
    fn italy_opens_on_the_catalog_books() {
        let italy = economy_for("380").expect("Italy");
        assert_eq!(italy.gdp_b, 2370.0);
        assert_eq!(italy.spread_bps, 128.0);
        assert_eq!(italy.treasury_b, 18.84);
        assert_eq!(italy.monthly_balance_b, -10.11);
        assert_eq!(italy.energy_reserve_ratio, 1.04);
        assert_eq!(italy.electricity_price_idx, 112.2);
    }

    #[test]
    fn italy_day_one_matches_the_typescript_tick() {
        let (_, market, climate, _, nations, _, _) = run_days(1);
        let italy = nation(&nations, "380");
        assert_eq!(market.oil_shock, 5.0);
        assert_eq!(climate.co2_ppm, 427.207);
        assert_eq!(italy.energy_reserve_ratio, 0.98);
        assert_eq!(italy.electricity_price_idx, 121.0);
        assert_eq!(italy.spread_bps, 113.41);
        assert_eq!(italy.monthly_balance_b, -7.28);
        let peru = nation(&nations, "604");
        assert_eq!(peru.gdp_b, 290.0);
        assert_eq!(peru.energy_reserve_ratio, 1.15);
    }

    #[test]
    fn italy_and_peru_match_the_first_month_close() {
        let (clock, market, _, _, nations, _, _) = run_days(30);
        assert_eq!(clock.day, 30);
        // Updated after fixing 16 inflated micro-territory seeds in world_2026.json (-0.14 oil idx).
        assert!((market.prices[OIL] - 125.18).abs() <= 0.25);
        assert_eq!(market.oil_shock, 4.29);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2371.92);
        assert_eq!(italy.gdp_growth_pct, 0.97);
        assert_eq!(italy.inflation_pct, 3.23);
        assert_eq!(italy.unemployment_pct, 6.42);
        assert_eq!(italy.debt_to_gdp_pct, 136.52);
        assert_eq!(italy.spread_bps, 110.85);
        assert!((italy.treasury_b - 10.99).abs() <= 0.05);
        assert!((italy.monthly_balance_b - (-8.22)).abs() <= 0.05);
        assert_eq!(italy.energy_reserve_ratio, 0.98);
        assert_eq!(italy.electricity_price_idx, 118.79);
        let peru = nation(&nations, "604");
        assert_eq!(peru.gdp_b, 290.78);
        assert_eq!(peru.gdp_growth_pct, 3.22);
        assert_eq!(peru.energy_reserve_ratio, 1.09);
        assert_eq!(peru.spread_bps, 15.0);
        assert_eq!(peru.treasury_b, 5.97);
    }

    #[test]
    fn russia_ukraine_front_matches_the_typescript_war() {
        let (_, _, _, wars, nations, _, _) = run_days(1);
        let war = &wars.fronts[0];
        assert_eq!(war.attacker_progress, 12.56);
        assert_eq!(war.intensity, 67.98);
        assert_eq!(war.attacker_commit.air, 61.0);
        assert_eq!(war.defender_commit.air, 55.0);
        let russia = nation(&nations, "643");
        assert_eq!(russia.war_exhaustion, 38.25);
        assert_eq!(russia.forces.land, 90.97);
        assert_eq!(russia.forces.air, 64.26);
        assert_eq!(russia.forces.sea, 67.33);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.war_exhaustion, 46.25);
        assert_eq!(ukraine.forces.land, 78.97);
        assert_eq!(ukraine.oil_shortage_pct(), 28.58);

        let (_, _, _, wars, nations, _, _) = run_days(30);
        let war = &wars.fronts[0];
        assert_eq!(war.attacker_progress, 30.13);
        assert_eq!(war.intensity, 67.4);
        let russia = nation(&nations, "643");
        assert_eq!(russia.forces.land, 90.17);
        assert_eq!(russia.forces.air, 63.73);
        assert_eq!(russia.military_strength, 91.9);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.forces.land, 78.22);
        assert_eq!(ukraine.military_strength, 81.1);

        let (_, market, _, wars, nations, _, _) = run_days(128);
        assert!(wars.fronts.is_empty());
        assert_eq!(market.oil_shock, 2.71);
        let russia = nation(&nations, "643");
        assert_eq!(russia.war_exhaustion, 50.0);
        assert_eq!(russia.war_count, 0.0);
        assert_eq!(russia.forces.land, 87.82);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.war_exhaustion, 58.0);
        assert_eq!(ukraine.controller_iso, "643");
        assert!(ukraine.occupied);
        assert_eq!(ukraine.forces.land, 76.24);
    }

    #[test]
    fn italy_research_matches_the_first_month_close() {
        let (_, _, _, _, nations, _, _) = run_days(30);
        let italy = nation(&nations, "380");
        // Updated for #10: only the active research program (default 0) advances each month.
        assert_eq!(italy.research, [8.0, 0.0, 0.0]);
        assert_eq!(italy.research_done, [false, false, false]);
        assert_eq!(italy.gdp_b, 2371.92);
    }

    #[test]
    fn major_ai_matches_the_first_month_builds() {
        let (_, _, _, _, nations, _, _) = run_days(30);
        let taiwan = nation(&nations, "158");
        assert_eq!(taiwan.treasury_b, 4.807);
        assert_eq!(taiwan.building_plants(), 1);
        assert_eq!(taiwan.plants[taiwan.plants.len() - 1].build_days_left, 150);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.99);
        assert_eq!(ukraine.gdp_growth_pct, -0.06);
        assert_eq!(ukraine.treasury_b, -3.96);
        assert_eq!(ukraine.debt_to_gdp_pct, 97.24);
        assert_eq!(
            ukraine.plants[ukraine.plants.len() - 1].kind,
            PlantKind::Gas
        );
        assert_eq!(
            ukraine.plants[ukraine.plants.len() - 1].build_days_left,
            140
        );
        let greece = nation(&nations, "300");
        assert_eq!(greece.income_tax, 33.4);
        assert_eq!(greece.budget_welfare, 14.5);
        let japan = nation(&nations, "392");
        assert_eq!(japan.income_tax, 33.4);
        assert_eq!(japan.corporate_tax, 29.3);
        assert_eq!(japan.budget_welfare, 15.9);
        let italy = nation(&nations, "380");
        assert_eq!(italy.treasury_b, 10.99);
        assert_eq!(italy.building_plants(), 0);

        let (_, _, _, _, nations, intel, _) = run_days(60);
        let taiwan = nation(&nations, "158");
        let left: Vec<u32> = taiwan
            .plants
            .iter()
            .filter(|plant| plant.build_days_left > 0)
            .map(|plant| plant.build_days_left)
            .collect();
        assert_eq!(left, vec![114, 150]);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2374.15);
        assert_eq!(italy.treasury_b, 2.259);
        // Updated for #10: only active_research (0) advances across months.
        assert_eq!(italy.research, [16.0, 0.0, 0.0]);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.76);
        assert_eq!(ukraine.building_plants(), 2);
        assert_eq!(ukraine.energy_reserve_ratio, 0.78);
        assert_eq!(ukraine.treasury_b, -10.837);
        let agency = intel.agency("804").expect("Ukraine agency");
        assert_eq!(agency.intel_points(), 26.0);
        assert_eq!(agency.posture, crate::intel::Posture::Lockdown);
        assert_eq!(agency.operations.len(), 1);
        assert_eq!(agency.operations[0].target, "643");
        assert_eq!(
            agency.operations[0].kind,
            crate::intel::OpKind::InfiltrateNetwork
        );
    }

    #[test]
    fn plant_infos_expose_kind_capacity_and_site_state() {
        let italy = crate::economy::economy_for("380").expect("Italy seed");
        let infos = italy.plant_infos();
        assert_eq!(infos.len() as u32, italy.plant_count());
        assert!(!infos.is_empty(), "Italy has seeded plants");
        assert!(infos
            .iter()
            .all(|info| info.capacity_gw > 0.0 && info.kind.label_it().len() > 2));
        assert_eq!(
            PlantKind::ALL.map(PlantKind::key),
            ["gas", "coal", "solar", "wind", "hydro", "nuclear"]
        );
        let mut indexes: Vec<usize> = PlantKind::ALL.iter().map(|kind| kind.index()).collect();
        indexes.sort_unstable();
        assert_eq!(indexes, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn build_player_plant_at_persists_chosen_coordinates() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let msg = build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "solar",
            Some(45.46),
            Some(9.19),
            true,
            None,
        )
        .expect("build solar at Milan");
        assert!(msg.contains("sito selezionato"), "{msg}");
        let player = nations.iter().find(|n| n.iso_num == "380").expect("player");
        let last = player.plant_infos().pop().expect("last plant");
        assert_eq!(last.kind, PlantKind::Solar);
        assert!((last.lat.unwrap() - 45.46).abs() < 1e-4);
        assert!((last.lon.unwrap() - 9.19).abs() < 1e-4);
    }

    #[test]
    fn plant_at_finds_existing_plant_at_same_coordinates() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "solar",
            Some(45.46),
            Some(9.19),
            true,
            None,
        )
        .expect("build solar at Milan");

        let player = nations.iter().find(|n| n.iso_num == "380").expect("player");
        assert!(
            player.plant_at(45.46, 9.19).is_some(),
            "solar found at Milan"
        );
        assert!(
            player.plant_at(45.47, 9.19).is_none(),
            "no plant 0.01° away"
        );
        assert!(
            player.plant_at(45.46, 9.20).is_none(),
            "no plant 0.01° away lon"
        );
        assert!(
            player.plant_at(40.71, -74.01).is_none(),
            "no plant in New York"
        );
    }

    #[test]
    fn build_player_plant_rejects_duplicate_coordinates() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "solar",
            Some(45.46),
            Some(9.19),
            true,
            None,
        )
        .expect("build solar at Milan");

        let err = build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "hydro",
            Some(45.46),
            Some(9.19),
            true,
            None,
        )
        .unwrap_err();
        assert!(err.contains("Sito già occupato"), "unexpected error: {err}");
    }

    #[test]
    fn hydro_plants_need_a_river() {
        let shapes = crate::countries::load_countries().expect("countries");
        let land = CountryLandIndex::from_shapes(&shapes);
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut build = |iso: &str, kind: &str, site: Option<(f32, f32)>| {
            let result = build_player_plant_at(
                iso,
                &mut nations,
                &GlobalMarket::default(),
                &ActiveWars::default(),
                &DiplomacyState::default(),
                10,
                kind,
                site.map(|s| s.0),
                site.map(|s| s.1),
                true,
                Some(&land),
            );
            let nation = nations.iter().find(|n| n.iso_num == iso).expect(iso);
            let last = nation.plant_infos().pop().expect("plant");
            result.map(|_| (last.lat.expect("lat"), last.lon.expect("lon")))
        };

        // About 9 km from the Po: accepted and moved onto the river.
        let po = build("380", "hydro", Some((45.20, 10.05))).expect("Po");
        assert!((po.0 - 45.20).hypot(po.1 - 10.05) < 0.25, "{po:?}");
        // The next one never lands on the same spot.
        let next = build("380", "hydro", Some((45.20, 10.05))).expect("Po again");
        assert!((po.0 - next.0).abs() > 0.01 || (po.1 - next.1).abs() > 0.01);

        // At sea, and on land with no river: refused with the reason.
        let sea = build("380", "hydro", Some((40.0, 11.8))).unwrap_err();
        assert!(sea.contains("terraferma"), "{sea}");
        let dry = build("380", "hydro", Some((40.63, 17.93))).unwrap_err();
        assert!(dry.contains("Nessun fiume entro 25 km"), "{dry}");

        // The automatic choice finds a river, or says that there is none.
        let auto = build("380", "hydro", None).expect("automatic");
        assert!(land.contains_point("380", f64::from(auto.1), f64::from(auto.0)));
        let none = build("682", "hydro", None).unwrap_err();
        assert!(none.contains("Nessun fiume adatto"), "{none}");
        // The rule is only for dams.
        build("380", "wind", Some((40.63, 17.93))).expect("wind farm in Salento");
    }

    #[test]
    fn build_player_plant_accepts_different_coordinates() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "solar",
            Some(45.46),
            Some(9.19),
            true,
            None,
        )
        .expect("build solar at Milan");

        let before = nations
            .iter()
            .find(|n| n.iso_num == "380")
            .expect("player")
            .plant_count();

        build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "wind",
            Some(46.0),
            Some(8.0),
            true,
            None,
        )
        .expect("build wind at different coords");

        let player = nations.iter().find(|n| n.iso_num == "380").expect("player");
        assert_eq!(
            player.plant_count(),
            before + 1,
            "one more plant at different site"
        );
        assert!(
            player.plant_at(46.0, 8.0).is_some(),
            "wind found at different coords"
        );
        assert_eq!(
            player.plant_at(46.0, 8.0).expect("wind").kind,
            PlantKind::Wind
        );
    }

    #[test]
    fn build_player_plant_rejects_offshore_coordinates() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let land_index = CountryLandIndex::default();

        let err = build_player_plant_at(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            10,
            "solar",
            Some(45.46),
            Some(9.19),
            true,
            Some(&land_index),
        )
        .unwrap_err();
        assert!(err.contains("terraferma"), "unexpected error: {err}");
    }

    #[test]
    fn intelligence_matches_the_first_two_month_closes() {
        let (_, _, _, _, nations, intel, _) = run_days(30);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.treasury_b, -3.96);
        let agency = intel.agency("804").expect("Ukraine agency");
        assert_eq!(agency.intel_points(), 38.0);
        assert_eq!(agency.posture, crate::intel::Posture::Lockdown);
        assert_eq!(agency.network_count(), 0);
        assert!(agency.operations.is_empty());
        let russia = intel.agency("643").expect("Russia agency");
        assert_eq!(russia.intel_points(), 38.0);
        assert_eq!(russia.posture, crate::intel::Posture::Lockdown);
        assert_eq!(russia.network_count(), 0);
        assert_eq!(intel.relation("804", "643"), -100.0);

        let (_, _, _, _, nations, intel, _) = run_days(72);
        let ukraine = intel.agency("804").expect("Ukraine agency");
        assert_eq!(ukraine.network_count(), 1);
        assert!(ukraine.operations.is_empty());
        assert_eq!(nation(&nations, "804").treasury_b, -10.837);

        let (_, _, _, _, nations, intel, _) = run_days(90);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2376.52);
        assert_eq!(italy.treasury_b, -7.072);
        // Updated for #10: only active_research (0) advances across months.
        assert_eq!(italy.research, [24.0, 0.0, 0.0]);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.41);
        assert_eq!(ukraine.treasury_b, -15.069);
        assert_eq!(ukraine.energy_reserve_ratio, 0.79);
        let started: Vec<String> = intel
            .agencies
            .iter()
            .flat_map(|agency| {
                agency
                    .operations
                    .iter()
                    .map(|op| format!("{}>{}:{}", agency.iso, op.target, op.days_left))
            })
            .collect();
        // Updated for Bug #7 (GDP-scaled intel treasury floor): China (156) is no longer
        // blocked at -$30B on day 90 and launches covert ops against Taiwan (158).
        assert_eq!(started.len(), 3);
        assert!(started.contains(&"158>156:12".to_string()));
        assert!(started.contains(&"203>643:12".to_string()));

        let (_, _, _, _, nations, _, _) = run_days(120);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2378.96);
        assert_eq!(italy.treasury_b, -17.042);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 194.98);
        assert_eq!(ukraine.treasury_b, -19.439);
        assert_eq!(ukraine.energy_reserve_ratio, 0.79);
    }

    #[test]
    fn diplomacy_matches_treaty_drift_and_intel_sharing() {
        let opening = IntelState::default();
        assert_eq!(opening.relation("356", "250"), 64.0);
        assert_eq!(DiplomacyState::default().active_count(), 12);

        let (_, _, _, _, _, intel, diplomacy) = run_days(30);
        assert_eq!(diplomacy.active_count(), 12);
        assert_eq!(intel.relation("356", "250"), 65.0);
        assert_eq!(intel.relation("250", "356"), 65.0);
        assert_eq!(intel.relation("380", "276"), 74.0);
        assert_eq!(intel.agency("840").expect("US").intel_points(), 51.0);
        assert_eq!(intel.agency("826").expect("UK").intel_points(), 51.0);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 49.0);

        let (_, _, _, _, _, intel, diplomacy) = run_days(60);
        assert_eq!(diplomacy.active_count(), 12);
        assert_eq!(intel.relation("356", "250"), 65.0);
        assert_eq!(intel.agency("840").expect("US").intel_points(), 67.0);
        assert_eq!(intel.agency("826").expect("UK").intel_points(), 57.0);

        let (_, _, _, _, _, intel, _) = run_days(120);
        assert_eq!(intel.agency("840").expect("US").intel_points(), 99.0);
        assert_eq!(intel.agency("826").expect("UK").intel_points(), 89.0);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 91.0);
    }

    #[test]
    fn strikes_and_trade_deals_match_a_zero_roll() {
        let (_, _, _, _, nations, _, _) = run_days_with(90, 0.0);
        let iran = nation(&nations, "364");
        assert!(iran.gdp_b > 423.0 && iran.gdp_b < 426.0);
        assert_eq!(iran.gdp_growth_pct, -7.5);
        // Updated after adding sovereign hydrocarbon royalties (Bug #4): Iran bleeds less cash.
        assert!(iran.treasury_b < -5.0 && iran.treasury_b > -14.0);
        assert_eq!(iran.strikes.len(), 1);
        assert_eq!(iran.strikes[0].group, SocialGroupId::Workers);
        assert_eq!(iran.strikes[0].days_left, 18);
        assert_eq!(iran.strikes[0].intensity, 0.58);
        assert_eq!(nation(&nations, "124").trade_partners, 9.0);
        assert_eq!(nation(&nations, "203").trade_partners, 7.0);

        let (_, _, _, _, nations, _, _) = run_days_with(91, 0.0);
        let iran = nation(&nations, "364");
        assert_eq!(iran.strikes[0].days_left, 17);
        assert!((iran.electricity_price_idx - 107.67).abs() <= 0.5);
        assert_eq!(iran.energy_reserve_ratio, 1.03);

        let (_, _, _, _, nations, _, _) = run_days_with(120, 0.0);
        let iran = nation(&nations, "364");
        assert!(iran.gdp_b > 419.0 && iran.gdp_b < 424.0);
        assert_eq!(iran.gdp_growth_pct, -8.4);
        // Updated for Bug #4 (hydrocarbon royalties): Iran bleeds less cash than legacy -22.89B.
        assert!(iran.treasury_b < -10.0 && iran.treasury_b > -24.0);
        assert!((iran.unrest_pct - 63.9).abs() <= 1.0);
        assert!((iran.strikes[0].intensity - 0.65).abs() <= 0.05);
        let ukraine = nation(&nations, "804");
        assert!((ukraine.gdp_b - 194.98).abs() <= 0.2);
        assert!((ukraine.treasury_b - (-19.439)).abs() <= 0.2);
        assert_eq!(ukraine.energy_reserve_ratio, 0.74);
        assert_eq!(ukraine.strikes[0].intensity, 0.64);
        assert_eq!(nation(&nations, "250").trade_partners, 9.0);
        let italy = nation(&nations, "380");
        assert!((italy.gdp_b - 2378.96).abs() <= 0.25);
        assert!((italy.treasury_b - (-17.04)).abs() <= 0.15);
    }

    #[test]
    fn hungary_election_matches_the_typescript_cabinet() {
        let (_, _, _, _, nations, _, _) = run_days(120);
        let hungary = nation(&nations, "348");
        // Updated for #42 bell-shaped Laffer curve (27% VAT > 24% peak) and #38 real
        // partner energy reliability (Hungary's energy partners include war/sanctioned Russia).
        assert_eq!(hungary.gdp_b, 237.74);
        assert!(hungary.treasury_b.is_finite());
        assert!(hungary.stability_pct > 70.0 && hungary.stability_pct < 78.0);
        assert_eq!(hungary.unrest_pct, 0.0);
        assert_eq!(hungary.next_election_day, 1580);
        assert_eq!(hungary.cab_growth, 1.04);
        let seats: Vec<String> = hungary
            .parties
            .iter()
            .map(|party| format!("{}:{}:{}", party.id, party.seats, party.in_coalition))
            .collect();
        // Updated for #42, #38, #137 and the opening seat weights: 45% of the votes keep
        // the majority they already gave in the seeded parliament.
        assert_eq!(
            seats,
            vec![
                "hu_dk:19:false".to_string(),
                "hu_tisza:54:false".to_string(),
                "hu_mom:11:false".to_string(),
                "hu_fid:105:true".to_string(),
                "hu_mh:10:false".to_string(),
            ]
        );

        let (_, _, _, _, nations, _, _) = run_days(150);
        let hungary = nation(&nations, "348");
        assert!(hungary.gdp_b > 237.5 && hungary.gdp_b < 239.2);
        assert!(hungary.treasury_b < -5.0 && hungary.treasury_b > -9.0);
        assert!(hungary.gdp_growth_pct > 3.5 && hungary.gdp_growth_pct < 4.5);
        assert_eq!(hungary.cab_growth, 1.04);
        let italy = nation(&nations, "380");
        assert!((italy.gdp_b - 2381.38).abs() <= 0.25);
        assert!((italy.treasury_b - (-27.59)).abs() <= 0.15);
        let ukraine = nation(&nations, "804");
        assert!(ukraine.gdp_b > 194.0 && ukraine.gdp_b < 196.0);
        assert!(ukraine.gdp_growth_pct > -1.0 && ukraine.gdp_growth_pct < 0.0);
        assert!(ukraine.treasury_b < -22.0 && ukraine.treasury_b > -25.0);
        assert!(ukraine.spread_bps > 420.0 && ukraine.spread_bps < 430.0);
    }

    #[test]
    fn later_elections_match_typescript_books() {
        // Tolerances updated for post-day-120 NAIRU labor recovery, capped inflation debt erosion,
        // realistic micro-territory world seeds, and GDP-proportional treasury floor.
        let (_, _, _, _, nations, _, _) = run_days(240);
        let russia = nation(&nations, "643");
        assert!(russia.gdp_b > 2065.0 && russia.gdp_b < 2090.0);
        // Updated for Bug #4 (hydrocarbon royalties for oil exporters) and issue #114
        // (opening balance on the IMF figure).
        assert!(
            russia.treasury_b < -8.0 && russia.treasury_b > -19.0,
            "unexpected day 240 russia treasury={}",
            russia.treasury_b
        );
        assert_eq!(russia.cab_growth, 0.83);

        let (_, _, _, _, nations, _, _) = run_days(270);
        let russia = nation(&nations, "643");
        assert!(russia.gdp_b > 2050.0 && russia.gdp_b < 2075.0);
        assert!(russia.treasury_b < -15.0 && russia.treasury_b > -27.0);
        assert!(russia.gdp_growth_pct < -8.0 && russia.gdp_growth_pct > -9.6);
        assert!(russia.unrest_pct > 45.0 && russia.unrest_pct < 60.0);
        assert!(russia.approval_pct > 15.0 && russia.approval_pct < 24.0);
        assert!(russia.stability_pct > 17.0 && russia.stability_pct < 26.0);
        assert_eq!(russia.next_election_day, 2095);
        // Updated for #137: bounded single-election swing prevents Russia's 61.5% ruling
        // party from collapsing into a KPRF takeover in a single election cycle.
        assert_eq!(russia.cab_growth, 0.83);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2388.0 && italy.gdp_b < 2394.0);
        assert!(italy.treasury_b < -70.0 && italy.treasury_b > -78.0);
        let defense = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_defense")
            .expect("italy defense");
        assert_eq!(defense.loyalty, 96.0);

        let (_, _, _, _, nations, _, _) = run_days(300);
        let korea = nation(&nations, "408");
        assert!(korea.gdp_b > 29.5 && korea.gdp_b < 30.5);
        assert!(korea.treasury_b < -1.0 && korea.treasury_b > -2.0);
        assert_eq!(korea.next_election_day, 1760);
        // Updated for #137: bounded single-election swing prevents North Korea's ruling
        // coalition from flipping automatically on day 300.
        assert_eq!(korea.cab_growth, 0.81);
        let russia = nation(&nations, "643");
        assert!(russia.gdp_b > 2035.0 && russia.gdp_b < 2060.0);
        assert!(russia.treasury_b < -21.0 && russia.treasury_b > -34.0);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2390.0 && italy.gdp_b < 2396.0);
        assert!(italy.treasury_b < -82.0 && italy.treasury_b > -90.0);

        let (_, _, _, _, nations, _, _) = run_days(330);
        let usa = nation(&nations, "840");
        // Updated for #10 and GDP-proportional treasury floor: USA no longer artificially clamps at -$250B.
        assert!(usa.gdp_b > 30210.0 && usa.gdp_b < 30240.0);
        assert!(
            usa.treasury_b < -250.0,
            "USA treasury must descend below -$250B under GDP-scaled floor, got {}",
            usa.treasury_b
        );
        assert_eq!(usa.next_election_day, 1790);
        // Issue #114: with sound books the opening government wins the election.
        assert_eq!(usa.cab_growth, 0.85);
        assert_eq!(usa.cab_revenue_mult, 1.1);
        assert_eq!(usa.cab_spread_bps, -41.7);
        assert!(usa.stability_pct > 74.0 && usa.stability_pct < 78.0);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2392.0 && italy.gdp_b < 2398.0);
        assert!(italy.treasury_b < -95.0 && italy.treasury_b > -104.0);

        let (_, _, _, _, nations, _, _) = run_days(360);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2394.0 && italy.gdp_b < 2400.0);
        assert!(italy.treasury_b < -108.0 && italy.treasury_b > -118.0);
        assert!(italy.gdp_growth_pct > 0.60 && italy.gdp_growth_pct < 0.95);
        let ukraine = nation(&nations, "804");
        assert!(ukraine.gdp_b > 196.0 && ukraine.gdp_b < 200.0);
        assert!(ukraine.treasury_b < -48.0 && ukraine.treasury_b > -57.0);
        let russia = nation(&nations, "643");
        assert!(russia.gdp_b > 2000.0 && russia.gdp_b < 2030.0);
        assert!(russia.treasury_b < -35.0 && russia.treasury_b > -51.0);
        let (_, _, _, _, nations, intel, diplomacy) = run_days(360);
        assert_eq!(diplomacy.active_count(), 12);
        let russia_director = nation(&nations, "643")
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::Intelligence))
            .expect("russia intel");
        // Updated for #137: Russia's ruling coalition holds the day-270 election so its
        // Intelligence director remains in office instead of being replaced by a KPRF pick.
        assert_eq!(russia_director.id, "pol_643_intelligence");
        assert!(russia_director.competence > 0.0);
        assert_eq!(intel.agency("643").expect("russia").intel_points(), 49.0);
        let usa = nation(&nations, "840");
        assert!(usa.gdp_b > 30235.0 && usa.gdp_b < 30270.0);
        let hungary = nation(&nations, "348");
        // Updated for #42: Hungary starts at 27% VAT (> 24% Laffer peak).
        assert!(hungary.gdp_b > 243.0 && hungary.gdp_b < 245.5);
        assert!(hungary.treasury_b < -20.0 && hungary.treasury_b > -32.0);
        assert_eq!(hungary.cab_growth, 1.04);

        let (_, _, _, _, nations, _, _) = run_days(420);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2396.0 && italy.gdp_b < 2404.0);
        assert!(italy.treasury_b < -134.0 && italy.treasury_b > -146.0);
        assert!(italy.gdp_growth_pct > 0.50 && italy.gdp_growth_pct < 0.90);
        assert!(italy.approval_pct > 43.0 && italy.approval_pct < 47.0);
    }

    fn run_campaign_days(
        days: u32,
        roll: f64,
    ) -> (Vec<NationEconomy>, crate::campaign::CampaignState) {
        let _web = crate::game::WebCalendar::start();
        let mut clock = GameClock::default();
        let mut market = legacy_raw_market();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect::<Vec<_>>();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        for _ in 0..days {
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
                &mut crate::events::EventState::default(),
                &mut || roll,
            );
        }
        (nations, campaign)
    }

    fn party<'a>(nation: &'a NationEconomy, id: &str) -> &'a crate::cabinet::Party {
        nation
            .parties
            .iter()
            .find(|party| party.id == id)
            .expect(id)
    }

    #[test]
    fn campaign_drift_and_italy_election_match_typescript() {
        let (nations, campaign) = run_campaign_days(450, 0.99);
        let italy = nation(&nations, "380");
        // Updated for #10, normalized Italy opening parties (100%), NAIRU labor recovery,
        // and capped post-day-120 inflation debt erosion.
        assert!(italy.gdp_b > 2398.0 && italy.gdp_b < 2406.0);
        assert!(italy.treasury_b < -148.0 && italy.treasury_b > -162.0);
        assert!(italy.gdp_growth_pct > 0.45 && italy.gdp_growth_pct < 0.85);
        assert!(italy.approval_pct > 42.5 && italy.approval_pct < 47.0);
        assert!(
            party(italy, "it_fdi").support_pct > 30.5 && party(italy, "it_fdi").support_pct < 34.5
        );
        assert!(campaign.active);
        assert_eq!(campaign.momentum, 0.0);

        let (nations, _) = run_campaign_days(480, 0.99);
        assert!(
            party(nation(&nations, "380"), "it_fdi").support_pct > 31.0
                && party(nation(&nations, "380"), "it_fdi").support_pct < 35.0
        );

        let (nations, _) = run_campaign_days(600, 0.99);
        assert!(
            party(nation(&nations, "380"), "it_fdi").support_pct > 33.0
                && party(nation(&nations, "380"), "it_fdi").support_pct < 37.5
        );
        assert!(nation(&nations, "380").gdp_b > 2402.0 && nation(&nations, "380").gdp_b < 2414.0);

        let (nations, campaign) = run_campaign_days(630, 0.99);
        let italy = nation(&nations, "380");
        assert!(italy.gdp_b > 2403.0 && italy.gdp_b < 2418.0);
        assert!(italy.treasury_b < -235.0 && italy.treasury_b > -265.0);
        assert!(
            italy.gdp_growth_pct > -0.25 && italy.gdp_growth_pct < 1.15,
            "unexpected day 630 italy gdp_growth_pct={}",
            italy.gdp_growth_pct
        );
        assert!(italy.approval_pct > 40.0 && italy.approval_pct < 46.5);
        assert!(italy.stability_pct > 64.0 && italy.stability_pct < 71.0);
        assert_eq!(italy.unrest_pct, 0.0);
        assert_eq!(italy.next_election_day, 2455);
        // Updated for #137: with bounded election swings, Italy's sitting coalition at ~43%
        // approval is no longer guaranteed to collapse automatically without opposition action.
        assert!(campaign.last_election_report.is_some());
        assert_eq!(
            campaign.player_government,
            party(italy, "it_fdi").in_coalition
        );
        let total_seats: u32 = italy.parties.iter().map(|p| p.seats).sum();
        assert_eq!(total_seats, italy.total_seats);
    }

    #[test]
    fn italy_plant_tax_and_budget_match_typescript() {
        let market = legacy_raw_market();
        let wars = ActiveWars::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        build_player_plant(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "solar",
            true,
            None,
        )
        .unwrap();
        let italy = nation(&nations, "380");
        assert_eq!(italy.treasury_b, 16.64);
        assert_eq!(italy.debt_to_gdp_pct, 137.0);
        assert_eq!(italy.approval_pct, 49.88);
        assert_eq!(italy.plant_count(), 7);
        assert_eq!(italy.building_plants(), 1);
        assert_eq!(italy.energy_reserve_ratio, 0.93);
        assert_eq!(italy.electricity_price_idx, 141.48);
        assert!(build_player_plant(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "nuclear",
            true,
            None,
        )
        .is_err());
        decommission_player_plant("380", &mut nations, &market, &wars, &diplomacy, 0, 6, true)
            .unwrap();
        let italy = nation(&nations, "380");
        assert_eq!(italy.treasury_b, 17.52);
        assert_eq!(italy.approval_pct, 49.88);
        assert_eq!(italy.plant_count(), 6);
        assert_eq!(italy.building_plants(), 0);
        assert_eq!(italy.energy_supply_gw(), 43.4);
        assert_eq!(italy.energy_reserve_ratio, 0.93);
        assert_eq!(italy.electricity_price_idx, 141.48);

        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        nudge_player_tax(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "income",
            1.0,
            true,
        )
        .unwrap();
        assert_eq!(nation(&nations, "380").monthly_balance_b, -6.6);
        assert_eq!(nation(&nations, "380").treasury_b, 18.84);

        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        nudge_player_budget(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "healthcare",
            0.2,
            true,
        )
        .unwrap();
        assert_eq!(nation(&nations, "380").monthly_balance_b, -7.87);
    }

    #[test]
    fn italy_opposition_actions_match_typescript() {
        let (mut nations, mut campaign) = run_campaign_days(630, 0.99);
        let italy = nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("italy");
        // Explicitly place player in opposition (since #137 prevents automatic passive loss).
        if campaign.player_government {
            crate::politics::form_caretaker_opposition_government(italy);
            campaign.player_government = false;
            campaign.active = true;
        }
        assert!(!campaign.player_government);
        let wins_before = campaign.elections_won;
        italy.approval_pct = 42.35;
        assert!(crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::NoConfidence,
        )
        .is_err());

        // Succeeds without CP requirement.

        let stab_before = italy.stability_pct;
        let fdi_before = party(italy, "it_fdi").support_pct;
        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::MediaCampaign,
        )
        .unwrap();
        // After #216 (ignored scandals erode approval over 3–6 months), the
        // pre-action social-group baseline can sit slightly lower than 42.35.
        assert!(
            italy.approval_pct > 31.0 && italy.approval_pct < 38.5,
            "unexpected approval after MediaCampaign: {}",
            italy.approval_pct
        );
        assert!((italy.stability_pct - (stab_before - 4.5)).abs() < 0.02);
        assert!(party(italy, "it_fdi").support_pct > fdi_before + 2.0);
        // Issue #134: repeating the same action on the same day is blocked by cooldown.
        assert!(crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::MediaCampaign,
        )
        .is_err());

        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::ShadowBudget,
        )
        .unwrap();
        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::Rally,
        )
        .unwrap();
        assert!(italy.approval_pct < 34.0);
        assert_eq!(italy.unrest_pct, 3.5);

        // Issue #134: force a fragile coalition so the parliamentary no-confidence vote passes.
        italy.coalition_cohesion = 15.0;
        italy.stability_pct = 18.0;
        italy.approval_pct = 20.0;
        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::NoConfidence,
        )
        .unwrap();
        assert!(campaign.player_government);
        assert_eq!(italy.unrest_pct, 0.0);
        assert_eq!(italy.next_election_day, 2455);
        assert!(party(italy, "it_fdi").in_coalition);
        assert!(party(italy, "it_fdi").seats > 170);
        assert_eq!(campaign.elections_won, wins_before + 1);
        assert_eq!(campaign.momentum, 4.0);
        assert!(!campaign.active);
        let pm = italy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("italy pm");
        assert_eq!(pm.id, "pol_380_premier");
    }

    #[test]
    fn italy_intel_budget_and_posture_match_typescript() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 35.0);
        assert_eq!(
            intel.agency("380").expect("Italy").budget_level,
            crate::intel::BudgetLevel::Standard
        );
        assert_eq!(crate::intel::defense_of(&intel, &nations, "380"), 72.38);
        assert_eq!(
            crate::intel::preview_success(
                &intel,
                &nations,
                "380",
                "250",
                crate::intel::OpKind::InfiltrateNetwork
            ),
            85.3
        );
        assert!(crate::intel::set_budget_level(
            "380",
            &mut intel,
            &nations,
            false,
            crate::intel::BudgetLevel::Expanded
        )
        .is_err());
        assert!(crate::intel::set_budget_level(
            "380",
            &mut intel,
            &nations,
            true,
            crate::intel::BudgetLevel::Standard
        )
        .is_err());

        crate::intel::set_budget_level(
            "380",
            &mut intel,
            &nations,
            true,
            crate::intel::BudgetLevel::Expanded,
        )
        .unwrap();
        assert_eq!(crate::intel::defense_of(&intel, &nations, "380"), 80.38);
        assert_eq!(
            crate::intel::preview_success(
                &intel,
                &nations,
                "380",
                "250",
                crate::intel::OpKind::InfiltrateNetwork
            ),
            95.0
        );
        let (nations_expanded, intel_expanded) = advance_intel(nations.clone(), intel.clone(), 30);
        assert_eq!(nation(&nations_expanded, "380").treasury_b, 10.19);
        assert_eq!(
            intel_expanded.agency("380").expect("Italy").intel_points(),
            54.0
        );
        assert_eq!(
            crate::intel::defense_of(&intel_expanded, &nations_expanded, "380"),
            79.95
        );

        let mut intel = IntelState::default();
        crate::intel::set_posture(
            "380",
            &mut intel,
            &nations,
            true,
            crate::intel::Posture::Lockdown,
        )
        .unwrap();
        assert_eq!(crate::intel::defense_of(&intel, &nations, "380"), 95.0);
        let (nations_lock, intel_lock) = advance_intel(nations.clone(), intel, 30);
        assert_eq!(nation(&nations_lock, "380").treasury_b, 10.99);
        assert_eq!(
            intel_lock.agency("380").expect("Italy").intel_points(),
            44.0
        );

        let mut intel = IntelState::default();
        crate::intel::set_posture(
            "380",
            &mut intel,
            &nations,
            true,
            crate::intel::Posture::Lockdown,
        )
        .unwrap();
        crate::intel::set_budget_level(
            "380",
            &mut intel,
            &nations,
            true,
            crate::intel::BudgetLevel::Wartime,
        )
        .unwrap();
        let (nations_war, intel_war) = advance_intel(nations.clone(), intel, 30);
        assert_eq!(nation(&nations_war, "380").treasury_b, 9.09);
        assert_eq!(intel_war.agency("380").expect("Italy").intel_points(), 54.0);

        let mut intel = IntelState::default();
        crate::intel::player_sweep("380", &mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 23.0);
        assert!(crate::intel::player_sweep("380", &mut intel, &mut nations, 0, true).is_err());
        assert_eq!(nation(&nations, "380").treasury_b, 18.84);

        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        assert_eq!(intel.agency("380").expect("Italy").agent_count(), 3);
        crate::intel::recruit_agent("380", &mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 20.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.44);
        assert_eq!(
            intel.agency("380").expect("Italy").newest_agent(),
            Some(("agent_380_0_4", 68.0, 78.0))
        );
        crate::intel::recruit_agent("380", &mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 5.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.04);
        assert_eq!(
            intel.agency("380").expect("Italy").newest_agent(),
            Some(("agent_380_0_5", 79.0, 75.0))
        );
        assert!(crate::intel::recruit_agent("380", &mut intel, &mut nations, 0, true).is_err());
        assert_eq!(intel.agency("380").expect("Italy").agent_count(), 5);

        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        crate::intel::launch_player_op(
            "380",
            &mut intel,
            &mut nations,
            &wars,
            clock.day,
            true,
            "124",
            crate::intel::OpKind::InfiltrateNetwork,
        )
        .unwrap();
        assert_eq!(nation(&nations, "380").treasury_b, 18.64);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 25.0);
        assert_eq!(intel.agency("380").expect("Italy").running_ops(), 1);
        assert!(crate::intel::launch_player_op(
            "380",
            &mut intel,
            &mut nations,
            &wars,
            clock.day,
            true,
            "643",
            crate::intel::OpKind::ExtractDossier,
        )
        .is_err());
        for _ in 0..12 {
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
                &mut crate::events::EventState::default(),
                &mut || 0.99,
            );
        }
        assert_eq!(nation(&nations, "380").treasury_b, 18.64);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 25.0);
        assert_eq!(intel.agency("380").expect("Italy").running_ops(), 0);
        assert_eq!(
            intel.agency("380").expect("Italy").network("124"),
            Some((22.0, 75.0, 18.0))
        );
        assert_eq!(intel.relation("380", "124"), 71.0);

        crate::intel::assign_agent("380", &mut intel, &nations, true, "124", "agent_380_0_1")
            .unwrap();
        let mut pulled = intel.clone();
        crate::intel::exfiltrate_network("380", &mut pulled, &nations, true, "124").unwrap();
        assert_eq!(pulled.agency("380").expect("Italy").network("124"), None);
        assert_eq!(
            pulled
                .agency("380")
                .expect("Italy")
                .agent_skill("agent_380_0_1"),
            Some((false, 83.0, 0))
        );
        crate::intel::launch_player_op(
            "380",
            &mut intel,
            &mut nations,
            &wars,
            clock.day,
            true,
            "124",
            crate::intel::OpKind::ExtractDossier,
        )
        .unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 13.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.44);
        for _ in 0..15 {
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
                &mut crate::events::EventState::default(),
                &mut || 0.99,
            );
        }
        assert_eq!(intel.agency("380").expect("Italy").dossier("124"), 28.0);
        assert_eq!(
            intel.agency("380").expect("Italy").network("124"),
            Some((22.0, 75.0, 18.0))
        );
        assert_eq!(intel.relation("380", "124"), 71.0);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 13.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.44);
        assert_eq!(
            intel
                .agency("380")
                .expect("Italy")
                .agent_skill("agent_380_0_1"),
            Some((true, 84.0, 1))
        );
    }

    fn advance_intel(
        mut nations: Vec<NationEconomy>,
        mut intel: IntelState,
        days: u32,
    ) -> (Vec<NationEconomy>, IntelState) {
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        for _ in 0..days {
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
                &mut crate::events::EventState::default(),
                &mut || 0.99,
            );
        }
        (nations, intel)
    }

    #[test]
    fn reseat_marks_the_coalition_party_of_the_chosen_nation() {
        let mut usa = economy_for("840").expect("usa");
        let mut italy = economy_for("380").expect("italy");
        reseat_player_party(&mut usa, "840");
        reseat_player_party(&mut italy, "840");
        assert!(usa
            .parties
            .iter()
            .any(|party| party.is_player_party && party.id == "us_gop"));
        assert!(italy.parties.iter().all(|party| !party.is_player_party));
    }
}

#[cfg(test)]
mod b3_tests {
    use super::*;
    use crate::economy::economy_for;

    fn nation<'a>(nations: &'a [NationEconomy], iso: &str) -> &'a NationEconomy {
        nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    #[test]
    fn seed_history_causal_log_fiscal_and_trade_match_web() {
        let italy = economy_for("380").expect("Italy");
        assert_eq!(italy.monthly_revenue_b, 88.01);
        assert_eq!(italy.monthly_expense_b, 89.12);
        assert_eq!(italy.monthly_interest_b, 9.0);
        assert_eq!(italy.trade_balance_b, -1.54);
        assert_eq!(italy.history.len(), 6);
        let labels: Vec<&str> = italy.history.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(
            labels,
            vec!["Lug 25", "Ago 25", "Set 25", "Ott 25", "Nov 25", "Dic 25"]
        );
        let days: Vec<i32> = italy.history.iter().map(|p| p.day).collect();
        assert_eq!(days, vec![-155, -124, -93, -62, -31, 0]);
        let gdp: Vec<f64> = italy.history.iter().map(|p| p.gdp_b).collect();
        assert_eq!(gdp, vec![2361.1, 2362.9, 2364.7, 2366.4, 2368.2, 2370.0]);
        let balance: Vec<f64> = italy.history.iter().map(|p| p.monthly_balance_b).collect();
        assert_eq!(balance, vec![-9.94, -10.31, -9.97, -9.31, -9.12, -10.11]);
        assert_eq!(italy.causal_log.len(), 3);
        assert_eq!(
            italy
                .causal_log
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            vec!["it_init_energy", "it_init_debt", "it_init_mfg"]
        );
        assert_eq!(
            italy.causal_log[0].headline,
            "Margine elettrico stretto (104%): forte esposizione al gas"
        );
        let russia = economy_for("643").expect("Russia");
        assert_eq!(russia.causal_log.len(), 3);
        assert_eq!(russia.causal_log[0].id, "ru_init_war");
        let ukraine = economy_for("804").expect("Ukraine");
        assert_eq!(ukraine.causal_log.len(), 3);
        assert_eq!(ukraine.causal_log[0].id, "ua_init_grid");
        let france = economy_for("250").expect("France");
        assert_eq!(france.causal_log.len(), 3);
        assert_eq!(
            france
                .causal_log
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            vec!["cl_250_en", "cl_250_macro", "cl_250_trade"]
        );
        for iso in world_isos() {
            let nation = economy_for(iso).expect(iso);
            assert_eq!(nation.history.len(), 6, "{iso} history");
            assert_eq!(nation.causal_log.len(), 3, "{iso} causal");
            assert!(nation.history.iter().all(|point| point.gdp_b.is_finite()));
        }
    }

    #[test]
    fn all_thirteen_fiscal_sliders_update_books_and_respect_opposition() {
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        for (field, is_tax) in [
            ("income", true),
            ("corporate", true),
            ("vat", true),
            ("excise", true),
            ("tariffs", true),
            ("wealth", true),
            ("healthcare", false),
            ("welfare", false),
            ("education", false),
            ("infrastructure", false),
            ("defense", false),
            ("research", false),
            ("security", false),
        ] {
            let mut nations = vec![economy_for("380").expect("Italy")];
            let before_balance = nations[0].monthly_balance_b;
            let before_value = if is_tax {
                match field {
                    "income" => nations[0].income_tax(),
                    "corporate" => nations[0].corporate_tax(),
                    "vat" => nations[0].vat_tax(),
                    "excise" => nations[0].energy_excise(),
                    "tariffs" => nations[0].tariffs(),
                    _ => nations[0].wealth_tax(),
                }
            } else {
                match field {
                    "healthcare" => nations[0].budget_healthcare(),
                    "welfare" => nations[0].budget_welfare(),
                    "education" => nations[0].budget_education(),
                    "infrastructure" => nations[0].budget_infrastructure(),
                    "defense" => nations[0].budget_defense(),
                    "research" => nations[0].budget_research(),
                    _ => nations[0].budget_security_value(),
                }
            };
            let result = if is_tax {
                nudge_player_tax(
                    "380",
                    &mut nations,
                    &market,
                    &wars,
                    &diplomacy,
                    0,
                    field,
                    0.5,
                    true,
                )
            } else {
                nudge_player_budget(
                    "380",
                    &mut nations,
                    &market,
                    &wars,
                    &diplomacy,
                    0,
                    field,
                    0.5,
                    true,
                )
            };
            assert!(result.is_ok(), "{field}: {result:?}");
            let after_value = if is_tax {
                match field {
                    "income" => nations[0].income_tax(),
                    "corporate" => nations[0].corporate_tax(),
                    "vat" => nations[0].vat_tax(),
                    "excise" => nations[0].energy_excise(),
                    "tariffs" => nations[0].tariffs(),
                    _ => nations[0].wealth_tax(),
                }
            } else {
                match field {
                    "healthcare" => nations[0].budget_healthcare(),
                    "welfare" => nations[0].budget_welfare(),
                    "education" => nations[0].budget_education(),
                    "infrastructure" => nations[0].budget_infrastructure(),
                    "defense" => nations[0].budget_defense(),
                    "research" => nations[0].budget_research(),
                    _ => nations[0].budget_security_value(),
                }
            };
            assert_eq!(after_value, round2(before_value + 0.5), "{field}");
            assert_ne!(
                nations[0].monthly_balance_b, before_balance,
                "{field} balance"
            );
            let blocked = if is_tax {
                nudge_player_tax(
                    "380",
                    &mut nations,
                    &market,
                    &wars,
                    &diplomacy,
                    0,
                    field,
                    0.5,
                    false,
                )
            } else {
                nudge_player_budget(
                    "380",
                    &mut nations,
                    &market,
                    &wars,
                    &diplomacy,
                    0,
                    field,
                    0.5,
                    false,
                )
            };
            assert!(blocked.is_err(), "{field} opposition guard");
        }
    }

    #[test]
    fn resources_metadata_and_balances_match_web() {
        let italy = economy_for("380").expect("Italy");
        assert_eq!(RESOURCE_META[0].name, "Energia Elettrica");
        assert_eq!(RESOURCE_META[0].unit, "GW");
        assert_eq!(RESOURCE_META[0].color, "#fbbf24");
        assert_eq!(RESOURCE_META[1].inputs, &[] as &[(usize, f64)]);
        assert_eq!(RESOURCE_META[5].inputs, &[(0, 0.3), (2, 0.25), (4, 0.2)]);
        assert_eq!(RESOURCE_META[7].color, "#f43f5e");
        let energy = italy.resource(0);
        assert!(energy.production > 0.0 && energy.demand > 0.0);
        assert!(energy.net_export > 0.0);
        assert!(italy.active_strikes().is_empty());
    }

    #[test]
    fn causal_log_order_cap_and_eu_dividend_match_web() {
        let mut italy = economy_for("380").expect("Italy");
        italy.politicians.clear();
        let base = build_causal_log(&italy, false, 10);
        assert_eq!(base.len(), 5);
        assert_eq!(base[0].id, "causal_energy_10");
        assert_eq!(base[1].id, "causal_gdp_10");
        assert_eq!(base[2].id, "causal_spread_10");
        assert_eq!(base[3].id, "causal_infl_10");
        assert_eq!(base[4].id, "causal_social_10");
        let eu = build_causal_log(&italy, true, 10);
        assert_eq!(eu.len(), 6);
        assert_eq!(eu[5].id, "causal_eu_10");
        assert_eq!(eu[5].headline, "Dividendo degli Stati Uniti d’Europa");
        italy.war_count = 1.0;
        let war = build_causal_log(&italy, true, 10);
        assert_eq!(war.last().unwrap().id, "causal_war_10");
        // With a functioning cabinet the seventh (war/EU) insight is cut by slice(0, 6).
        let mut with_cabinet = economy_for("380").expect("Italy");
        for person in &mut with_cabinet.politicians {
            person.competence = 95.0;
            person.integrity = 95.0;
            person.loyalty = 95.0;
        }
        let capped = build_causal_log(&with_cabinet, true, 10);
        assert_eq!(capped.len(), 6);
        assert!(capped.iter().any(|item| item.id == "causal_cab_strong_10"));
        assert!(!capped.iter().any(|item| item.id == "causal_eu_10"));
    }

    #[test]
    fn eu_dividend_changes_monthly_growth_for_ue_member_only() {
        let market = GlobalMarket::default();
        let mut clean = economy_for("380").expect("Italy");
        let mut federated = clean.clone();
        let mut rng = || 0.99;
        clean.settle_month(&market, 30, 0, TreatyMods::default(), true, false, &mut rng);
        let mut rng = || 0.99;
        let mut federated_copy = federated.clone();
        federated_copy.settle_month(&market, 30, 0, TreatyMods::default(), true, true, &mut rng);
        assert!(federated_copy.gdp_growth_pct > clean.gdp_growth_pct);
        federated.history.push(HistoryPoint::default());
        assert!(federated.history.len() == 7);
    }

    #[test]
    fn empty_social_groups_shift_sets_weighted_approval_to_50() {
        let mut nation = economy_for("380").expect("Italy");
        nation.social_groups.clear();
        nation.approval_pct = 12.0;
        nation.shift_groups(&[(SocialGroupId::Workers, 5.0)]);
        assert_eq!(nation.approval_pct, 50.0);
        nation.approval_pct = 12.0;
        nation.shift_groups(&[]);
        assert_eq!(nation.approval_pct, 50.0);
    }

    #[test]
    fn finance_sanction_pressure_increases_spread() {
        let market = GlobalMarket::default();
        let mut clean = economy_for("380").expect("Italy");
        clean.set_sanction_pressure(0.0, 0.0, 0.0);
        clean.recalculate(&market, 0, 0, TreatyMods::default());
        let mut financed = economy_for("380").expect("Italy");
        financed.set_sanction_pressure(0.0, 1.0, 0.0);
        financed.recalculate(&market, 0, 0, TreatyMods::default());
        assert!(financed.spread_bps > clean.spread_bps);
    }

    #[test]
    fn opening_snapshot_day_zero_matches_web_sync_and_news() {
        // GlobalMarket default is the Day-0 opening market (issue #26): same
        // fixed prices, oil shock 5 instead of the legacy 8.
        let market = GlobalMarket::default();
        assert_eq!(
            market.prices,
            [106.0, 108.0, 104.0, 103.0, 100.0, 105.0, 100.0, 112.0]
        );
        assert_eq!(market.oil_shock, 5.0);

        let snapshot = opening_snapshot("380", true);
        assert_eq!(snapshot.market, market);
        let italy = nation(&snapshot.nations, "380");
        assert_eq!(italy.gdp_b, 2370.0);
        assert_eq!(italy.energy_reserve_ratio, 0.98);
        assert_eq!(italy.spread_bps, 113.37);
        assert_eq!(italy.monthly_balance_b, -7.28);
        assert_eq!(italy.electricity_price_idx, 120.95);
        assert_eq!(italy.treasury_b, 18.84);
        assert_eq!(italy.approval_pct, 49.7);
        assert_eq!(italy.stability_pct, 71.0);
        assert_eq!(italy.unrest_pct, 24.0);
        assert_eq!(italy.inflation_pct, 2.1);
        assert_eq!(italy.unemployment_pct, 6.4);
        assert_eq!(italy.debt_to_gdp_pct, 137.0);

        let last = italy.history.last().expect("history");
        assert_eq!(last.day, 0);
        assert_eq!(last.gdp_b, 2370.0);
        assert_eq!(last.gdp_growth_pct, 0.9);
        assert_eq!(last.approval_pct, 49.7);
        assert_eq!(last.energy_ratio_pct, 98.0);
        assert_eq!(last.inflation_pct, 2.1);
        assert_eq!(last.debt_to_gdp_pct, 137.0);
        assert_eq!(last.monthly_balance_b, -7.28);
        assert_eq!(last.unemployment_pct, 6.4);

        assert_eq!(italy.causal_log.len(), 6);
        assert!(italy
            .causal_log
            .iter()
            .all(|insight| insight.id.starts_with("causal_")));
        assert!(italy
            .causal_log
            .iter()
            .all(|insight| insight.id != "it_init_energy"));
        let headlines: Vec<&str> = italy
            .causal_log
            .iter()
            .map(|insight| insight.headline.as_str())
            .collect();
        assert!(headlines.contains(&"Equilibrio energetico sottile (98%)"));
        assert!(headlines.contains(&"Crescita moderata del PIL (+0.90%/anno)"));
        assert!(headlines.contains(&"Mercati fiduciosi: Spread contenuto (113 pb)"));
        assert!(headlines.contains(&"Prezzi sotto controllo (inflazione 2.1%)"));
        assert!(headlines.contains(&"Clima sociale stabile (consenso 49.7%)"));
        assert!(headlines.contains(&"Esecutivo ad alta competenza (83/100)"));

        // Initial news mirrors buildInitialNews(evaluatedNations).
        assert_eq!(snapshot.news.len(), 5);
        let energy_news = &snapshot.news[0];
        assert_eq!(energy_news.day, 0);
        assert_eq!(energy_news.category, "energy");
        assert_eq!(energy_news.severity, "warning");
        assert_eq!(
            energy_news.title,
            "Italia: rete elettrica al 98% nei picchi invernali, aperto il dossier nucleare e rinnovabili"
        );
        assert_eq!(energy_news.nation_iso, "380");
        assert!(energy_news.body.contains(&format!(
            "{:.1} GW su {:.1} GW richiesti",
            italy.energy_supply_gw, italy.energy_demand_gw
        )));
        let economy_news = &snapshot.news[1];
        assert_eq!(economy_news.category, "economy");
        assert_eq!(economy_news.severity, "info");
        assert!(economy_news.title.contains("Spread BTP-Bund a 113 punti"));
        assert!(economy_news.body.contains("al 137% del PIL"));
        let war_news = &snapshot.news[2];
        let ukraine = nation(&snapshot.nations, "804");
        assert_eq!(war_news.category, "war");
        assert_eq!(war_news.severity, "critical");
        assert_eq!(war_news.nation_iso, "804");
        assert!(war_news.body.contains(&format!(
            "copertura al {}%",
            js_round(ukraine.energy_reserve_ratio * 100.0)
        )));
        // Native extension: Day-0 AI & semiconductor race bulletin uses the dedicated "ai" category.
        assert_eq!(snapshot.news[3].category, "ai");
        assert_eq!(snapshot.news[3].severity, "warning");
        assert_eq!(snapshot.news[3].nation_iso, "840");
        assert_eq!(
            snapshot.news[3].title,
            "Corsa globale a semiconduttori, AI e dazi: Washington e Pechino alzano la competizione"
        );
        assert_eq!(snapshot.news[4].category, "diplomacy");
        assert_eq!(snapshot.news[4].severity, "info");
        assert_eq!(snapshot.news[4].nation_iso, "276");
        assert_eq!(
            snapshot.news[4].title,
            "Vertice UE di Capodanno: rilanciati difesa comune, interconnessioni elettriche e unione fiscale"
        );

        // Germany is synced too: 105% grid and 15 bps spread.
        let germany = nation(&snapshot.nations, "276");
        assert_eq!(germany.energy_reserve_ratio, 1.05);
        assert_eq!(germany.spread_bps, 15.0);
        let sync_germany = snap_lookup(&snapshot, "276");
        assert_eq!(sync_germany.causal_log.len(), 6);
        assert!(sync_germany
            .causal_log
            .iter()
            .all(|insight| insight.id.starts_with("causal_")));

        // Sanction pressure is applied per instrument at Day 0.
        let russia = nation(&snapshot.nations, "643");
        assert!(russia.sanction_trade > 0.0);
        assert!(russia.sanction_finance > 0.0);
        assert!(russia.sanction_energy > 0.0);

        // A non-major player gets the dynamic causal log for its own nation and
        // the role-appropriate player party; raw economy_for stays pre-sync.
        let peru_raw = economy_for("604").expect("Peru raw");
        assert!(peru_raw
            .causal_log
            .iter()
            .any(|i| i.id.starts_with("cl_604_")));
        let peru_snapshot = opening_snapshot("604", false);
        let peru = nation(&peru_snapshot.nations, "604");
        assert!(!peru.is_major);
        assert!(!peru.causal_log.is_empty());
        assert!(peru.causal_log.len() <= 6);
        assert!(peru
            .causal_log
            .iter()
            .all(|insight| insight.id.starts_with("causal_")));
        let player_party = peru
            .parties
            .iter()
            .find(|party| party.is_player_party)
            .expect("player party");
        assert!(!player_party.in_coalition);
        let other = peru
            .parties
            .iter()
            .find(|party| party.id != player_party.id)
            .expect("other party");
        assert!(!other.is_player_party);
    }

    fn snap_lookup<'a>(snapshot: &'a OpeningSnapshot, iso: &str) -> &'a NationEconomy {
        nation(&snapshot.nations, iso)
    }

    #[test]
    fn opening_snapshot_day_one_matches_web_preview_and_integration() {
        let snapshot = opening_snapshot("380", true);
        let italy0 = nation(&snapshot.nations, "380").clone();
        let germany0 = nation(&snapshot.nations, "276").clone();
        let last_hist = italy0.history.last().expect("history").clone();

        // Web simulation.test.ts:1204: Day-0 preview matches the Day-1 live KPIs.
        let mut clock = GameClock::default();
        let mut market = snapshot.market.clone();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = snapshot.nations.clone();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState::default();
        let _drafts = advance_world(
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
        let italy1 = nation(&nations, "380");
        assert_eq!(
            js_round(italy0.energy_reserve_ratio * 100.0),
            js_round(italy1.energy_reserve_ratio * 100.0)
        );
        assert_eq!(js_round(italy0.spread_bps), js_round(italy1.spread_bps));
        assert!((italy0.monthly_balance_b - italy1.monthly_balance_b).abs() < 0.05);
        assert_eq!(
            js_round(last_hist.energy_ratio_pct),
            js_round(italy0.energy_reserve_ratio * 100.0)
        );
        let live_energy = format!("{}%", js_round(italy0.energy_reserve_ratio * 100.0));
        let live_spread = format!("{}", js_round(italy0.spread_bps));
        assert!(snapshot.news[0].title.contains(&live_energy));
        assert!(snapshot.news[1].title.contains(&live_spread));
        let spread_causal = italy0
            .causal_log
            .iter()
            .find(|insight| insight.id.starts_with("causal_spread_"))
            .expect("spread causal");
        assert!(spread_causal.headline.contains(&live_spread));
        let germany1 = nation(&nations, "276");
        assert_eq!(
            js_round(germany0.energy_reserve_ratio * 100.0),
            js_round(germany1.energy_reserve_ratio * 100.0)
        );
        assert_eq!(js_round(germany0.spread_bps), js_round(germany1.spread_bps));

        // The web Day-1 baseline after the Day-0 sync (inventory §4.1).
        assert_eq!(italy1.energy_reserve_ratio, 0.98);
        assert_eq!(italy1.electricity_price_idx, 120.77);
        assert_eq!(italy1.spread_bps, 113.3);
        assert_eq!(italy1.monthly_balance_b, -7.28);

        // Web integration.test.ts: solar storm drops Italy below 96% and
        // publishes a fresh critical energy headline on Day 1.
        let snapshot = opening_snapshot("380", true);
        let mut clock = GameClock::default();
        let mut market = snapshot.market.clone();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations = snapshot.nations.clone();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState {
            solar_storm_days: 2,
            ..crate::events::EventState::default()
        };
        let drafts = advance_world(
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
        let italy = nation(&nations, "380");
        assert_eq!(clock.day, 1);
        assert!(italy.energy_reserve_ratio < 0.96);
        let fresh = drafts
            .iter()
            .find(|draft| draft.day == 1 && draft.category == "energy")
            .expect("fresh energy headline");
        assert_eq!(fresh.severity, "critical");
        assert!(fresh.title.contains("rete elettrica al"));
        assert_eq!(fresh.nation_iso, "380");
    }

    #[test]
    fn kpi_breakdowns_and_laffer_match_web() {
        let snapshot = opening_snapshot("380", true);
        let nations = &snapshot.nations;
        let italy = nation(nations, "380");
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let breakdowns = compute_nation_breakdowns(italy, nations, &wars, &diplomacy, 0);

        assert!(!breakdowns.gdp.factors.is_empty());
        assert!(!breakdowns.treasury.factors.is_empty());
        assert!(breakdowns.treasury.factors.len() >= 3);
        assert!(!breakdowns.debt_spread.factors.is_empty());
        assert!(!breakdowns.energy.factors.is_empty());
        assert!(!breakdowns.approval.factors.is_empty());
        assert_eq!(breakdowns.gdp.title, "Crescita PIL — Fattori");
        assert_eq!(breakdowns.treasury.title, "Cassa & Bilancio Mensile");
        assert_eq!(breakdowns.debt_spread.title, "Debito & Spread Sovrano");
        assert_eq!(breakdowns.energy.title, "Copertura Rete Elettrica");
        assert_eq!(breakdowns.approval.title, "Consenso Popolare — Fattori");
        assert_eq!(breakdowns.gdp.summary_value, "+0.90%/a");
        assert_eq!(breakdowns.treasury.summary_value, "-$7.28B/m");
        assert_eq!(breakdowns.debt_spread.summary_value, "113 pb");
        assert_eq!(breakdowns.energy.summary_value, "98%");
        assert_eq!(breakdowns.approval.summary_value, "49.7%");
        assert!(breakdowns
            .gdp
            .subtitle
            .starts_with("Tendenza mensile stimata: "));
        assert!(breakdowns
            .treasury
            .subtitle
            .starts_with("Riserve liquide: $18.8B · Commercio: "));
        assert!(breakdowns
            .debt_spread
            .subtitle
            .starts_with("Debito/PIL 137.0% · Interessi "));
        assert!(breakdowns.energy.subtitle.contains("Prezzo idx 121"));
        assert!(breakdowns.approval.subtitle.contains("Stabilità "));
        assert!(breakdowns.approval.subtitle.contains("Tensioni "));

        let gdp_labels: Vec<&str> = breakdowns
            .gdp
            .factors
            .iter()
            .map(|factor| factor.label.as_str())
            .collect();
        assert!(gdp_labels.contains(&"Base strutturale economia"));
        assert!(gdp_labels.contains(&"Export, partner & trattati"));
        assert!(gdp_labels.contains(&"Peso debito & spread"));
        assert!(breakdowns
            .treasury
            .factors
            .iter()
            .any(|factor| factor.label == "Entrate fiscali mensili"
                && factor.formatted.starts_with("+$")
                && factor.tone == KpiTone::Positive));
        assert!(breakdowns
            .treasury
            .factors
            .iter()
            .any(|factor| factor.label == "Spesa pubblica & centrali"
                && factor.formatted.starts_with("-$")
                && factor.tone == KpiTone::Negative));
        assert!(breakdowns
            .debt_spread
            .factors
            .iter()
            .any(|factor| factor.label == "Debito/PIL (137%)"
                && factor.formatted.ends_with(" pb")
                && factor.tone == KpiTone::Negative));
        assert!(breakdowns
            .debt_spread
            .factors
            .iter()
            .any(|factor| factor.label == "Scudo alleanze, leggi & trattati"
                && factor.tone == KpiTone::Positive));
        assert_eq!(breakdowns.energy.factors[0].label, "Centrali operative");
        assert_eq!(
            breakdowns.energy.factors[0].formatted,
            format!("+{:.1} GW", breakdowns.energy.factors[0].delta)
        );
        assert!(breakdowns
            .energy
            .factors
            .iter()
            .any(|factor| factor.label == "Domanda rete (picco invernale +4%)"));
        assert!(breakdowns
            .approval
            .factors
            .iter()
            .any(|factor| factor.label == "Prezzi stabili (2.1%)"
                && factor.formatted == "+1.2 pt"
                && factor.tone == KpiTone::Positive));
        for factors in [
            &breakdowns.gdp.factors,
            &breakdowns.debt_spread.factors,
            &breakdowns.approval.factors,
        ] {
            assert!(factors.len() <= 6);
            for pair in factors.windows(2) {
                assert!(pair[0].delta.abs() >= pair[1].delta.abs());
            }
            assert!(factors.iter().all(|factor| factor.delta.is_finite()
                && !factor.label.is_empty()
                && !factor.formatted.is_empty()));
        }
        assert!(breakdowns.energy.factors.len() <= 6);
        assert!(breakdowns.treasury.factors.len() <= 5);
        assert_eq!(
            make_factor("Positivo", 1.0, "+1".into(), false).tone,
            KpiTone::Positive
        );
        assert_eq!(
            make_factor("Negativo", -1.0, "-1".into(), false).tone,
            KpiTone::Negative
        );
        assert_eq!(
            make_factor("Neutro", 0.0, "0".into(), true).tone,
            KpiTone::Neutral
        );
        assert_eq!(
            make_factor("Invertito su", 1.0, "+1".into(), true).tone,
            KpiTone::Negative
        );
        assert_eq!(
            make_factor("Invertito giu", -1.0, "-1".into(), true).tone,
            KpiTone::Positive
        );
        assert_eq!(
            make_factor("Arrotonda", 0.1234, "+0.12".into(), false).delta,
            0.12
        );

        // LAFFER_PEAKS / laffer_rate public contract (updated for #42 bell-shaped curve:
        // deviates intentionally from legacy web linear drag where 50% still yielded 44.5%).
        assert_eq!(LAFFER_PEAKS.income, 40.0);
        assert_eq!(LAFFER_PEAKS.corporate, 32.0);
        assert_eq!(LAFFER_PEAKS.vat, 24.0);
        assert_eq!(LAFFER_PEAKS.tariffs, 22.0);
        assert_eq!(LAFFER_PEAKS.wealth, 8.0);
        assert_eq!(LAFFER_PEAKS.for_key("incomeTax"), Some(40.0));
        assert_eq!(LAFFER_PEAKS.for_key("energyExcise"), None);
        assert_eq!(laffer_rate(40.0, 40.0), 40.0);
        assert!(laffer_rate(50.0, 40.0) < 40.0);
        assert_eq!(laffer_rate(50.0, 40.0), 35.71);

        // Over-Laffer and treasury overdraft factors use the web labels/thresholds.
        let mut stressed = italy.clone();
        stressed.income_tax = 45.0;
        stressed.corporate_tax = 35.0;
        stressed.vat_tax = 25.0;
        stressed.treasury_b = -5.0;
        let stressed_breakdown =
            compute_nation_breakdowns(&stressed, nations, &wars, &diplomacy, 0);
        assert_eq!(stressed_breakdown.treasury.factors.len(), 5);
        assert!(stressed_breakdown
            .treasury
            .factors
            .iter()
            .any(|factor| factor.label == "3 aliquote oltre soglia Laffer"
                && factor.delta == -3.0
                && factor.formatted == "Evasione ↑"
                && factor.tone == KpiTone::Negative));
        assert!(stressed_breakdown
            .treasury
            .factors
            .iter()
            .any(
                |factor| factor.label == "Scoperto di cassa (emissione titoli)"
                    && factor.delta == -5.0
                    && factor.tone == KpiTone::Negative
            ));
        assert!(stressed_breakdown
            .debt_spread
            .factors
            .iter()
            .any(|factor| factor.label == "Scoperto di cassa"));
        assert!(stressed_breakdown
            .gdp
            .factors
            .iter()
            .any(|factor| factor.label == "Riforme e leggi attive"
                || factor.label == "Pressione fiscale su imprese/redditi"
                || factor.label == "Fisco favorevole a imprese/redditi"));

        // Energy grid shocks/sabotage add the web factors in construction order.
        let mut shocked = italy.clone();
        shocked.grid_shock = true;
        shocked.intel_grid_sabotage_days = 1;
        let shocked_energy = compute_nation_breakdowns(&shocked, nations, &wars, &diplomacy, 0);
        let energy_labels: Vec<&str> = shocked_energy
            .energy
            .factors
            .iter()
            .map(|factor| factor.label.as_str())
            .collect();
        assert!(energy_labels.contains(&"Sabotaggio rete attivo"));
        assert!(energy_labels.contains(&"Tempesta solare (rinnovabili)"));
        let sabotage = energy_labels
            .iter()
            .position(|label| *label == "Sabotaggio rete attivo")
            .expect("sabotage");
        let storm = energy_labels
            .iter()
            .position(|label| *label == "Tempesta solare (rinnovabili)")
            .expect("storm");
        assert!(sabotage < storm);
        assert!(shocked_energy.energy.factors.len() <= 6);
    }
}

#[cfg(test)]
mod b3_soak_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    #[test]
    fn world_after_120_days_keeps_history_and_causal_log_for_player() {
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState::default();
        for _ in 0..120 {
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
                &mut || 0.99,
            );
        }
        let italy = nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert!(italy.history.len() >= 9, "history {}", italy.history.len());
        assert!(!italy.causal_log.is_empty());
        assert!(italy.causal_log.len() <= 6);
        assert!(italy.gdp_b.is_finite());
        assert!(italy.spread_bps.is_finite());
        assert!(italy.debt_to_gdp_pct.is_finite());
    }
}

#[cfg(test)]
mod issue32_economy_tests {
    use super::*;

    fn player_nations() -> Vec<NationEconomy> {
        world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect()
    }

    #[test]
    fn every_tax_slider_has_revenue_and_expected_effects() {
        let italy = economy_for("380").expect("Italy");
        for field in TAX_FIELDS {
            let current = tax_rate_of(&italy, field).expect("rate");
            let revenue = estimated_tax_revenue_b(&italy, field).expect("revenue");
            assert!(revenue > 0.0 && revenue.is_finite(), "{field}: {revenue}");
            let flat = preview_tax_change(&italy, field, current).expect("preview");
            assert_eq!(flat.revenue_b, revenue, "{field}");
            assert_eq!(flat.balance_delta_b, 0.0, "{field}");
            assert_eq!(flat.approval_delta_pt, 0.0, "{field}");
            assert_eq!(flat.inflation_delta_pt, 0.0, "{field}");

            let raised = preview_tax_change(&italy, field, current + 1.0).expect("raised");
            assert!(raised.revenue_b.is_finite(), "{field}");
            assert!(raised.balance_delta_b > 0.0, "{field} balance");
            assert!(raised.approval_delta_pt.is_finite(), "{field}");
            assert!(raised.inflation_delta_pt.is_finite(), "{field}");
        }
        let income_up = preview_tax_change(&italy, "income", italy.income_tax + 1.0).unwrap();
        assert!(income_up.approval_delta_pt < 0.0);
        let vat_up = preview_tax_change(&italy, "vat", italy.vat_tax + 1.0).unwrap();
        assert!(vat_up.inflation_delta_pt > 0.0);
        assert!(vat_up.approval_delta_pt < 0.0);
        let wealth_up = preview_tax_change(&italy, "wealth", italy.wealth_tax + 1.0).unwrap();
        assert!(wealth_up.approval_delta_pt > 0.0);
        let clamped = preview_tax_change(&italy, "income", 999.0).unwrap();
        let at_max = preview_tax_change(&italy, "income", 55.0).unwrap();
        assert_eq!(clamped, at_max);
    }

    #[test]
    fn maneuver_draft_preview_confirm_and_cancel() {
        let mut nations = player_nations();
        let italy_before = nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy")
            .clone();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        let mut draft = TaxManeuverDraft::default();
        assert!(draft.is_empty());
        let income_target = italy_before.income_tax() + 2.0;
        let vat_target = italy_before.vat_tax() + 1.0;
        draft.set("income", income_target);
        draft.set("vat", vat_target);
        let changes = draft.changes(&italy_before);
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].field, "income");
        assert_eq!(changes[0].to, round2(income_target));
        assert_eq!(changes[1].field, "vat");
        assert!(changes[0].preview.balance_delta_b > 0.0);
        assert!(changes[0].preview.approval_delta_pt < 0.0);
        assert!(changes[1].preview.inflation_delta_pt > 0.0);

        // Cancel: clearing the draft drops every pending change, rates untouched.
        let mut cancelled = draft.clone();
        cancelled.clear();
        assert!(cancelled.is_empty());
        assert!(cancelled.changes(&italy_before).is_empty());
        assert_eq!(
            nations
                .iter()
                .find(|nation| nation.iso_num == "380")
                .unwrap()
                .income_tax(),
            italy_before.income_tax()
        );

        // Opposition cannot confirm the maneuver.
        let blocked = confirm_tax_maneuver(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            &draft,
            false,
        )
        .expect_err("opposition blocked");
        assert!(blocked.contains("Governo"));

        // Confirm as Government: no CP, tax rates, approval, balance and news.
        let outcome = confirm_tax_maneuver(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            &draft,
            true,
        )
        .expect("maneuver confirmed");
        assert_eq!(outcome.changes.len(), 2);
        assert!(outcome.balance_delta_b > 0.0);
        assert!(outcome.approval_delta_pt < 0.0);
        assert!(outcome.inflation_delta_pt > 0.0);
        assert!(outcome.message.contains("Manovra"));
        assert_eq!(outcome.news.title, "Manovra economica varata dal Governo");
        let italy_after = nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy_after.income_tax, round2(income_target));
        assert_eq!(italy_after.vat_tax, round2(vat_target));
        assert_eq!(
            italy_after.approval_pct,
            round2(italy_before.approval_pct + outcome.approval_delta_pt)
        );
        assert_ne!(
            italy_after.monthly_balance_b,
            italy_before.monthly_balance_b
        );
    }

    /// What the dock promises is what the confirmation does, shock included.
    #[test]
    fn maneuver_forecast_matches_what_confirmation_applies() {
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let mut opening = player_nations();
        // Settle the derived figures first, so only the maneuver moves them.
        refresh_nation(&mut opening, "380", &market, &wars, &diplomacy, 0);
        let drafts: [&[(&str, f64)]; 9] = [
            &[("income", 2.0)],
            &[("corporate", -3.0)],
            &[("vat", 1.0), ("income", -1.0)],
            &[("excise", 3.0)],
            &[("tariffs", 2.0)],
            &[("wealth", 1.0)],
            &[("healthcare", 1.0), ("defense", -0.5)],
            &[("income", 20.0)],
            &[("pensions", -5.0), ("healthcare", -3.0)],
        ];
        for steps in drafts {
            let mut nations = opening.clone();
            let index = nations.iter().position(|n| n.iso_num == "380").unwrap();
            let before = nations[index].clone();
            let mut draft = TaxManeuverDraft::default();
            for (field, step) in steps {
                let current = tax_rate_of(&before, field)
                    .or_else(|| budget_rate_of(&before, field))
                    .unwrap();
                draft.set(field, current + step);
            }
            let forecast = forecast_maneuver(&before, &draft.changes(&before));
            let outcome = confirm_tax_maneuver(
                "380",
                &mut nations,
                &market,
                &wars,
                &diplomacy,
                0,
                &draft,
                true,
            )
            .expect("confirmed");
            let after = &nations[index];
            let near = |label: &str, real: f64, expected: f64, tolerance: f64| {
                assert!(
                    (real - expected).abs() <= tolerance,
                    "{steps:?} {label}: real {real}, forecast {expected}"
                );
            };
            assert_eq!(outcome.balance_delta_b, forecast.balance_delta_b);
            assert_eq!(outcome.inflation_delta_pt, forecast.inflation_delta_pt);
            near(
                "approval",
                after.approval_pct - before.approval_pct,
                forecast.approval_delta_pt,
                0.02,
            );
            near(
                "unrest",
                after.unrest_pct - before.unrest_pct,
                forecast.unrest_delta_pt,
                0.02,
            );
            near(
                "stability",
                after.stability_pct - before.stability_pct,
                forecast.stability_delta_pt,
                0.02,
            );
            near(
                "balance",
                after.monthly_balance_b - before.monthly_balance_b,
                forecast.balance_delta_b,
                if forecast.is_shock() { 0.2 } else { 0.02 },
            );
        }
    }

    /// Issue #189: a large rise weighs for months, however it is split.
    #[test]
    fn large_tax_rises_last_for_months_and_cannot_be_split() {
        let world = player_nations();
        let raise = |steps: &[f64]| {
            let mut nations = world.clone();
            for step in steps {
                let index = nations.iter().position(|n| n.iso_num == "380").unwrap();
                let mut draft = TaxManeuverDraft::default();
                draft.set("income", nations[index].income_tax + step);
                confirm_tax_maneuver(
                    "380",
                    &mut nations,
                    &GlobalMarket::default(),
                    &ActiveWars::default(),
                    &DiplomacyState::default(),
                    0,
                    &draft,
                    true,
                )
                .expect("maneuver");
            }
            nations.into_iter().find(|n| n.iso_num == "380").unwrap()
        };
        assert_eq!(raise(&[3.0]).tax_shock_growth(), 0.0);
        let whole = raise(&[12.0]);
        let split = raise(&[3.0, 3.0, 3.0, 3.0]);
        assert!(whole.tax_shock_growth() < -0.4 && whole.tax_shock_approval() < -4.0);
        assert!((whole.tax_shock_growth() - split.tax_shock_growth()).abs() < 1e-9);
        assert_eq!(raise(&[12.0, -12.0]).tax_shock_growth(), 0.0);
        let breakdowns = compute_nation_breakdowns(
            &whole,
            std::slice::from_ref(&whole),
            &ActiveWars::default(),
            &DiplomacyState::default(),
            0,
        );
        for breakdown in [&breakdowns.gdp, &breakdowns.approval] {
            assert!(breakdown
                .factors
                .iter()
                .any(|factor| factor.label == "Stangata fiscale recente"));
        }
        let mut hikes = whole.recent_tax_hikes;
        for month in 0..4 {
            assert!(tax_shock_growth(&hikes) < 0.0, "month {month}");
            hikes = absorb_tax_hikes(hikes);
        }

        // Saves written before the two fields still load.
        let mut value = serde_json::to_value(&whole).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .remove("recent_tax_hikes")
            .expect("recent_tax_hikes");
        let old: NationEconomy = serde_json::from_value(value).unwrap();
        assert_eq!(old.tax_shock_growth(), 0.0);
    }

    #[test]
    fn maneuver_requires_changes_but_no_capital() {
        let mut nations = vec![economy_for("380").expect("Italy")];
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let empty = TaxManeuverDraft::default();
        assert!(confirm_tax_maneuver(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            &empty,
            true
        )
        .is_err());

        let before_income = nations[0].income_tax;
        let mut draft = TaxManeuverDraft::default();
        draft.set("income", before_income + 1.0);
        confirm_tax_maneuver(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            &draft,
            true,
        )
        .expect("no CP needed");
        assert_eq!(nations[0].income_tax, round2(before_income + 1.0));
    }
}

#[cfg(test)]
mod issue_42_laffer_tests {
    use super::*;

    fn run_italy_months(months: u32, income_hike_delta: f64) -> NationEconomy {
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState::default();
        if income_hike_delta.abs() > 1e-9 {
            nudge_player_tax(
                "380",
                &mut nations,
                &market,
                &wars,
                &diplomacy,
                0,
                "income",
                income_hike_delta,
                true,
            )
            .expect("tax hike");
        }
        // Deterministic roll 0.05 lets high strike_risk actually trigger strikes.
        for _ in 0..(months * 30) {
            events.pending = None;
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
                &mut || 0.05,
            );
        }
        nations
            .into_iter()
            .find(|n| n.iso_num == "380")
            .expect("Italy")
    }

    #[test]
    fn bell_shaped_laffer_curve_declines_past_all_five_peaks() {
        let cases = [
            ("income", LAFFER_PEAKS.income, 55.0),
            ("corporate", LAFFER_PEAKS.corporate, 45.0),
            ("vat", LAFFER_PEAKS.vat, 30.0),
            ("tariffs", LAFFER_PEAKS.tariffs, 40.0),
            ("wealth", LAFFER_PEAKS.wealth, 15.0),
        ];
        for (name, peak, slider_max) in cases {
            assert_eq!(laffer_rate(peak, peak), peak, "{name} at peak");
            assert!(
                laffer_rate(peak - 2.0, peak) < laffer_rate(peak, peak),
                "{name} rises up to peak"
            );
            assert!(
                laffer_rate(slider_max, peak) < laffer_rate(peak, peak),
                "{name} max ({slider_max}) must yield less than peak ({peak}), got {}",
                laffer_rate(slider_max, peak)
            );
        }
        // Specifically for Italy: 55% IRPEF yields strictly less effective rate than 40% (and even 36%)!
        assert!(laffer_rate(55.0, 40.0) < 36.0);
    }

    #[test]
    fn extreme_irpef_55_has_immediate_backlash_and_six_month_recession_and_unrest() {
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let before = nations.iter().find(|n| n.iso_num == "380").unwrap().clone();
        let opp_before: f64 = before
            .parties
            .iter()
            .filter(|p| !p.in_coalition)
            .map(|p| p.support_pct)
            .sum();

        // Immediate backlash when slamming IRPEF from 36% -> 55%
        nudge_player_tax(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "income",
            19.0,
            true,
        )
        .expect("hike to 55%");
        let immediate = nations.iter().find(|n| n.iso_num == "380").unwrap();
        let opp_immediate: f64 = immediate
            .parties
            .iter()
            .filter(|p| !p.in_coalition)
            .map(|p| p.support_pct)
            .sum();
        assert_eq!(immediate.income_tax(), 55.0);
        assert!(
            immediate.monthly_revenue_b < before.monthly_revenue_b,
            "55% IRPEF must lose revenue vs 36% due to bell-shaped Laffer curve"
        );
        assert!(immediate.approval_pct < before.approval_pct - 4.0);
        assert!(immediate.unrest_pct > before.unrest_pct + 5.0);
        assert!(immediate.stability_pct < before.stability_pct - 2.0);
        assert!(opp_immediate > opp_before + 1.0);

        // 6-month comparative simulation: baseline 36% vs extreme 55%
        let base_6m = run_italy_months(6, 0.0);
        let extreme_6m = run_italy_months(6, 19.0);

        assert!(
            extreme_6m.gdp_growth_pct < 0.0,
            "55% IRPEF should push Italy into recession, got {}%",
            extreme_6m.gdp_growth_pct
        );
        assert!(extreme_6m.gdp_growth_pct < base_6m.gdp_growth_pct - 2.0);
        assert!(extreme_6m.unemployment_pct > base_6m.unemployment_pct + 1.5);
        assert!(extreme_6m.debt_to_gdp_pct > base_6m.debt_to_gdp_pct + 1.0);
        assert!(extreme_6m.approval_pct < base_6m.approval_pct - 10.0);
        assert!(extreme_6m.unrest_pct > base_6m.unrest_pct + 15.0);
        assert!(
            !extreme_6m.strikes.is_empty()
                || extreme_6m
                    .social_groups
                    .iter()
                    .any(|g| g.strike_risk > 65.0),
            "55% IRPEF should trigger strikes or critical strike risk"
        );

        let opp_base: f64 = base_6m
            .parties
            .iter()
            .filter(|p| !p.in_coalition)
            .map(|p| p.support_pct)
            .sum();
        let opp_extreme: f64 = extreme_6m
            .parties
            .iter()
            .filter(|p| !p.in_coalition)
            .map(|p| p.support_pct)
            .sum();
        assert!(
            opp_extreme > opp_base + 5.0,
            "opposition polls should surge under 55% IRPEF: base {opp_base} vs extreme {opp_extreme}"
        );

        // Retirees, Youth and Business must also suffer visibly compared to baseline
        for gid in [
            SocialGroupId::Retirees,
            SocialGroupId::Youth,
            SocialGroupId::Business,
        ] {
            let b_app = base_6m
                .social_groups
                .iter()
                .find(|g| g.id == gid)
                .unwrap()
                .approval;
            let e_app = extreme_6m
                .social_groups
                .iter()
                .find(|g| g.id == gid)
                .unwrap()
                .approval;
            assert!(
                e_app < b_app - 6.0,
                "{gid:?} approval should drop significantly: base {b_app} vs extreme {e_app}"
            );
        }
    }

    #[test]
    fn sanctions_on_a_minor_state_leave_the_retaliation_queue_at_month_end() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        intel.add_sanction("380", "040");
        intel.set_sanction_instruments(
            "380",
            "380",
            "040",
            &[crate::intel::SanctionInstrument::Trade],
        );
        assert!(!intel.pending_retaliation_targets().is_empty());
        run_major_ai(
            "380",
            &mut nations,
            &GlobalMarket::default(),
            &mut ActiveWars::default(),
            &mut DiplomacyState::default(),
            &mut intel,
            30,
            0,
            &mut || 0.5,
            &Default::default(),
        );
        assert!(intel.pending_retaliation_targets().is_empty());
        assert!(intel.sanctions_against("380", "040"));
    }

    #[test]
    fn issue_6_major_ai_retaliates_to_player_sanctions_and_emits_news() {
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState::default();

        // Italy imposes Trade + Energy sanctions on China ("156", no Day-0 sanctions).
        intel.add_sanction("380", "156");
        intel.set_sanction_instruments(
            "380",
            "380",
            "156",
            &[
                crate::intel::SanctionInstrument::Trade,
                crate::intel::SanctionInstrument::Energy,
            ],
        );
        let rel_before = intel.relation("156", "380");

        let mut all_news = Vec::new();
        for _ in 0..30 {
            all_news.extend(advance_world(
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
                &mut || 0.5,
            ));
        }

        // China must have retaliated with reciprocal Trade + Energy sanctions and a warning news.
        assert!(intel.sanctions_against("156", "380"));
        assert_eq!(
            intel.instruments_from("156", "380"),
            vec![
                crate::intel::SanctionInstrument::Trade,
                crate::intel::SanctionInstrument::Energy
            ]
        );
        assert!(intel.relation("156", "380") < rel_before);
        assert!(all_news.iter().any(|d| {
            d.category == "diplomacy"
                && d.severity == "warning"
                && d.nation_iso == "156"
                && d.title.contains("controsanzioni")
        }));
    }

    #[test]
    fn issue_10_selectable_research_advances_only_active_program_and_switches() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        // Opposition cannot switch active research.
        assert!(set_player_active_research("380", &mut nations, 1, false).is_err());

        // Select program 1 ("Semiconduttori & AI") and advance one month.
        set_player_active_research("380", &mut nations, 1, true).expect("select program 1");
        let italy = nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
        assert_eq!(italy.active_research, 1);
        italy.advance_research(0.0, false);
        assert_eq!(italy.research[0], 0.0);
        assert!(italy.research[1] > 0.0);
        assert_eq!(italy.research[2], 0.0);

        // Complete program 1 and verify auto-switch to first incomplete program (0).
        italy.research[1] = 118.0;
        italy.advance_research(0.0, false);
        assert!(italy.research_done[1]);
        assert_eq!(italy.research[1], RESEARCH_THRESHOLDS[1]);
        assert_eq!(italy.active_research, 0);

        // Cannot re-select a completed program.
        assert!(set_player_active_research("380", &mut nations, 1, true).is_err());
    }

    #[test]
    fn unified_maneuver_handles_spend_cuts_over_laffer_shock_and_baseload_penalty() {
        // 1. Slashing healthcare/pensions via maneuver drops social_groups approval,
        //    raises unrest, and persists after recomputing weighted approval.
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();
        let before = nations.iter().find(|n| n.iso_num == "380").unwrap().clone();
        let mut draft = TaxManeuverDraft::default();
        draft.set("healthcare", 2.0);
        draft.set("pensions", 3.0);
        confirm_tax_maneuver(
            "380",
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            5,
            &draft,
            true,
        )
        .expect("austerity maneuver");
        let after = nations.iter().find(|n| n.iso_num == "380").unwrap();
        assert!(after.unrest_pct > before.unrest_pct + 5.0);
        assert!(after.stability_pct < before.stability_pct - 2.0);
        assert!(after.approval_pct < before.approval_pct - 5.0);
        assert_eq!(after.approval_pct, weighted_approval(&after.social_groups));

        // 2. Pushing IRPEF to 55% via maneuver triggers immediate #42 shock too.
        let mut nations2: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let before2 = nations2
            .iter()
            .find(|n| n.iso_num == "380")
            .unwrap()
            .clone();
        let mut draft2 = TaxManeuverDraft::default();
        draft2.set("income", 55.0);
        let out2 = confirm_tax_maneuver(
            "380",
            &mut nations2,
            &market,
            &wars,
            &diplomacy,
            5,
            &draft2,
            true,
        )
        .expect("55% irpef maneuver");
        let after2 = nations2.iter().find(|n| n.iso_num == "380").unwrap();
        assert_eq!(out2.news.severity, "warning");
        assert!(after2.unrest_pct > before2.unrest_pct + 8.0);
        assert!(after2.approval_pct < before2.approval_pct - 6.0);

        // 3. Baseload / intermittency penalty kicks in above 60% (72% with storage tech).
        assert_eq!(intermittent_grid_penalty(0.45, false), (1.0, 0.0));
        let (derate_no_store, sur_no_store) = intermittent_grid_penalty(0.85, false);
        assert!(derate_no_store < 0.90 && sur_no_store > 10.0);
        let (derate_store, sur_store) = intermittent_grid_penalty(0.85, true);
        assert!(derate_store > derate_no_store && sur_store < sur_no_store);
    }

    #[test]
    fn issue38_energy_coverage_depends_on_real_partner_health() {
        let mut nations_healthy: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = DiplomacyState::default();

        let grid_ok = grid_snapshot(&nations_healthy);
        let italy_ok_idx = nations_healthy
            .iter()
            .position(|n| n.iso_num == "380")
            .expect("italy");
        let mods_ok = treaty_mods("380", &grid_ok, &wars, &diplomacy);
        nations_healthy[italy_ok_idx].recalculate(&market, 1, 0, mods_ok);
        let (rel_ok, distressed_ok) = compute_partner_energy_reliability(
            &nations_healthy[italy_ok_idx],
            &nations_healthy,
            &wars,
        );
        assert_eq!(rel_ok, 1.0);
        assert_eq!(distressed_ok, 0);

        let mut nations_crisis = nations_healthy.clone();
        let partner_isos = nations_crisis[italy_ok_idx].energy_partner_isos.clone();
        for p_iso in &partner_isos {
            if let Some(partner) = nations_crisis.iter_mut().find(|n| &n.iso_num == p_iso) {
                partner.war_count = 1.0;
                partner.sanction_energy = 3.0;
                partner.stability_pct = 20.0;
            }
        }
        let grid_bad = grid_snapshot(&nations_crisis);
        let mods_bad = treaty_mods("380", &grid_bad, &wars, &diplomacy);
        nations_crisis[italy_ok_idx].recalculate(&market, 1, 0, mods_bad);
        let (rel_bad, distressed_bad) = compute_partner_energy_reliability(
            &nations_crisis[italy_ok_idx],
            &nations_crisis,
            &wars,
        );
        assert!(
            rel_bad < 0.35,
            "distressed partners must drop reliability ({rel_bad})"
        );
        assert_eq!(distressed_bad as usize, partner_isos.len());
        assert!(
            nations_crisis[italy_ok_idx].oil_shortage_pct()
                > nations_healthy[italy_ok_idx].oil_shortage_pct(),
            "distressed energy partners must worsen oil/gas shortage"
        );
        assert!(
            nations_crisis[italy_ok_idx].electricity_price_idx
                > nations_healthy[italy_ok_idx].electricity_price_idx,
            "distressed energy partners must raise electricity prices"
        );
    }

    #[test]
    fn issue88_ai_declares_war_on_hostile_crisis_with_causal_news() {
        let snapshot = opening_snapshot("380", true);
        let mut nations = snapshot.nations;
        let market = GlobalMarket::default();
        let mut wars = ActiveWars::default();
        let mut diplomacy = DiplomacyState::default();
        let mut intel = IntelState::default();

        // Create an explicit hostile regional crisis between two non-allied majors (e.g. Iran 364 & Israel 376)
        intel.set_relation_pair("364", "376", -75.0);
        intel.add_sanction("364", "376");
        if let Some(iran) = nations.iter_mut().find(|n| n.iso_num == "364") {
            iran.stability_pct = 65.0;
            iran.military_strength = 72.0;
            iran.war_exhaustion = 0.0;
            iran.treasury_b = 20.0;
        }
        // Low rolls start the dispute, a high one means nobody gives in.
        let luck = std::cell::Cell::new(0.05);
        let mut roll = || luck.get();
        let mut month = |wars: &mut ActiveWars, intel: &mut IntelState, day| {
            run_major_ai(
                "380",
                &mut nations,
                &market,
                wars,
                &mut diplomacy,
                intel,
                day,
                4,
                &mut roll,
                &Default::default(),
            )
        };
        let news = month(&mut wars, &mut intel, 120);
        assert_eq!(wars.fronts.len(), 1, "a crisis is announced first");
        assert!(news.iter().any(|d| d.title.starts_with("Crisi grave")));
        // The grounds vanish: no war.
        let (mut calm_wars, mut calm_intel) = (wars.clone(), intel.clone());
        let crisis = wars.crisis.clone().expect("announced crisis");
        calm_intel.set_relation_pair(&crisis.attacker, &crisis.defender, 20.0);
        let calm = month(&mut calm_wars, &mut calm_intel, 150);
        assert_eq!(calm_wars.fronts.len(), 1);
        assert!(calm.iter().any(|d| d.title.starts_with("Rientra")));
        let news = month(&mut wars, &mut intel, 150);
        assert!(news
            .iter()
            .any(|d| d.title.contains("presenta una richiesta")));
        let news = month(&mut wars, &mut intel, 180);
        assert!(news.iter().any(|d| d.title.starts_with("Ultimatum")));
        assert_eq!(wars.fronts.len(), 1, "no war before the ultimatum ends");
        luck.set(0.95);
        let news = month(&mut wars, &mut intel, 210);
        assert_eq!(wars.fronts.len(), 2);
        assert!(
            news.iter()
                .any(|d| d.category == "war" && d.title.contains("dichiara guerra")),
            "AI war declaration must emit causal war news, got {news:?}"
        );
    }

    #[test]
    fn issue88_five_year_multi_seed_world_is_neither_static_nor_total_war() {
        for &init_seed in &[0x1111_0088u64, 0x2222_0088u64, 0x3333_0088u64] {
            let snapshot = opening_snapshot("380", true);
            let mut nations = snapshot.nations;
            let mut clock = GameClock::default();
            let mut market = GlobalMarket::default();
            let mut climate = ClimateState::default();
            let mut wars = ActiveWars::default();
            let mut intel = IntelState::default();
            let mut diplomacy = DiplomacyState::default();
            let mut campaign = crate::campaign::CampaignState::default();
            let mut events = crate::events::EventState::default();

            let mut seed = init_seed;
            let mut roll = || {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                ((seed >> 11) as f64) / ((1u64 << 53) as f64)
            };

            let mut new_ai_wars = 0usize;
            for _ in 0..1800 {
                let drafts = advance_world(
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
                new_ai_wars += drafts
                    .iter()
                    .filter(|d| d.category == "war" && d.title.contains("dichiara guerra"))
                    .count();
            }
            assert!(
                (1..=10).contains(&new_ai_wars),
                "seed {init_seed:#x}: expected 1..=10 new AI wars over 5 years, got {new_ai_wars}"
            );
        }
    }

    /// Issue #139: same world and same dice, only the player's posture differs.
    #[test]
    fn deterrence_lowers_the_chance_that_an_ai_attacks_the_player() {
        let wars_on_player = |posture, trust| {
            (1..=300u64)
                .filter(|&seed| {
                    let mut nations = opening_snapshot("158", true).nations;
                    let mut wars = ActiveWars::default();
                    let mut diplomacy = DiplomacyState::default();
                    let mut intel = IntelState::default();
                    nations
                        .iter_mut()
                        .find(|n| n.iso_num == "158")
                        .expect("player")
                        .defense_posture = posture;
                    let leaders = crate::nexus::LeaderMemories::from([(
                        "156".to_string(),
                        crate::nexus::LeaderMemory {
                            trust,
                            ..Default::default()
                        },
                    )]);
                    let mut rng = crate::rng::SimRng::from_state(
                        seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
                    );
                    for month in 0..6 {
                        intel.set_relation_pair("156", "158", -60.0);
                        run_ai_geopolitics_step(
                            "158",
                            &mut nations,
                            &mut wars,
                            &mut diplomacy,
                            &mut intel,
                            &["156".to_string()],
                            150 + month * 30,
                            &mut || rng.roll(),
                            &leaders,
                        );
                    }
                    wars.at_war("156", "158")
                })
                .count()
        };
        let deterrence = wars_on_player(DefensePosture::Deterrence, 0.0);
        let readiness = wars_on_player(DefensePosture::Readiness, 0.0);
        assert!(deterrence > 0);
        assert!(
            readiness > deterrence + 15,
            "wars in 300 games: deterrence {deterrence}, readiness {readiness}"
        );
        // Same dice again: what the leader thinks of us counts too (#145).
        let trusted = wars_on_player(DefensePosture::Deterrence, 80.0);
        let distrusted = wars_on_player(DefensePosture::Deterrence, -80.0);
        assert!(
            distrusted > deterrence + 15 && deterrence > trusted + 15,
            "wars in 300 games: {distrusted} / {deterrence} / {trusted}"
        );
    }

    #[test]
    fn ai_attacks_respect_pacts_between_the_two_nations() {
        use crate::diplomacy::Treaty;
        let crisis_with = |pact: Option<TreatyKind>| {
            let mut nations = opening_snapshot("380", true).nations;
            let mut wars = ActiveWars::default();
            let mut diplomacy = DiplomacyState::default();
            let mut intel = IntelState::default();
            intel.set_relation_pair("156", "158", -90.0);
            if let Some(kind) = pact {
                diplomacy.treaties.push(Treaty {
                    kind,
                    a: "158".into(),
                    b: "156".into(),
                    level: 1,
                    expires_day: 900,
                    active: true,
                });
            }
            // First roll: no alliance shift. Second roll: the crisis breaks out.
            let mut rolls = [0.99, 0.0].into_iter();
            run_ai_geopolitics_step(
                "380",
                &mut nations,
                &mut wars,
                &mut diplomacy,
                &mut intel,
                &["156".to_string()],
                150,
                &mut || rolls.next().unwrap_or(0.0),
                &Default::default(),
            );
            wars.crisis.is_some()
        };
        assert!(crisis_with(None));
        assert!(!crisis_with(Some(TreatyKind::NonAggression)));
        assert!(!crisis_with(Some(TreatyKind::DefensePact)));
    }
}
