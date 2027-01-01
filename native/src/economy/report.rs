//! Named terms of the monthly formulas, the energy surplus sale and the
//! "what caused it" summary (#241). The month close adds up these very terms,
//! so the summary and the previews cannot drift from the simulation.

use super::*;

pub(crate) type Terms = Vec<(&'static str, f64)>;

/// Sale of one surplus GW for a month at a market price of 100, in billions
/// (about 80 $/MWh).
const SALE_B_PER_GW_MONTH: f64 = 0.058;

pub(crate) fn total(terms: &Terms) -> f64 {
    terms.iter().map(|(_, value)| value).sum()
}

/// What the month close feeds the group targets with.
pub(crate) struct GroupContext {
    pub growth: f64,
    pub inflation: f64,
    pub unemployment: f64,
    pub fiscal_anxiety: f64,
    pub stagnation: f64,
    pub renewable_share: f64,
    pub coal_plants: f64,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MonthTerms {
    values: [f64; 4],
    inflation: Vec<(String, f64)>,
    growth: Vec<(String, f64)>,
    /// Already weighted by group size.
    approval: Vec<(String, f64)>,
    balance: Vec<(String, f64)>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricReport {
    pub name: String,
    pub before: f64,
    pub after: f64,
    /// Largest first.
    pub causes: Vec<(String, f64)>,
}

/// Causes smaller than this are noise in the summary.
const MIN_CAUSE: f64 = 0.01;
const OTHER_CAUSES: &str = "Decisioni immediate, eventi e inerzia";

fn owned(terms: &Terms) -> Vec<(String, f64)> {
    terms
        .iter()
        .map(|(label, value)| (label.to_string(), *value))
        .collect()
}

fn diff(before: &[(String, f64)], now: &[(String, f64)], weight: f64) -> Vec<(String, f64)> {
    let find = |list: &[(String, f64)], key: &str| -> f64 {
        list.iter()
            .filter(|(label, _)| label == key)
            .map(|(_, value)| value)
            .sum()
    };
    let mut labels: Vec<&String> = Vec::new();
    for (label, _) in before.iter().chain(now) {
        if !labels.contains(&label) {
            labels.push(label);
        }
    }
    labels
        .into_iter()
        .map(|label| {
            let delta = (find(now, label) - find(before, label)) * weight;
            (label.clone(), delta)
        })
        .collect()
}

/// The four lines of the summary: balance, inflation, growth, approval.
/// Weights are how much of a target change reaches the figure in one month.
pub(crate) fn month_report(
    before: &MonthTerms,
    now: &MonthTerms,
    approval_blend: f64,
) -> Vec<MetricReport> {
    let lines = [
        ("Saldo mensile", &before.balance, &now.balance, 1.0),
        ("Inflazione", &before.inflation, &now.inflation, 0.38),
        ("Crescita", &before.growth, &now.growth, 0.45),
        ("Consenso", &before.approval, &now.approval, approval_blend),
    ];
    lines
        .into_iter()
        .enumerate()
        .map(|(index, (name, was, is, weight))| {
            let mut causes = diff(was, is, weight);
            let explained: f64 = causes.iter().map(|(_, value)| value).sum();
            let change = now.values[index] - before.values[index];
            causes.push((OTHER_CAUSES.to_string(), change - explained));
            causes.retain(|(_, value)| value.abs() >= MIN_CAUSE);
            causes.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
            MetricReport {
                name: name.to_string(),
                before: before.values[index],
                after: now.values[index],
                causes,
            }
        })
        .collect()
}

impl MonthTerms {
    pub(crate) fn new(
        values: [f64; 4],
        inflation: &Terms,
        growth: &Terms,
        approval: &Terms,
        balance: &Terms,
    ) -> Self {
        Self {
            values,
            inflation: owned(inflation),
            growth: owned(growth),
            approval: owned(approval),
            balance: owned(balance),
        }
    }
}

impl NationEconomy {
    /// Monthly income from the energy the country produces beyond its own demand.
    pub(crate) fn energy_sales(&self, market: &GlobalMarket, demand_gw: f64, ratio: f64) -> f64 {
        // The web fixtures were recorded without energy sales.
        #[cfg(test)]
        if crate::game::WebCalendar::active() {
            return 0.0;
        }
        // Energy imported through treaties or emergency supplies is not resold.
        let surplus_gw =
            ((ratio - 1.0).clamp(0.0, 1.0) * demand_gw - self.energy_import_gw()).max(0.0);
        let embargo = (1.0 - self.sanction_energy * 0.3).max(0.4);
        round2(surplus_gw * SALE_B_PER_GW_MONTH * market.prices[ENERGY] / 100.0 * embargo)
    }

    /// Where the monthly balance comes from: revenue positive, spending negative.
    pub(crate) fn balance_terms(&self) -> Terms {
        let monthly_gdp = self.gdp_b / 12.0;
        let tax_revenue =
            self.monthly_revenue_b - self.monthly_energy_sales_b - self.hub_income_b();
        let share_total = tax_share_values(self) + self.non_tax_share;
        let part = |share: f64| tax_revenue * share / share_total.max(0.001);
        let mut terms: Terms = TAX_FIELDS
            .into_iter()
            .map(|field| {
                let rate = tax_rate_of(self, field).unwrap_or(0.0);
                (tax_field_label(field), part(tax_component(field, rate)))
            })
            .collect();
        terms.push(("Royalty e altre entrate", part(0.068 + self.non_tax_share)));
        terms.push(("Vendita di energia", self.monthly_energy_sales_b));
        terms.push(("Porti e aeroporti", self.hub_income_b()));
        let mut listed = 0.0;
        for field in BUDGET_FIELDS {
            let cost = monthly_gdp * budget_rate_of(self, field).unwrap_or(0.0) / 100.0;
            listed += cost;
            terms.push((tax_field_label(field), -cost));
        }
        let investments = self.investment_cost_b();
        let war = self.war_count * monthly_gdp * WAR_MONTHLY_GDP_SHARE;
        terms.push(("Piani di investimento", -investments));
        terms.push(("Manutenzione centrali", -self.plant_maint_b));
        terms.push(("Costi di guerra", -war));
        let other = self.monthly_expense_b - listed - investments - war - self.plant_maint_b;
        terms.push(("Trattati di guerra e presìdi", self.treaty_flow_b));
        terms.push(("Spese fisse dello Stato", -other));
        terms.push(("Interessi sul debito", -self.monthly_interest_b));
        terms
    }

    pub(crate) fn inflation_terms(&self, growth: f64, fiscal_deficit: f64) -> Terms {
        vec![
            ("Inflazione di fondo", 2.0),
            (
                "Prezzo dell’elettricità",
                (self.electricity_price_idx - 100.0).max(0.0) * 0.038,
            ),
            (
                "Prezzo del cibo",
                (self.resources[AGRICULTURE].local_price_idx - 100.0).max(0.0) * 0.022,
            ),
            (
                "Prezzo di gas e petrolio",
                (self.resources[OIL].local_price_idx - 100.0).max(0.0) * 0.018,
            ),
            (tax_field_label("vat"), (self.vat_tax - 18.0) * 0.07),
            (
                tax_field_label("excise"),
                (self.energy_excise - 15.0) * 0.03,
            ),
            (tax_field_label("tariffs"), self.tariffs * 0.05),
            ("Economia surriscaldata", (growth - 2.8).max(0.0) * 0.25),
            ("Deficit", (fiscal_deficit - 4.0).max(0.0) * 0.12),
            ("Guerra", self.war_count * 1.4),
            ("Sanzioni", self.sanction_finance * 0.6),
            ("Leggi", self.law_effects().inflation),
            ("Dottrine", self.doctrine.inflation),
        ]
    }

    pub(crate) fn growth_terms(&self, treaty: TreatyMods, eu_dividend: bool) -> Terms {
        let deficit = (1.0 - self.energy_reserve_ratio).max(0.0);
        let energy = if deficit > 0.0 {
            -(deficit * 14.5 + ((self.electricity_price_idx - 110.0).max(0.0) / 100.0) * 1.2)
        } else if self.energy_reserve_ratio >= 1.07 {
            0.18
        } else {
            -(self.electricity_price_idx - 108.0).max(0.0) * 0.011
        };
        let shortage = (self.resources[MANUFACTURING].shortage_pct
            + self.resources[TECH].shortage_pct
            + self.resources[MINERALS].shortage_pct
            + self.resources[SERVICES].shortage_pct)
            / 4.0;
        let gdp_per_capita_k = self.gdp_b / self.population_m.max(0.2);
        vec![
            (
                "Potenziale di base",
                0.72 + clamp(2.1 - gdp_per_capita_k / 20.0, 0.0, 2.5),
            ),
            ("Energia", energy),
            ("Carenze di materie", -shortage * 0.055),
            (
                tax_field_label("corporate"),
                (24.0 - self.corporate_tax) * 0.045,
            ),
            (tax_field_label("income"), (30.0 - self.income_tax) * 0.025),
            (
                "Tasse oltre il picco di Laffer",
                self.extreme_tax_growth_drag(),
            ),
            (
                tax_field_label("infrastructure"),
                (self.budget_infrastructure - 3.0) * 0.14,
            ),
            (
                tax_field_label("education"),
                (self.budget_education - 4.5) * 0.09,
            ),
            (
                tax_field_label("research"),
                (self.budget_research - 1.8) * 0.18,
            ),
            (
                "Ricerca completata",
                if self.research_done[2] { 0.12 } else { 0.0 },
            ),
            (
                "Qualità di scuole e infrastrutture",
                ((self.infrastructure_quality - 55.0) + (self.education_quality - 55.0)) * 0.0065,
            ),
            (tax_field_label("business_aid"), self.welfare_tilt(2) * 0.10),
            (
                "Investimenti nei settori",
                (0..3).map(|sector| self.sector_growth_points(sector)).sum(),
            ),
            ("Porti", self.hub_growth_points(super::HubKind::Port)),
            (
                "Turismo e aeroporti",
                self.hub_growth_points(super::HubKind::Airport),
            ),
            (
                "Peso del debito",
                -((self.debt_to_gdp_pct - 95.0).max(0.0)) * 0.0085,
            ),
            ("Spread", -((self.spread_bps - 115.0).max(0.0)) * 0.005),
            (
                "Partner commerciali",
                (self.trade_partners * 0.045).min(0.42),
            ),
            ("Sanzioni", -self.sanction_trade * 0.55),
            ("Guerra", -self.war_count * 1.65),
            ("Scioperi", -self.strike_intensity() * 1.45),
            (
                "Unione Europea federale",
                if eu_dividend { 0.85 } else { 0.0 },
            ),
            ("Governo", self.cab_growth),
            ("Stangata fiscale recente", self.tax_shock_growth()),
            ("Trattati", treaty.gdp_growth),
            ("Leggi", self.law_effects().gdp_growth),
            ("Dottrine", self.doctrine.growth),
        ]
    }

    /// Terms of the approval one group drifts towards.
    pub(crate) fn group_terms(&self, id: SocialGroupId, c: &GroupContext) -> Terms {
        let unemployed = (c.unemployment - 6.0).max(0.0);
        let prices = (c.inflation - 2.3).max(0.0);
        let bills = (self.electricity_price_idx - 103.0).max(0.0);
        let income_excess = (self.income_tax - LAFFER_PEAKS.income).max(0.0);
        let corp_excess = (self.corporate_tax - LAFFER_PEAKS.corporate).max(0.0);
        let welfare = self.welfare_felt(Some(id)) - 12.0;
        let income = tax_field_label("income");
        let vat = tax_field_label("vat");
        let mut terms: Terms = match id {
            SocialGroupId::Workers => vec![
                ("Base", 51.0),
                ("Disoccupazione", -unemployed * 2.4),
                ("Inflazione", -prices * 2.6),
                ("Bollette", -bills * 0.24),
                ("Welfare e pensioni", welfare * 0.95),
                (vat, -(self.vat_tax - 19.0) * 0.8),
                (income, -(self.income_tax - 28.0) * 0.45),
                ("Tasse oltre il picco di Laffer", -income_excess * 1.15),
                ("Stagnazione", -c.stagnation),
                ("Investimenti nei settori", self.sector_approval_points(1)),
            ],
            SocialGroupId::MiddleClass => vec![
                ("Base", 51.0),
                (income, -(self.income_tax - 28.0) * 0.9),
                ("Tasse oltre il picco di Laffer", -income_excess * 1.55),
                (vat, -(self.vat_tax - 19.0) * 1.0),
                ("Inflazione", -prices * 2.5),
                ("Bollette", -bills * 0.22),
                ("Sanità", (self.healthcare_quality - 60.0) * 0.25),
                ("Crescita", c.growth * 2.1),
                ("Timori sui conti", -c.fiscal_anxiety * 0.7),
                ("Stagnazione", -c.stagnation),
                (
                    tax_field_label("family_welfare"),
                    self.welfare_tilt(1) * 1.5,
                ),
                (
                    tax_field_label("worker_welfare"),
                    self.welfare_tilt(3) * 0.5,
                ),
            ],
            SocialGroupId::Business => vec![
                ("Base", 53.0),
                (
                    tax_field_label("corporate"),
                    (24.0 - self.corporate_tax) * 1.25,
                ),
                ("Tasse oltre il picco di Laffer", -corp_excess * 1.2),
                ("Tasse oltre il picco di Laffer", -income_excess * 0.85),
                (tax_field_label("wealth"), -self.wealth_tax * 1.4),
                ("Spread", -(self.spread_bps - 125.0).max(0.0) * 0.09),
                (
                    "Energia",
                    -(1.0 - self.energy_reserve_ratio).max(0.0) * 95.0,
                ),
                ("Crescita", c.growth * 3.4),
                ("Timori sui conti", -c.fiscal_anxiety * 0.9),
                ("Scioperi", -self.strike_intensity() * 14.0),
                (tax_field_label("business_aid"), self.welfare_tilt(2) * 2.0),
            ],
            SocialGroupId::Retirees => vec![
                ("Base", 51.0),
                ("Welfare e pensioni", welfare * 1.45),
                ("Sanità", (self.healthcare_quality - 60.0) * 0.42),
                (income, -(self.income_tax - 36.0).max(0.0) * 0.45),
                ("Tasse oltre il picco di Laffer", -income_excess * 0.95),
                ("Inflazione", -prices * 2.8),
                ("Bollette", -bills * 0.18),
            ],
            SocialGroupId::Youth => vec![
                ("Base", 50.0),
                ("Disoccupazione", -unemployed * 2.3),
                (
                    "Scuole e università",
                    (self.education_quality - 60.0) * 0.36,
                ),
                (
                    tax_field_label("research"),
                    (self.budget_research - 1.8) * 2.6,
                ),
                ("Rinnovabili", (c.renewable_share - 0.35) * 14.0),
                (income, -(self.income_tax - 36.0).max(0.0) * 0.45),
                ("Tasse oltre il picco di Laffer", -income_excess * 1.1),
                ("Crescita", c.growth * 2.0),
                ("Stagnazione", -c.stagnation),
                (
                    tax_field_label("family_welfare"),
                    self.welfare_tilt(1) * 1.5,
                ),
            ],
            SocialGroupId::Farmers => vec![
                ("Base", 50.0),
                (
                    tax_field_label("excise"),
                    -(self.energy_excise - 15.0) * 0.85,
                ),
                (
                    tax_field_label("tariffs"),
                    clamp(self.tariffs - 5.0, -5.0, 14.0) * 0.65,
                ),
                ("Tasse oltre il picco di Laffer", -income_excess * 0.65),
                ("Inflazione", -(c.inflation - 2.6).max(0.0) * 1.7),
                (
                    "Cibo mancante",
                    -self.resources[AGRICULTURE].shortage_pct * 0.35,
                ),
                ("Investimenti nei settori", self.sector_approval_points(0)),
            ],
            SocialGroupId::Greens => vec![
                ("Base", 49.0),
                (
                    tax_field_label("research"),
                    (self.budget_research - 1.8) * 3.8,
                ),
                ("Rinnovabili", (c.renewable_share - 0.35) * 32.0),
                ("Centrali a carbone", -c.coal_plants * 4.5),
                (
                    "Emissioni",
                    -(self.co2_emissions_mt / self.gdp_b.max(20.0) - 0.18).max(0.0) * 45.0,
                ),
            ],
        };
        terms.extend([
            ("Guerra", -self.war_count * 5.0),
            ("Governo", self.cab_approval * 0.45),
            ("Stangata fiscale recente", self.tax_shock_approval()),
            ("Dottrine", self.doctrine.approval_of(id)),
        ]);
        terms
    }

    /// Share of renewable capacity and number of coal plants.
    pub(crate) fn plant_mix(&self) -> (f64, f64) {
        let mut renewable = 0.0;
        let mut coal = 0.0;
        let mut all = 0.0;
        for plant in self.plants.iter().filter(|p| p.build_days_left == 0) {
            all += plant.capacity_gw;
            if matches!(
                plant.kind,
                PlantKind::Solar | PlantKind::Wind | PlantKind::Hydro
            ) {
                renewable += plant.capacity_gw;
            }
            if plant.kind == PlantKind::Coal {
                coal += 1.0;
            }
        }
        (if all > 0.0 { renewable / all } else { 0.3 }, coal)
    }
}

/// Where a drafted set of measures would take the country, computed on a copy
/// with the same formulas the month close uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    /// Balance over a year: negative is more deficit.
    pub annual_balance_b: f64,
    /// Changes of the targets the figures drift towards, in points.
    pub inflation_pt: f64,
    pub growth_pt: f64,
    groups: Vec<(SocialGroupId, f64)>,
}

fn group_name(id: SocialGroupId) -> &'static str {
    match id {
        SocialGroupId::Workers => "lavoratori",
        SocialGroupId::MiddleClass => "famiglie",
        SocialGroupId::Business => "imprese",
        SocialGroupId::Retirees => "pensionati",
        SocialGroupId::Youth => "giovani",
        SocialGroupId::Farmers => "agricoltori",
        SocialGroupId::Greens => "ambientalisti",
    }
}

impl Effects {
    /// Plain Italian, the biggest reactions first.
    pub fn sentence(&self) -> String {
        let amount = super::format_billions(self.annual_balance_b.abs());
        let mut parts = vec![if self.annual_balance_b < -0.005 {
            format!("{amount} di deficit in più l’anno")
        } else if self.annual_balance_b > 0.005 {
            format!("{amount} di saldo in più l’anno")
        } else {
            "conti quasi invariati".to_string()
        }];
        if self.inflation_pt.abs() >= 0.05 {
            parts.push(format!("inflazione {:+.1}", self.inflation_pt));
        }
        if self.growth_pt.abs() >= 0.05 {
            parts.push(format!("crescita {:+.1}", self.growth_pt));
        }
        let mut groups = self.groups.clone();
        groups.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (id, delta) in groups.into_iter().take(2) {
            if delta.abs() >= 0.5 {
                parts.push(format!("consenso {} {delta:+.0}", group_name(id)));
            }
        }
        parts.join(" · ")
    }
}

pub fn expected_effects(
    nation: &NationEconomy,
    market: &GlobalMarket,
    day: u32,
    month: u8,
    changes: &[TaxManeuverChange],
) -> Effects {
    let mut before = nation.clone();
    before.recalculate(market, day, month, TreatyMods::default());
    let mut after = nation.clone();
    for change in changes {
        apply_fiscal_rate(&mut after, change.field, change.to);
    }
    after.recent_tax_hikes = hikes_after(nation, changes);
    after.recalculate(market, day, month, TreatyMods::default());
    let outlook = |n: &NationEconomy| {
        let deficit = (-n.monthly_balance_b / (n.gdp_b / 12.0).max(0.1) * 100.0).max(0.0);
        let (renewable_share, coal_plants) = n.plant_mix();
        let context = GroupContext {
            growth: nation.gdp_growth_pct,
            inflation: nation.inflation_pct,
            unemployment: nation.unemployment_pct,
            fiscal_anxiety: (deficit - 2.5).max(0.0) * 0.75
                + (n.spread_bps - 140.0).max(0.0) * 0.028,
            stagnation: 0.0,
            renewable_share,
            coal_plants,
        };
        let inflation = total(&n.inflation_terms(nation.gdp_growth_pct, deficit));
        let growth = total(&n.growth_terms(TreatyMods::default(), false));
        let groups: Vec<_> = n
            .social_groups
            .iter()
            .map(|group| total(&n.group_terms(group.id, &context)).clamp(5.0, 96.0))
            .collect();
        (inflation, growth, groups)
    };
    let (inflation_before, growth_before, groups_before) = outlook(&before);
    let (inflation_after, growth_after, groups_after) = outlook(&after);
    Effects {
        annual_balance_b: (after.monthly_balance_b - before.monthly_balance_b) * 12.0,
        inflation_pt: inflation_after - inflation_before,
        growth_pt: growth_after - growth_before,
        groups: nation
            .social_groups
            .iter()
            .zip(groups_after.iter().zip(groups_before))
            .map(|(group, (after, before))| (group.id, after - before))
            .collect(),
    }
}
