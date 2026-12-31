//! Sector investment plans: agriculture, industry and energy (#243).

use super::{NationEconomy, AGRICULTURE, ENERGY, MANUFACTURING};

/// Sectors of the first release, in the order of `sector_boost`.
pub const SECTOR_NAMES: [&str; 3] = ["Agricoltura", "Manifattura", "Energia"];
pub(crate) const SECTOR_RESOURCES: [usize; 3] = [AGRICULTURE, MANUFACTURING, ENERGY];

pub const PLAN_MONTHS: u32 = 12;
/// Total cost of a plan as a share of GDP, paid in monthly instalments.
const PLAN_COST_SHARE: f64 = 0.006;
/// Production gained with each paid month.
const MONTHLY_BOOST: [f64; 3] = [0.015, 0.015, 0.0075];
/// Growth points and approval points (farmers, workers) a whole unit of
/// development is worth; energy acts through bills and sales instead.
const GROWTH_PER_UNIT: [f64; 3] = [0.5, 1.0, 0.5];
const APPROVAL_PER_UNIT: [f64; 3] = [20.0, 15.0, 0.0];
/// A sector cannot grow without limit on public money.
pub const MAX_BOOST: f64 = 0.6;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SectorPlan {
    pub sector: usize,
    pub months_left: u32,
    pub monthly_cost_b: f64,
    /// Production of the sector when the plan started, then after each month.
    pub production: Vec<f64>,
}

impl NationEconomy {
    /// How much investments have grown a sector: `0.18` is +18% production.
    /// Index as in `SECTOR_NAMES`; the map reads it to grow cities (#242, #244).
    pub fn sector_growth(&self, sector: usize) -> f64 {
        self.sector_boost.get(sector).copied().unwrap_or(0.0)
    }

    /// Points of yearly growth the investments in a sector add.
    pub fn sector_growth_points(&self, sector: usize) -> f64 {
        self.sector_growth(sector) * GROWTH_PER_UNIT.get(sector).copied().unwrap_or(0.0)
    }

    /// Approval points added for the group closest to a sector.
    pub fn sector_approval_points(&self, sector: usize) -> f64 {
        self.sector_growth(sector) * APPROVAL_PER_UNIT.get(sector).copied().unwrap_or(0.0)
    }

    pub(crate) fn sector_factor(&self, resource: usize) -> f64 {
        SECTOR_RESOURCES
            .iter()
            .position(|res| *res == resource)
            .map_or(1.0, |sector| 1.0 + self.sector_growth(sector))
    }

    pub fn sector_plan(&self, sector: usize) -> Option<&SectorPlan> {
        self.sector_plans.iter().find(|plan| plan.sector == sector)
    }

    pub fn sector_plan_cost_b(&self) -> f64 {
        self.gdp_b * PLAN_COST_SHARE / f64::from(PLAN_MONTHS)
    }

    pub(crate) fn investment_cost_b(&self) -> f64 {
        self.sector_plans
            .iter()
            .filter(|plan| plan.months_left > 0)
            .map(|plan| plan.monthly_cost_b)
            .sum()
    }

    /// Starts a plan. It costs cash every month and no political capital.
    pub(crate) fn start_sector_plan(&mut self, sector: usize) -> Result<String, String> {
        let Some(name) = SECTOR_NAMES.get(sector) else {
            return Err("Settore sconosciuto.".into());
        };
        if self
            .sector_plan(sector)
            .is_some_and(|plan| plan.months_left > 0)
        {
            return Err(format!("{name}: c’è già un piano in corso."));
        }
        if self.sector_growth(sector) >= MAX_BOOST {
            return Err(format!("{name}: il settore è già al massimo sviluppo."));
        }
        let monthly = self.sector_plan_cost_b();
        if self.treasury_b < monthly {
            return Err(format!(
                "Cassa insufficiente: la prima rata è {}.",
                super::format_billions(monthly)
            ));
        }
        self.sector_plans.retain(|plan| plan.sector != sector);
        let production = self.resources[SECTOR_RESOURCES[sector]].production;
        self.sector_plans.push(SectorPlan {
            sector,
            months_left: PLAN_MONTHS,
            monthly_cost_b: monthly,
            production: vec![production],
        });
        Ok(format!(
            "Piano {name} avviato: {} al mese per {PLAN_MONTHS} mesi.",
            super::format_billions(monthly)
        ))
    }

    /// Stops the instalments; what is already built stays.
    pub(crate) fn cancel_sector_plan(&mut self, sector: usize) -> bool {
        let before = self.sector_plans.len();
        self.sector_plans
            .retain(|plan| plan.sector != sector || plan.months_left == 0);
        before != self.sector_plans.len()
    }

    /// The instalment of this month is paid: the sector grows.
    pub(super) fn advance_sector_plans(&mut self) {
        for plan in &mut self.sector_plans {
            if plan.months_left == 0 || plan.sector >= SECTOR_NAMES.len() {
                continue;
            }
            plan.months_left -= 1;
            let boost = &mut self.sector_boost[plan.sector];
            *boost = (*boost + MONTHLY_BOOST[plan.sector]).min(MAX_BOOST);
        }
    }

    /// Writes down the production reached by the plans that paid this month.
    pub(super) fn log_sector_plans(&mut self, paid: &[usize]) {
        for plan in &mut self.sector_plans {
            if paid.contains(&plan.sector) {
                let production = self.resources[SECTOR_RESOURCES[plan.sector]].production;
                plan.production.push(production);
            }
        }
    }

    pub(super) fn running_sector_plans(&self) -> Vec<usize> {
        self.sector_plans
            .iter()
            .filter(|plan| plan.months_left > 0 && plan.sector < SECTOR_NAMES.len())
            .map(|plan| plan.sector)
            .collect()
    }

    /// People employed in a sector, in millions: an estimate from population,
    /// unemployment, income level and the production gained.
    pub fn sector_jobs_m(&self, sector: usize) -> f64 {
        let workforce = self.population_m * 0.45 * (1.0 - self.unemployment_pct / 100.0);
        let income_k = self.gdp_b / self.population_m.max(0.2);
        let share = match sector {
            0 => (0.35 - income_k * 0.008).clamp(0.015, 0.45),
            1 => 0.18,
            _ => 0.02,
        };
        workforce * share * (1.0 + self.sector_growth(sector) * 0.5)
    }
}

/// Starts or cancels the player's plan and updates this month's books.
#[allow(clippy::too_many_arguments)]
pub fn set_sector_plan(
    player: &str,
    nations: &mut [NationEconomy],
    market: &super::GlobalMarket,
    wars: &crate::war::ActiveWars,
    diplomacy: &crate::diplomacy::DiplomacyState,
    day: u32,
    sector: usize,
    start: bool,
) -> Result<String, String> {
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let message = if start {
        nation.start_sector_plan(sector)?
    } else if nation.cancel_sector_plan(sector) {
        "Piano annullato: le rate si fermano, quanto costruito resta.".into()
    } else {
        return Err("Nessun piano in corso in questo settore.".into());
    };
    super::refresh_nation(nations, player, market, wars, diplomacy, day);
    Ok(message)
}
