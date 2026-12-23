use bevy::prelude::*;

use crate::countries::Nation;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, attach_featured_economies);
    }
}

/// Monthly macro slice for the featured nations in `world2026.ts`.
/// shortcut: wars, laws, strikes, and cabinet stay out of the fiscal tick, port them with politics
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NationEconomy {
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
    pub in_eu: bool,
    pub in_g7: bool,
    pub corporate_tax: f64,
    pub education_quality: f64,
    pub vat_tax: f64,
    pub energy_excise: f64,
    pub tariffs: f64,
    pub tax_share: f64,
    pub budget_pct: f64,
    pub plant_maint_b: f64,
    pub energy_reserve_ratio: f64,
    pub electricity_price_idx: f64,
    energy_deficit_pct: f64,
    lat: f64,
    infrastructure_quality: f64,
    base_gdp_b: f64,
    base_energy_demand_gw: f64,
    oil_gas_endowment: f64,
    trade_partners: f64,
    energy_partners: f64,
    sanction_energy: f64,
    war_count: f64,
    war_exhaustion: f64,
    plants: &'static [PlantSeed],
}

impl NationEconomy {
    pub fn settle_month(&mut self, year: u32, month: u8) {
        // Energy is refreshed before the books, same order as recalculateNationEconomy.
        self.refresh_energy(year, month);
        // Spread and balance are refreshed before growth, same order as recalculateNationEconomy.
        self.refresh_books();
        let gdp_per_capita_k = self.gdp_b / self.population_m.max(0.2);
        let convergence_base = 0.72 + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5);
        let debt_overhang_drag = -((self.debt_to_gdp_pct - 95.0).max(0.0)) * 0.0085;
        let spread_drag = -((self.spread_bps - 115.0).max(0.0)) * 0.005;
        // Growth and unemployment use the rounded reserve, same as settleNationMonthly.
        let reserve_deficit = (1.0 - self.energy_reserve_ratio).max(0.0);
        let energy_growth_impact = if reserve_deficit > 0.0 {
            -(reserve_deficit * 14.5
                + ((self.electricity_price_idx - 110.0).max(0.0) / 100.0) * 1.2)
        } else if self.energy_reserve_ratio >= 1.07 {
            0.18
        } else {
            -(self.electricity_price_idx - 108.0).max(0.0) * 0.011
        };
        // shortcut: supply-chain drag, fiscal stimulus, wars, laws, and cabinet stay out of growth
        let target_growth = clamp(
            convergence_base + energy_growth_impact + debt_overhang_drag + spread_drag,
            -9.5,
            11.0,
        );

        // Balance is taken from the books before GDP grows, same order as settleNationMonthly.
        let balance = self.monthly_balance_b;

        let next_growth = round2(self.gdp_growth_pct * 0.55 + target_growth * 0.45);
        let prev_gdp = self.gdp_b;
        let next_gdp = round2((prev_gdp * (1.0 + next_growth / 1200.0)).max(0.5));

        let monthly_gdp = (next_gdp / 12.0).max(0.1);
        let fiscal_deficit = ((-balance / monthly_gdp) * 100.0).max(0.0);
        // shortcut: oil, agriculture, wars, sanctions, and laws stay out of inflation
        let target_inflation = clamp(
            2.0 + (self.electricity_price_idx - 100.0).max(0.0) * 0.038
                + (self.vat_tax - 18.0) * 0.07
                + (self.energy_excise - 15.0) * 0.03
                + self.tariffs * 0.05
                + (next_growth - 2.8).max(0.0) * 0.25
                + (fiscal_deficit - 4.0).max(0.0) * 0.12,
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

        // shortcut: manufacturing shortage and laws stay out of unemployment
        let delta_unemp = -(next_growth - 1.35) * 0.14
            + reserve_deficit * 2.2
            + (self.corporate_tax - 24.0) * 0.015
            - (self.education_quality - 55.0) * 0.004;
        let next_unemployment = round2(clamp(self.unemployment_pct + delta_unemp, 1.8, 35.0));

        self.gdp_b = next_gdp;
        self.gdp_growth_pct = next_growth;
        self.inflation_pct = next_inflation;
        self.unemployment_pct = next_unemployment;
        self.treasury_b = next_treasury;
        self.debt_to_gdp_pct = next_debt;
        self.refresh_energy(year, month);
        self.refresh_books();
    }

