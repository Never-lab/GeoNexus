use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    countries::Nation,
    diplomacy::{self, DiplomacyState, TreatyKind},
    game::GameClock,
    intel::{self, IntelState},
    war::{
        advance_wars, recover_forces, ActiveWars, CampaignDirective, Forces, OccupationKind,
        ReinforcementPriority, WarPhase,
    },
};

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GlobalMarket>()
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
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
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
    pub(crate) political_capital: f64,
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
    budget_research: f64,
    pub(crate) budget_security: f64,
    budget_pct: f64,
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
    sanctioned_by: f64,
    sanction_trade: f64,
    sanction_finance: f64,
    sanction_energy: f64,
    pub(crate) war_count: f64,
    /// Legacy opening snapshot of the ally defense bonus. Kept only so old
    /// saves keep deserializing; war logic now recomputes the bonus from live
    /// alliances and bilateral relations.
    #[serde(default)]
    #[allow(dead_code)]
    pub(crate) ally_defense_bonus: f64,
    drought_severity: f64,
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
    pub(crate) cab_political_capital: f64,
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
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct ActiveStrike {
    group: SocialGroupId,
    days_left: u32,
    intensity: f64,
}

#[derive(Resource, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GlobalMarket {
    pub prices: [f64; 8],
    pub oil_shock: f64,
}

