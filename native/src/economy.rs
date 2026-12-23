use bevy::prelude::*;

use crate::countries::Nation;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, attach_featured_economies);
    }
}

/// Monthly macro slice for the featured nations in `world2026.ts`.
/// shortcut: energy, taxes, budget, wars, laws, and the treasury balance stay out, port them with the fiscal tick
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NationEconomy {
    pub population_m: f64,
    pub gdp_b: f64,
    pub gdp_growth_pct: f64,
    pub debt_to_gdp_pct: f64,
    pub spread_bps: f64,
    pub inflation_pct: f64,
}

impl NationEconomy {
    pub fn settle_month(&mut self) {
        let gdp_per_capita_k = self.gdp_b / self.population_m.max(0.2);
        let convergence_base = 0.72 + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5);
        let debt_overhang_drag = -((self.debt_to_gdp_pct - 95.0).max(0.0)) * 0.0085;
        let spread_drag = -((self.spread_bps - 115.0).max(0.0)) * 0.005;
        let target_growth = clamp(
            convergence_base + debt_overhang_drag + spread_drag,
            -9.5,
            11.0,
        );

        let next_growth = round2(self.gdp_growth_pct * 0.55 + target_growth * 0.45);
        let prev_gdp = self.gdp_b;
        let next_gdp = round2((prev_gdp * (1.0 + next_growth / 1200.0)).max(0.5));

        let target_inflation = clamp(2.0 + (next_growth - 2.8).max(0.0) * 0.25, -1.0, 35.0);
        let next_inflation = round2(self.inflation_pct * 0.62 + target_inflation * 0.38);

        // Debt stock stays put until the treasury balance is ported, so the ratio follows nominal GDP.
        let debt_stock_b = prev_gdp * (self.debt_to_gdp_pct / 100.0);
        let nominal_gdp_b = next_gdp * (1.0 + (-0.02_f64).max(next_inflation / 1200.0));
        let next_debt = round2(clamp(
            (debt_stock_b / nominal_gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));

        self.gdp_b = next_gdp;
        self.gdp_growth_pct = next_growth;
        self.inflation_pct = next_inflation;
        self.debt_to_gdp_pct = next_debt;
    }
}

pub fn featured_isos() -> impl Iterator<Item = &'static str> {
    FEATURED.iter().map(|seed| seed.iso_num)
}

