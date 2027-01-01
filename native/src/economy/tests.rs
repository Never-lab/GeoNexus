//! Issues #240, #241 and #243.

use super::*;
use crate::war::ActiveWars;

fn world_now() -> Vec<NationEconomy> {
    world_isos()
        .map(|iso| economy_for(iso).expect(iso))
        .collect()
}

fn player<'a>(nations: &'a [NationEconomy], iso: &str) -> &'a NationEconomy {
    nations.iter().find(|n| n.iso_num == iso).expect(iso)
}

fn index_of(nations: &[NationEconomy], iso: &str) -> usize {
    nations.iter().position(|n| n.iso_num == iso).expect(iso)
}

fn close_month(nation: &mut NationEconomy, day: u32, month: u8) {
    nation.settle_month(
        &GlobalMarket::default(),
        day,
        month,
        TreatyMods::default(),
        true,
        false,
        &mut || 1.0,
    );
}

fn maneuver(
    nations: &mut [NationEconomy],
    iso: &str,
    day: u32,
    field: &str,
    step: f64,
) -> ManeuverOutcome {
    let nation = player(nations, iso);
    let current = tax_rate_of(nation, field)
        .or_else(|| budget_rate_of(nation, field))
        .expect(field);
    let mut draft = TaxManeuverDraft::default();
    draft.set(field, current + step);
    confirm_tax_maneuver(
        iso,
        nations,
        &GlobalMarket::default(),
        &ActiveWars::default(),
        &DiplomacyState::default(),
        day,
        &draft,
        true,
    )
    .expect(field)
}

#[test]
fn issue240_budget_maneuvers_never_cost_political_capital() {
    for iso in ["380", "076"] {
        let mut nations = world_now();
        let index = index_of(&nations, iso);
        nations[index].political_capital = 0.0;
        for day in 0..6 {
            maneuver(&mut nations, iso, day, "income", 0.5);
            maneuver(&mut nations, iso, day, "infrastructure", -0.1);
        }
        assert_eq!(nations[index].political_capital, 0.0, "{iso}");
    }
}

#[test]
fn issue240_brazil_regenerates_no_less_than_italy_at_equal_stability() {
    let gain = |nation: &NationEconomy| {
        monthly_political_capital_gain(
            60.0,
            nation.has_law("electoral_stability"),
            nation.cab_political_capital,
        )
    };
    let nations = world_now();
    let (italy, brazil) = (player(&nations, "380"), player(&nations, "076"));
    assert!(
        gain(brazil) >= gain(italy),
        "Brazil {} < Italy {}",
        gain(brazil),
        gain(italy)
    );
}

#[test]
fn issue240_close_reforms_cost_more_and_then_the_price_comes_back() {
    let mut nations = world_now();
    let index = index_of(&nations, "076");
    let nation = &mut nations[index];
    assert_eq!(nation.reform_cost(20.0, 0), 20.0);
    nation.reform_days = vec![0, 5];
    assert_eq!(nation.reform_cost(20.0, 10), 40.0);
    assert_eq!(nation.fatigue_days_left(10), 20);
    assert_eq!(nation.reform_cost(20.0, 30), 30.0);
    assert_eq!(nation.reform_cost(20.0, 35), 20.0);
    nation.reform_days = vec![0; 9];
    assert_eq!(nation.fatigue_multiplier(1), 2.5);
}

#[test]
fn issue241_split_welfare_keeps_opening_totals_and_old_saves_load() {
    for nation in world_now() {
        let parts: f64 = WELFARE_FIELDS
            .iter()
            .map(|field| nation.welfare_item(field).expect(field))
            .sum();
        assert!((parts - nation.budget_welfare).abs() < 1e-9);
        for group in &nation.social_groups {
            assert_eq!(nation.welfare_felt(Some(group.id)), nation.budget_welfare);
        }
    }
    let italy = economy_for("380").expect("Italy");
    let mut value = serde_json::to_value(&italy).expect("json");
    let object = value.as_object_mut().expect("object");
    for field in [
        "welfare_mix",
        "reform_days",
        "monthly_energy_sales_b",
        "sector_boost",
        "sector_plans",
        "month_terms",
        "month_report",
    ] {
        object.remove(field).expect(field);
    }
    let old: NationEconomy = serde_json::from_value(value).expect("old save");
    assert_eq!(old.budget_welfare, italy.budget_welfare);
    assert_eq!(old.welfare_item("pensions"), italy.welfare_item("pensions"));
}