impl Default for GlobalMarket {
    fn default() -> Self {
        Self {
            prices: [106.0, 108.0, 104.0, 103.0, 100.0, 105.0, 100.0, 112.0],
            oil_shock: 8.0,
        }
    }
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
struct ResourceBalance {
    production: f64,
    demand: f64,
    net_export: f64,
    shortage_pct: f64,
    local_price_idx: f64,
}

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
    disposable_income_idx: f64,
    strike_risk: f64,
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

#[allow(clippy::too_many_arguments)]
pub fn advance_world(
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
    clock.advance_day();
    let day = clock.day;
    let month = clock.month_index();
    if nations.iter().any(|nation| nation.bloc.is_none()) {
        crate::blocs::review(nations, intel, wars);
    }
    let shocked = events.solar_storm_days > 0;
    for nation in nations.iter_mut() {
        nation.grid_shock = shocked;
    }
    for nation in nations.iter_mut() {
        nation.sanction_trade = nation.sanctioned_by;
        nation.sanction_finance = nation.sanctioned_by;
        nation.sanction_energy = nation.sanctioned_by;
    }
    let mut war_news = advance_wars(wars, nations, intel, day);
    let war_count = wars.fronts.len() as f64;
    market.oil_shock = round2(clamp(
        market.oil_shock * 0.996 + war_count * 0.004,
        0.0,
        5.0,
    ));
    advance_climate(climate, nations);
    let daily_grid = grid_snapshot(nations);
    for nation in nations.iter_mut() {
        let (crop_yield, drought) = crop_conditions(nation, climate, month);
        nation.crop_yield = crop_yield;
        nation.drought_severity = drought;
        let detailed = nation.is_major || nation.iso_num == player_iso();
        nation.advance_plants(day, detailed);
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
            let mods = treaty_mods(&nation.iso_num, &daily_grid, wars, diplomacy);
            nation.recalculate(market, day, month, mods);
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
    let mutated = intel::advance_day(intel, nations, wars, day);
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
    if clock.is_month_end() {
        let month_grid = grid_snapshot(nations);
        let mut cabinet_news = Vec::new();
        for nation in nations.iter_mut() {
            let mods = treaty_mods(&nation.iso_num, &month_grid, wars, diplomacy);
            let detailed = nation.is_major || nation.iso_num == player_iso();
            nation.settle_month(market, day, month, mods, detailed, rng);
            cabinet_news.extend(crate::cabinet::settle_month(
                nation,
                day,
                nation.iso_num == player_iso(),
                campaign.player_government,
            ));
            nation.advance_research(mods.research, nation.intel_cyber_sabotage_days > 0);
        }
        war_news.extend(cabinet_news);
        update_market(market, nations, war_count);
        crate::blocs::review(nations, intel, wars);
        run_major_ai(nations, market, wars, diplomacy, intel, day, month, rng);
        diplomacy::settle_month(
            diplomacy,
            intel,
            wars,
            nations,
            day,
            campaign.player_government,
        );
        intel::settle_month(intel, nations, day);
        intel::run_ai(intel, nations, wars, day);
        if let Some(player) = nations
            .iter_mut()
            .find(|nation| nation.iso_num == player_iso())
        {
            crate::campaign::settle_month(campaign, player, day);
        }
        crate::politics::run_due_elections(nations, &world().nation_order, day, false, campaign);
        crate::events::maybe_trigger(events, nations, campaign, day, rng);
    } else {
        crate::politics::run_due_elections(nations, &world().nation_order, day, true, campaign);
    }
    war_news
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
                * if self.research_done[0] { 0.97 } else { 1.0 })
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

        let base_scale = (self.gdp_b.max(1.0).sqrt() * 4.5).max(10.0);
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
            let coverage = clamp(
                0.92 + self.trade_partners * 0.02 + self.energy_partners * 0.045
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
            supply_raw += output;
        }
        if self.intel_grid_sabotage_days > 0 {
            supply_raw *= 0.84;
        }
        let strike_energy = 1.0 - (strike * 0.1).min(0.15);
        let supply =
            round2((supply_raw * strike_energy * war_energy + treaty.energy_bonus_gw).max(0.0));
        let ratio = round2(if demand > 0.0 { supply / demand } else { 1.2 });
        let deficit = ((demand - supply) / demand.max(0.1)).max(0.0);
        let surplus = ((supply - demand) / demand.max(0.1)).max(0.0);
        let raw_price = 100.0
            + if deficit > 0.0 {
                deficit * 280.0
            } else {
                -(surplus * 24.0).min(18.0)
            }
            + (self.energy_excise - 15.0) * 0.42
            + fossil_share * ((oil_price - 100.0) * 0.35);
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

        let compliance = 0.88 + (self.stability_pct / 100.0) * 0.16;
        let revenue = round2(
            (monthly_gdp
                * tax_share_values(self)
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
        let war_expense = self.war_count * monthly_gdp * 0.035;
        let expense = round2(
            monthly_gdp * ((self.budget_pct + 8.95) / 100.0) + self.plant_maint_b + war_expense,
        );
        let primary_deficit = if monthly_gdp > 0.0 {
            ((expense - revenue) / monthly_gdp) * 100.0
        } else {
            0.0
        };
        let overdraft = if self.treasury_b < 0.0 {
            (-self.treasury_b * 1.25).min(180.0)
        } else {
            0.0
        };
        let mut spread = 34.0
            + (self.debt_to_gdp_pct - 55.0).max(0.0) * 1.18
            + (self.debt_to_gdp_pct - 120.0).max(0.0) * 1.28
            + (primary_deficit - 0.5).max(0.0) * 14.0
            + overdraft
            + (68.0 - self.stability_pct).max(0.0) * 1.65
            + (self.unrest_pct - 25.0).max(0.0) * 1.2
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
        if treaty.spread_reduction_bps > 0.0 {
            spread -= treaty.spread_reduction_bps;
        }
        self.spread_bps = round2(clamp(spread, 15.0, 1200.0));
        let debt_stock = self.gdp_b * (self.debt_to_gdp_pct / 100.0);
        let yield_rate = clamp(
            (2.5 + self.inflation_pct * 0.25 + self.spread_bps / 100.0) / 100.0,
            0.014,
            0.16,
        );
        let interest = round2((debt_stock * yield_rate * 0.88) / 12.0);
        self.monthly_balance_b = round2(revenue - expense - interest);
    }

    fn settle_month(
        &mut self,
        market: &GlobalMarket,
        day: u32,
        month: u8,
        treaty: TreatyMods,
        detailed: bool,
        rng: &mut impl FnMut() -> f64,
    ) {
        self.recalculate(market, day, month, treaty);
        let strike = self.strike_intensity();
        let deficit = (1.0 - self.energy_reserve_ratio).max(0.0);
        let gdp_per_capita_k = self.gdp_b / self.population_m.max(0.2);
        let convergence_base = 0.72 + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5);
        let energy_growth_impact = if deficit > 0.0 {
            -(deficit * 14.5 + ((self.electricity_price_idx - 110.0).max(0.0) / 100.0) * 1.2)
        } else if self.energy_reserve_ratio >= 1.07 {
            0.18
        } else {
            -(self.electricity_price_idx - 108.0).max(0.0) * 0.011
        };
        let avg_shortage = (self.resources[MANUFACTURING].shortage_pct
            + self.resources[TECH].shortage_pct
            + self.resources[MINERALS].shortage_pct
            + self.resources[SERVICES].shortage_pct)
            / 4.0;
        let supply_chain_drag = -avg_shortage * 0.055;
        let fiscal_stimulus = (24.0 - self.corporate_tax) * 0.045
            + (30.0 - self.income_tax) * 0.025
            + (self.budget_infrastructure - 3.0) * 0.14
            + (self.budget_education - 4.5) * 0.09
            + (self.budget_research - 1.8) * 0.18
            + if self.research_done[2] { 0.12 } else { 0.0 }
            + ((self.infrastructure_quality - 55.0) + (self.education_quality - 55.0)) * 0.0065;
        let debt_overhang_drag = -((self.debt_to_gdp_pct - 95.0).max(0.0)) * 0.0085;
        let spread_drag = -((self.spread_bps - 115.0).max(0.0)) * 0.005;
        let geo_mod = (self.trade_partners * 0.045).min(0.42)
            - self.sanction_trade * 0.55
            - self.war_count * 1.65
            - strike * 1.45;
        let target_growth = clamp(
            convergence_base
                + energy_growth_impact
                + supply_chain_drag
                + fiscal_stimulus
                + debt_overhang_drag
                + spread_drag
                + geo_mod
                + self.cab_growth
                + treaty.gdp_growth
                + self.law_effects().gdp_growth,
            -9.5,
            11.0,
        );
        let balance = self.monthly_balance_b;
        let next_growth = round2(self.gdp_growth_pct * 0.55 + target_growth * 0.45);
        let prev_gdp = self.gdp_b;
        let next_gdp = round2((prev_gdp * (1.0 + next_growth / 1200.0)).max(0.5));
        let monthly_gdp = (next_gdp / 12.0).max(0.1);
        let fiscal_deficit = ((-balance / monthly_gdp) * 100.0).max(0.0);
        let target_inflation = clamp(
            2.0 + (self.electricity_price_idx - 100.0).max(0.0) * 0.038
                + (self.resources[AGRICULTURE].local_price_idx - 100.0).max(0.0) * 0.022
                + (self.resources[OIL].local_price_idx - 100.0).max(0.0) * 0.018
                + (self.vat_tax - 18.0) * 0.07
                + (self.energy_excise - 15.0) * 0.03
                + self.tariffs * 0.05
                + (next_growth - 2.8).max(0.0) * 0.25
                + (fiscal_deficit - 4.0).max(0.0) * 0.12
                + self.war_count * 1.4
                + self.sanction_finance * 0.6
                + self.law_effects().inflation,
            -1.0,
            35.0,
        );
        let next_inflation = round2(self.inflation_pct * 0.62 + target_inflation * 0.38);
        let raw_treasury = self.treasury_b + balance;
        let next_treasury = round2(clamp(raw_treasury, -250.0, 2500.0));
        let prev_debt_b = prev_gdp * (self.debt_to_gdp_pct / 100.0);
        let mut debt_delta_b = 0.0;
        if balance < 0.0 && raw_treasury < 0.0 {
            debt_delta_b = (-balance).min(-raw_treasury);
        } else if balance > 0.0 && self.treasury_b < 0.0 {
            debt_delta_b = -balance.min(-self.treasury_b);
        }
        let next_debt_b = (prev_debt_b + debt_delta_b).max(0.0);
        let nominal_gdp_b = next_gdp * (1.0 + (-0.02_f64).max(next_inflation / 1200.0));
        let next_debt = round2(clamp(
            (next_debt_b / nominal_gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
        let delta_unemp = -(next_growth - 1.35) * 0.14
            + deficit * 2.2
            + (self.resources[MANUFACTURING].shortage_pct / 100.0) * 0.85
            + (self.corporate_tax - 24.0) * 0.015
            - (self.education_quality - 55.0) * 0.004
            + self.law_effects().unemployment * 0.12;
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
        let pol_gain = 4.0
            + (self.stability_pct / 100.0) * 2.5
            + if self.has_law("electoral_stability") {
                1.5
            } else {
                0.0
            }
            + self.cab_political_capital;
        self.political_capital = round2(clamp(self.political_capital + pol_gain, 0.0, 100.0));

        let mut renew_gw = 0.0;
        let mut coal_plants = 0.0;
        let mut total_gw = 0.0;
        for plant in &self.plants {
            if plant.build_days_left > 0 {
                continue;
            }
            total_gw += plant.capacity_gw;
            if matches!(
                plant.kind,
                PlantKind::Solar | PlantKind::Wind | PlantKind::Hydro
            ) {
                renew_gw += plant.capacity_gw;
            }
            if plant.kind == PlantKind::Coal {
                coal_plants += 1.0;
            }
        }
        let renewable_share = if total_gw > 0.0 {
            renew_gw / total_gw
        } else {
            0.3
        };
        let mut triggered = None;
        let base_disposable = clamp(
            100.0 + (next_growth - 1.2) * 1.4
                - (next_inflation - 2.2).max(0.0) * 2.2
                - (self.electricity_price_idx - 102.0).max(0.0) * 0.16
                - (self.income_tax - 28.0) * 0.35
                - (self.vat_tax - 19.0) * 0.45
                - (next_unemployment - 6.5).max(0.0) * 0.8
                + (self.budget_welfare - 12.0) * 0.4,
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
        for group in &mut self.social_groups {
            let mut disposable = base_disposable;
            let mut target;
            match group.id {
                SocialGroupId::Workers => {
                    disposable -= (next_unemployment - 6.0).max(0.0) * 0.6;
                    target = 51.0
                        - (next_unemployment - 6.0).max(0.0) * 2.4
                        - (next_inflation - 2.3).max(0.0) * 2.6
                        - (self.electricity_price_idx - 103.0).max(0.0) * 0.24
                        + (self.budget_welfare - 12.0) * 0.95
                        - (self.vat_tax - 19.0) * 0.8
                        - (self.income_tax - 28.0) * 0.45
                        - stagnation;
                }
                SocialGroupId::MiddleClass => {
                    target = 51.0
                        - (self.income_tax - 28.0) * 0.9
                        - (self.vat_tax - 19.0) * 1.0
                        - (next_inflation - 2.3).max(0.0) * 2.5
                        - (self.electricity_price_idx - 103.0).max(0.0) * 0.22
                        + (self.healthcare_quality - 60.0) * 0.25
                        + next_growth * 2.1
                        - fiscal_anxiety * 0.7
                        - stagnation;
                }
                SocialGroupId::Business => {
                    disposable += (24.0 - self.corporate_tax) * 0.4;
                    target = 53.0 + (24.0 - self.corporate_tax) * 1.25
                        - self.wealth_tax * 1.4
                        - (self.spread_bps - 125.0).max(0.0) * 0.09
                        - deficit * 95.0
                        + next_growth * 3.4
                        - fiscal_anxiety * 0.9
                        - strike * 14.0;
                }
                SocialGroupId::Retirees => {
                    disposable += (self.budget_welfare - 12.0) * 0.6;
                    target = 51.0
                        + (self.budget_welfare - 12.0) * 1.45
                        + (self.healthcare_quality - 60.0) * 0.42
                        - (next_inflation - 2.3).max(0.0) * 2.8
                        - (self.electricity_price_idx - 103.0).max(0.0) * 0.18;
                }
                SocialGroupId::Youth => {
                    target = 50.0 - (next_unemployment - 6.0).max(0.0) * 2.3
                        + (self.education_quality - 60.0) * 0.36
                        + (self.budget_research - 1.8) * 2.6
                        + (renewable_share - 0.35) * 14.0
                        + next_growth * 2.0
                        - stagnation;
                }
                SocialGroupId::Farmers => {
                    target = 50.0 - (self.energy_excise - 15.0) * 0.85
                        + clamp(self.tariffs - 5.0, -5.0, 14.0) * 0.65
                        - (next_inflation - 2.6).max(0.0) * 1.7
                        - self.resources[AGRICULTURE].shortage_pct * 0.35;
                }
                SocialGroupId::Greens => {
                    target =
                        49.0 + (self.budget_research - 1.8) * 3.8 + (renewable_share - 0.35) * 32.0
                            - coal_plants * 4.5
                            - (self.co2_emissions_mt / self.gdp_b.max(20.0) - 0.18).max(0.0) * 45.0;
                }
            }
            target = clamp(
                target - self.war_count * 5.0 + self.cab_approval * 0.45,
                5.0,
                96.0,
            );
            group.approval = round2(clamp(group.approval * 0.82 + target * 0.18, 5.0, 98.0));
            group.disposable_income_idx = round2(clamp(
                group.disposable_income_idx * 0.75 + disposable * 0.25,
                50.0,
                135.0,
            ));
            group.strike_risk = round2(clamp(
                (52.0 - group.approval) * 1.45
                    + (96.0 - group.disposable_income_idx).max(0.0) * 1.15
                    + (self.electricity_price_idx - 122.0).max(0.0) * 0.32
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
                    });
                }
            }
        }
        if let Some(strike) = triggered {
            self.strikes.push(strike);
        }
        let next_approval = weighted_approval(&self.social_groups);
        let target_unrest = clamp(
            (54.0 - next_approval) * 1.15
                + (next_inflation - 3.5).max(0.0) * 2.5
                + (next_unemployment - 8.0).max(0.0) * 1.8
                + deficit * 95.0
                + self.strikes.len() as f64 * 10.0
                - self.budget_security * 2.8
                - self.budget_welfare * 0.65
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
        self.recalculate(market, day, month, treaty);
    }
}

type FreshGlobeNation = (Added<Nation>, With<crate::countries::GlobeSurface>);

fn attach_world_economies(
    mut commands: Commands,
    nations: Query<(Entity, &Nation), FreshGlobeNation>,
) {
    for (entity, nation) in &nations {
        if let Some(economy) = economy_for(&nation.iso_num) {
            commands.entity(entity).insert(economy);
        }
    }
}

fn economy_from_seed(seed: &WorldSeed) -> NationEconomy {
    let plants = seed.plants.clone();
    let plant_maint_b = plants
        .iter()
        .map(|plant| plant_maintenance(plant.kind, plant.capacity_gw))
        .sum();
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
        political_capital: seed.political_capital,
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
        trade_balance_b: 0.0,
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
        cab_political_capital: seed.cab_political_capital,
        resources: {
            let mut resources = [ResourceBalance::default(); 8];
            resources[OIL].shortage_pct = seed.oil_shortage_pct;
            resources
        },
        social_groups: seed.social_groups.clone(),
        plants,
        strikes: Vec::new(),
        total_seats: seed.total_seats,
        election_cycle_days: seed.election_cycle_days,
        next_election_day: seed.next_election_day,
        parties: seed.parties.clone(),
        politicians: seed.politicians.clone(),
        last_cabinet_action_day: std::collections::HashMap::new(),
        bloc: None,
    };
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

impl NationEconomy {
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

    pub(crate) fn plant_count(&self) -> u32 {
        self.plants.len() as u32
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

    pub(crate) fn add_emergency_gas(&mut self, capacity_gw: f64) {
        self.plants.push(PlantSeed {
            kind: PlantKind::Gas,
            capacity_gw,
            build_days_left: 0,
            maintenance_b: 0.14,
            co2_per_gw: 2.2,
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

    pub(crate) fn apply_default_bailout(&mut self) {
        self.treasury_b = 6.0;
        self.debt_to_gdp_pct = round2((self.debt_to_gdp_pct - 12.0).max(45.0));
        self.spread_bps = round2(self.spread_bps.min(210.0));
        self.stability_pct = round2(clamp(self.stability_pct - 10.0, 22.0, 95.0));
        self.unrest_pct = round2(clamp(self.unrest_pct + 12.0, 0.0, 95.0));
        self.political_capital = 15.0;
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
        self.political_capital = self.political_capital.min(20.0);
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
        self.sanction_trade = self.sanctioned_by;
        self.sanction_finance = self.sanctioned_by;
        self.sanction_energy = self.sanctioned_by;
    }

    pub(crate) fn remove_sanctioned_by(&mut self) {
        self.sanctioned_by = (self.sanctioned_by - 1.0).max(0.0);
        self.sanction_trade = self.sanctioned_by;
        self.sanction_finance = self.sanctioned_by;
        self.sanction_energy = self.sanctioned_by;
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

    pub(crate) fn shares_alliance(&self, other: &NationEconomy) -> bool {
        self.alliances
            .iter()
            .any(|alliance| other.alliances.iter().any(|item| item == alliance))
    }

    pub(crate) fn shift_groups(&mut self, deltas: &[(SocialGroupId, f64)]) {
        if self.social_groups.is_empty() {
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

    pub(crate) fn has_energy_surplus(&self) -> bool {
        self.endowment[OIL] >= 1.1
            || self.energy_reserve_ratio >= 1.12
            || self.resources[OIL].net_export > 0.0
            || self.resources[ENERGY].net_export > 0.0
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

    fn start_plant(
        &mut self,
        kind: PlantKind,
        market: &GlobalMarket,
        day: u32,
        month: u8,
        treaty: TreatyMods,
    ) {
        let (capacity_gw, cost_b, build_days) = plant_blueprint(kind);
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
        self.plants.push(PlantSeed {
            kind,
            capacity_gw,
            build_days_left: build_days,
            maintenance_b: plant_blueprint_maintenance(kind),
            co2_per_gw: 0.0,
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

    fn advance_research(&mut self, treaty_bonus: f64, cyber: bool) {
        const THRESHOLD: [f64; 3] = [100.0, 120.0, 90.0];
        let mult = if cyber { 0.5 } else { 1.0 };
        let points = self.budget_research.max(0.5) * 3.4 * mult;
        let treaty_bonus = treaty_bonus * mult;
        let previous = self.research;
        let was_done = self.research_done;
        for index in 0..3 {
            if was_done[index] {
                continue;
            }
            let next = previous[index] + points;
            if next >= THRESHOLD[index] {
                self.research[index] = THRESHOLD[index];
                self.research_done[index] = true;
            } else {
                self.research[index] = round1(next);
            }
        }
        if treaty_bonus <= 0.0 {
            return;
        }
        for index in 0..3 {
            if was_done[index] {
                continue;
            }
            let base_next = if self.research_done[index] {
                THRESHOLD[index]
            } else {
                self.research[index]
            };
            let next = round1(previous[index] + (base_next - previous[index]) + treaty_bonus);
            if next >= THRESHOLD[index] {
                self.research[index] = THRESHOLD[index];
                self.research_done[index] = true;
            } else {
                self.research[index] = next;
                self.research_done[index] = false;
            }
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
    market.oil_shock = round2(clamp(market.oil_shock * 0.92 + war_count * 0.08, 0.0, 5.0));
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
    laffer(nation.income_tax, 40.0) * 0.0042
        + laffer(nation.corporate_tax, 32.0) * 0.0028
        + laffer(nation.vat_tax, 24.0) * 0.0052
        + nation.energy_excise * 0.0012
        + laffer(nation.tariffs, 22.0) * 0.001
        + laffer(nation.wealth_tax, 8.0) * 0.0022
        + 0.068
}

fn weighted_approval(groups: &[SocialGroup]) -> f64 {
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

fn laffer(rate: f64, peak: f64) -> f64 {
    let excess = (rate - peak).max(0.0);
    rate * (1.0 - excess * 0.011).max(0.45)
}

#[derive(Debug, Deserialize)]
struct WorldFile {
    player: String,
    nation_order: Vec<String>,
    major_order: Vec<String>,
    wars: Vec<WarSeed>,
    nations: Vec<WorldSeed>,
}

#[derive(Clone, Copy, Debug, Default)]
struct TreatyMods {
    trade_bonus: f64,
    energy_bonus_gw: f64,
    spread_reduction_bps: f64,
    gdp_growth: f64,
    stability: f64,
    military: f64,
    research: f64,
}

struct GridPoint {
    demand: f64,
    supply: f64,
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
    political_capital: f64,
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
    oil_shortage_pct: f64,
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
    cab_political_capital: f64,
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

fn load_world() -> Result<WorldFile, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/world_2026.json");
    let text =
        std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let world: WorldFile = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    if world.nations.len() != 173 {
        return Err(format!("expected 173 nations, got {}", world.nations.len()));
    }
    Ok(world)
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PlantKind {
    Gas,
    Coal,
    Solar,
    Wind,
    Hydro,
    Nuclear,
}

impl PlantKind {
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
struct PlantSeed {
    kind: PlantKind,
    capacity_gw: f64,
    #[serde(default)]
    build_days_left: u32,
    #[serde(default)]
    maintenance_b: f64,
    #[serde(default)]
    co2_per_gw: f64,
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

#[allow(clippy::too_many_arguments)]
fn run_major_ai(
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    intel: &IntelState,
    day: u32,
    month: u8,
    rng: &mut impl FnMut() -> f64,
) {
    let player = player_iso().to_string();
    for iso in world().major_order.clone() {
        if iso == player {
            continue;
        }
        let Some(index) = nations.iter().position(|nation| nation.iso_num == iso) else {
            continue;
        };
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
            nations[index].start_plant(pick, market, day, month, mods);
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
    let majors = world().major_order.clone();
    if majors.len() >= 2 && rng() < 0.25 {
        let pick = ((rng() * majors.len() as f64).floor() as usize).min(majors.len() - 1);
        let iso_a = majors[pick].clone();
        let partner = majors.iter().find(|iso_b| {
            iso_b.as_str() != iso_a
                && nations.iter().any(|nation| {
                    nation.iso_num == iso_a
                        && !nation.partner_isos.iter().any(|have| have == *iso_b)
                })
                && !wars.at_war(&iso_a, iso_b)
                && !intel.sanctions_against(&iso_a, iso_b)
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
                },
            )
        })
        .collect()
}

fn treaty_mods(
    iso: &str,
    grid: &std::collections::BTreeMap<String, GridPoint>,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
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
    for treaty in &diplomacy.treaties {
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
    if active == 0 {
        return TreatyMods::default();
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

static PLAYER: Mutex<Option<String>> = Mutex::new(None);

pub fn player_iso() -> &'static str {
    let chosen = PLAYER
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    if let Some(iso) = chosen {
        if let Some(nation) = world().nations.iter().find(|nation| nation.iso_num == iso) {
            return nation.iso_num.as_str();
        }
    }
    world().player.as_str()
}

pub fn set_player_iso(iso: &str) -> bool {
    let Some(nation) = world().nations.iter().find(|nation| nation.iso_num == iso) else {
        return false;
    };
    *PLAYER.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(nation.iso_num.clone());
    true
}

pub fn reseat_player_party(nation: &mut NationEconomy, player: &str) {
    let chosen = if nation.iso_num == player {
        nation
            .parties
            .iter()
            .enumerate()
            .filter(|(_, party)| party.in_coalition)
            .max_by(|(_, left), (_, right)| left.support_pct.total_cmp(&right.support_pct))
            .or_else(|| {
                nation
                    .parties
                    .iter()
                    .enumerate()
                    .max_by(|(_, left), (_, right)| left.support_pct.total_cmp(&right.support_pct))
            })
            .map(|(index, _)| index)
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

pub fn decommission_player_plant(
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
    let player = player_iso();
    let Some(nation_index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if index >= nations[nation_index].plants.len() {
        return Err("Centrale assente".into());
    }
    let plant = nations[nation_index].plants[index];
    let refund = if plant.build_days_left > 0 {
        round2(plant_blueprint(plant.kind).1 * 0.4)
    } else {
        0.0
    };
    nations[nation_index].plants.remove(index);
    nations[nation_index].treasury_b = round2(nations[nation_index].treasury_b + refund);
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

pub fn build_player_plant(
    nations: &mut [NationEconomy],
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    day: u32,
    kind: &str,
    government: bool,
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
    let player = player_iso();
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if kind == PlantKind::Nuclear && player == "380" && !nations[index].has_law("nuclear_revival") {
        return Err("Serve prima la legge sul nucleare".into());
    }
    if nations[index].treasury_b <= -30.0 {
        return Err("Cassa oltre il limite di debito".into());
    }
    let month = crate::game::GameClock { day }.month_index();
    let grid = grid_snapshot(nations);
    let mods = treaty_mods(player, &grid, wars, diplomacy);
    nations[index].start_plant(kind, market, day, month, mods);
    Ok("Cantiere avviato".into())
}

#[allow(clippy::too_many_arguments)]
pub fn nudge_player_tax(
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
    let player = player_iso();
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    match field {
        "income" => nation.income_tax = round2(clamp(nation.income_tax + delta, 10.0, 55.0)),
        "corporate" => {
            nation.corporate_tax = round2(clamp(nation.corporate_tax + delta, 8.0, 45.0));
        }
        "vat" => nation.vat_tax = round2(clamp(nation.vat_tax + delta, 5.0, 30.0)),
        "excise" => nation.energy_excise = round2(clamp(nation.energy_excise + delta, 0.0, 45.0)),
        "tariffs" => nation.tariffs = round2(clamp(nation.tariffs + delta, 0.0, 40.0)),
        "wealth" => nation.wealth_tax = round2(clamp(nation.wealth_tax + delta, 0.0, 15.0)),
        _ => return Err("Imposta sconosciuta".into()),
    }
    refresh_nation(nations, player, market, wars, diplomacy, day);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn nudge_player_budget(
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
    let player = player_iso();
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
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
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
        assert_eq!(market.prices[OIL], 125.32);
        assert_eq!(market.oil_shock, 4.29);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2371.92);
        assert_eq!(italy.gdp_growth_pct, 0.97);
        assert_eq!(italy.inflation_pct, 3.23);
        assert_eq!(italy.unemployment_pct, 6.42);
        assert_eq!(italy.debt_to_gdp_pct, 136.52);
        assert_eq!(italy.spread_bps, 110.85);
        assert_eq!(italy.treasury_b, 10.99);
        assert_eq!(italy.monthly_balance_b, -8.22);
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
        assert_eq!(italy.research, [8.0, 8.0, 8.0]);
        assert_eq!(italy.research_done, [false, false, false]);
        assert_eq!(italy.gdp_b, 2371.92);
    }

    #[test]
    fn major_ai_matches_the_first_month_builds() {
        let (_, _, _, _, nations, _, _) = run_days(30);
        let taiwan = nation(&nations, "158");
        assert_eq!(taiwan.treasury_b, 4.42);
        assert_eq!(taiwan.building_plants(), 1);
        assert_eq!(taiwan.plants[taiwan.plants.len() - 1].build_days_left, 150);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.99);
        assert_eq!(ukraine.gdp_growth_pct, -0.06);
        assert_eq!(ukraine.treasury_b, -4.51);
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
        assert_eq!(italy.treasury_b, 2.26);
        assert_eq!(italy.research, [16.0, 16.0, 16.0]);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.76);
        assert_eq!(ukraine.building_plants(), 2);
        assert_eq!(ukraine.energy_reserve_ratio, 0.78);
        assert_eq!(ukraine.treasury_b, -12.12);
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
    fn intelligence_matches_the_first_two_month_closes() {
        let (_, _, _, _, nations, intel, _) = run_days(30);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.treasury_b, -4.51);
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
        assert_eq!(nation(&nations, "804").treasury_b, -12.12);

        let (_, _, _, _, nations, intel, _) = run_days(90);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2376.52);
        assert_eq!(italy.treasury_b, -7.07);
        assert_eq!(italy.research, [24.0, 24.0, 24.0]);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 195.41);
        assert_eq!(ukraine.treasury_b, -16.9);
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
        assert_eq!(
            started,
            vec![
                "158>156:12".to_string(),
                "203>643:12".to_string(),
                "208>643:12".to_string()
            ]
        );

        let (_, _, _, _, nations, _, _) = run_days(120);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2378.96);
        assert_eq!(italy.treasury_b, -17.04);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 194.98);
        assert_eq!(ukraine.treasury_b, -21.82);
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
        assert_eq!(iran.gdp_b, 424.19);
        assert_eq!(iran.gdp_growth_pct, -7.5);
        assert_eq!(iran.treasury_b, -13.03);
        assert_eq!(iran.strikes.len(), 1);
        assert_eq!(iran.strikes[0].group, SocialGroupId::Workers);
        assert_eq!(iran.strikes[0].days_left, 18);
        assert_eq!(iran.strikes[0].intensity, 0.58);
        assert_eq!(nation(&nations, "124").trade_partners, 9.0);
        assert_eq!(nation(&nations, "203").trade_partners, 7.0);

        let (_, _, _, _, nations, _, _) = run_days_with(91, 0.0);
        let iran = nation(&nations, "364");
        assert_eq!(iran.strikes[0].days_left, 17);
        assert_eq!(iran.electricity_price_idx, 107.67);
        assert_eq!(iran.energy_reserve_ratio, 1.03);

        let (_, _, _, _, nations, _, _) = run_days_with(120, 0.0);
        let iran = nation(&nations, "364");
        assert_eq!(iran.gdp_b, 421.22);
        assert_eq!(iran.gdp_growth_pct, -8.4);
        assert_eq!(iran.treasury_b, -22.89);
        assert_eq!(iran.unrest_pct, 63.9);
        assert_eq!(iran.strikes[0].intensity, 0.65);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 194.98);
        assert_eq!(ukraine.treasury_b, -21.82);
        assert_eq!(ukraine.energy_reserve_ratio, 0.74);
        assert_eq!(ukraine.strikes[0].intensity, 0.64);
        assert_eq!(nation(&nations, "250").trade_partners, 9.0);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2378.96);
        assert_eq!(italy.treasury_b, -17.04);
    }

    #[test]
    fn hungary_election_matches_the_typescript_cabinet() {
        let (_, _, _, _, nations, _, _) = run_days(120);
        let hungary = nation(&nations, "348");
        assert_eq!(hungary.gdp_b, 237.97);
        assert_eq!(hungary.treasury_b, -4.92);
        assert_eq!(hungary.stability_pct, 73.7);
        assert_eq!(hungary.unrest_pct, 0.0);
        assert_eq!(hungary.next_election_day, 1580);
        assert_eq!(hungary.cab_growth, 1.06);
        let seats: Vec<String> = hungary
            .parties
            .iter()
            .map(|party| format!("{}:{}:{}", party.id, party.seats, party.in_coalition))
            .collect();
        assert_eq!(
            seats,
            vec![
                "hu_dk:16:true".to_string(),
                "hu_tisza:66:true".to_string(),
                "hu_mom:7:true".to_string(),
                "hu_fid:98:false".to_string(),
                "hu_mh:12:true".to_string(),
            ]
        );

        let (_, _, _, _, nations, _, _) = run_days(150);
        let hungary = nation(&nations, "348");
        assert_eq!(hungary.gdp_b, 238.82);
        assert_eq!(hungary.treasury_b, -6.99);
        assert_eq!(hungary.gdp_growth_pct, 4.31);
        assert_eq!(hungary.cab_growth, 1.06);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2381.38);
        assert_eq!(italy.treasury_b, -27.59);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 194.91);
        assert_eq!(ukraine.gdp_growth_pct, -0.45);
        assert_eq!(ukraine.treasury_b, -26.37);
        assert_eq!(ukraine.spread_bps, 424.71);
    }

    #[test]
    fn later_elections_match_typescript_books() {
        let (_, _, _, _, nations, _, _) = run_days(240);
        let russia = nation(&nations, "643");
        assert_eq!(russia.gdp_b, 2077.94);
        assert_eq!(russia.treasury_b, -146.49);
        assert_eq!(russia.cab_growth, 0.83);

        let (_, _, _, _, nations, _, _) = run_days(270);
        let russia = nation(&nations, "643");
        assert_eq!(russia.gdp_b, 2061.58);
        assert_eq!(russia.treasury_b, -170.35);
        assert_eq!(russia.gdp_growth_pct, -9.45);
        assert_eq!(russia.unrest_pct, 53.81);
        assert_eq!(russia.approval_pct, 17.01);
        assert_eq!(russia.stability_pct, 19.62);
        assert_eq!(russia.next_election_day, 2095);
        assert_eq!(russia.cab_growth, 1.2);
        assert_eq!(russia.cab_revenue_mult, 1.09);
        assert_eq!(russia.cab_spread_bps, -41.0);
        assert_eq!(russia.cab_energy_build_speed, 0.45);
        let pm = russia
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("russia pm");
        assert_eq!(pm.id, "pol_643_opp_ru_kprf");
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2390.22);
        assert_eq!(italy.treasury_b, -73.57);
        let defense = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_defense")
            .expect("italy defense");
        assert_eq!(defense.loyalty, 96.0);

        let (_, _, _, _, nations, _, _) = run_days(300);
        let korea = nation(&nations, "408");
        assert_eq!(korea.gdp_b, 29.98);
        assert_eq!(korea.treasury_b, -1.42);
        assert_eq!(korea.next_election_day, 1760);
        assert_eq!(korea.cab_growth, 1.2);
        assert_eq!(korea.cab_revenue_mult, 1.06);
        assert_eq!(korea.cab_spread_bps, -26.4);
        let russia = nation(&nations, "643");
        assert_eq!(russia.gdp_b, 2045.31);
        assert_eq!(russia.treasury_b, -193.49);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2392.17);
        assert_eq!(italy.treasury_b, -85.76);

        let (_, _, _, _, nations, _, _) = run_days(330);
        let usa = nation(&nations, "840");
        assert_eq!(usa.gdp_b, 30087.06);
        assert_eq!(usa.treasury_b, -250.0);
        assert_eq!(usa.next_election_day, 1790);
        assert_eq!(usa.cab_growth, 0.87);
        assert_eq!(usa.cab_revenue_mult, 1.05);
        assert_eq!(usa.cab_spread_bps, -14.8);
        assert_eq!(usa.stability_pct, 70.1);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2393.98);
        assert_eq!(italy.treasury_b, -98.22);

        let (_, _, _, _, nations, _, _) = run_days(360);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2395.66);
        assert_eq!(italy.treasury_b, -110.98);
        assert_eq!(italy.gdp_growth_pct, 0.84);
        let ukraine = nation(&nations, "804");
        assert_eq!(ukraine.gdp_b, 197.59);
        assert_eq!(ukraine.treasury_b, -58.96);
        let russia = nation(&nations, "643");
        assert_eq!(russia.gdp_b, 2013.1);
        assert_eq!(russia.treasury_b, -240.93);
        let (_, _, _, _, nations, intel, diplomacy) = run_days(360);
        assert_eq!(diplomacy.active_count(), 12);
        let russia_director = nation(&nations, "643")
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::Intelligence))
            .expect("russia intel");
        assert_eq!(russia_director.id, "pol_643_elec_intelligence_2095_15");
        assert_eq!(russia_director.competence, 91.0);
        assert_eq!(intel.agency("643").expect("russia").intel_points(), 49.0);
        let usa = nation(&nations, "840");
        assert_eq!(usa.gdp_b, 30100.6);
        let hungary = nation(&nations, "348");
        assert_eq!(hungary.gdp_b, 244.96);
        assert_eq!(hungary.treasury_b, -22.07);
        assert_eq!(hungary.cab_growth, 1.06);

        let (_, _, _, _, nations, _, _) = run_days(420);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2398.8);
        assert_eq!(italy.treasury_b, -137.7);
        assert_eq!(italy.gdp_growth_pct, 0.75);
        assert_eq!(italy.approval_pct, 45.03);
    }

    fn run_campaign_days(
        days: u32,
        roll: f64,
    ) -> (Vec<NationEconomy>, crate::campaign::CampaignState) {
        let mut clock = GameClock::default();
        let mut market = GlobalMarket::default();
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
        assert_eq!(italy.gdp_b, 2400.16);
        assert_eq!(italy.treasury_b, -151.87);
        assert_eq!(italy.gdp_growth_pct, 0.68);
        assert_eq!(italy.approval_pct, 44.47);
        assert_eq!(party(italy, "it_fdi").support_pct, 31.28);
        assert!(campaign.active);
        assert_eq!(campaign.momentum, 0.0);

        let (nations, _) = run_campaign_days(480, 0.99);
        assert_eq!(party(nation(&nations, "380"), "it_fdi").support_pct, 31.81);

        let (nations, _) = run_campaign_days(600, 0.99);
        assert_eq!(party(nation(&nations, "380"), "it_fdi").support_pct, 33.93);
        assert_eq!(nation(&nations, "380").gdp_b, 2406.06);

        let (nations, campaign) = run_campaign_days(630, 0.99);
        let italy = nation(&nations, "380");
        assert_eq!(italy.gdp_b, 2407.08);
        assert_eq!(italy.treasury_b, -240.69);
        assert_eq!(italy.gdp_growth_pct, 0.51);
        assert_eq!(italy.approval_pct, 42.35);
        assert_eq!(italy.stability_pct, 66.06);
        assert_eq!(italy.unrest_pct, 0.0);
        assert_eq!(italy.next_election_day, 2455);
        assert_eq!(party(italy, "it_avs").seats, 33);
        assert!(party(italy, "it_avs").in_coalition);
        assert_eq!(party(italy, "it_m5s").seats, 58);
        assert_eq!(party(italy, "it_pd").seats, 96);
        assert_eq!(party(italy, "it_az").seats, 21);
        assert_eq!(party(italy, "it_fdi").seats, 129);
        assert!(!party(italy, "it_fdi").in_coalition);
        assert_eq!(party(italy, "it_fdi").support_pct, 32.28);
        assert_eq!(party(italy, "it_lega").seats, 29);
        assert_eq!(party(italy, "it_fi").seats, 34);
        let pm = italy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("italy pm");
        assert_eq!(pm.id, "pol_380_opp_pd");
        assert!(!campaign.player_government);
        assert!(campaign.active);
        assert_eq!(campaign.momentum, -2.0);
    }

    #[test]
    fn italy_plant_tax_and_budget_match_typescript() {
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        build_player_plant(&mut nations, &market, &wars, &diplomacy, 0, "solar", true).unwrap();
        let italy = nation(&nations, "380");
        assert_eq!(italy.treasury_b, 16.64);
        assert_eq!(italy.debt_to_gdp_pct, 137.0);
        assert_eq!(italy.approval_pct, 49.88);
        assert_eq!(italy.plant_count(), 7);
        assert_eq!(italy.building_plants(), 1);
        assert_eq!(italy.energy_reserve_ratio, 0.93);
        assert_eq!(italy.electricity_price_idx, 141.48);
        assert!(
            build_player_plant(&mut nations, &market, &wars, &diplomacy, 0, "nuclear", true,)
                .is_err()
        );
        decommission_player_plant(&mut nations, &market, &wars, &diplomacy, 0, 6, true).unwrap();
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
        assert!(!campaign.player_government);
        let italy = nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("italy");
        assert!(crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::NoConfidence,
        )
        .is_err());
        assert_eq!(italy.political_capital, 100.0);

        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::MediaCampaign,
        )
        .unwrap();
        assert_eq!(italy.approval_pct, 37.85);
        assert_eq!(italy.stability_pct, 61.56);
        assert_eq!(italy.political_capital, 88.0);
        assert_eq!(party(italy, "it_fdi").support_pct, 35.05);
        assert_eq!(party(italy, "it_pd").support_pct, 22.88);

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
        assert_eq!(italy.approval_pct, 32.68);
        assert_eq!(italy.stability_pct, 56.56);
        assert_eq!(italy.unrest_pct, 3.5);
        assert_eq!(italy.political_capital, 64.0);
        assert_eq!(party(italy, "it_fdi").support_pct, 44.62);

        crate::politics::perform_opposition(
            italy,
            &mut campaign,
            630,
            crate::politics::OppositionAction::NoConfidence,
        )
        .unwrap();
        assert!(campaign.player_government);
        assert_eq!(italy.political_capital, 55.0);
        assert_eq!(italy.stability_pct, 55.56);
        assert_eq!(italy.unrest_pct, 0.0);
        assert_eq!(italy.next_election_day, 2455);
        assert_eq!(party(italy, "it_fdi").seats, 190);
        assert_eq!(party(italy, "it_fdi").support_pct, 47.59);
        assert!(party(italy, "it_fdi").in_coalition);
        assert_eq!(party(italy, "it_lega").seats, 43);
        assert_eq!(party(italy, "it_pd").seats, 63);
        assert_eq!(campaign.career_xp, 765);
        assert_eq!(campaign.elections_won, 2);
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
            &mut intel,
            &nations,
            false,
            crate::intel::BudgetLevel::Expanded
        )
        .is_err());
        assert!(crate::intel::set_budget_level(
            &mut intel,
            &nations,
            true,
            crate::intel::BudgetLevel::Standard
        )
        .is_err());

        crate::intel::set_budget_level(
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
        crate::intel::set_posture(&mut intel, &nations, true, crate::intel::Posture::Lockdown)
            .unwrap();
        assert_eq!(crate::intel::defense_of(&intel, &nations, "380"), 95.0);
        let (nations_lock, intel_lock) = advance_intel(nations.clone(), intel, 30);
        assert_eq!(nation(&nations_lock, "380").treasury_b, 10.99);
        assert_eq!(
            intel_lock.agency("380").expect("Italy").intel_points(),
            44.0
        );

        let mut intel = IntelState::default();
        crate::intel::set_posture(&mut intel, &nations, true, crate::intel::Posture::Lockdown)
            .unwrap();
        crate::intel::set_budget_level(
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
        crate::intel::player_sweep(&mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 23.0);
        assert!(crate::intel::player_sweep(&mut intel, &mut nations, 0, true).is_err());
        assert_eq!(nation(&nations, "380").treasury_b, 18.84);

        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let mut intel = IntelState::default();
        assert_eq!(intel.agency("380").expect("Italy").agent_count(), 3);
        crate::intel::recruit_agent(&mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 20.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.44);
        assert_eq!(
            intel.agency("380").expect("Italy").newest_agent(),
            Some(("agent_380_0_4", 68.0, 78.0))
        );
        crate::intel::recruit_agent(&mut intel, &mut nations, 0, true).unwrap();
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 5.0);
        assert_eq!(nation(&nations, "380").treasury_b, 18.04);
        assert_eq!(
            intel.agency("380").expect("Italy").newest_agent(),
            Some(("agent_380_0_5", 79.0, 75.0))
        );
        assert!(crate::intel::recruit_agent(&mut intel, &mut nations, 0, true).is_err());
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
        assert_eq!(nation(&nations, "380").political_capital, 68.0);
        crate::intel::launch_player_op(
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
        assert_eq!(nation(&nations, "380").political_capital, 66.0);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 25.0);
        assert_eq!(intel.agency("380").expect("Italy").running_ops(), 1);
        assert!(crate::intel::launch_player_op(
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
        assert_eq!(nation(&nations, "380").political_capital, 66.0);
        assert_eq!(intel.agency("380").expect("Italy").intel_points(), 25.0);
        assert_eq!(intel.agency("380").expect("Italy").running_ops(), 0);
        assert_eq!(
            intel.agency("380").expect("Italy").network("124"),
            Some((22.0, 75.0, 18.0))
        );
        assert_eq!(intel.relation("380", "124"), 71.0);

        crate::intel::assign_agent(&mut intel, &nations, true, "124", "agent_380_0_1").unwrap();
        let mut pulled = intel.clone();
        crate::intel::exfiltrate_network(&mut pulled, &nations, true, "124").unwrap();
        assert_eq!(pulled.agency("380").expect("Italy").network("124"), None);
        assert_eq!(
            pulled
                .agency("380")
                .expect("Italy")
                .agent_skill("agent_380_0_1"),
            Some((false, 83.0, 0))
        );
        crate::intel::launch_player_op(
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
        assert_eq!(nation(&nations, "380").political_capital, 64.0);
        for _ in 0..15 {
            advance_world(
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