    pub fn refresh_energy(&mut self, year: u32, month: u8) {
        let month_index = month.saturating_sub(1) as f64;
        let months = year.saturating_sub(2026) * 12 + u32::from(month.saturating_sub(1));
        let day = f64::from(months * 30);
        let hemi = if self.lat >= 0.0 { 1.0 } else { -1.0 };
        let abs_lat = self.lat.abs();
        let season_cos = (2.0 * std::f64::consts::PI * month_index / 12.0).cos();
        let winter_load = (season_cos * hemi).max(0.0) * 0.048;
        let summer_cooling = if abs_lat < 50.0 {
            (-season_cos * hemi).max(0.0) * 0.064
        } else {
            0.0
        };
        let season_wave = 1.0 + winter_load + summer_cooling - 0.008;
        let electrification = 1.0 + (day / 365.0 * 0.022).min(0.14);
        let gdp_scale = (self.gdp_b / self.base_gdp_b.max(0.2)).max(0.2).powf(0.78);
        let grid = clamp(
            1.0 + (58.0 - self.infrastructure_quality) * 0.001,
            0.94,
            1.06,
        );
        // shortcut: laws, cabinet, and grid storage stay out of demand
        let demand = round2(
            (self.base_energy_demand_gw * gdp_scale * grid * season_wave * electrification)
                .max(0.3),
        );

        let mut raw_gw = 0.0;
        let mut fossil_gw = 0.0;
        for plant in self.plants {
            raw_gw += plant.capacity_gw;
            if plant.kind.needs_fuel() {
                fossil_gw += plant.capacity_gw;
            }
        }
        let fossil_share = if raw_gw > 0.0 {
            fossil_gw / raw_gw
        } else {
            0.4
        };

        // Opening market stays at oil/gas 108 and shock 8. shortcut: daily market prices stay out
        let base_scale = (self.gdp_b.max(1.0).sqrt() * 4.5).max(10.0);
        let war_prod = if self.war_count > 0.0 {
            (self.war_count * 0.08 + self.war_exhaustion * 0.002).min(0.28)
        } else {
            0.0
        };
        let oil_demand = round2(base_scale * (0.95 + fossil_share * 0.55));
        let oil_prod =
            round2((base_scale * self.oil_gas_endowment * (1.0 - war_prod * 0.85)).max(0.1));
        let oil_net = round2(oil_prod - oil_demand);
        let mut oil_shortage = 0.0;
        if oil_net < 0.0 {
            let coverage = clamp(
                0.92 + self.trade_partners * 0.02 + self.energy_partners * 0.045
                    - self.sanction_energy * 0.17
                    - self.war_count * 0.16
                    - self.tariffs * 0.004
                    - (108.0 - 110.0_f64).max(0.0) * 0.0032
                    - 8.0 * 0.11,
                0.15,
                0.99,
            );
            oil_shortage = round2(clamp(
                ((-oil_net) * (1.0 - coverage) / oil_demand.max(0.1)) * 100.0,
                0.0,
                100.0,
            ));
        }
        let oil_price = round2(clamp(
            108.0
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
        let fuel_derate = 1.0 - ((oil_shortage / 100.0) * 0.5).min(0.25);
        // shortcut: strikes, drought, grid shock, sabotage, and treaties stay out of supply
        let war_energy = 1.0 - (self.war_count * 0.06 + self.war_exhaustion * 0.0008).min(0.16);
        let mut supply_raw = 0.0;
        for plant in self.plants {
            let mut output = plant.capacity_gw;
            if plant.kind.needs_fuel() {
                output *= fuel_derate;
            } else if plant.kind == PlantKind::Solar {
                output *= 1.0 - 0.06 * season_cos * hemi;
            } else if plant.kind == PlantKind::Wind {
                output *= 1.0 + 0.04 * season_cos * hemi;
            }
            supply_raw += output;
        }
        let supply = round2((supply_raw * war_energy).max(0.0));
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
        self.energy_reserve_ratio = ratio;
        self.energy_deficit_pct = deficit;
        self.electricity_price_idx = round2(clamp(raw_price, 65.0, 420.0));
    }

    fn refresh_books(&mut self) {
        let monthly_gdp = self.gdp_b / 12.0;
        let compliance = 0.88 + (self.stability_pct / 100.0) * 0.16;
        let revenue = round2((monthly_gdp * self.tax_share * compliance).max(0.01));
        let expense = round2(monthly_gdp * ((self.budget_pct + 8.95) / 100.0) + self.plant_maint_b);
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
        // shortcut: wars, sanctions, laws, and cabinet stay out of the spread
        let mut spread = 34.0
            + (self.debt_to_gdp_pct - 55.0).max(0.0) * 1.18
            + (self.debt_to_gdp_pct - 120.0).max(0.0) * 1.28
            + (primary_deficit - 0.5).max(0.0) * 14.0
            + overdraft
            + (68.0 - self.stability_pct).max(0.0) * 1.65
            + (self.unrest_pct - 25.0).max(0.0) * 1.2
            + self.energy_deficit_pct * 180.0
            - clamp(self.gdp_growth_pct, -2.0, 4.0) * 9.0;
        if self.in_eu {
            spread -= 22.0;
        }
        if self.in_g7 {
            spread -= 12.0;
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
}

pub fn featured_isos() -> impl Iterator<Item = &'static str> {
    FEATURED.iter().map(|seed| seed.iso_num)
}

pub fn economy_for(iso_num: &str) -> Option<NationEconomy> {
    FEATURED
        .iter()
        .find(|seed| seed.iso_num == iso_num)
        .and_then(|seed| energy_for(iso_num).map(|energy| (seed, energy)))
        .map(|(seed, energy)| {
            let tax_share = tax_share(seed);
            let mut economy = NationEconomy {
                population_m: seed.population_m,
                gdp_b: seed.gdp_b,
                gdp_growth_pct: seed.gdp_growth_pct,
                debt_to_gdp_pct: seed.debt_to_gdp_pct,
                spread_bps: seed.spread_bps,
                inflation_pct: seed.inflation_pct,
                unemployment_pct: seed.unemployment_pct,
                treasury_b: 0.0,
                monthly_balance_b: 0.0,
                stability_pct: seed.stability_pct,
                unrest_pct: seed.unrest_pct,
                in_eu: seed.in_eu,
                in_g7: seed.in_g7,
                corporate_tax: seed.corporate_tax,
                education_quality: seed.education_quality,
                vat_tax: seed.vat_tax,
                energy_excise: seed.energy_excise,
                tariffs: seed.tariffs,
                tax_share,
                budget_pct: seed.budget_pct,
                plant_maint_b: seed.plant_maint_b,
                energy_reserve_ratio: 1.0,
                electricity_price_idx: 100.0,
                energy_deficit_pct: 0.0,
                lat: energy.lat,
                infrastructure_quality: energy.infrastructure_quality,
                base_gdp_b: seed.gdp_b,
                base_energy_demand_gw: energy.base_energy_demand_gw,
                oil_gas_endowment: energy.oil_gas_endowment,
                trade_partners: energy.trade_partners,
                energy_partners: energy.energy_partners,
                sanction_energy: energy.sanction_energy,
                war_count: energy.war_count,
                war_exhaustion: energy.war_exhaustion,
                plants: energy.plants,
            };
            let liquidity = clamp(
                0.021 - (seed.debt_to_gdp_pct - 50.0).max(0.0) * 0.00015,
                0.007,
                0.021,
            );
            economy.treasury_b = round2((seed.gdp_b * liquidity).max(1.5));
            economy.monthly_balance_b = opening_balance(&economy);
            economy.refresh_energy(2026, 1);
            economy
        })
}

fn attach_featured_economies(
    mut commands: Commands,
    nations: Query<(Entity, &Nation), Added<Nation>>,
) {
    for (entity, nation) in &nations {
        if let Some(economy) = economy_for(&nation.iso_num) {
            commands.entity(entity).insert(economy);
        }
    }
}

struct FeaturedSeed {
    iso_num: &'static str,
    population_m: f64,
    gdp_b: f64,
    gdp_growth_pct: f64,
    debt_to_gdp_pct: f64,
    spread_bps: f64,
    inflation_pct: f64,
    unemployment_pct: f64,
    education_quality: f64,
    stability_pct: f64,
    unrest_pct: f64,
    in_eu: bool,
    in_g7: bool,
    income_tax: f64,
    corporate_tax: f64,
    vat_tax: f64,
    energy_excise: f64,
    tariffs: f64,
    wealth_tax: f64,
    budget_pct: f64,
    plant_maint_b: f64,
}

fn tax_share(seed: &FeaturedSeed) -> f64 {
    laffer(seed.income_tax, 40.0) * 0.0042
        + laffer(seed.corporate_tax, 32.0) * 0.0028
        + laffer(seed.vat_tax, 24.0) * 0.0052
        + seed.energy_excise * 0.0012
        + laffer(seed.tariffs, 22.0) * 0.001
        + laffer(seed.wealth_tax, 8.0) * 0.0022
        + 0.068
}

fn laffer(rate: f64, peak: f64) -> f64 {
    let excess = (rate - peak).max(0.0);
    rate * (1.0 - excess * 0.011).max(0.45)
}

fn opening_balance(economy: &NationEconomy) -> f64 {
    let revenue = round2(((economy.gdp_b * economy.tax_share) / 12.0) * 1.02);
    let expense = round2(
        (economy.gdp_b * ((economy.budget_pct + 8.95) / 100.0)) / 12.0 + economy.plant_maint_b,
    );
    let debt_stock = economy.gdp_b * (economy.debt_to_gdp_pct / 100.0);
    let annual_rate = clamp((2.5 + economy.spread_bps / 100.0) / 100.0, 0.014, 0.16) * 0.88;
    let interest = round2((debt_stock * annual_rate) / 12.0);
    round2(revenue - expense - interest)
}

// Opening figures copied from FEATURED_NATIONS in src/data/world2026.ts.
const FEATURED: &[FeaturedSeed] = &[
    FeaturedSeed {
        iso_num: "380",
        population_m: 58.9,
        gdp_b: 2370.0,
        gdp_growth_pct: 0.9,
        debt_to_gdp_pct: 137.0,
        spread_bps: 128.0,
        inflation_pct: 2.1,
        unemployment_pct: 6.4,
        education_quality: 74.0,
        stability_pct: 71.0,
        unrest_pct: 24.0,
        in_eu: true,
        in_g7: true,
        income_tax: 36.0,
        corporate_tax: 24.0,
        vat_tax: 22.0,
        energy_excise: 24.0,
        tariffs: 4.0,
        wealth_tax: 1.5,
        budget_pct: 35.5,
        plant_maint_b: 1.33,
    },
    FeaturedSeed {
        iso_num: "840",
        population_m: 339.5,
        gdp_b: 29800.0,
        gdp_growth_pct: 2.2,
        debt_to_gdp_pct: 124.5,
        spread_bps: 45.0,
        inflation_pct: 2.5,
        unemployment_pct: 4.1,
        education_quality: 83.0,
        stability_pct: 74.0,
        unrest_pct: 26.0,
        in_eu: false,
        in_g7: true,
        income_tax: 28.0,
        corporate_tax: 21.0,
        vat_tax: 8.0,
        energy_excise: 8.0,
        tariffs: 10.0,
        wealth_tax: 0.0,
        budget_pct: 33.1,
        plant_maint_b: 13.4,
    },
    FeaturedSeed {
        iso_num: "156",
        population_m: 1406.0,
        gdp_b: 19450.0,
        gdp_growth_pct: 4.4,
        debt_to_gdp_pct: 88.5,
        spread_bps: 92.0,
        inflation_pct: 1.3,
        unemployment_pct: 5.1,
        education_quality: 81.0,
        stability_pct: 79.0,
        unrest_pct: 17.0,
        in_eu: false,
        in_g7: false,
        income_tax: 22.0,
        corporate_tax: 25.0,
        vat_tax: 13.0,
        energy_excise: 12.0,
        tariffs: 11.0,
        wealth_tax: 1.0,
        budget_pct: 29.7,
        plant_maint_b: 26.3,
    },
    FeaturedSeed {
        iso_num: "276",
        population_m: 84.4,
        gdp_b: 4680.0,
        gdp_growth_pct: 0.8,
        debt_to_gdp_pct: 64.0,
        spread_bps: 0.0,
        inflation_pct: 2.2,
        unemployment_pct: 3.6,
        education_quality: 84.0,
        stability_pct: 76.0,
        unrest_pct: 21.0,
        in_eu: true,
        in_g7: true,
        income_tax: 39.0,
        corporate_tax: 29.0,
        vat_tax: 19.0,
        energy_excise: 26.0,
        tariffs: 4.0,
        wealth_tax: 1.0,
        budget_pct: 38.8,
        plant_maint_b: 1.81,
    },
    FeaturedSeed {
        iso_num: "250",
        population_m: 68.4,
        gdp_b: 3210.0,
        gdp_growth_pct: 1.2,
        debt_to_gdp_pct: 113.5,
        spread_bps: 74.0,
        inflation_pct: 2.0,
        unemployment_pct: 7.4,
        education_quality: 82.0,
        stability_pct: 68.0,
        unrest_pct: 31.0,
        in_eu: true,
        in_g7: true,
        income_tax: 38.0,
        corporate_tax: 25.0,
        vat_tax: 20.0,
        energy_excise: 22.0,
        tariffs: 4.0,
        wealth_tax: 2.5,
        budget_pct: 41.5,
        plant_maint_b: 1.29,
    },
    FeaturedSeed {
        iso_num: "826",
        population_m: 68.7,
        gdp_b: 3640.0,
        gdp_growth_pct: 1.4,
        debt_to_gdp_pct: 103.5,
        spread_bps: 88.0,
        inflation_pct: 2.6,
        unemployment_pct: 4.3,
        education_quality: 85.0,
        stability_pct: 75.0,
        unrest_pct: 22.0,
        in_eu: false,
        in_g7: true,
        income_tax: 33.0,
        corporate_tax: 25.0,
        vat_tax: 20.0,
        energy_excise: 18.0,
        tariffs: 5.0,
        wealth_tax: 1.0,
        budget_pct: 35.4,
        plant_maint_b: 1.21,
    },
    FeaturedSeed {
        iso_num: "643",
        population_m: 143.5,
        gdp_b: 2190.0,
        gdp_growth_pct: 1.4,
        debt_to_gdp_pct: 22.5,
        spread_bps: 420.0,
        inflation_pct: 7.8,
        unemployment_pct: 2.9,
        education_quality: 74.0,
        stability_pct: 68.0,
        unrest_pct: 26.0,
        in_eu: false,
        in_g7: false,
        income_tax: 18.0,
        corporate_tax: 25.0,
        vat_tax: 20.0,
        energy_excise: 18.0,
        tariffs: 15.0,
        wealth_tax: 1.0,
        budget_pct: 32.4,
        plant_maint_b: 5.45,
    },
    FeaturedSeed {
        iso_num: "804",
        population_m: 36.2,
        gdp_b: 196.0,
        gdp_growth_pct: 2.4,
        debt_to_gdp_pct: 96.0,
        spread_bps: 540.0,
        inflation_pct: 9.2,
        unemployment_pct: 14.5,
        education_quality: 74.0,
        stability_pct: 58.0,
        unrest_pct: 32.0,
        in_eu: false,
        in_g7: false,
        income_tax: 22.0,
        corporate_tax: 18.0,
        vat_tax: 20.0,
        energy_excise: 12.0,
        tariffs: 6.0,
        wealth_tax: 0.0,
        budget_pct: 37.1,
        plant_maint_b: 0.27,
    },
    FeaturedSeed {
        iso_num: "392",
        population_m: 123.2,
        gdp_b: 4320.0,
        gdp_growth_pct: 1.1,
        debt_to_gdp_pct: 248.0,
        spread_bps: 32.0,
        inflation_pct: 2.3,
        unemployment_pct: 2.5,
        education_quality: 90.0,
        stability_pct: 83.0,
        unrest_pct: 10.0,
        in_eu: false,
        in_g7: true,
        income_tax: 33.0,
        corporate_tax: 29.0,
        vat_tax: 10.0,
        energy_excise: 16.0,
        tariffs: 4.0,
        wealth_tax: 1.0,
        budget_pct: 38.6,
        plant_maint_b: 3.66,
    },
    FeaturedSeed {
        iso_num: "356",
        population_m: 1452.0,
        gdp_b: 4380.0,
        gdp_growth_pct: 6.5,
        debt_to_gdp_pct: 81.5,
        spread_bps: 175.0,
        inflation_pct: 4.8,
        unemployment_pct: 7.4,
        education_quality: 66.0,
        stability_pct: 74.0,
        unrest_pct: 23.0,
        in_eu: false,
        in_g7: false,
        income_tax: 22.0,
        corporate_tax: 25.0,
        vat_tax: 18.0,
        energy_excise: 18.0,
        tariffs: 14.0,
        wealth_tax: 0.5,
        budget_pct: 26.0,
        plant_maint_b: 6.32,
    },
    FeaturedSeed {
        iso_num: "076",
        population_m: 213.0,
        gdp_b: 2340.0,
        gdp_growth_pct: 2.3,
        debt_to_gdp_pct: 79.5,
        spread_bps: 215.0,
        inflation_pct: 4.4,
        unemployment_pct: 6.9,
        education_quality: 69.0,
        stability_pct: 70.0,
        unrest_pct: 25.0,
        in_eu: false,
        in_g7: false,
        income_tax: 25.0,
        corporate_tax: 32.0,
        vat_tax: 20.0,
        energy_excise: 15.0,
        tariffs: 11.0,
        wealth_tax: 0.5,
        budget_pct: 31.6,
        plant_maint_b: 1.97,
    },
    FeaturedSeed {
        iso_num: "792",
        population_m: 86.2,
        gdp_b: 1340.0,
        gdp_growth_pct: 3.1,
        debt_to_gdp_pct: 31.0,
        spread_bps: 275.0,
        inflation_pct: 24.5,
        unemployment_pct: 8.8,
        education_quality: 73.0,
        stability_pct: 67.0,
        unrest_pct: 28.0,
        in_eu: false,
        in_g7: false,
        income_tax: 26.0,
        corporate_tax: 25.0,
        vat_tax: 20.0,
        energy_excise: 22.0,
        tariffs: 9.0,
        wealth_tax: 0.5,
        budget_pct: 29.2,
        plant_maint_b: 1.23,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum PlantKind {
    Gas,
    Coal,
    Solar,
    Wind,
    Hydro,
    Nuclear,
}

impl PlantKind {
    fn needs_fuel(self) -> bool {
        matches!(self, Self::Gas | Self::Coal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PlantSeed {
    kind: PlantKind,
    capacity_gw: f64,
}

struct EnergySeed {
    iso_num: &'static str,
    lat: f64,
    infrastructure_quality: f64,
    base_energy_demand_gw: f64,
    oil_gas_endowment: f64,
    trade_partners: f64,
    energy_partners: f64,
    sanction_energy: f64,
    war_count: f64,
    war_exhaustion: f64,
    plants: &'static [PlantSeed],
}

fn energy_for(iso_num: &str) -> Option<&'static EnergySeed> {
    ENERGY.iter().find(|seed| seed.iso_num == iso_num)
}

const fn plant(kind: PlantKind, capacity_gw: f64) -> PlantSeed {
    PlantSeed { kind, capacity_gw }
}

// Opening plants, demand, and 2026 sanction/war pressure from world2026.ts.
const ENERGY: &[EnergySeed] = &[
    EnergySeed {
        iso_num: "380",
        lat: 41.9,
        infrastructure_quality: 73.0,
        base_energy_demand_gw: 48.0,
        oil_gas_endowment: 0.22,
        trade_partners: 8.0,
        energy_partners: 6.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Gas, 16.5),
            plant(PlantKind::Hydro, 10.2),
            plant(PlantKind::Gas, 7.8),
            plant(PlantKind::Solar, 6.4),
            plant(PlantKind::Solar, 4.0),
            plant(PlantKind::Wind, 5.0),
        ],
    },
    EnergySeed {
        iso_num: "840",
        lat: 38.9,
        infrastructure_quality: 78.0,
        base_energy_demand_gw: 510.0,
        oil_gas_endowment: 1.58,
        trade_partners: 8.0,
        energy_partners: 5.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Gas, 135.0),
            plant(PlantKind::Nuclear, 102.0),
            plant(PlantKind::Coal, 92.0),
            plant(PlantKind::Wind, 90.0),
            plant(PlantKind::Solar, 84.0),
            plant(PlantKind::Hydro, 68.0),
        ],
    },
    EnergySeed {
        iso_num: "156",
        lat: 39.9,
        infrastructure_quality: 88.0,
        base_energy_demand_gw: 1080.0,
        oil_gas_endowment: 0.52,
        trade_partners: 8.0,
        energy_partners: 6.0,
        sanction_energy: 0.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Coal, 470.0),
            plant(PlantKind::Hydro, 215.0),
            plant(PlantKind::Solar, 195.0),
            plant(PlantKind::Wind, 155.0),
            plant(PlantKind::Nuclear, 82.0),
            plant(PlantKind::Gas, 75.0),
        ],
    },
    EnergySeed {
        iso_num: "276",
        lat: 52.5,
        infrastructure_quality: 82.0,
        base_energy_demand_gw: 68.0,
        oil_gas_endowment: 0.16,
        trade_partners: 8.0,
        energy_partners: 5.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Wind, 24.5),
            plant(PlantKind::Gas, 21.0),
            plant(PlantKind::Solar, 15.2),
            plant(PlantKind::Coal, 10.8),
            plant(PlantKind::Hydro, 3.2),
        ],
    },
    EnergySeed {
        iso_num: "250",
        lat: 48.85,
        infrastructure_quality: 85.0,
        base_energy_demand_gw: 62.0,
        oil_gas_endowment: 0.14,
        trade_partners: 8.0,
        energy_partners: 6.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Nuclear, 44.5),
            plant(PlantKind::Hydro, 12.2),
            plant(PlantKind::Wind, 7.8),
            plant(PlantKind::Solar, 6.1),
            plant(PlantKind::Gas, 4.8),
        ],
    },
    EnergySeed {
        iso_num: "826",
        lat: 51.5,
        infrastructure_quality: 80.0,
        base_energy_demand_gw: 44.0,
        oil_gas_endowment: 0.72,
        trade_partners: 7.0,
        energy_partners: 5.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Wind, 18.2),
            plant(PlantKind::Gas, 17.5),
            plant(PlantKind::Nuclear, 7.6),
            plant(PlantKind::Solar, 4.2),
            plant(PlantKind::Hydro, 2.1),
        ],
    },
    EnergySeed {
        iso_num: "643",
        lat: 55.75,
        infrastructure_quality: 68.0,
        base_energy_demand_gw: 155.0,
        oil_gas_endowment: 2.4,
        trade_partners: 7.0,
        energy_partners: 5.0,
        sanction_energy: 24.0,
        war_count: 1.0,
        war_exhaustion: 38.0,
        plants: &[
            plant(PlantKind::Gas, 78.0),
            plant(PlantKind::Hydro, 34.0),
            plant(PlantKind::Nuclear, 31.0),
            plant(PlantKind::Coal, 28.0),
            plant(PlantKind::Gas, 11.0),
        ],
    },
    EnergySeed {
        iso_num: "804",
        lat: 50.45,
        infrastructure_quality: 52.0,
        base_energy_demand_gw: 16.5,
        oil_gas_endowment: 0.44,
        trade_partners: 7.0,
        energy_partners: 5.0,
        sanction_energy: 0.0,
        war_count: 1.0,
        war_exhaustion: 46.0,
        plants: &[
            plant(PlantKind::Nuclear, 7.8),
            plant(PlantKind::Hydro, 2.8),
            plant(PlantKind::Gas, 2.2),
            plant(PlantKind::Solar, 1.7),
        ],
    },
    EnergySeed {
        iso_num: "392",
        lat: 35.68,
        infrastructure_quality: 93.0,
        base_energy_demand_gw: 122.0,
        oil_gas_endowment: 0.08,
        trade_partners: 7.0,
        energy_partners: 6.0,
        sanction_energy: 1.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Gas, 44.0),
            plant(PlantKind::Coal, 34.0),
            plant(PlantKind::Solar, 24.5),
            plant(PlantKind::Nuclear, 16.5),
            plant(PlantKind::Hydro, 15.0),
        ],
    },
    EnergySeed {
        iso_num: "356",
        lat: 28.61,
        infrastructure_quality: 67.0,
        base_energy_demand_gw: 245.0,
        oil_gas_endowment: 0.42,
        trade_partners: 7.0,
        energy_partners: 6.0,
        sanction_energy: 0.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Coal, 152.0),
            plant(PlantKind::Solar, 52.0),
            plant(PlantKind::Hydro, 31.0),
            plant(PlantKind::Wind, 24.0),
            plant(PlantKind::Nuclear, 11.5),
        ],
    },
    EnergySeed {
        iso_num: "076",
        lat: -15.79,
        infrastructure_quality: 68.0,
        base_energy_demand_gw: 112.0,
        oil_gas_endowment: 1.54,
        trade_partners: 7.0,
        energy_partners: 4.0,
        sanction_energy: 0.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Hydro, 72.0),
            plant(PlantKind::Wind, 24.5),
            plant(PlantKind::Solar, 16.5),
            plant(PlantKind::Gas, 14.5),
            plant(PlantKind::Nuclear, 3.2),
        ],
    },
    EnergySeed {
        iso_num: "792",
        lat: 39.93,
        infrastructure_quality: 77.0,
        base_energy_demand_gw: 46.0,
        oil_gas_endowment: 0.28,
        trade_partners: 7.0,
        energy_partners: 5.0,
        sanction_energy: 0.0,
        war_count: 0.0,
        war_exhaustion: 0.0,
        plants: &[
            plant(PlantKind::Hydro, 15.2),
            plant(PlantKind::Gas, 13.8),
            plant(PlantKind::Coal, 11.4),
            plant(PlantKind::Solar, 6.2),
            plant(PlantKind::Wind, 4.2),
        ],
    },
];

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round2(value: f64) -> f64 {
    // Match JavaScript Math.round, which sends halves toward +infinity.
    (value * 100.0 + 0.5).floor() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn italy_seed_matches_the_catalog() {
        let italy = economy_for("380").expect("Italy is featured");
        assert_eq!(italy.gdp_b, 2370.0);
        assert_eq!(italy.gdp_growth_pct, 0.9);
        assert_eq!(italy.inflation_pct, 2.1);
        assert_eq!(italy.unemployment_pct, 6.4);
        assert_eq!(italy.spread_bps, 128.0);
        assert_eq!(italy.treasury_b, 18.84);
        assert_eq!(italy.monthly_balance_b, -10.11);
        assert_eq!(italy.energy_reserve_ratio, 0.88);
        assert_eq!(italy.electricity_price_idx, 154.49);
        assert!(economy_for("604").is_none());
    }

    #[test]
    fn italy_month_uses_the_catalog_settlement() {
        let mut italy = economy_for("380").expect("Italy is featured");
        italy.settle_month(2026, 2);
        // Energy deficit hits spread first, then growth, inflation, and unemployment.
        assert_eq!(italy.gdp_growth_pct, -0.33);
        assert_eq!(italy.gdp_b, 2369.35);
        assert_eq!(italy.inflation_pct, 3.26);
        assert_eq!(italy.debt_to_gdp_pct, 136.67);
        assert_eq!(italy.treasury_b, 4.74);
        assert_eq!(italy.spread_bps, 157.83);
        assert_eq!(italy.monthly_balance_b, -15.00);
        assert_eq!(italy.unemployment_pct, 6.80);
        assert_eq!(italy.energy_reserve_ratio, 0.89);
        assert_eq!(italy.electricity_price_idx, 153.04);
    }

    #[test]
    fn brazil_month_matches_the_rounded_settlement() {
        let mut brazil = economy_for("076").expect("Brazil is featured");
        assert_eq!(brazil.spread_bps, 215.0);
        assert_eq!(brazil.treasury_b, 38.79);
        assert_eq!(brazil.monthly_balance_b, -8.48);
        assert_eq!(brazil.energy_reserve_ratio, 1.12);
        assert_eq!(brazil.electricity_price_idx, 97.52);
        brazil.settle_month(2026, 2);
        assert_eq!(brazil.gdp_growth_pct, 2.37);
        assert_eq!(brazil.gdp_b, 2344.62);
        assert_eq!(brazil.inflation_pct, 3.80);
        assert_eq!(brazil.debt_to_gdp_pct, 79.09);
        assert_eq!(brazil.treasury_b, 28.68);
        assert_eq!(brazil.spread_bps, 64.98);
        assert_eq!(brazil.monthly_balance_b, -9.89);
        assert_eq!(brazil.unemployment_pct, 6.82);
        assert_eq!(brazil.energy_reserve_ratio, 1.12);
        assert_eq!(brazil.electricity_price_idx, 97.39);
    }

    #[test]
    fn ukraine_opening_reserve_includes_the_war_derate() {
        let ukraine = economy_for("804").expect("Ukraine is featured");
        assert_eq!(ukraine.energy_reserve_ratio, 0.72);
        assert_eq!(ukraine.electricity_price_idx, 180.62);
    }

    #[test]
    fn gdp_stays_at_the_floor() {
        let mut nation = economy_for("380").expect("Italy is featured");
        nation.gdp_b = 0.5;
        nation.gdp_growth_pct = -9.5;
        nation.settle_month(2026, 2);
        assert!(nation.gdp_b >= 0.5);
        assert!(nation.gdp_growth_pct >= -9.5);
        assert!(nation.gdp_growth_pct <= 11.0);
        assert!(nation.unemployment_pct >= 1.8 && nation.unemployment_pct <= 35.0);
    }
}