#[test]
fn issue241_each_welfare_item_moves_only_its_own_amount() {
    let mut italy = economy_for("380").expect("Italy");
    let total = italy.budget_welfare;
    let business = italy.welfare_item("business_aid").expect("aid");
    let pensions = italy.welfare_item("pensions").expect("pensions");
    assert!(italy.set_welfare_item("business_aid", business + 1.0));
    assert!((italy.budget_welfare - total - 1.0).abs() < 1e-9);
    assert!((italy.welfare_item("pensions").unwrap() - pensions).abs() < 1e-9);
    assert!(italy.welfare_felt(Some(SocialGroupId::Retirees)) - total < 1e-9);
}

#[test]
fn issue241_surplus_energy_is_sold_every_month() {
    let sales_at = |ratio: f64| {
        let mut nation = economy_for("380").expect("Italy");
        nation.recalculate(&GlobalMarket::default(), 0, 0, TreatyMods::default());
        nation.nexus_reserve_bonus = ratio - nation.energy_reserve_ratio;
        close_month(&mut nation, 30, 0);
        assert!((nation.energy_reserve_ratio - ratio).abs() < 0.05);
        let terms = nation.balance_terms();
        assert!(terms
            .iter()
            .any(|(label, value)| *label == "Vendita di energia" && *value > 0.0));
        nation.monthly_energy_sales_b
    };
    let (small, large) = (sales_at(1.20), sales_at(2.00));
    assert!(small > 0.0 && large > small, "{small} {large}");
}

#[test]
fn issue241_the_balance_terms_add_up_to_the_balance() {
    for mut nation in world_now() {
        close_month(&mut nation, 30, 0);
        let sum = report::total(&nation.balance_terms());
        assert!(
            (sum - nation.monthly_balance_b).abs() < 0.05,
            "{}: {sum} {}",
            nation.name,
            nation.monthly_balance_b
        );
    }
}

#[test]
fn issue241_the_month_report_names_the_measure_that_weighed() {
    let mut nations = world_now();
    let index = index_of(&nations, "076");
    close_month(&mut nations[index], 30, 0);
    assert!(nations[index].month_report.is_empty());
    maneuver(&mut nations, "076", 31, "excise", 10.0);
    close_month(&mut nations[index], 60, 1);
    let report = &nations[index].month_report;
    let names: Vec<&str> = report.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(
        names,
        ["Saldo mensile", "Inflazione", "Crescita", "Consenso"]
    );
    let excise = tax_field_label("excise");
    let inflation = &report[1];
    let cause = inflation
        .causes
        .iter()
        .find(|(label, _)| label == excise)
        .expect("excise among the causes");
    assert!((cause.1 - 10.0 * 0.03 * 0.38).abs() < 1e-9);
    for metric in report {
        assert!(metric
            .causes
            .windows(2)
            .all(|pair| pair[0].1.abs() >= pair[1].1.abs()));
    }
}

#[test]
fn issue241_expected_effects_read_in_plain_words() {
    let italy = economy_for("380").expect("Italy");
    let mut draft = TaxManeuverDraft::default();
    draft.set("pensions", italy.welfare_item("pensions").unwrap() + 2.0);
    let effects = expected_effects(
        &italy,
        &GlobalMarket::default(),
        0,
        0,
        &draft.changes(&italy),
    );
    assert!(effects.annual_balance_b < 0.0);
    let sentence = effects.sentence();
    assert!(sentence.contains("di deficit in più l’anno"), "{sentence}");
    assert!(sentence.contains("consenso pensionati +"), "{sentence}");
}

#[test]
fn issue243_investment_grows_manufacturing_month_by_month() {
    let mut nation = economy_for("380").expect("Italy");
    nation.treasury_b = 500.0;
    let mut idle = nation.clone();
    nation.start_sector_plan(1).expect("plan");
    assert!(nation.start_sector_plan(1).is_err());
    let cost = nation.investment_cost_b();
    assert!(cost > 0.0);
    for month in 1..=PLAN_MONTHS {
        close_month(&mut nation, month * 30, (month % 12) as u8);
        close_month(&mut idle, month * 30, (month % 12) as u8);
        let plan = nation.sector_plan(1).expect("plan");
        assert_eq!(plan.production.len() as u32, month + 1);
    }
    assert_eq!(nation.investment_cost_b(), 0.0);
    assert!((nation.sector_growth(1) - 0.18).abs() < 1e-9);
    assert!(
        nation.resources[MANUFACTURING].production > idle.resources[MANUFACTURING].production * 1.1
    );
    assert!(nation.treasury_b < idle.treasury_b + cost * 12.0);
}