pub fn economy_for(iso_num: &str) -> Option<NationEconomy> {
    FEATURED
        .iter()
        .find(|seed| seed.iso_num == iso_num)
        .map(|seed| NationEconomy {
            population_m: seed.population_m,
            gdp_b: seed.gdp_b,
            gdp_growth_pct: seed.gdp_growth_pct,
            debt_to_gdp_pct: seed.debt_to_gdp_pct,
            spread_bps: seed.spread_bps,
            inflation_pct: seed.inflation_pct,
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
    },
    FeaturedSeed {
        iso_num: "840",
        population_m: 339.5,
        gdp_b: 29800.0,
        gdp_growth_pct: 2.2,
        debt_to_gdp_pct: 124.5,
        spread_bps: 45.0,
        inflation_pct: 2.5,
    },
    FeaturedSeed {
        iso_num: "156",
        population_m: 1406.0,
        gdp_b: 19450.0,
        gdp_growth_pct: 4.4,
        debt_to_gdp_pct: 88.5,
        spread_bps: 92.0,
        inflation_pct: 1.3,
    },
    FeaturedSeed {
        iso_num: "276",
        population_m: 84.4,
        gdp_b: 4680.0,
        gdp_growth_pct: 0.8,
        debt_to_gdp_pct: 64.0,
        spread_bps: 0.0,
        inflation_pct: 2.2,
    },
    FeaturedSeed {
        iso_num: "250",
        population_m: 68.4,
        gdp_b: 3210.0,
        gdp_growth_pct: 1.2,
        debt_to_gdp_pct: 113.5,
        spread_bps: 74.0,
        inflation_pct: 2.0,
    },
    FeaturedSeed {
        iso_num: "826",
        population_m: 68.7,
        gdp_b: 3640.0,
        gdp_growth_pct: 1.4,
        debt_to_gdp_pct: 103.5,
        spread_bps: 88.0,
        inflation_pct: 2.6,
    },
    FeaturedSeed {
        iso_num: "643",
        population_m: 143.5,
        gdp_b: 2190.0,
        gdp_growth_pct: 1.4,
        debt_to_gdp_pct: 22.5,
        spread_bps: 420.0,
        inflation_pct: 7.8,
    },
    FeaturedSeed {
        iso_num: "804",
        population_m: 36.2,
        gdp_b: 196.0,
        gdp_growth_pct: 2.4,
        debt_to_gdp_pct: 96.0,
        spread_bps: 540.0,
        inflation_pct: 9.2,
    },
    FeaturedSeed {
        iso_num: "392",
        population_m: 123.2,
        gdp_b: 4320.0,
        gdp_growth_pct: 1.1,
        debt_to_gdp_pct: 248.0,
        spread_bps: 32.0,
        inflation_pct: 2.3,
    },
    FeaturedSeed {
        iso_num: "356",
        population_m: 1452.0,
        gdp_b: 4380.0,
        gdp_growth_pct: 6.5,
        debt_to_gdp_pct: 81.5,
        spread_bps: 175.0,
        inflation_pct: 4.8,
    },
    FeaturedSeed {
        iso_num: "076",
        population_m: 213.0,
        gdp_b: 2340.0,
        gdp_growth_pct: 2.3,
        debt_to_gdp_pct: 79.5,
        spread_bps: 215.0,
        inflation_pct: 4.4,
    },
    FeaturedSeed {
        iso_num: "792",
        population_m: 86.2,
        gdp_b: 1340.0,
        gdp_growth_pct: 3.1,
        debt_to_gdp_pct: 31.0,
        spread_bps: 275.0,
        inflation_pct: 24.5,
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
        assert!(economy_for("604").is_none());
    }

    #[test]
    fn italy_month_uses_the_catalog_settlement() {
        let mut italy = economy_for("380").expect("Italy is featured");
        italy.settle_month();

        let gdp_per_capita_k = 2370.0 / 58.9;
        let target_growth = 0.72
            + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5)
            - (137.0 - 95.0) * 0.0085
            - (128.0 - 115.0) * 0.005;
        let next_growth = round2(0.9 * 0.55 + target_growth * 0.45);
        let next_gdp = round2(2370.0 * (1.0 + next_growth / 1200.0));
        let next_inflation = round2(2.1 * 0.62 + 2.0 * 0.38);
        let debt_stock = 2370.0 * 1.37;
        let nominal = next_gdp * (1.0 + next_inflation / 1200.0);
        let next_debt = round2((debt_stock / nominal) * 100.0);

        assert_eq!(italy.gdp_growth_pct, next_growth);
        assert_eq!(italy.gdp_b, next_gdp);
        assert_eq!(italy.inflation_pct, next_inflation);
        assert_eq!(italy.debt_to_gdp_pct, next_debt);
        assert!(italy.gdp_b > 2370.0);
    }

    #[test]
    fn brazil_month_matches_the_rounded_settlement() {
        let mut brazil = economy_for("076").expect("Brazil is featured");
        brazil.settle_month();
        assert_eq!(brazil.gdp_growth_pct, 2.06);
        assert_eq!(brazil.gdp_b, 2344.02);
        assert_eq!(brazil.inflation_pct, 3.49);
        assert_eq!(brazil.debt_to_gdp_pct, 79.13);
    }

    #[test]
    fn gdp_stays_at_the_floor() {
        let mut nation = NationEconomy {
            population_m: 10.0,
            gdp_b: 0.5,
            gdp_growth_pct: -9.5,
            debt_to_gdp_pct: 40.0,
            spread_bps: 80.0,
            inflation_pct: 2.0,
        };
        nation.settle_month();
        assert!(nation.gdp_b >= 0.5);
        assert!(nation.gdp_growth_pct >= -9.5);
        assert!(nation.gdp_growth_pct <= 11.0);
    }
}
