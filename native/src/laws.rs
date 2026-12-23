use crate::cabinet::{Ministry, TraitId};
use crate::economy::{NationEconomy, SocialGroupId};

/// Parliament laws. Passive books stay unchanged until a law is enacted.
/// shortcut: EU federation progress stays out until the federation meter exists
#[derive(Clone, Copy)]
enum Category {
    Energy,
    Economy,
    Social,
    Institutions,
    Diplomacy,
}

pub struct Law {
    pub id: &'static str,
    pub title: &'static str,
    category: Category,
    political_cost: f64,
    econ: f64,
    social: f64,
    green: f64,
    groups: &'static [(SocialGroupId, f64)],
    treasury: f64,
    pub gdp_growth: f64,
    inflation: f64,
    unemployment: f64,
    stability: f64,
    energy_demand: f64,
    co2: f64,
    healthcare: f64,
    research: f64,
    exclusive: &'static [&'static str],
    alliance: Option<&'static str>,
}

#[derive(Clone, Copy, Default)]
pub struct LawEffects {
    pub gdp_growth: f64,
    pub inflation: f64,
    pub unemployment: f64,
    pub stability: f64,
    pub energy_demand: f64,
    pub co2: f64,
    pub healthcare: f64,
    pub research: f64,
}

const LAWS: &[Law] = &[
    Law {
        id: "nuclear_revival",
        title: "Piano Nucleare SMR",
        category: Category::Energy,
        political_cost: 18.0,
        econ: 0.3,
        social: 0.1,
        green: -0.25,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::MiddleClass, 5.0),
            (SocialGroupId::Workers, 4.0),
            (SocialGroupId::Greens, -12.0),
            (SocialGroupId::Youth, -2.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.25,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: -0.06,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["nuclear_ban"],
        alliance: None,
    },
    Law {
        id: "green_grid_act",
        title: "Decreto Transizione Verde",
        category: Category::Energy,
        political_cost: 14.0,
        econ: -0.25,
        social: -0.35,
        green: 0.9,
        groups: &[
            (SocialGroupId::Greens, 16.0),
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::MiddleClass, 3.0),
            (SocialGroupId::Business, -4.0),
            (SocialGroupId::Farmers, -3.0),
        ],
        treasury: -8.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: -0.07,
        co2: -0.15,
        healthcare: 0.0,
        research: 4.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "energy_price_cap",
        title: "Scudo Bollette",
        category: Category::Energy,
        political_cost: 12.0,
        econ: -0.65,
        social: -0.1,
        green: 0.0,
        groups: &[
            (SocialGroupId::Workers, 10.0),
            (SocialGroupId::MiddleClass, 11.0),
            (SocialGroupId::Retirees, 8.0),
            (SocialGroupId::Business, -9.0),
        ],
        treasury: -10.0,
        gdp_growth: 0.0,
        inflation: -0.8,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "nationalize_grid",
        title: "Nazionalizzazione Rete",
        category: Category::Energy,
        political_cost: 22.0,
        econ: -0.85,
        social: -0.1,
        green: 0.1,
        groups: &[
            (SocialGroupId::Workers, 9.0),
            (SocialGroupId::Retirees, 5.0),
            (SocialGroupId::Business, -14.0),
            (SocialGroupId::MiddleClass, 2.0),
        ],
        treasury: -16.0,
        gdp_growth: -0.12,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "minimum_wage",
        title: "Salario Minimo",
        category: Category::Economy,
        political_cost: 15.0,
        econ: -0.7,
        social: -0.3,
        green: 0.1,
        groups: &[
            (SocialGroupId::Workers, 14.0),
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::MiddleClass, 4.0),
            (SocialGroupId::Business, -9.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.0,
        inflation: 0.35,
        unemployment: 0.25,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "tax_wedge_cut",
        title: "Taglio Cuneo Fiscale",
        category: Category::Economy,
        political_cost: 12.0,
        econ: 0.25,
        social: 0.0,
        green: 0.0,
        groups: &[
            (SocialGroupId::Workers, 9.0),
            (SocialGroupId::MiddleClass, 8.0),
            (SocialGroupId::Business, 7.0),
            (SocialGroupId::Youth, 6.0),
        ],
        treasury: -12.0,
        gdp_growth: 0.35,
        inflation: 0.0,
        unemployment: -0.8,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "semiconductor_chips_act",
        title: "Piano Semiconduttori",
        category: Category::Economy,
        political_cost: 16.0,
        econ: 0.15,
        social: -0.2,
        green: 0.1,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::Youth, 9.0),
            (SocialGroupId::MiddleClass, 5.0),
        ],
        treasury: -15.0,
        gdp_growth: 0.55,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 10.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "deregulation_market",
        title: "Liberalizzazioni",
        category: Category::Economy,
        political_cost: 15.0,
        econ: 0.85,
        social: 0.15,
        green: -0.15,
        groups: &[
            (SocialGroupId::Business, 13.0),
            (SocialGroupId::Youth, 5.0),
            (SocialGroupId::Workers, -6.0),
            (SocialGroupId::Farmers, -4.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.45,
        inflation: -0.25,
        unemployment: -0.4,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "agro_protection",
        title: "Sovranita Alimentare",
        category: Category::Economy,
        political_cost: 10.0,
        econ: -0.1,
        social: 0.45,
        green: 0.1,
        groups: &[
            (SocialGroupId::Farmers, 18.0),
            (SocialGroupId::MiddleClass, 4.0),
            (SocialGroupId::Retirees, 3.0),
        ],
        treasury: -6.0,
        gdp_growth: 0.0,
        inflation: -0.35,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "austerity_debt_brake",
        title: "Freno al Debito",
        category: Category::Economy,
        political_cost: 18.0,
        econ: 0.75,
        social: 0.35,
        green: -0.1,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::Retirees, -8.0),
            (SocialGroupId::Workers, -7.0),
            (SocialGroupId::Youth, -5.0),
        ],
        treasury: 14.0,
        gdp_growth: -0.3,
        inflation: -0.4,
        unemployment: 0.0,
        stability: -3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "healthcare_hiring",
        title: "Piano Medici",
        category: Category::Social,
        political_cost: 11.0,
        econ: -0.45,
        social: -0.2,
        green: 0.05,
        groups: &[
            (SocialGroupId::Retirees, 13.0),
            (SocialGroupId::MiddleClass, 9.0),
            (SocialGroupId::Workers, 7.0),
            (SocialGroupId::Youth, 5.0),
        ],
        treasury: -11.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 5.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 14.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "pension_reform_flex",
        title: "Pensioni Flessibili",
        category: Category::Social,
        political_cost: 14.0,
        econ: -0.6,
        social: 0.15,
        green: 0.0,
        groups: &[
            (SocialGroupId::Retirees, 16.0),
            (SocialGroupId::Workers, 8.0),
            (SocialGroupId::Business, -5.0),
            (SocialGroupId::Youth, -4.0),
        ],
        treasury: -9.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["pension_age_raise"],
        alliance: None,
    },
    Law {
        id: "pension_age_raise",
        title: "Eta Pensionabile",
        category: Category::Social,
        political_cost: 22.0,
        econ: 0.7,
        social: 0.25,
        green: 0.0,
        groups: &[
            (SocialGroupId::Business, 8.0),
            (SocialGroupId::Workers, -14.0),
            (SocialGroupId::Retirees, -11.0),
            (SocialGroupId::MiddleClass, -6.0),
        ],
        treasury: 12.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: -6.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["pension_reform_flex"],
        alliance: None,
    },
    Law {
        id: "housing_youth_plan",
        title: "Piano Casa Giovani",
        category: Category::Social,
        political_cost: 11.0,
        econ: -0.35,
        social: -0.35,
        green: 0.1,
        groups: &[
            (SocialGroupId::Youth, 15.0),
            (SocialGroupId::MiddleClass, 7.0),
            (SocialGroupId::Workers, 5.0),
        ],
        treasury: -8.0,
        gdp_growth: 0.2,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "electoral_stability",
        title: "Premio di Governabilita",
        category: Category::Institutions,
        political_cost: 24.0,
        econ: 0.15,
        social: 0.4,
        green: -0.1,
        groups: &[
            (SocialGroupId::Business, 5.0),
            (SocialGroupId::MiddleClass, 2.0),
            (SocialGroupId::Youth, -4.0),
            (SocialGroupId::Workers, -3.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 8.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "anti_corruption_digital",
        title: "Lotta all Evasione",
        category: Category::Institutions,
        political_cost: 16.0,
        econ: -0.1,
        social: -0.25,
        green: 0.2,
        groups: &[
            (SocialGroupId::MiddleClass, 7.0),
            (SocialGroupId::Youth, 8.0),
            (SocialGroupId::Workers, 6.0),
            (SocialGroupId::Business, -3.0),
        ],
        treasury: 11.0,
        gdp_growth: 0.25,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "defense_modernization",
        title: "Scudo Aereo",
        category: Category::Institutions,
        political_cost: 15.0,
        econ: 0.35,
        social: 0.65,
        green: -0.35,
        groups: &[
            (SocialGroupId::Business, 5.0),
            (SocialGroupId::Retirees, 4.0),
            (SocialGroupId::Greens, -7.0),
            (SocialGroupId::Youth, -4.0),
        ],
        treasury: -13.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
    },
    Law {
        id: "eu_fiscal_union",
        title: "Unione Fiscale UE",
        category: Category::Diplomacy,
        political_cost: 22.0,
        econ: 0.1,
        social: -0.45,
        green: 0.3,
        groups: &[
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::Business, 8.0),
            (SocialGroupId::MiddleClass, 5.0),
            (SocialGroupId::Farmers, -5.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.35,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: Some("UE"),
    },
    Law {
        id: "eu_federal_referendum",
        title: "Referendum Federale UE",
        category: Category::Diplomacy,
        political_cost: 28.0,
        econ: 0.0,
        social: -0.55,
        green: 0.35,
        groups: &[
            (SocialGroupId::Youth, 12.0),
            (SocialGroupId::Business, 9.0),
            (SocialGroupId::Greens, 7.0),
            (SocialGroupId::Farmers, -7.0),
            (SocialGroupId::Retirees, -3.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.45,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: Some("UE"),
    },
];

pub fn catalog() -> &'static [Law] {
    LAWS
}

pub fn effects(ids: &[String]) -> LawEffects {
    let mut agg = LawEffects::default();
    for id in ids {
        let Some(law) = LAWS.iter().find(|law| law.id == id) else {
            continue;
        };
        agg.gdp_growth += law.gdp_growth;
        agg.inflation += law.inflation;
        agg.unemployment += law.unemployment;
        agg.stability += law.stability;
        agg.energy_demand += law.energy_demand;
        agg.co2 += law.co2;
        agg.healthcare += law.healthcare;
        agg.research += law.research;
    }
    agg
}

pub fn forecast(nation: &NationEconomy, law: &Law, concessions: f64) -> (u32, u32, u32, bool) {
    let (we, ws, wg) = match law.category {
        Category::Energy => (0.4, 0.15, 0.45),
        Category::Economy => (0.6, 0.25, 0.15),
        Category::Social => (0.45, 0.45, 0.1),
        Category::Institutions => (0.35, 0.5, 0.15),
        Category::Diplomacy => (0.25, 0.5, 0.25),
    };
    let raw_e = we * (0.35 + law.econ.abs());
    let raw_s = ws * (0.35 + law.social.abs());
    let raw_g = wg * (0.35 + law.green.abs());
    let weight = (raw_e + raw_s + raw_g).max(1e-9);
    let mut share = 0.0;
    let mut public = 0.0;
    for group in &nation.social_groups {
        let group_share = group.share_pct.max(0.1);
        share += group_share;
        let delta = law
            .groups
            .iter()
            .find(|(id, _)| *id == group.id)
            .map(|(_, value)| *value)
            .unwrap_or(0.0);
        public += delta * group_share;
    }
    let public_mod = clamp(
        if share > 0.0 { public / share } else { 0.0 } * 0.025,
        -0.22,
        0.28,
    );
    let vote_bonus = law_vote_bonus(nation);
    let mut yes = 0;
    let mut no = 0;
    let mut abstain = 0;
    for party in &nation.parties {
        let ideology = (1.0 - (party.econ_axis - law.econ).abs()) * (raw_e / weight)
            + (1.0 - (party.social_axis - law.social).abs()) * (raw_s / weight)
            + (1.0 - (party.green_axis - law.green).abs()) * (raw_g / weight);
        let coalition = if party.is_player_party && party.in_coalition {
            0.45
        } else if party.in_coalition {
            0.28
        } else {
            -0.48
        };
        let score =
            round2((ideology - 0.35) * 1.25 + coalition + public_mod + concessions + vote_bonus);
        if score >= 0.12 {
            yes += party.seats;
        } else if score <= -0.1 {
            no += party.seats;
        } else {
            abstain += party.seats;
        }
    }
    let quorum = ((f64::from(nation.total_seats) * 0.45).ceil()) as u32;
    (yes, no, abstain, yes > no && yes >= quorum)
}

pub fn propose(
    nation: &mut NationEconomy,
    player_government: bool,
    law_id: &str,
    concessions: bool,
) -> Result<bool, String> {
    if !player_government {
        return Err("solo il governo propone leggi".into());
    }
    let Some(law) = LAWS.iter().find(|law| law.id == law_id) else {
        return Err("legge sconosciuta".into());
    };
    if nation.has_law(law_id) {
        return Err("legge gia in vigore".into());
    }
    if law.exclusive.iter().any(|other| nation.has_law(other)) {
        return Err("legge incompatibile".into());
    }
    if let Some(alliance) = law.alliance {
        if !nation.alliances.iter().any(|item| item == alliance) {
            return Err("alleanza richiesta".into());
        }
    }
    let cost = law.political_cost + if concessions { 10.0 } else { 0.0 };
    if nation.political_capital < cost {
        return Err("capitale politico insufficiente".into());
    }
    let boost = if concessions { 0.25 } else { 0.0 };
    let (_, _, _, will_pass) = forecast(nation, law, boost);
    if !will_pass {
        let spent = (cost * 0.5).ceil();
        nation.political_capital = round2(clamp(nation.political_capital - spent, 0.0, 100.0));
        nation.stability_pct = round2(clamp(nation.stability_pct - 3.5, 0.0, 100.0));
        nation.unrest_pct = round2(clamp(nation.unrest_pct + 2.5, 0.0, 100.0));
        nation.shift_groups(&[
            (SocialGroupId::Workers, -1.5),
            (SocialGroupId::MiddleClass, -1.5),
            (SocialGroupId::Business, -1.5),
            (SocialGroupId::Retirees, -1.5),
            (SocialGroupId::Youth, -1.5),
            (SocialGroupId::Farmers, -1.5),
            (SocialGroupId::Greens, -1.5),
        ]);
        return Ok(false);
    }
    let treasury_delta = law.treasury + if concessions { -3.0 } else { 0.0 };
    let next_treasury = round2(nation.treasury_b + treasury_delta);
    if treasury_delta < 0.0 && next_treasury < 0.0 {
        let borrowed = (-treasury_delta).min(-next_treasury);
        nation.debt_to_gdp_pct = round2(clamp(
            nation.debt_to_gdp_pct + (borrowed / nation.gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
    } else if treasury_delta > 0.0 && nation.treasury_b < 0.0 {
        let repaid = treasury_delta.min(-nation.treasury_b);
        nation.debt_to_gdp_pct = round2(clamp(
            nation.debt_to_gdp_pct - (repaid / nation.gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
    }
    nation.treasury_b = next_treasury;
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    nation.stability_pct = round2(clamp(nation.stability_pct + law.stability, 0.0, 100.0));
    nation.healthcare_quality = round2(clamp(
        nation.healthcare_quality + law.healthcare,
        0.0,
        100.0,
    ));
    nation.education_quality = round2(clamp(
        nation.education_quality + law.research * 0.4,
        0.0,
        100.0,
    ));
    if law.id == "defense_modernization" {
        nation.military_strength = round2(clamp(nation.military_strength + 10.0, 0.0, 100.0));
    }
    nation.shift_groups(law.groups);
    nation.law_ids.push(law.id.to_string());
    if law.id == "nuclear_revival" {
        nation.nuclear_law = true;
    }
    Ok(true)
}

fn law_vote_bonus(nation: &NationEconomy) -> f64 {
    let mut bonus = 0.0;
    let mut seen = Vec::new();
    for person in &nation.politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        if seen.contains(&ministry) {
            continue;
        }
        seen.push(ministry);
        let comp = (person.competence - 50.0) / 50.0;
        let charm = (person.charisma - 50.0) / 50.0;
        let loyalty = if person.loyalty < 40.0 {
            0.55 + (person.loyalty / 40.0) * 0.45
        } else {
            1.0
        };
        let effect = if comp > 0.0 {
            comp * loyalty
        } else {
            comp * (2.0 - loyalty)
        };
        if ministry == Ministry::HeadOfGovernment {
            bonus += effect * 0.07 + charm * 0.04;
        }
        if person.traits.contains(&TraitId::IronChancellor) {
            bonus += 0.06;
        }
        if person.traits.contains(&TraitId::PopulistTribune) {
            bonus += 0.04;
        }
        if person.traits.contains(&TraitId::BackroomBroker) {
            bonus += 0.1;
        }
    }
    round2(clamp(bonus, -0.18, 0.3))
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::economy_for;

    #[test]
    fn italy_law_votes_match_typescript() {
        let mut nuclear = economy_for("380").expect("italy");
        let law = catalog()
            .iter()
            .find(|law| law.id == "nuclear_revival")
            .expect("nuclear");
        let (yes, no, abstain, pass) = forecast(&nuclear, law, 0.25);
        assert_eq!((yes, no, abstain, pass), (254, 18, 128, true));
        assert!(propose(&mut nuclear, true, "nuclear_revival", true).expect("vote"));
        assert_eq!(nuclear.political_capital, 40.0);
        assert_eq!(nuclear.treasury_b, 15.84);
        assert_eq!(nuclear.approval_pct, 52.19);
        assert!(nuclear.has_law("nuclear_revival"));

        let mut tax = economy_for("380").expect("italy");
        assert!(propose(&mut tax, true, "tax_wedge_cut", false).expect("vote"));
        assert_eq!(tax.political_capital, 56.0);
        assert_eq!(tax.treasury_b, 6.84);
        assert_eq!(tax.approval_pct, 55.06);

        let mut grid = economy_for("380").expect("italy");
        assert!(propose(&mut grid, true, "green_grid_act", false).expect("vote"));
        assert_eq!(grid.treasury_b, 10.84);
        assert_eq!(grid.education_quality, 75.6);
        assert_eq!(grid.approval_pct, 51.55);

        let mut national = economy_for("380").expect("italy");
        assert!(propose(&mut national, true, "nationalize_grid", false).expect("vote"));
        assert_eq!(national.political_capital, 46.0);
        assert_eq!(national.stability_pct, 74.0);
        assert_eq!(national.approval_pct, 51.7);
    }
}