#[test]
fn issue243_a_plan_can_be_cancelled_and_needs_cash() {
    let mut nation = economy_for("380").expect("Italy");
    nation.treasury_b = 500.0;
    nation.start_sector_plan(0).expect("plan");
    close_month(&mut nation, 30, 0);
    assert!(nation.cancel_sector_plan(0));
    assert_eq!(nation.investment_cost_b(), 0.0);
    assert!(nation.sector_growth(0) > 0.0);
    nation.treasury_b = 0.0;
    assert!(nation.start_sector_plan(2).is_err());
}

mod hubs {
    use super::*;
    use crate::countries::{load_countries, CountryLandIndex};

    const BARI: (f32, f32) = (41.05, 16.85);
    const MILAN: (f32, f32) = (45.3, 9.3);

    fn land() -> CountryLandIndex {
        CountryLandIndex::from_shapes(&load_countries().expect("countries"))
    }

    #[test]
    fn a_port_needs_the_coast_and_an_airport_does_not() {
        let (land, mut nations) = (land(), world_now());
        let mut build = |kind, site, government| {
            build_player_hub("380", &mut nations, kind, site, government, &land)
        };
        assert!(build(HubKind::Port, BARI, false).is_err());
        assert!(build(HubKind::Port, MILAN, true)
            .unwrap_err()
            .contains("costa"));
        assert!(
            build(HubKind::Port, (40.0, 12.0), true).is_err(),
            "open sea"
        );
        assert!(
            build(HubKind::Airport, (48.5, 2.5), true).is_err(),
            "France"
        );
        build(HubKind::Port, BARI, true).expect("port");
        build(HubKind::Airport, MILAN, true).expect("airport");
        assert!(build(HubKind::Port, BARI, true).unwrap_err().contains("km"));
        assert_eq!(nations[index_of(&nations, "380")].hubs.len(), 2);
    }

    #[test]
    fn a_hub_costs_money_and_pays_only_once_open() {
        let (land, mut nations) = (land(), world_now());
        let italy = index_of(&nations, "380");
        let before = nations[italy].treasury_b;
        build_player_hub("380", &mut nations, HubKind::Port, BARI, true, &land).expect("port");
        let nation = &mut nations[italy];
        assert!((before - nation.treasury_b - 4.0).abs() < 0.011);
        assert_eq!(nation.hub_income_b(), 0.0);
        let days = nation.hubs[0].build_days_left;
        for day in 1..=days {
            assert_eq!(nation.advance_hubs().len(), usize::from(day == days));
        }
        assert!(nation.hub_income_b() > 0.0);
        assert!(nation.hub_growth_points(HubKind::Port) > 0.0);
        let revenue = nation.monthly_revenue_b;
        nation.recalculate(&GlobalMarket::default(), 0, 0, TreatyMods::default());
        assert!(nation.monthly_revenue_b > revenue);
    }

    #[test]
    fn a_lost_partner_closes_the_route_until_another_is_found() {
        let (land, mut nations) = (land(), world_now());
        build_player_hub("380", &mut nations, HubKind::Port, BARI, true, &land).expect("port");
        let italy = index_of(&nations, "380");
        let nation = &mut nations[italy];
        nation.hubs[0].build_days_left = 0;
        let lost = nation.hubs[0].partner_iso.clone().expect("partner");
        nation.partner_isos.retain(|iso| *iso != lost);
        assert!(!nation.hub_is_open(&nation.hubs[0]));
        nation.reroute_hubs();
        assert!(nation.hub_is_open(&nation.hubs[0]));
        assert_ne!(nation.hubs[0].partner_iso, Some(lost));
    }

    #[test]
    fn saves_without_hubs_load_and_new_ones_keep_them() {
        let (land, mut nations) = (land(), world_now());
        build_player_hub("380", &mut nations, HubKind::Port, BARI, true, &land).expect("port");
        let italy = player(&nations, "380");
        let mut data = serde_json::to_value(italy).expect("write");
        let same: NationEconomy = serde_json::from_value(data.clone()).expect("read");
        assert_eq!(same.hubs, italy.hubs);
        data.as_object_mut().expect("object").remove("hubs");
        let old: NationEconomy = serde_json::from_value(data).expect("old save");
        assert!(old.hubs.is_empty());
    }
}
