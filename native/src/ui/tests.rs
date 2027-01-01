use super::*;

/// From afar the badge shrinks to a mark instead of covering Belarus (#181).
#[test]
fn front_badge_shrinks_when_it_would_cover_a_country() {
    let width = 125.0;
    // 900 px of window: 45 and then 120 degrees of ground.
    assert!(front_badge_fits(width, 900.0 / 45.0));
    assert!(!front_badge_fits(width, 900.0 / 120.0));
    assert!(!front_badge_fits(width, 0.0));
}

/// The badge of a front stays next to it, on the given side only (#181).
#[test]
fn front_badge_stays_beside_the_line_without_covering_the_other_side() {
    let anchor = egui::pos2(400.0, 300.0);
    let size = egui::vec2(170.0, 20.0);
    for step in 0..36 {
        let lean = egui::Vec2::angled(step as f32 * std::f32::consts::TAU / 36.0);
        let pill = front_badge_rect(anchor, lean, size);
        let gap = pill.distance_to_pos(anchor);
        assert!((13.9..=19.9).contains(&gap), "{lean:?}: {gap}");
        assert!((pill.center() - anchor).normalized().dot(lean) > 0.999);
    }
}

#[test]
fn start_menu_defaults_to_main_view_and_government_role() {
    let menu = StartMenuState::default();
    assert_eq!(menu.view, StartMenuView::Main);
    assert!(menu.role_government);
    assert!(menu.search.is_empty());
    assert_eq!(StartMenuView::default(), StartMenuView::Main);
}

#[test]
fn start_menu_nation_filter_matches_web_contract() {
    let briefs = crate::economy::world_briefs();
    let featured = filter_menu_nations(&briefs, "");
    assert_eq!(featured.len(), FEATURED_NATIONS.len());
    for (index, iso) in FEATURED_NATIONS.iter().enumerate() {
        assert_eq!(featured[index].iso_num, *iso);
    }
    let italy = filter_menu_nations(&briefs, "italia");
    assert_eq!(italy.first().map(|b| b.iso_num.as_str()), Some("380"));
    assert!(!filter_menu_nations(&briefs, "europa").is_empty());
    let all = filter_menu_nations(&briefs, "a");
    assert!(all.len() <= 18);
    assert!(all.windows(2).all(|pair| pair[0].gdp_b >= pair[1].gdp_b));
}

#[test]
fn hud_kpi_states_match_web_thresholds_on_day0_and_edges() {
    let mut italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let cred = 78.0;
    assert_eq!(
        hud_chip_state(HudKpi::Gdp, &italy, cred),
        HudChipState::Neutral
    );
    assert_eq!(
        hud_chip_state(HudKpi::Treasury, &italy, cred),
        HudChipState::Warn
    );
    assert_eq!(
        hud_chip_state(HudKpi::DebtSpread, &italy, cred),
        HudChipState::Neutral
    );
    assert_eq!(
        hud_chip_state(HudKpi::Credibility, &italy, cred),
        HudChipState::Ok
    );
    // Issue #135: unified energy severity across HUD, Stato, and Energia:
    // Day-0 Italy is at ~98% (< 102%, >= 96%), so it is Warn rather than Ok.
    assert_eq!(
        hud_chip_state(HudKpi::Energy, &italy, cred),
        HudChipState::Warn
    );
    assert_eq!(
        hud_chip_state(HudKpi::Approval, &italy, cred),
        HudChipState::Ok
    );

    italy.monthly_balance_b = -4.0;
    assert_eq!(
        hud_chip_state(HudKpi::Treasury, &italy, cred),
        HudChipState::Neutral
    );
    italy.monthly_balance_b = -4.01;
    assert_eq!(
        hud_chip_state(HudKpi::Treasury, &italy, cred),
        HudChipState::Warn
    );

    italy.spread_bps = 150.0;
    assert_eq!(
        hud_chip_state(HudKpi::DebtSpread, &italy, cred),
        HudChipState::Neutral
    );
    italy.spread_bps = 150.01;
    assert_eq!(
        hud_chip_state(HudKpi::DebtSpread, &italy, cred),
        HudChipState::Warn
    );
    italy.spread_bps = 220.0;
    assert_eq!(
        hud_chip_state(HudKpi::DebtSpread, &italy, cred),
        HudChipState::Warn
    );
    italy.spread_bps = 220.01;
    assert_eq!(
        hud_chip_state(HudKpi::DebtSpread, &italy, cred),
        HudChipState::Danger
    );

    assert_eq!(
        hud_chip_state(HudKpi::Credibility, &italy, 34.0),
        HudChipState::Danger
    );
    assert_eq!(
        hud_chip_state(HudKpi::Credibility, &italy, 54.0),
        HudChipState::Warn
    );
    assert_eq!(
        hud_chip_state(HudKpi::Credibility, &italy, 55.0),
        HudChipState::Ok
    );

    italy.energy_reserve_ratio = 1.02;
    assert_eq!(
        hud_chip_state(HudKpi::Energy, &italy, cred),
        HudChipState::Ok
    );
    italy.energy_reserve_ratio = 0.98;
    assert_eq!(
        hud_chip_state(HudKpi::Energy, &italy, cred),
        HudChipState::Warn
    );
    italy.energy_reserve_ratio = 0.96;
    assert_eq!(
        hud_chip_state(HudKpi::Energy, &italy, cred),
        HudChipState::Warn
    );
    italy.energy_reserve_ratio = 0.959;
    assert_eq!(
        hud_chip_state(HudKpi::Energy, &italy, cred),
        HudChipState::Danger
    );

    italy.approval_pct = 48.0;
    assert_eq!(
        hud_chip_state(HudKpi::Approval, &italy, cred),
        HudChipState::Ok
    );
    italy.approval_pct = 47.99;
    assert_eq!(
        hud_chip_state(HudKpi::Approval, &italy, cred),
        HudChipState::Warn
    );
    italy.approval_pct = 38.0;
    assert_eq!(
        hud_chip_state(HudKpi::Approval, &italy, cred),
        HudChipState::Warn
    );
    italy.approval_pct = 37.99;
    assert_eq!(
        hud_chip_state(HudKpi::Approval, &italy, cred),
        HudChipState::Danger
    );
}

#[test]
fn hud_kpi_content_and_tabs_match_web() {
    let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let cred = 78.0;
    assert_eq!(HudKpi::Gdp.tab(), UiTab::Economy);
    assert_eq!(HudKpi::Treasury.tab(), UiTab::Economy);
    assert_eq!(HudKpi::DebtSpread.tab(), UiTab::Economy);
    assert_eq!(HudKpi::Credibility.tab(), UiTab::Politics);
    assert_eq!(HudKpi::Energy.tab(), UiTab::Energy);
    assert_eq!(HudKpi::Approval.tab(), UiTab::Politics);

    let (main, extra) = hud_kpi_content(HudKpi::Gdp, &italy, cred);
    assert_eq!(main, format_billions(italy.gdp_b));
    let (growth, growth_color) = extra.expect("gdp growth sub-value");
    assert_eq!(
        growth,
        format!(
            "{}{:.1}%",
            if italy.gdp_growth_pct >= 0.0 { "+" } else { "" },
            italy.gdp_growth_pct
        )
    );
    assert_eq!(
        growth_color,
        if italy.gdp_growth_pct >= 0.0 {
            crate::theme::TEXT_OK
        } else {
            crate::theme::TEXT_DANGER
        }
    );
    let (treasury, bal) = hud_kpi_content(HudKpi::Treasury, &italy, cred);
    assert_eq!(treasury, format_billions(italy.treasury_b));
    assert!(bal.expect("monthly balance").0.ends_with("/m"));

    let (debt, spread) = hud_kpi_content(HudKpi::DebtSpread, &italy, cred);
    assert_eq!(debt, format!("{:.0}%", italy.debt_to_gdp_pct));
    assert_eq!(
        spread.expect("spread").0,
        format!("{:.0} pb", italy.spread_bps.round())
    );
    let (cred_val, cred_sub) = hud_kpi_content(HudKpi::Credibility, &italy, cred);
    assert_eq!(cred_val, "78");
    assert_eq!(cred_sub.expect("cred sub").0, "/100");

    let (energy, gw_margin) = hud_kpi_content(HudKpi::Energy, &italy, cred);
    assert_eq!(
        energy,
        format!("{:.0}%", (italy.energy_reserve_ratio * 100.0).round())
    );
    assert!(gw_margin.expect("gw margin").0.ends_with(" GW"));

    let snapshot = crate::economy::opening_snapshot("380", true);
    let wars = crate::war::ActiveWars::default();
    let diplomacy = crate::diplomacy::DiplomacyState::default();
    let breakdowns =
        crate::economy::compute_nation_breakdowns(&italy, &snapshot.nations, &wars, &diplomacy, 0);
    for kpi in HudKpi::ALL {
        let breakdown = kpi.breakdown(&breakdowns, cred);
        assert!(!breakdown.title.is_empty());
        assert!(!breakdown.factors.is_empty());
    }
}

fn causal_base() -> CausalInputs {
    CausalInputs {
        energy_ratio: 1.05,
        oil_shortage_pct: 0.0,
        electricity_price_idx: 105.0,
        inflation_pct: 2.0,
        approval_pct: 55.0,
        unrest_pct: 20.0,
        active_strikes: 0,
        energy_supply_gw: 45.0,
        energy_demand_gw: 43.0,
        vat_tax: 22.0,
    }
}

#[test]
fn causal_chain_thresholds_match_web_overview() {
    let nodes = causal_chain_nodes(&causal_base());
    assert_eq!(nodes.len(), 5);
    assert!(nodes.iter().all(|node| node.level == CausalLevel::Ok));
    assert_eq!(
        causal_footer_text(&nodes),
        "Filiera nazionale in equilibrio: nessun collo di bottiglia critico rilevato."
    );

    let mut input = causal_base();
    input.energy_ratio = 1.019;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Warn);
    input.energy_ratio = 1.02;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Ok);
    input.energy_ratio = 0.959;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Critical);
    input.energy_ratio = 1.05;
    input.oil_shortage_pct = 3.0;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Ok);
    input.oil_shortage_pct = 3.01;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Warn);
    input.oil_shortage_pct = 12.01;
    assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Critical);

    let mut input = causal_base();
    input.electricity_price_idx = 109.4;
    assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Ok);
    input.electricity_price_idx = 110.0;
    assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Warn);
    input.electricity_price_idx = 127.9;
    assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Critical);

    let mut input = causal_base();
    input.inflation_pct = 3.19;
    assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Ok);
    input.inflation_pct = 3.2;
    assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Warn);
    input.inflation_pct = 5.0;
    assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Critical);

    let mut input = causal_base();
    input.approval_pct = 50.0;
    assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Ok);
    input.approval_pct = 49.99;
    assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Warn);
    input.approval_pct = 41.99;
    assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Critical);

    let mut input = causal_base();
    input.unrest_pct = 33.9;
    assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Ok);
    input.unrest_pct = 34.0;
    assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Warn);
    input.unrest_pct = 50.0;
    assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Critical);
    input.unrest_pct = 20.0;
    input.active_strikes = 1;
    let strike_node = &causal_chain_nodes(&input)[4];
    assert_eq!(strike_node.level, CausalLevel::Critical);
    assert_eq!(strike_node.value, "1 attivo");
    input.active_strikes = 2;
    assert_eq!(causal_chain_nodes(&input)[4].value, "2 attivi");
}

#[test]
fn causal_chain_matches_italy_day0_values() {
    let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let inputs = causal_inputs(&italy);
    let nodes = causal_chain_nodes(&inputs);
    let values: Vec<&str> = nodes.iter().map(|node| node.value.as_str()).collect();
    assert_eq!(values, vec!["98%", "Indice 121", "2.1%", "50%", "24%"]);
    // Live Italia Day-0 has oil shortage > 12%, so Gas & Rete is critical
    // (web rule: energy < 0.96 || oilShortage > 12) while the displayed
    // coverage value stays 98%.
    assert!(inputs.oil_shortage_pct > 12.0);
    assert!(nodes[0].hint.contains("Carenza gas"));
    let levels: Vec<CausalLevel> = nodes.iter().map(|node| node.level).collect();
    assert_eq!(
        levels,
        vec![
            CausalLevel::Critical,
            CausalLevel::Warn,
            CausalLevel::Ok,
            CausalLevel::Warn,
            CausalLevel::Ok
        ]
    );
    assert_eq!(causal_bottlenecks(&nodes).len(), 3);
    assert_eq!(
        causal_footer_text(&nodes),
        "Pressione attiva su: Gas & Rete (98%) · Bollette (Indice 121) · Famiglie (50%)"
    );
    let tabs: Vec<UiTab> = nodes.iter().map(|node| node.tab).collect();
    assert_eq!(
        tabs,
        vec![
            UiTab::Energy,
            UiTab::Energy,
            UiTab::Economy,
            UiTab::Politics,
            UiTab::Politics
        ]
    );
}

#[test]
fn overview_kpi_cards_thresholds_and_titles() {
    let mut economy = crate::economy::opening_nation_for("380", "380").expect("italy");
    let card = |cards: &[OverviewKpiCard], label: &str| {
        cards
            .iter()
            .find(|card| card.label == label)
            .cloned()
            .expect("card")
    };
    let bad = parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER);
    let warn = parse_hex_color("#dec084", crate::theme::TEXT_WARN);
    // Healthy values stay neutral: colour only flags a problem.
    let good = crate::theme::TEXT_PRIMARY;

    economy.inflation_pct = 5.0;
    assert_eq!(card(&overview_kpi_cards(&economy), "Inflazione").color, bad);
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Inflazione").value,
        "5.0%"
    );
    economy.inflation_pct = 3.2;
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Inflazione").color,
        warn
    );
    economy.inflation_pct = 3.19;
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Inflazione").color,
        good
    );

    economy.unemployment_pct = 10.0;
    assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, bad);
    economy.unemployment_pct = 7.5;
    assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, warn);
    economy.unemployment_pct = 7.49;
    assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, good);

    economy.stability_pct = 44.9;
    assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, bad);
    economy.stability_pct = 45.0;
    assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, warn);
    economy.stability_pct = 65.0;
    assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, good);

    economy.monthly_balance_b = 0.0;
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Saldo / mese").color,
        good
    );
    economy.monthly_balance_b = -5.0;
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Saldo / mese").color,
        warn
    );
    economy.monthly_balance_b = -5.01;
    assert_eq!(
        card(&overview_kpi_cards(&economy), "Saldo / mese").color,
        bad
    );
    let cards = overview_kpi_cards(&economy);
    assert_eq!(
        card(&cards, "Saldo / mese").value,
        format_signed_billions(-5.01)
    );
    assert!(card(&cards, "Saldo / mese").title.contains("Entrate +"));
}

#[test]
fn tooltip_anchor_flips_with_available_space_and_clamps_in_viewport() {
    let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 720.0));
    let (pos, pivot) = tooltip_anchor(egui::pos2(100.0, 100.0), viewport);
    assert_eq!(pivot, egui::Align2::LEFT_TOP);
    assert_eq!(pos, egui::pos2(114.0, 114.0));
    let (pos, pivot) = tooltip_anchor(egui::pos2(1200.0, 100.0), viewport);
    assert_eq!(pivot, egui::Align2::RIGHT_TOP);
    assert_eq!(pos, egui::pos2(1186.0, 114.0));
    let (pos, pivot) = tooltip_anchor(egui::pos2(100.0, 700.0), viewport);
    assert_eq!(pivot, egui::Align2::LEFT_BOTTOM);
    assert_eq!(pos, egui::pos2(114.0, 686.0));
    let (pos, pivot) = tooltip_anchor(egui::pos2(1200.0, 700.0), viewport);
    assert_eq!(pivot, egui::Align2::RIGHT_BOTTOM);
    assert_eq!(pos, egui::pos2(1186.0, 686.0));

    // Real Area with constrain_to clamps the measured tooltip in the viewport.
    let ctx = egui::Context::default();
    let small = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(420.0, 300.0));
    let pointer = egui::pos2(410.0, 290.0);
    let (pos, pivot) = tooltip_anchor(pointer, small);
    let mut last_rect = egui::Rect::NOTHING;
    for _ in 0..2 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(small),
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx().clone();
                let area = egui::Area::new(egui::Id::new("tooltip-clamp-test"))
                    .order(egui::Order::Tooltip)
                    .interactable(false)
                    .fixed_pos(pos)
                    .pivot(pivot)
                    .constrain_to(small)
                    .show(&ctx, |ui| {
                        ui.set_width(220.0);
                        ui.label("Tooltip di prova\nRiga 2\nRiga 3\nRiga 4\nRiga 5");
                    });
                last_rect = area.response.rect;
            },
        );
        output.textures_delta.clear();
    }
    assert!(
        last_rect.min.x >= small.min.x - 0.5
            && last_rect.min.y >= small.min.y - 0.5
            && last_rect.max.x <= small.max.x + 0.5
            && last_rect.max.y <= small.max.y + 0.5,
        "tooltip rect {last_rect:?} not clamped inside {small:?}"
    );
}

#[test]
fn every_window_blocks_the_game_through_one_condition() {
    #[derive(Default)]
    struct Open {
        overlay: UiOverlayState,
        gov_ui: GovernmentUiState,
        events: EventState,
        mandate: MandateState,
        nexus: crate::nexus::NexusState,
        wars: ActiveWars,
    }
    let blocked = |open: fn(&mut Open)| {
        let mut state = Open::default();
        open(&mut state);
        let decision = decision_pending(&state.events, &state.mandate, &state.nexus, &state.wars);
        let game = game_blocked_by_window(
            &state.overlay,
            &state.gov_ui,
            &state.events,
            &state.mandate,
            &state.nexus,
            &state.wars,
        );
        (decision, game)
    };
    assert_eq!(blocked(|_| {}), (false, false));
    // Menus and dialogs opened by the player.
    let dialogs: [fn(&mut Open); 6] = [
        |s| s.overlay.pause_open = true,
        |s| s.overlay.settings_open = true,
        |s| s.overlay.save_load_open = true,
        |s| s.overlay.treaty_negotiator_iso = Some("076".into()),
        |s| s.gov_ui.dossier = Some("minister".into()),
        |s| s.gov_ui.replace_ministry = Some(Ministry::Economy),
    ];
    for open in dialogs {
        assert_eq!(blocked(open), (false, true));
    }
    // Windows that wait for an answer.
    let decisions: [fn(&mut Open); 5] = [
        |s| s.wars.fronts[0].log.prompt = true,
        |s| {
            s.wars.aftermath.recap = Some(crate::peace::WarRecap {
                enemy: "434".into(),
                days: 40,
                cost_b: 1.0,
                forces_lost: 2.0,
                front: 10.0,
                approval_change: None,
                outcome: String::new(),
            });
        },
        |s| {
            s.events.pending = Some(crate::events::PendingEvent {
                template_id: "test".into(),
                title: "Crisi".into(),
                description: String::new(),
                opposition: false,
                choices: Vec::new(),
            });
        },
        |s| s.mandate.council.open = true,
        |s| {
            s.nexus.pending_call = Some(crate::nexus::RedPhoneCall {
                id: "test".into(),
                kicker: String::new(),
                title: String::new(),
                speaker_iso: "840".into(),
                speaker_ministry: None,
                quote: String::new(),
                context: String::new(),
                chokepoint: None,
                choices: Vec::new(),
            });
        },
    ];
    for open in decisions {
        assert_eq!(blocked(open), (true, true));
    }
}

#[test]
fn enter_loaded_world_keeps_drawer_open_and_pause() {
    let mut overlay = UiOverlayState {
        pause_open: true,
        save_load_open: true,
        drawer_open: false,
        ..Default::default()
    };
    let mut speed = ClockSpeed {
        speed: GameSpeed::X4,
        hour: 9,
        carry_secs: 0.2,
    };
    enter_loaded_world(&mut overlay, &mut speed, 14);
    assert_eq!(speed.speed, GameSpeed::Paused);
    assert_eq!(speed.hour, 14);
    assert_eq!(speed.carry_secs, 0.0);
    assert!(overlay.drawer_open);
    assert!(!overlay.pause_open);
    assert!(!overlay.save_load_open);
    assert!(!overlay.settings_open);
    assert_eq!(overlay.pause_last_running_speed, GameSpeed::X1);
}

#[test]
fn map_cursor_shows_what_can_be_clicked() {
    use egui::CursorIcon::{Crosshair, PointingHand};
    assert_eq!(map_cursor_icon(false, true, false), Some(PointingHand));
    assert_eq!(map_cursor_icon(true, true, false), Some(Crosshair));
    assert_eq!(map_cursor_icon(false, false, false), None);
    assert_eq!(map_cursor_icon(false, true, true), None);
}

#[test]
fn switch_map_view_clears_hover_but_keeps_selection() {
    let mut view = NextState::<MapView>::default();
    let mut focus = NationFocus {
        hovered: Some("276".into()),
        hovered_province: Some("Bayern".into()),
        hovered_province_index: None,
        selected: Some("380".into()),
    };
    switch_map_view(&mut view, MapView::Map, &mut focus);
    assert!(matches!(view, NextState::PendingIfDifferent(MapView::Map)));
    assert_eq!(focus.hovered, None);
    assert_eq!(focus.hovered_province, None);
    assert_eq!(focus.selected.as_deref(), Some("380"));
}

#[test]
fn floating_shell_geometry_matches_web_clamps_and_offsets() {
    assert_eq!(drawer_width(1000.0), 540.0);
    assert!((drawer_width(1400.0) - 560.0).abs() < 0.01);
    assert_eq!(drawer_width(1600.0), 640.0);
    assert_eq!(drawer_width(1920.0), 660.0);
    assert_eq!(inspector_width(900.0), 348.0);
    assert_eq!(inspector_width(1000.0), 400.0);
    assert_eq!(inspector_width(1920.0), 400.0);
    assert_eq!(rail_area_offset(), [12.0, 72.0]);
    assert_eq!(drawer_area_offset(), [108.0, 72.0]);
    assert_eq!(dock_area_offset(), [-12.0, -48.0]);
    assert_eq!(inspector_area_offset(), [-12.0, 72.0]);
    assert_eq!(rail_max_height(660.0), 524.0);
    assert_eq!(rail_max_height(900.0), 764.0);
    assert_eq!(drawer_height(900.0), 780.0);
    assert_eq!(inspector_max_height(900.0), 680.0);
    assert_eq!(drawer_footer_height(0.0), 0.0);
    assert_eq!(drawer_footer_height(14.0), 39.0);
}

#[test]
fn rail_icons_and_alerts_match_web_items() {
    assert_eq!(rail_icon(UiTab::State), Icon::Activity);
    assert_eq!(rail_icon(UiTab::Government), Icon::Landmark);
    assert_eq!(rail_icon(UiTab::Economy), Icon::BarChart3);
    assert_eq!(rail_icon(UiTab::Energy), Icon::Zap);
    assert_eq!(rail_icon(UiTab::Politics), Icon::Scale);
    assert_eq!(rail_icon(UiTab::World), Icon::Globe);
    assert_eq!(rail_icon(UiTab::War), Icon::Swords);
    assert_eq!(rail_icon(UiTab::Intelligence), Icon::Eye);
    assert_eq!(rail_icon(UiTab::News), Icon::Newspaper);
    let alerts = RailAlerts {
        state_count: 1,
        state_reason: Some("allerta crisi".to_string()),
        government_count: 1,
        government_reason: Some("1 dicastero/i vacanti".to_string()),
        economy_count: 1,
        economy_reason: Some("saldo mensile negativo".to_string()),
        energy_count: 1,
        energy_reason: Some("copertura rete 94%".to_string()),
        politics_count: 1,
        politics_reason: Some("scioperi attivi".to_string()),
        world_proposals: 2,
        war_count: 1,
        war_reason: Some("1 fronte/i attivo/i".to_string()),
        intel_count: 1,
        intel_reason: Some("1 operazione/i in corso".to_string()),
        news_unread: 3,
    };
    assert!(alerts.alert_for(UiTab::State));
    assert!(alerts.alert_for(UiTab::Government));
    assert!(alerts.alert_for(UiTab::Economy));
    assert!(alerts.alert_for(UiTab::Energy));
    assert!(alerts.alert_for(UiTab::Politics));
    assert!(alerts.alert_for(UiTab::World));
    assert!(alerts.alert_for(UiTab::War));
    assert!(alerts.alert_for(UiTab::Intelligence));
    assert!(alerts.alert_for(UiTab::News));
    assert_eq!(alerts.count_for(UiTab::News), 3);
    assert_eq!(
        alerts.tooltip_for(UiTab::World),
        "Mondo, Trattati & Vertici (Alt+6) — 2 proposte diplomatiche in arrivo"
    );
    let single = RailAlerts {
        world_proposals: 1,
        ..Default::default()
    };
    assert_eq!(
        single.tooltip_for(UiTab::World),
        "Mondo, Trattati & Vertici (Alt+6) — 1 proposta diplomatica in arrivo"
    );
    let quiet = RailAlerts::default();
    assert_eq!(
        quiet.tooltip_for(UiTab::World),
        "Mondo, Trattati & Vertici (Alt+6)"
    );
    assert_eq!(quiet.tooltip_for(UiTab::News), "Notizie (Alt+9)");
}

#[test]
fn block_one_helpers_difficulty_parties_and_news_targets() {
    let usa = crate::economy::opening_nation_for("840", "840").expect("usa");
    let ita = crate::economy::opening_nation_for("380", "380").expect("italy");
    let (usa_diff, _) = nation_difficulty(&usa, false);
    let (ita_war_diff, _) = nation_difficulty(&ita, true);
    assert_ne!(usa_diff, "Estrema");
    assert!(matches!(ita_war_diff, "Alta" | "Estrema"));

    let colors = distinct_party_colors(&ita.parties);
    assert_eq!(colors.len(), ita.parties.len());
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            assert_ne!(
                colors[i],
                colors[j],
                "duplicate hemicycle colour between {} and {}",
                ita.parties[i].short_label(),
                ita.parties[j].short_label()
            );
        }
    }

    let energy_news = NewsItem {
        day: 1,
        category: "energy".into(),
        severity: "warning".into(),
        title: "Rete sotto pressione".into(),
        body: String::new(),
        nation_iso: "380".into(),
    };
    assert_eq!(
        news_action_target(&energy_news, "380"),
        Some((UiTab::Energy, None, "Apri Energia →"))
    );
    let war_news = NewsItem {
        day: 2,
        category: "war".into(),
        severity: "critical".into(),
        title: "Fronte attivo".into(),
        body: String::new(),
        nation_iso: "804".into(),
    };
    assert_eq!(
        news_action_target(&war_news, "380"),
        Some((UiTab::War, Some("804".into()), "Apri Guerra →"))
    );
}

#[test]
fn block_two_helpers_tooltip_modes_and_plant_clustering() {
    let ita = crate::economy::opening_nation_for("380", "380").expect("italy");
    for mode in MapMode::ALL {
        let res = tooltip_mode_highlight(mode, &ita, 35.0, false, false);
        if mode == MapMode::Politica {
            assert!(res.is_none());
        } else {
            let (label, val) = res.expect("thematic tooltip");
            assert!(!label.is_empty());
            assert!(!val.is_empty());
        }
    }
    let pts = vec![
        (0usize, egui::pos2(100.0, 100.0)),
        (1, egui::pos2(110.0, 108.0)),
        (2, egui::pos2(240.0, 240.0)),
    ];
    let clusters = cluster_plant_markers(&pts, 22.0);
    assert_eq!(clusters.len(), 2);
    assert_eq!(clusters[0].len(), 2);
    assert_eq!(clusters[1].len(), 1);
}

#[test]
fn floating_shell_widgets_paint_headless_in_middle_order() {
    let ctx = egui::Context::default();
    theme::apply_theme(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let area = egui::Area::new(egui::Id::new("shell-test"))
            .order(egui::Order::Middle)
            .anchor(egui::Align2::LEFT_TOP, rail_area_offset())
            .show(ui.ctx(), |ui| {
                draw_map_legend("380", ui, MapMode::Politica, Some("Italia"));
                let map = map_view_button(
                    ui,
                    "Mappa",
                    Icon::Map,
                    true,
                    "Mappa tattica piana con confini, fronti e province",
                );
                assert!(map.rect.width() > 13.0);
                let rail = rail_button(ui, UiTab::World, true, 1, "Mondo");
                assert_eq!(rail.rect.size(), egui::vec2(76.0, 52.0));
            });
        assert!(area.response.rect.is_positive());
    });
    output.textures_delta.clear();
}

#[test]
fn map_mode_changes_only_when_another_view_is_picked() {
    #[derive(Resource, Default)]
    struct Changes(usize);
    let ctx = egui::Context::default();
    theme::apply_theme(&ctx);
    let mut app = App::new();
    app.init_resource::<MapMode>()
        .init_resource::<Changes>()
        .add_systems(Update, move |mut mode: ResMut<MapMode>| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(!map_mode_combo(ui, &mut mode, true));
            });
            output.textures_delta.clear();
        })
        .add_systems(
            PostUpdate,
            |mode: Res<MapMode>, mut changes: ResMut<Changes>| {
                changes.0 += usize::from(mode.is_changed());
            },
        );
    app.update();
    app.world_mut().resource_mut::<Changes>().0 = 0;
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(app.world().resource::<Changes>().0, 0);

    *app.world_mut().resource_mut::<MapMode>() = MapMode::Blocco;
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Changes>().0, 1);
}

#[test]
fn news_category_labels_and_filter_order_match_web() {
    assert_eq!(news_category_label("war"), "Guerra");
    assert_eq!(news_category_label("ai"), "Intelligenza Artificiale");
    assert_eq!(news_category_label("energy"), "Energia");
    assert_eq!(news_category_label("economy"), "Economia");
    assert_eq!(news_category_label("politics"), "Politica");
    assert_eq!(news_category_label("diplomacy"), "Diplomazia");
    assert_eq!(news_category_label("intelligence"), "Intel");
    assert_eq!(news_category_label("general"), "Generale");

    let mut news = NewsLog::default();
    for (idx, category) in ["energy", "ai", "war", "politics", "energy", "general"]
        .into_iter()
        .enumerate()
    {
        news.push_draft(&crate::news::NewsDraft {
            day: 1,
            category,
            severity: "info",
            title: format!("Titolo {idx}"),
            body: "Corpo".into(),
            nation_iso: String::new(),
        });
    }
    assert_eq!(
        news_filter_categories(&news),
        vec!["war", "ai", "energy", "politics", "general"]
    );
}

#[test]
fn laffer_metrics_match_web_peaks_and_efficiency() {
    assert_eq!(LAFFER_PEAKS.for_key("income"), Some(40.0));
    assert_eq!(LAFFER_PEAKS.for_key("corporate"), Some(32.0));
    assert_eq!(LAFFER_PEAKS.for_key("vat"), Some(24.0));
    assert_eq!(LAFFER_PEAKS.for_key("tariffs"), Some(22.0));
    assert_eq!(LAFFER_PEAKS.for_key("wealth"), Some(8.0));
    assert_eq!(LAFFER_PEAKS.for_key("excise"), None);

    let peak_pct = |key: &str, min: f64, max: f64| {
        laffer_row_metrics(min, min, max, LAFFER_PEAKS.for_key(key))
            .peak_pct
            .expect("peak pct")
    };
    assert!((peak_pct("income", 10.0, 55.0) - 66.6667).abs() < 0.01);
    assert!((peak_pct("corporate", 8.0, 45.0) - 64.8649).abs() < 0.01);
    assert!((peak_pct("vat", 5.0, 30.0) - 76.0).abs() < 0.001);
    assert!((peak_pct("tariffs", 0.0, 40.0) - 55.0).abs() < 0.001);
    assert!((peak_pct("wealth", 0.0, 15.0) - 53.3333).abs() < 0.01);

    let at_peak = laffer_row_metrics(40.0, 10.0, 55.0, Some(40.0));
    assert!(!at_peak.over_laffer);
    assert_eq!(at_peak.effective, 40.0);
    assert_eq!(at_peak.efficiency_pct, 100);

    // Updated for #42 bell-shaped Laffer curve (50% over 40% peak -> 35.71% effective, 71% efficiency).
    let over = laffer_row_metrics(50.0, 10.0, 55.0, Some(40.0));
    assert!(over.over_laffer);
    assert!((over.effective - 35.71).abs() < 1e-9);
    assert_eq!(over.efficiency_pct, 71);

    let zero = laffer_row_metrics(0.0, 0.0, 15.0, Some(8.0));
    assert_eq!(zero.efficiency_pct, 100);

    let excise = laffer_row_metrics(18.0, 0.0, 45.0, None);
    assert!(!excise.over_laffer);
    assert_eq!(excise.peak_pct, None);
    assert_eq!(excise.effective, 18.0);
    assert_eq!(excise.efficiency_pct, 100);
}

#[test]
fn vote_transparency_helpers_match_web() {
    assert!(!can_topple_government(42.0, 45.0));
    assert!(can_topple_government(41.9, 80.0));
    assert!(can_topple_government(80.0, 44.9));

    let forecast = crate::laws::VoteForecast {
        law_id: "test",
        yes_seats: 55,
        no_seats: 45,
        abstain_seats: 0,
        will_pass: true,
        party_votes: vec![
            crate::laws::PartyVote {
                party_id: "a".into(),
                party_name: "Alfa".into(),
                short_name: "AL".into(),
                color: "#ffffff".into(),
                seats: 10,
                stance: crate::laws::VoteStance::No,
                score: -0.4,
                factors: vec![crate::laws::VoteFactor {
                    label: "Ideologia",
                    delta: -0.5,
                }],
                primary_reason: "Ideologia (-0.50)".into(),
            },
            crate::laws::PartyVote {
                party_id: "b".into(),
                party_name: "Beta".into(),
                short_name: "BE".into(),
                color: "#ffffff".into(),
                seats: 40,
                stance: crate::laws::VoteStance::Yes,
                score: 0.3,
                factors: vec![
                    crate::laws::VoteFactor {
                        label: "Ideologia",
                        delta: 0.4,
                    },
                    crate::laws::VoteFactor {
                        label: "Coalizione",
                        delta: 0.45,
                    },
                ],
                primary_reason: "Coalizione (+0.45)".into(),
            },
            crate::laws::PartyVote {
                party_id: "c".into(),
                party_name: "Gamma".into(),
                short_name: "GA".into(),
                color: "#ffffff".into(),
                seats: 25,
                stance: crate::laws::VoteStance::Abstain,
                score: 0.01,
                factors: vec![],
                primary_reason: "Equilibrio in aula".into(),
            },
        ],
    };
    let ordered: Vec<&str> = sorted_party_votes(&forecast)
        .iter()
        .map(|vote| vote.party_id.as_str())
        .collect();
    assert_eq!(ordered, vec!["b", "c", "a"]);

    let tooltip = vote_tooltip(
        "Beta",
        40,
        forecast
            .party_votes
            .iter()
            .find(|vote| vote.party_id == "b"),
    );
    assert_eq!(
        tooltip,
        "Beta (SÌ, score +0.30): Ideologia +0.40 · Coalizione +0.45"
    );
    assert_eq!(vote_tooltip("Alfa", 10, None), "Alfa (10 seggi)");
    assert_eq!(signed_score(0.3), "+0.30");
    assert_eq!(signed_score(-0.4), "-0.40");
}

#[test]
fn world_pagination_starts_at_sixty_and_reveals_more() {
    let state = WorldUiState::default();
    assert_eq!(state.world_limit, WORLD_PAGE);
    assert_eq!(WORLD_PAGE, 60);
    assert_eq!(world_visible_count(173, 60), 60);
    assert_eq!(world_visible_count(30, 60), 30);
    assert_eq!(world_visible_count(173, 120), 120);
    assert_eq!(world_next_limit(60, 173), 120);
    assert_eq!(world_next_limit(120, 173), 173);
    assert_eq!(world_next_limit(173, 173), 173);
}

#[test]
fn plant_lines_parse_mix_and_energy_stats() {
    let building = parse_plant_line("0 solare 1.2 GW cantiere 90g").expect("building line");
    assert_eq!(building.index, 0);
    assert_eq!(building.kind, "solare");
    assert_eq!(building.capacity_gw, 1.2);
    assert_eq!(building.build_days_left, Some(90));
    assert_eq!(building.label, "Parco Solare · 1.2 GW · cantiere 90g");

    let operational = parse_plant_line("3 nucleare 3.2 GW").expect("operational line");
    assert_eq!(operational.index, 3);
    assert_eq!(operational.build_days_left, None);
    assert_eq!(operational.label, "Centrale Nucleare · 3.2 GW");

    let lines = vec![
        "0 solare 1.2 GW".to_string(),
        "1 solare 0.8 GW cantiere 30g".to_string(),
        "2 gas 1.8 GW".to_string(),
        "3 nucleare 3.2 GW".to_string(),
    ];
    let mix = energy_mix(&lines);
    assert_eq!(mix.len(), 3);
    assert_eq!(mix[0].0, "nucleare");
    assert!((mix[0].1 - 3.2).abs() < 1e-9);
    assert_eq!(mix[1].0, "gas");
    assert!((mix[1].1 - 1.8).abs() < 1e-9);
    assert_eq!(mix[2].0, "solare");
    assert!((mix[2].1 - 1.2).abs() < 1e-9);

    let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let stats = energy_stats(&italy);
    assert_eq!(stats.coverage_pct, 98);
    assert!((stats.own_gw + stats.import_gw - italy.energy_supply_gw()).abs() < 1e-9);
    assert!((stats.demand_gw - italy.energy_demand_gw()).abs() < 1e-9);
    assert!((stats.margin_gw - (stats.available_gw - stats.demand_gw)).abs() < 1e-9);
    assert!((stats.price_idx - italy.electricity_price_idx).abs() < 1e-9);
}

#[test]
fn campaign_metadata_and_aula_summary_cover_engine_actions() {
    for action in crate::campaign::CampaignAction::ALL {
        let meta = campaign_action_ui(action);
        assert!(!meta.title.is_empty());
        assert!(!meta.description.is_empty());
        assert!(!meta.summary.is_empty());
        assert!(meta.cooldown_days > 0);
        assert!(meta.political_cost >= 0.0);
        assert!(meta.funds_cost_m >= 0.0);
    }
    let summary = aula_opposition_summary();
    assert!(summary.contains("Ostruzionismo Parlamentare"));
    assert!(summary.contains("Contro-manovra"));
    assert!(summary.contains("Mozione di sfiducia"));

    assert_eq!(ministry_icon("crown"), Icon::Crown);
    assert_eq!(ministry_icon("landmark"), Icon::Landmark);
    assert_eq!(ministry_icon("globe"), Icon::Globe);
    assert_eq!(ministry_icon("shield"), Icon::Shield);
    assert_eq!(ministry_icon("shield-alert"), Icon::AlertTriangle);
    assert_eq!(ministry_icon("zap"), Icon::Zap);
    assert_eq!(ministry_icon("heart-pulse"), Icon::Activity);
    assert_eq!(ministry_icon("scale"), Icon::Scale);
    assert_eq!(ministry_icon("eye"), Icon::Eye);
}

#[test]
fn government_modal_guards_and_esc_target_order() {
    let mut gov = GovernmentUiState::default();
    assert!(!government_modal_open(&gov));
    let overlay = UiOverlayState::default();
    assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::None);

    gov.replace_ministry = Some(Ministry::Economy);
    assert!(government_modal_open(&gov));
    assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::Appoint);

    let mut overlay_negotiator = UiOverlayState::default();
    overlay_negotiator.open_treaty_negotiator("076", TreatyNegotiatorTab::Treaties);
    assert_eq!(
        esc_modal_target(&overlay_negotiator, &gov),
        EscModalTarget::Negotiator
    );

    gov.replace_ministry = None;
    gov.dossier = Some("politico_1".into());
    assert!(government_modal_open(&gov));
    assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::Dossier);

    gov.dossier = None;
    assert!(!government_modal_open(&gov));
}

#[test]
fn summit_availability_tooltip_and_error_mapping() {
    let foreign = SummitTrack::Foreign.meta();
    let ready = summit_availability(foreign, 0, true, true, true, 10.0);
    assert!(ready.enabled);
    assert!(!ready.host_missing && !ready.guest_missing);
    assert_eq!(ready.cost_label, format!("{}g", foreign.cooldown_days));

    let cooling = summit_availability(foreign, 12, true, true, true, 10.0);
    assert!(!cooling.enabled);
    assert_eq!(cooling.cost_label, "12g");

    let no_host = summit_availability(foreign, 0, false, true, true, 10.0);
    assert!(!no_host.enabled && no_host.host_missing);
    let no_guest = summit_availability(foreign, 0, true, false, true, 10.0);
    assert!(!no_guest.enabled && no_guest.guest_missing);
    let opposition = summit_availability(foreign, 0, true, true, false, 10.0);
    assert!(!opposition.enabled);

    let energy = SummitTrack::Energy.meta();
    assert!(energy.treasury_cost_b > 0.0);
    let floor = -30.0 + energy.treasury_cost_b;
    assert!(
        summit_availability(energy, 0, true, true, true, floor).enabled,
        "treasury exactly at -30 must be allowed"
    );
    assert!(
        !summit_availability(energy, 0, true, true, true, floor - 0.1).enabled,
        "treasury below -30 must block the summit"
    );

    let hog = SummitTrack::HeadsOfGovernment.meta();
    let tooltip = summit_tooltip(hog, false, false);
    assert!(tooltip.starts_with(&format!("Vertice Capi di Governo ({}g", hog.cooldown_days)));
    assert!(tooltip.contains(&format_billions(hog.treasury_cost_b)));
    assert!(tooltip.contains("—"));
    assert!(tooltip.contains("[Dicastero vacante]"));
    assert!(tooltip.contains("[Controparte assente]"));
    let clean_tooltip = summit_tooltip(foreign, true, true);
    assert!(!clean_tooltip.contains("[Dicastero vacante]"));
    assert!(!clean_tooltip.contains("[Controparte assente]"));

    assert_eq!(
        map_summit_error("vertice in ricarica"),
        "Vertice in ricarica"
    );
    assert_eq!(
        map_summit_error("cassa insufficiente"),
        "Fondi in cassa insufficienti"
    );
    assert_eq!(
        map_summit_error("dicastero vacante"),
        "Dicastero vacante: nomina un ministro"
    );
    assert_eq!(
        map_summit_error("guerra"),
        "Impossibile tenere vertici durante una guerra"
    );
    assert_eq!(map_summit_error("altro"), "altro");
}

#[test]
fn treaty_probability_outcome_and_history_helpers() {
    assert_eq!(treaty_probability_color(70), theme::TEXT_OK);
    assert_eq!(treaty_probability_color(69), theme::TEXT_WARN);
    assert_eq!(treaty_probability_color(40), theme::TEXT_WARN);
    assert_eq!(treaty_probability_color(39), theme::TEXT_DANGER);

    assert_eq!(exchange_outcome_style("breakthrough").0, "Svolta");
    assert_eq!(exchange_outcome_style("positive").0, "Intesa");
    assert_eq!(exchange_outcome_style("stalled").0, "Cauti");

    let record = ExchangeRecord {
        id: "ex_1".into(),
        day: 12,
        date_str: "13 Gen 2026".into(),
        host_iso: "380".into(),
        guest_iso: "076".into(),
        track: SummitTrack::Foreign,
        host_official_id: "h".into(),
        guest_official_id: "g".into(),
        host_official_name: "Host".into(),
        guest_official_name: "Guest".into(),
        outcome: "positive".into(),
        headline: "Intesa".into(),
        effects_summary: "+10 Relazioni".into(),
    };
    assert!(exchange_matches_target(&record, "076"));
    assert!(exchange_matches_target(&record, "380"));
    assert!(!exchange_matches_target(&record, "250"));
}

#[test]
fn active_pair_treaties_filters_pair_and_keeps_real_indices() {
    let diplomacy = DiplomacyState {
        treaties: vec![
            Treaty {
                kind: TreatyKind::PreferentialTrade,
                a: "380".into(),
                b: "076".into(),
                level: 2,
                expires_day: 720,
                active: true,
            },
            Treaty {
                kind: TreatyKind::DefensePact,
                a: "076".into(),
                b: "380".into(),
                level: 1,
                expires_day: 1080,
                active: false,
            },
            Treaty {
                kind: TreatyKind::NonAggression,
                a: "380".into(),
                b: "250".into(),
                level: 1,
                expires_day: 540,
                active: true,
            },
        ],
        proposals: Vec::new(),
        exchanges: 0,
        exchange_log: Vec::new(),
        summit_cooldowns: Default::default(),
        aid_ready: Default::default(),
        eu_federation_progress: 22.0,
        eu_federated: false,
        initiative: Default::default(),
    };
    let rows = active_pair_treaties(&diplomacy, "380", "076");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, 0);
    assert_eq!(rows[0].1.kind, TreatyKind::PreferentialTrade);
    let reversed = active_pair_treaties(&diplomacy, "076", "380");
    assert_eq!(reversed.len(), 1);
    assert_eq!(reversed[0].0, 0);
    assert_eq!(
        crate::diplomacy::get_treaties_between(&diplomacy, "380", "076").len(),
        1
    );
    assert_eq!(
        treaty_revoke_key(&diplomacy.treaties[0]),
        "PreferentialTrade|380|076"
    );
    assert_ne!(
        treaty_revoke_key(&diplomacy.treaties[0]),
        treaty_revoke_key(&diplomacy.treaties[2])
    );
}

#[test]
fn label_box_is_rejected_over_shell_and_outside_margin() {
    let rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1000.0, 700.0));
    let block = ShellPointerBlock {
        dock: Some(UiRect {
            min: Vec2::new(800.0, 600.0),
            max: Vec2::new(990.0, 690.0),
        }),
        ..Default::default()
    };
    // Centre outside the dock rect but the label box overlaps its edge.
    let overlapping =
        egui::Rect::from_center_size(egui::pos2(760.0, 620.0), egui::vec2(120.0, 12.0));
    assert!(!label_box_visible(&rect, &block, &overlapping));
    let clear = egui::Rect::from_center_size(egui::pos2(500.0, 350.0), egui::vec2(100.0, 12.0));
    assert!(label_box_visible(&rect, &block, &clear));
    let edge = egui::Rect::from_center_size(egui::pos2(20.0, 350.0), egui::vec2(80.0, 12.0));
    assert!(!label_box_visible(&rect, &block, &edge));
}

#[test]
fn globe_label_budget_narrows_when_zoomed_out() {
    assert_eq!(globe_label_budget(6.0), 30);
    assert_eq!(globe_label_budget(4.5), 48);
    assert_eq!(globe_label_budget(3.2), 72);
    assert!(globe_label_budget(6.0) < globe_label_budget(3.2));
}

#[test]
fn label_priority_order_puts_player_selected_hovered_first() {
    let ranked = vec![
        ("840".to_string(), 100.0),
        ("156".to_string(), 90.0),
        ("380".to_string(), 80.0),
        ("643".to_string(), 70.0),
    ];
    let order = label_candidate_order(ranked, "380", Some("643"), Some("840"));
    assert_eq!(&order[..3], &["380", "643", "840"]);
    assert_eq!(order[3], "156");
    assert_eq!(order.iter().filter(|iso| iso.as_str() == "380").count(), 1);
    // All nations are included in declutter priority order (not cut off at 40).
    let many: Vec<(String, f64)> = (0..60)
        .map(|index| (format!("{index:03}"), 1000.0 - index as f64))
        .collect();
    let selected = label_candidate_order(many, "380", Some("999"), Some("998"));
    assert_eq!(&selected[..3], &["380", "999", "998"]);
    assert_eq!(selected.len(), 63);
}

#[test]
fn close_zoom_nation_label_fade_is_progressive_and_keeps_priority() {
    assert_eq!(nation_label_fade(240.0, false), 1.0);
    assert_eq!(nation_label_fade(NATION_LABEL_FADE_START, false), 1.0);
    let mid = nation_label_fade(80.0, false);
    assert!(mid < 1.0 && mid > NATION_LABEL_MIN_FADE);
    assert!((nation_label_fade(NATION_LABEL_FADE_END, false) - NATION_LABEL_MIN_FADE).abs() < 1e-6);
    let samples: Vec<f32> = [135.0, 110.0, 80.0, 55.0, 32.0]
        .into_iter()
        .map(|height| nation_label_fade(height, false))
        .collect();
    assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
    // Priority labels also fade softly when zooming in close while remaining
    // at or above non-priority labels at every zoom level.
    for height in [240.0, 135.0, 80.0, 40.0, 32.0] {
        assert!(nation_label_fade(height, true) >= nation_label_fade(height, false));
    }
    assert!(nation_label_fade(32.0, true) < 1.0);
    assert_eq!(nation_label_fade(f32::MAX, false), 1.0);
    assert!(is_priority_label("380", "380", None, None));
    assert!(is_priority_label("643", "380", Some("643"), None));
    assert!(is_priority_label("840", "380", None, Some("840")));
    assert!(!is_priority_label("156", "380", Some("643"), Some("840")));
}

#[test]
fn close_zoom_province_label_fade_is_progressive_and_shallower_than_nations() {
    assert_eq!(province_label_fade(240.0), 1.0);
    assert_eq!(province_label_fade(120.0), 1.0);
    let mid = province_label_fade(80.0);
    assert!(mid < 1.0 && mid > PROVINCE_LABEL_MIN_FADE);
    assert!((province_label_fade(40.0) - PROVINCE_LABEL_MIN_FADE).abs() < 1e-6);
    let samples: Vec<f32> = [120.0, 100.0, 80.0, 60.0, 40.0]
        .into_iter()
        .map(province_label_fade)
        .collect();
    assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
    assert_eq!(province_label_fade(f32::MAX), 1.0);
}

#[test]
fn label_declutter_prioritizes_nations_and_gives_provinces_more_padding() {
    let mut accepted = Vec::new();
    let nation_pos = egui::pos2(100.0, 100.0);
    assert!(label_box_accepted(
        &mut accepted,
        label_box(nation_pos, "Nazione", 12.0),
        NATION_LABEL_PADDING
    ));
    // Same spot: province label rejected, never over a nation box.
    assert!(!label_box_accepted(
        &mut accepted,
        label_box(nation_pos, "P", 9.0),
        PROVINCE_LABEL_PADDING
    ));
    // Nearby outside the nation box: accepted with nation padding,
    // rejected with the wider province padding.
    let near = egui::pos2(132.0, 100.0);
    let mut probe = accepted.clone();
    assert!(label_box_accepted(
        &mut probe,
        label_box(near, "P", 9.0),
        NATION_LABEL_PADDING
    ));
    assert!(!label_box_accepted(
        &mut accepted,
        label_box(near, "P", 9.0),
        PROVINCE_LABEL_PADDING
    ));
}

#[test]
fn province_labels_gate_smaller_font_and_keep_clear_of_viewport_shell() {
    assert!(province_labels_allowed(119.9));
    assert!(!province_labels_allowed(120.0));
    assert!(!province_labels_allowed(240.0));
    for nation_font in [8.0, 11.0, 15.0] {
        assert!(province_label_font(nation_font) < nation_font);
    }
    assert!(theme::MAP_LABEL_PROVINCE.to_array()[3] < theme::TEXT_PRIMARY.to_array()[3]);
    let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 720.0));
    let block = ShellPointerBlock {
        hud: Some(UiRect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(300.0, 60.0),
        }),
        ..Default::default()
    };
    let clear = egui::Rect::from_center_size(egui::pos2(640.0, 360.0), egui::vec2(80.0, 12.0));
    assert!(label_box_visible(&viewport, &block, &clear));
    let under_shell = egui::Rect::from_center_size(egui::pos2(150.0, 55.0), egui::vec2(80.0, 12.0));
    assert!(!label_box_visible(&viewport, &block, &under_shell));
    let offscreen = egui::Rect::from_center_size(egui::pos2(1275.0, 360.0), egui::vec2(80.0, 12.0));
    assert!(!label_box_visible(&viewport, &block, &offscreen));
    // Wide nation names may graze the screen edge, never a panel.
    let wide = |x: f32, y: f32| {
        let size = egui::vec2(200.0, 20.0);
        egui::Rect::from_center_size(egui::pos2(x, y), size)
    };
    assert!(wide_label_visible(&viewport, &block, &wide(1240.0, 360.0)));
    assert!(!wide_label_visible(&viewport, &block, &wide(390.0, 40.0)));
}

#[test]
fn globe_capitals_leave_readable_nation_names_clear() {
    assert!(globe_name_blocks_city(3.85, true));
    assert!(globe_name_blocks_city(3.85, false));
    assert!(!globe_name_blocks_city(2.8, true));
    assert!(globe_name_blocks_city(2.8, false));
}

#[test]
fn region_names_wait_until_they_fit_their_own_area() {
    let width = |name: &str| label_box(egui::Pos2::ZERO, name, 9.0).width();
    // px per degree at 900 px: Europe (height 100) and a close regional zoom (20).
    let (europe, close) = (900.0 / 100.0, 900.0 / 20.0);
    // Areas in square degrees: Piemonte ~2.9, canton Zug ~0.03.
    assert!(!province_label_fits(2.9, europe, width("Piemonte")));
    assert!(province_label_fits(2.9, close, width("Piemonte")));
    assert!(!province_label_fits(0.03, close, width("Zug")));
    assert!(!province_label_fits(0.0, close, width("Zug")));
}

#[test]
fn map_legend_chips_paint_compactly_in_every_mode() {
    for mode in MapMode::ALL {
        let ctx = egui::Context::default();
        crate::theme::apply_theme(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let area = egui::Area::new(egui::Id::new("legend-test"))
                .order(egui::Order::Middle)
                .show(ui.ctx(), |ui| {
                    ui.spacing_mut().item_spacing.y = 7.0;
                    draw_map_legend("380", ui, mode, None);
                    draw_map_legend("380", ui, mode, Some("Italia"));
                });
            assert!(
                area.response.rect.width() <= 400.0,
                "{mode:?} legend chip too wide: {}",
                area.response.rect.width()
            );
        });
        output.textures_delta.clear();
    }
}

#[test]
fn atlas_cartographic_fonts_seas_and_city_labels_render_cleanly() {
    assert!(WORLD_SEA_LABELS.iter().any(|s| s.name == "OCEANO INDIANO"));
    assert!(WORLD_SEA_LABELS.iter().any(|s| s.name == "OCEANO PACIFICO"));
    assert!(WORLD_SEA_LABELS
        .iter()
        .any(|s| s.name == "OCEANO ATLANTICO"));
    assert!(WORLD_SEA_LABELS
        .iter()
        .any(|s| s.name == "MAR MEDITERRANEO"));
    assert!(WORLD_SEA_LABELS.iter().any(|s| s.name == "MAR ADRIATICO"));
    assert!(WORLD_SEA_LABELS.iter().all(|s| {
        s.lat.is_finite()
            && (-85.0..=85.0).contains(&s.lat)
            && s.lon.is_finite()
            && (-180.0..=180.0).contains(&s.lon)
            && s.span_deg > 1.0
    }));

    assert!(city_label_font(12.0, true) >= 12.5);
    assert!(city_label_font(12.0, false) >= 11.5);
    assert!(city_label_font(12.0, true) > city_label_font(12.0, false));

    // Country labels on 2D map and 3D globe use uppercase Italian names, never English GeoJSON names.
    assert_eq!(atlas_country_label("380", "Italy"), "ITALIA");
    assert_eq!(atlas_country_label("250", "France"), "FRANCIA");
    assert_eq!(atlas_country_label("724", "Spain"), "SPAGNA");
    assert_eq!(atlas_country_label("348", "Hungary"), "UNGHERIA");
    assert_eq!(atlas_country_label("642", "Romania"), "ROMANIA");
    assert_eq!(atlas_country_label("304", "Greenland"), "GROENLANDIA");

    // 3D globe tangent frame is orthonormal and matches lat_lon_to_vec3 derivatives.
    for &(lat, lon) in &[
        (42.6f32, 12.6f32),
        (39.2, -98.5),
        (-10.5, -52.5),
        (35.8, 103.5),
    ] {
        let (n, e, no) = globe_tangent_frame(lat, lon);
        assert!((n.length() - 1.0).abs() < 1e-4);
        assert!((e.length() - 1.0).abs() < 1e-4);
        assert!((no.length() - 1.0).abs() < 1e-4);
        assert!(n.dot(e).abs() < 1e-4);
        assert!(n.dot(no).abs() < 1e-4);
        assert!(e.dot(no).abs() < 1e-4);
        let p0 = lat_lon_to_vec3(lat, lon, 1.0);
        let p_east = lat_lon_to_vec3(lat, lon + 0.1, 1.0);
        let p_north = lat_lon_to_vec3(lat + 0.1, lon, 1.0);
        assert!((p_east - p0).normalize().dot(e) > 0.99);
        assert!((p_north - p0).normalize().dot(no) > 0.99);
    }

    // 3D globe facing-hemisphere culling: viewing Europe shows Europe & nearby
    // nations at full opacity while completely hiding distant limb nations
    // (Canada, USA, China, Brazil), and rotating to America/Asia flips visibility.
    let r = GLOBE_RADIUS + 0.02;
    let cam_europe = lat_lon_to_vec3(47.0, 5.0, 5.1);
    for (name, lat, lon) in [
        ("Italia", 42.6, 12.6),
        ("Francia", 46.6, 2.4),
        ("Germania", 51.2, 10.4),
        ("Spagna", 40.2, -3.7),
        ("Regno Unito", 54.3, -2.5),
        ("Turchia", 39.1, 35.2),
    ] {
        let alpha = globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(lat, lon, r),
            cam_europe,
        ));
        assert!(
            alpha >= 0.99,
            "{name} should be visible from Europe, got {alpha}"
        );
    }
    for (name, lat, lon) in [
        ("Canada", 57.5, -104.0),
        ("Stati Uniti", 39.2, -98.5),
        ("Cina", 35.8, 103.5),
        ("Brasile", -10.5, -52.5),
    ] {
        let alpha = globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(lat, lon, r),
            cam_europe,
        ));
        assert_eq!(
            alpha, 0.0,
            "{name} must be hidden when viewing Europe, got {alpha}"
        );
    }

    let cam_america = lat_lon_to_vec3(42.0, -98.0, 4.5);
    assert!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(39.2, -98.5, r),
            cam_america
        )) >= 0.99
    );
    assert!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(57.5, -104.0, r),
            cam_america
        )) >= 0.99
    );
    assert_eq!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(42.6, 12.6, r),
            cam_america
        )),
        0.0
    );
    assert_eq!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(35.8, 103.5, r),
            cam_america
        )),
        0.0
    );

    let cam_china = lat_lon_to_vec3(35.0, 105.0, 4.5);
    assert!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(35.8, 103.5, r),
            cam_china
        )) >= 0.99
    );
    assert!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(36.5, 138.2, r),
            cam_china
        )) >= 0.70
    );
    assert_eq!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(42.6, 12.6, r),
            cam_china
        )),
        0.0
    );
    assert_eq!(
        globe_limb_alpha(globe_surface_facing(
            lat_lon_to_vec3(39.2, -98.5, r),
            cam_china
        )),
        0.0
    );

    let (small_f, small_s) = country_label_style("ITALIA", 11.0, 75.0);
    let (wide_f, wide_s) = country_label_style("RUSSIA", 11.0, 420.0);
    assert!(wide_f >= small_f);
    assert!(wide_s >= small_s);

    let ctx = egui::Context::default();
    // Simulate Frame 1 when `apply_theme` runs *inside* `run_ui` (after
    // `begin_pass()`): custom font families are not bound until Frame 2 and
    // must fall back safely without panicking.
    for frame in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            crate::theme::apply_theme(ui.ctx());
            if frame == 1 {
                assert_eq!(
                    crate::theme::font_carto_country(ui.ctx(), 16.0).family,
                    egui::FontFamily::Name(crate::theme::FONT_FAMILY_CARTO_COUNTRY.into())
                );
                assert_eq!(
                    crate::theme::font_carto_sea(ui.ctx(), 14.0).family,
                    egui::FontFamily::Name(crate::theme::FONT_FAMILY_CARTO_SEA.into())
                );
                assert_eq!(
                    crate::theme::font_title(ui.ctx(), 12.0).family,
                    egui::FontFamily::Name(crate::theme::FONT_FAMILY_CARTO_CITY.into())
                );
            }
            let painter = ui.painter();
            paint_nation_label_atlas(
                painter,
                "ITALIA",
                egui::pos2(240.0, 200.0),
                18.0,
                4.0,
                0.62,
                0.9,
                true,
            );
            paint_city_marker(
                painter,
                &crate::cities::CityAnchor {
                    iso_num: "380".into(),
                    name: "Roma".into(),
                    lat: 41.9,
                    lon: 12.5,
                    is_capital: true,
                    tier: 1,
                },
                egui::pos2(240.0, 220.0),
                13.5,
                0.95,
            );
            paint_city_marker(
                painter,
                &crate::cities::CityAnchor {
                    iso_num: "380".into(),
                    name: "Milano".into(),
                    lat: 45.46,
                    lon: 9.19,
                    is_capital: false,
                    tier: 1,
                },
                egui::pos2(220.0, 175.0),
                12.0,
                0.95,
            );
        });
        output.textures_delta.clear();
    }
}

#[test]
fn hud_beginner_guides_and_regional_energy_slots_work() {
    for kpi in HudKpi::ALL {
        let (title, body, tip) = kpi.beginner_guide();
        assert!(!title.is_empty() && !body.is_empty() && !tip.is_empty());
    }
    let mut snapshot = crate::economy::opening_snapshot("380", true);
    let base = crate::economy::base_region_slots("Lombardia", 2.8);
    assert!((1..=8).contains(&base));
    let before = snapshot
        .nations
        .iter()
        .find(|n| n.iso_num == "380")
        .unwrap()
        .region_max_slots("Lombardia", base);
    let msg = crate::economy::expand_player_region_slot(
        "380",
        &mut snapshot.nations,
        "Lombardia",
        base,
        true,
    )
    .expect("expand slot");
    assert!(msg.contains("Lombardia"));
    let after = snapshot
        .nations
        .iter()
        .find(|n| n.iso_num == "380")
        .unwrap()
        .region_max_slots("Lombardia", base);
    assert_eq!(after, (before + 1).min(crate::economy::MAX_REGION_SLOTS));
}

#[test]
fn italian_energy_mix_colors_inspector_labels_and_city_plant_separation() {
    // Regression: plant_kind_color must resolve Italian plant_lines() keys,
    // never falling back to uniform slate gray.
    let fallback = parse_hex_color("#94a3b8", theme::TEXT_MUTED);
    for key in ["solare", "eolico", "gas", "idro", "nucleare"] {
        assert_ne!(
            plant_kind_color(key),
            fallback,
            "Italian energy mix key '{key}' fell back to gray"
        );
    }
    // Foreign inspector tabs must be localized in Italian.
    assert_eq!(InspectorTab::Overview.title(), "Panoramica");
    assert_eq!(InspectorTab::Diplomacy.title(), "Diplomazia");
    assert_eq!(InspectorTab::Intel.title(), "Intelligence");

    // 3D power plants near Rome must separate cleanly from Rome's skyline while staying on land.
    let shapes = crate::countries::load_countries().expect("countries");
    let land = crate::countries::CountryLandIndex::from_shapes(&shapes);
    let provinces = crate::map::load_provinces().expect("provinces");
    let cities = crate::cities::WorldCities::build(&provinces);
    let (lat, lon) = crate::world3d::infra::separate_plant_from_cities(
        "380",
        41.90,
        12.50,
        Some(&cities),
        Some(&land),
        &[],
    );
    assert!(
        ((lat - 41.90).powi(2) + (lon - 12.50).powi(2)).sqrt() >= 0.70,
        "Rome plant should separate from Rome skyline: ({lat}, {lon})"
    );
    assert!(
        land.contains_point("380", f64::from(lon), f64::from(lat)),
        "Separated plant must stay strictly on Italian land: ({lat}, {lon})"
    );

    // A plant, a wind farm and a data center of the same region must not pile up.
    let same = [(44.5, 11.3, false); 3];
    let sites = crate::world3d::infra::separate_sites("380", same, Some(&cities), Some(&land));
    for (i, a) in sites.iter().enumerate() {
        for b in &sites[i + 1..] {
            assert!((a.0 - b.0).hypot(a.1 - b.1) >= 0.80, "overlap: {sites:?}");
        }
    }

    // A dam stays on its river: where it was placed, or a little along the water
    // when a city is in the way.
    let dam = |lat, lon| {
        crate::world3d::infra::separate_sites("380", [(lat, lon, true)], Some(&cities), Some(&land))
            [0]
    };
    let near = |lat, lon, km| crate::rivers::nearest_river(lat, lon, km, |_, _| true);
    let po = near(45.07, 10.9, 30.0).expect("Po");
    assert_eq!(dam(po.0, po.1), po);
    let tiber = near(41.9, 12.48, 30.0).expect("Tiber");
    let moved = dam(tiber.0, tiber.1);
    assert!(
        (moved.0 - 41.9).hypot(moved.1 - 12.5) >= 0.5,
        "in Rome: {moved:?}"
    );
    assert!(
        near(moved.0, moved.1, 1.0).is_some(),
        "off the river: {moved:?}"
    );
    // An old plant with no river around keeps its place, clear of the cities.
    assert!(land.contains_point(
        "380",
        f64::from(dam(40.6, 17.9).1),
        f64::from(dam(40.6, 17.9).0)
    ));

    // Western Pyrenees: the French wind farm was half buried in the mountain side.
    let started = std::time::Instant::now();
    let (lat, lon) = crate::world3d::infra::separate_plant_from_cities(
        "250",
        42.95,
        -0.45,
        Some(&cities),
        Some(&land),
        &[],
    );
    println!("slope search: {:?} -> ({lat}, {lon})", started.elapsed());
    let base = crate::terrain::flat_surface_z(lat, lon);
    for (dy, dx) in [(-0.35, -0.35), (-0.35, 0.35), (0.35, -0.35), (0.35, 0.35)] {
        let z = crate::terrain::flat_surface_z(lat + dy, lon + dx);
        assert!(
            (z - base).abs() <= 0.06,
            "plant still on a slope: {z} vs {base}"
        );
    }
}

#[test]
fn custom_leader_creator_updates_president_and_party() {
    let mut italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let custom = CustomLeaderDraft {
        enabled: true,
        first_name: "Elena".into(),
        last_name: "Valenti".into(),
        party_name: "Alleanza Civica".into(),
        party_short: "AC".into(),
        age: 46,
        ideology_index: 2,
        portrait_index: 3,
    };
    apply_custom_leader(&mut italy, true, &custom);
    let hog = italy
        .politicians
        .iter()
        .find(|p| p.ministry == Some(Ministry::HeadOfGovernment))
        .expect("head of government");
    assert_eq!(hog.first_name, "Elena");
    assert_eq!(hog.last_name, "Valenti");
    assert_eq!(hog.age, 46);
    assert_eq!(hog.ideology_label, CUSTOM_IDEOLOGIES[2].0);
    assert_eq!(
        hog.portrait_key.as_deref(),
        Some(crate::portraits::PORTRAIT_ASSETS[3].key)
    );
    let party = italy
        .parties
        .iter()
        .find(|p| p.is_player_party)
        .expect("player party");
    assert_eq!(party.name, "Alleanza Civica");
    assert_eq!(party.short_name, "AC");
}

#[test]
fn representative_plants_cap_hundreds_in_same_region() {
    let mut plants = Vec::new();
    // Simulate a player spamming 250 solar plants in Lombardia + 50 across other regions.
    for i in 0..250 {
        plants.push((
            crate::economy::PlantInfo {
                kind: crate::economy::PlantKind::Solar,
                capacity_gw: 0.4 + (i as f64) * 0.01,
                build_days_left: 0,
                lat: Some(45.4 + ((i % 5) as f32) * 0.05),
                lon: Some(9.2 + ((i % 7) as f32) * 0.05),
            },
            45.4 + ((i % 5) as f32) * 0.05,
            9.2 + ((i % 7) as f32) * 0.05,
        ));
    }
    for r in 0..20 {
        let lat = 37.5 + (r as f32) * 0.95;
        let lon = 12.0 + ((r % 4) as f32) * 1.8;
        plants.push((
            crate::economy::PlantInfo {
                kind: crate::economy::PlantKind::Wind,
                capacity_gw: 1.5,
                build_days_left: 0,
                lat: Some(lat),
                lon: Some(lon),
            },
            lat,
            lon,
        ));
    }
    let kept = crate::globe::select_representative_plants(plants);
    assert!(
        kept.len() <= 10,
        "representative map plants must stay capped at <= 10, got {}",
        kept.len()
    );
    assert!(
        !kept.is_empty(),
        "representative map plants must keep top installations"
    );
    let lombardy_count = kept
        .iter()
        .filter(|(_, la, lo)| (*la - 45.5).abs() < 0.8 && (*lo - 9.3).abs() < 0.8)
        .count();
    assert!(
        lombardy_count <= 1,
        "250 plants in Lombardia must collapse to at most 1 map miniature, got {lombardy_count}"
    );
}

#[test]
fn issue132_ocean_click_and_drawer_fallback_keep_player_active() {
    assert_eq!(
        crate::picking::ocean_click_selection("380").as_deref(),
        Some("380")
    );
    assert_eq!(effective_drawer_iso(None, "380"), "380");
    assert_eq!(effective_drawer_iso(Some("112"), "380"), "112");
}

#[test]
fn issue133_quick_package_precision_and_advanced_sliders_default() {
    assert!((apply_quick_package_delta(2.6, 0.5, 1.0, 9.0) - 3.1).abs() < 1e-9);
    assert!((apply_quick_package_delta(10.0, -0.8, 3.0, 19.0) - 9.2).abs() < 1e-9);
    assert!((apply_quick_package_delta(1.2, -0.5, 1.0, 9.0) - 1.0).abs() < 1e-9);
}

#[test]
fn issue135_hud_cp_unified_energy_severity_and_next_deadline() {
    let mut italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    assert_eq!(energy_chip_state(1.05), HudChipState::Ok);
    assert_eq!(energy_chip_state(1.02), HudChipState::Ok);
    assert_eq!(energy_chip_state(0.98), HudChipState::Warn);
    assert_eq!(energy_chip_state(0.96), HudChipState::Warn);
    assert_eq!(energy_chip_state(0.959), HudChipState::Danger);

    let events = EventState::default();
    let mandate = MandateState::default();
    let wars = ActiveWars::default();
    italy.next_election_day = 180;
    let dl_election =
        next_hud_deadline(10, &italy, &events, &mandate, &wars, true).expect("election deadline");
    assert_eq!(dl_election.days_left, 170);
    assert_eq!(dl_election.tab, UiTab::Politics);
    assert_eq!(
        dl_election.politics_sub_tab,
        Some(PoliticsSubTab::Elections)
    );

    // Active bill closer than election takes priority.
    let law = &crate::laws::catalog()[0];
    italy.active_bill = Some(crate::laws::ActiveBill {
        full_cp: 0.0,
        law_id: law.id.to_string(),
        started_day: 5,
        days_left: 5,
        total_days: 10,
        concessions: false,
        negotiated_parties: Vec::new(),
        seed: 42,
        deposit_cp: 0.0,
    });
    let dl_bill =
        next_hud_deadline(10, &italy, &events, &mandate, &wars, true).expect("bill deadline");
    assert_eq!(dl_bill.days_left, 5);
    assert!(dl_bill.urgent);
    assert_eq!(dl_bill.politics_sub_tab, Some(PoliticsSubTab::Laws));

    let (_, cred_extra) = hud_kpi_content(HudKpi::Credibility, &italy, 78.0);
    assert_eq!(cred_extra.expect("cred sub").0, "/100");
}

#[test]
fn issue138_proposal_details_and_belarus_causal_log_consistency() {
    let treaty_prop = crate::diplomacy::Proposal {
        id: "p1".into(),
        from_iso: "250".into(),
        to_iso: "380".into(),
        expires_day: 45,
        kind: crate::diplomacy::ProposalKind::Treaty,
        treaty: Some(crate::diplomacy::TreatyKind::PreferentialTrade),
        track: None,
        aid_b: None,
        title: "Proposta commerciale".into(),
    };
    let details = proposal_details(&treaty_prop, 15);
    assert!(!details.gives.contains("CP"));
    assert!(details.gives.contains("Durata"));
    assert!(details.receives.contains("Accordo Commerciale"));
    assert!(details.expiry.contains("tra 30 giorni"));

    let aid_prop = crate::diplomacy::Proposal {
        id: "p2".into(),
        from_iso: "276".into(),
        to_iso: "380".into(),
        expires_day: 16,
        kind: crate::diplomacy::ProposalKind::AidExchange,
        treaty: None,
        track: None,
        aid_b: Some(3.0),
        title: "Aiuti".into(),
    };
    let aid_details = proposal_details(&aid_prop, 15);
    assert!(
        aid_details
            .receives
            .contains(&crate::economy::format_billions(3.0)),
        "expected aid amount in '{}'",
        aid_details.receives
    );
    assert!(aid_details.expiry.contains("tra 1 giorno"));

    let summit_prop = crate::diplomacy::Proposal {
        id: "p3".into(),
        from_iso: "276".into(),
        to_iso: "380".into(),
        expires_day: 30,
        kind: crate::diplomacy::ProposalKind::Summit,
        treaty: None,
        track: Some(SummitTrack::Energy),
        aid_b: None,
        title: "Vertice energia".into(),
    };
    let summit_details = proposal_details(&summit_prop, 15);
    assert!(summit_details.gives.contains("Contropartita"));
    assert!(summit_details.receives.contains("Energia"));

    // Belarus (non-major) causal_log must match live energy_reserve_ratio on Day 0 (#138).
    let snapshot = crate::economy::opening_snapshot("380", true);
    let belarus = snapshot
        .nations
        .iter()
        .find(|n| n.iso_num == "112")
        .expect("Belarus present");
    let energy_entry = belarus
        .causal_log
        .iter()
        .find(|entry| entry.category == crate::economy::CausalCategory::Energy)
        .expect("Belarus energy causal log entry");
    assert!(
        !energy_entry.headline.contains("117%") && !energy_entry.detail.contains("117%"),
        "Belarus causal log still contains stale 117% seed text: {energy_entry:?}"
    );
    let live_pct = (belarus.energy_reserve_ratio * 100.0).round() as i64;
    let surplus_pct = ((belarus.energy_reserve_ratio - 1.0) * 100.0).round() as i64;
    let deficit_pct = ((1.0 - belarus.energy_reserve_ratio) * 100.0).round() as i64;
    assert!(
        energy_entry.headline.contains(&format!("{live_pct}%"))
            || energy_entry.headline.contains(&format!("+{surplus_pct}%"))
            || energy_entry.headline.contains(&format!("{deficit_pct}%")),
        "Belarus causal log '{:?}' contradicts live energy {}%",
        energy_entry,
        live_pct
    );
}

/// Accepting a treaty offered by another nation signs it, with its stinger.
#[test]
fn accepting_a_foreign_treaty_plays_the_signature_once() {
    use crate::diplomacy::{DiplomacyState, Proposal, ProposalKind, TreatyKind};
    use bevy::ecs::system::RunSystemOnce;

    let proposal = |id: &str, kind| Proposal {
        id: id.into(),
        from_iso: "250".into(),
        to_iso: "380".into(),
        expires_day: 45,
        kind,
        treaty: (kind == ProposalKind::Treaty).then_some(TreatyKind::PreferentialTrade),
        track: None,
        aid_b: None,
        title: "Proposta".into(),
    };
    for (kind, accept, expected) in [
        (ProposalKind::Treaty, true, 1),
        (ProposalKind::Treaty, false, 0),
        (ProposalKind::AidExchange, true, 0),
    ] {
        let mut world = World::new();
        world.insert_resource(DiplomacyState {
            proposals: vec![proposal("p1", kind)],
            ..Default::default()
        });
        world.init_resource::<IntelState>();
        world.insert_resource(ActiveWars::with_fronts(Vec::new()));
        world.init_resource::<CampaignState>();
        world.init_resource::<GameClock>();
        world.init_resource::<NewsLog>();
        world.init_resource::<SfxRequests>();
        for iso in ["380", "250"] {
            let economy = crate::economy::economy_for(iso).expect(iso);
            world.spawn((
                Nation {
                    iso_num: iso.into(),
                    name: iso.into(),
                },
                economy,
            ));
        }
        world
            .run_system_once(
                move |mut diplomacy: ResMut<DiplomacyState>,
                      mut intel: ResMut<IntelState>,
                      wars: Res<ActiveWars>,
                      campaign: Res<CampaignState>,
                      clock: Res<GameClock>,
                      mut economies: Query<(&Nation, &mut NationEconomy)>,
                      mut news: ResMut<NewsLog>,
                      mut sfx: ResMut<SfxRequests>| {
                    // The second answer finds no proposal left.
                    for _ in 0..2 {
                        answer_proposal(
                            "380",
                            &mut diplomacy,
                            &mut intel,
                            &wars,
                            &campaign,
                            &clock,
                            &mut economies,
                            "p1",
                            accept,
                            0.0,
                            &mut news,
                            &mut sfx,
                        );
                    }
                },
            )
            .expect("system");
        let signed = world
            .resource::<SfxRequests>()
            .0
            .iter()
            .filter(|request| {
                matches!(
                    request,
                    crate::audio::SfxRequest::Play(SfxKind::TreatySigned)
                )
            })
            .count();
        assert_eq!(signed, expected, "{kind:?} accept {accept}");
        let treaties = world.resource::<DiplomacyState>().treaties.len();
        assert!(expected == 0 || treaties > 0);
    }
}

#[test]
fn issue60_promise_status_counts_down_until_it_is_settled() {
    let nation = crate::economy::opening_snapshot("380", true)
        .nations
        .into_iter()
        .find(|nation| nation.iso_num == "380")
        .unwrap();
    let mut promise = crate::mandate::preview_opening_promises(&nation, true).remove(0);
    let deadline = promise.deadline_day;
    assert_eq!(
        promise_status_text(&promise, deadline - 12),
        "In corso · 12g alla scadenza"
    );
    assert_eq!(
        promise_status_text(&promise, deadline + 5),
        "In corso · in scadenza"
    );
    promise.status = crate::mandate::PromiseStatus::Kept;
    assert_eq!(promise_status_text(&promise, deadline), "Mantenuta");
}

use bevy::ecs::system::RunSystemOnce;

/// The live world of a passive game with Italy: one entity for each nation.
fn day_world(seed: u64) -> World {
    let run = crate::sim::harness::Run::new("380", crate::nexus::ScenarioId::Sandbox2026, seed);
    let mut world = World::new();
    world.init_resource::<PlayerNation>();
    world.insert_resource(run.clock);
    world.insert_resource(run.market);
    world.insert_resource(run.climate);
    world.insert_resource(run.wars);
    world.insert_resource(run.intel);
    world.insert_resource(run.diplomacy);
    world.insert_resource(run.campaign);
    world.init_resource::<EventState>();
    world.insert_resource(run.mandate);
    world.insert_resource(run.nexus);
    world.insert_resource(run.rng);
    world.insert_resource(run.news);
    // Not in ISO order, as nothing promises it.
    for economy in run.nations.into_iter().rev() {
        let nation = Nation {
            iso_num: economy.iso_num.clone(),
            name: economy.name.clone(),
        };
        world.spawn((nation, economy));
    }
    world
}

/// Close every window without choosing, so that the next day can start.
fn drop_pending(world: &mut WorldResources) {
    world.events.pending = None;
    world.mandate.outcome = None;
    world.mandate.pending_quarterly_report = None;
    world.nexus.pending_call = None;
}

/// Issue #105: the clock moves the nations out of the entities and back.
#[test]
fn a_day_on_the_clock_equals_a_day_on_a_plain_list() {
    const DAYS: u32 = 400;
    let mut live = day_world(105);
    let mut plain = day_world(105);
    live.run_system_once(
        |mut clock: ResMut<GameClock>,
         mut world: WorldResources,
         mut economies: Query<(&Nation, &mut NationEconomy)>,
         mut news: ResMut<NewsLog>| {
            for _ in 0..DAYS {
                advance_one_day(&mut clock, &mut world, &mut economies, &mut news, true);
                drop_pending(&mut world);
            }
        },
    )
    .expect("live");
    plain
        .run_system_once(
            |mut clock: ResMut<GameClock>,
             mut world: WorldResources,
             mut economies: Query<(&Nation, &mut NationEconomy)>,
             mut news: ResMut<NewsLog>| {
                let mut nations: Vec<NationEconomy> =
                    economies.iter().map(|(_, n)| n.clone()).collect();
                nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
                for _ in 0..DAYS {
                    let had_outcome = world.mandate.outcome.is_some();
                    let rng = &mut *world.rng;
                    crate::sim::advance_day(
                        &mut crate::sim::WorldDay {
                            player: world.player.iso(),
                            clock: &mut clock,
                            market: &mut world.market,
                            climate: &mut world.climate,
                            wars: &mut world.wars,
                            intel: &mut world.intel,
                            diplomacy: &mut world.diplomacy,
                            campaign: &mut world.campaign,
                            events: &mut world.events,
                            mandate: &mut world.mandate,
                            nexus: &mut world.nexus,
                            nations: &mut nations,
                            news: &mut news,
                        },
                        true,
                        &mut || rng.roll(),
                    );
                    push_outcome_if_new(&mut news, &world, had_outcome, clock.day);
                    drop_pending(&mut world);
                }
                for (nation, mut economy) in economies.iter_mut() {
                    let next = nations.iter().find(|n| n.iso_num == nation.iso_num);
                    *economy = next.expect("nation").clone();
                }
            },
        )
        .expect("plain");
    let capture = |world: &mut World| {
        world
            .run_system_once(
                |clock: Res<GameClock>,
                 world: WorldResources,
                 economies: Query<(&Nation, &mut NationEconomy)>,
                 news: Res<NewsLog>| {
                    for (nation, economy) in &economies {
                        assert_eq!(nation.iso_num, economy.iso_num);
                    }
                    NativeSave::capture(
                        *world.player,
                        &clock,
                        0,
                        &world.market,
                        &world.climate,
                        &world.wars,
                        &world.intel,
                        &world.diplomacy,
                        &world.campaign,
                        &world.events,
                        &world.mandate,
                        &world.nexus,
                        &world.rng,
                        &news,
                        &economies,
                    )
                },
            )
            .expect("capture")
    };
    let (live, plain) = (capture(&mut live), capture(&mut plain));
    assert_eq!(live.day, DAYS);
    assert_eq!(live.nations.len(), world_isos().count());
    assert!(live == plain, "the two worlds differ after {DAYS} days");
}

/// Cost of a day as the clock runs it, and a fingerprint of the final state to
/// compare two versions. In PowerShell: `$env:CARGO_PROFILE_TEST_OPT_LEVEL=3;
/// cargo test -- --ignored --nocapture day_cost_timing`.
#[test]
#[ignore = "manual timing"]
fn day_cost_timing() {
    let mut live = day_world(105);
    let (mut normal, mut closing): (Vec<f64>, Vec<f64>) = Default::default();
    for _ in 0..1095 {
        let (time, month_end) = live
            .run_system_once(
                |mut clock: ResMut<GameClock>,
                 mut world: WorldResources,
                 mut economies: Query<(&Nation, &mut NationEconomy)>,
                 mut news: ResMut<NewsLog>| {
                    let start = std::time::Instant::now();
                    advance_one_day(&mut clock, &mut world, &mut economies, &mut news, true);
                    let time = start.elapsed().as_secs_f64() * 1000.0;
                    drop_pending(&mut world);
                    (time, clock.is_month_end())
                },
            )
            .expect("day");
        if month_end {
            closing.push(time);
        } else {
            normal.push(time);
        }
    }
    for (label, times) in [("normal", &mut normal), ("month end", &mut closing)] {
        times.sort_by(f64::total_cmp);
        let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
        println!(
            "{label}: {} days, p50 {:.3} p95 {:.3} p99 {:.3} max {:.3} ms",
            times.len(),
            at(0.50),
            at(0.95),
            at(0.99),
            at(1.0)
        );
    }
    let mut nations: Vec<serde_json::Value> = live
        .query::<&NationEconomy>()
        .iter(&live)
        .map(|nation| serde_json::to_value(nation).unwrap())
        .collect();
    nations.sort_by_key(|nation| nation["iso_num"].to_string());
    // FNV-1a.
    let hash = serde_json::to_string(&nations)
        .unwrap()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        });
    println!("final state {hash:016x}");
}

/// `recolor_nations_by_mode` and `sync_annexed_map_borders` wake on this.
#[test]
fn a_day_marks_every_nation_as_changed() {
    #[derive(Resource, Default)]
    struct Seen(Vec<usize>);
    #[derive(Resource)]
    struct Advance(bool);
    let count = world_isos().count();
    let mut world = day_world(1);
    world.init_resource::<Seen>();
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            |advance: Res<Advance>,
             mut clock: ResMut<GameClock>,
             mut world: WorldResources,
             mut economies: Query<(&Nation, &mut NationEconomy)>,
             mut news: ResMut<NewsLog>| {
                if advance.0 {
                    advance_one_day(&mut clock, &mut world, &mut economies, &mut news, true);
                }
            },
            |changed: Query<(), Changed<NationEconomy>>, mut seen: ResMut<Seen>| {
                seen.0.push(changed.iter().count());
            },
        )
            .chain(),
    );
    for advance in [false, false, true, false] {
        world.insert_resource(Advance(advance));
        schedule.run(&mut world);
    }
    assert_eq!(world.resource::<Seen>().0, [count, 0, count, 0]);
}

/// Issue #222: coverage, GW and message agree, with and without a reserve bonus.
#[test]
fn energy_tab_tells_one_story_with_and_without_bonus() {
    let (market, wars, diplomacy) = Default::default();
    let opening: Vec<NationEconomy> = world_isos()
        .map(|iso| crate::economy::economy_for(iso).expect(iso))
        .collect();
    let mut seen = [false; 2];
    for iso in ["380", "804", "840", "233"] {
        for bonus in [0.0, 0.03, 0.14, 0.45, -0.12, 3.0] {
            for just_bought in [false, true] {
                let mut nations = opening.clone();
                let index = nations.iter().position(|n| n.iso_num == iso).unwrap();
                nations[index].add_emergency_power("prova", 0.5, 30);
                if !just_bought {
                    nations[index].nexus_reserve_bonus = bonus;
                }
                crate::economy::refresh_nation(&mut nations, iso, &market, &wars, &diplomacy, 0);
                if just_bought {
                    // A doctrine moves the coverage at once, the recalculation comes later.
                    nations[index].energy_reserve_ratio =
                        (nations[index].energy_reserve_ratio + bonus).min(1.45);
                }
                let nation = &nations[index];
                let stats = energy_stats(nation);
                let case = format!("{iso} bonus {bonus} bought {just_bought}: {stats:?}");
                assert!(stats.import_gw >= 0.5 - 1e-9, "{case}");
                assert!(
                    (stats.own_gw + stats.import_gw + stats.bonus_gw - stats.available_gw).abs()
                        < 0.006,
                    "{case}"
                );
                if bonus == 0.0 {
                    assert_eq!(stats.bonus_gw, 0.0, "{case}");
                }
                let deficit = energy_verdict(nation).0.contains("Deficit");
                assert_eq!(deficit, stats.coverage_pct < 100, "{case}");
                if stats.coverage_pct > 100 {
                    assert!(stats.margin_gw >= 0.0, "{case}");
                } else if stats.coverage_pct < 100 {
                    assert!(stats.margin_gw <= 0.0, "{case}");
                }
                // The text appears only when growth really pays for the missing power.
                let brake = crate::economy::compute_nation_breakdowns(
                    nation, &nations, &wars, &diplomacy, 0,
                )
                .gdp
                .factors
                .iter()
                .any(|factor| factor.label == "Deficit e caro energia");
                assert_eq!(deficit, brake, "{case}");
                seen[usize::from(deficit)] = true;
            }
        }
    }
    assert_eq!(seen, [true, true]);
}

/// Text painted by a frame, with the centre of each piece.
pub(super) fn painted_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Pos2)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Pos2)>) {
        match shape {
            egui::Shape::Text(text) => out.push((
                text.galley.text().to_string(),
                text.pos + text.galley.size() / 2.0,
            )),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Issue #208: the first click only asks; the plant goes with "Conferma".
#[test]
fn first_click_on_decommission_never_removes_the_plant() {
    let (market, wars, diplomacy) = Default::default();
    let mut nations: Vec<NationEconomy> = world_isos()
        .map(|iso| crate::economy::economy_for(iso).expect(iso))
        .collect();
    let index = nations.iter().position(|n| n.iso_num == "380").unwrap();
    nations[index].treasury_b = 100.0;
    crate::economy::build_player_plant(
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
    .expect("building site");
    let preview = |nations: &[NationEconomy], plant| {
        crate::economy::preview_decommission(
            "380", nations, &market, &wars, &diplomacy, 0, plant, true,
        )
    };
    let lines = nations[index].plant_lines();
    let running = (0..lines.len())
        .find(|plant| preview(&nations, *plant).is_ok_and(|preview| !preview.building))
        .expect("a plant that can go");
    let site = (0..lines.len())
        .find(|plant| preview(&nations, *plant).is_ok_and(|preview| preview.building))
        .expect("a site");

    let ctx = egui::Context::default();
    theme::apply_theme(&ctx);
    let frame = |economy: &NationEconomy,
                 pending: Option<&PendingDecommission>,
                 events: Vec<egui::Event>| {
        let mut action = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(620.0, 4000.0),
                )),
                events,
                ..Default::default()
            },
            |ui| action = action.or(draw_plant_list(ui, economy, pending)),
        );
        output.textures_delta.clear();
        (action, painted_texts(&output.shapes))
    };
    let click = |economy: &NationEconomy,
                 pending: Option<&PendingDecommission>,
                 label: &str,
                 nth: usize| {
        frame(economy, pending, Vec::new());
        let (_, texts) = frame(economy, pending, Vec::new());
        let pos = texts
            .iter()
            .filter(|(text, _)| text == label)
            .nth(nth)
            .unwrap_or_else(|| panic!("{label} not painted: {texts:?}"))
            .1;
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            economy,
            pending,
            vec![egui::Event::PointerMoved(pos), button(true)],
        );
        frame(economy, pending, vec![button(false)]).0
    };

    for plant in [running, site] {
        assert_eq!(
            click(&nations[index], None, "Dismetti", plant),
            Some(PlantListAction::Ask(plant))
        );
        let pending = PendingDecommission {
            index: plant,
            day: 0,
            preview: preview(&nations, plant).unwrap(),
        };
        // A second click on the same button still removes nothing.
        assert_eq!(
            click(&nations[index], Some(&pending), "Dismetti", plant),
            Some(PlantListAction::Ask(plant))
        );
        assert_eq!(
            click(&nations[index], Some(&pending), "Mantieni", 0),
            Some(PlantListAction::Cancel)
        );
        assert_eq!(
            click(&nations[index], Some(&pending), "Conferma", 0),
            Some(PlantListAction::Confirm(plant))
        );
        assert_eq!(nations[index].plant_lines(), lines);

        // What was announced is what happens.
        let mut after = nations.clone();
        crate::economy::decommission_player_plant(
            "380", &mut after, &market, &wars, &diplomacy, 0, plant, true,
        )
        .unwrap();
        assert_eq!(
            after[index].energy_reserve_ratio,
            pending.preview.coverage_after
        );
        let refund = after[index].treasury_b - nations[index].treasury_b;
        assert!((refund - pending.preview.refund_b).abs() < 0.011);
        assert_eq!(pending.preview.building, refund > 0.0);
        let text = pending.text();
        if plant == site {
            assert!(
                text.contains(&crate::economy::format_billions(refund)),
                "{text}"
            );
        } else {
            assert!(
                text.contains(&format!("{:.1} GW", pending.preview.capacity_gw))
                    && text.contains(&format!("a {:.0}%", pending.preview.coverage_after * 100.0)),
                "{text}"
            );
        }
    }
}

/// Issue #208: scrolling a tab does not move the others.
#[test]
fn every_tab_keeps_its_own_scroll() {
    let ctx = egui::Context::default();
    let show = |tab: UiTab, scroll_to: Option<f32>| {
        let mut offset = 0.0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut area = tab_body_scroll(tab).max_height(200.0);
            if let Some(y) = scroll_to {
                area = area.vertical_scroll_offset(y);
            }
            offset = area
                .show(ui, |ui| ui.allocate_space(egui::vec2(50.0, 3000.0)))
                .state
                .offset
                .y;
        });
        output.textures_delta.clear();
        offset
    };
    show(UiTab::Politics, Some(900.0));
    assert_eq!(show(UiTab::Politics, None), 900.0);
    for tab in UiTab::ALL {
        if tab != UiTab::Politics {
            assert_eq!(show(tab, None), 0.0, "{tab:?}");
        }
    }
    assert_eq!(show(UiTab::Politics, None), 900.0);
}

/// Issue #220: the rating reads the accounts in proportion and never denies an alarm.
#[test]
fn sovereign_rating_agrees_with_the_accounts_and_the_alarm() {
    const ORDER: [&str; 6] = ["CCC", "BB", "BBB", "A", "AA", "AAA"];
    let grade = |economy: &NationEconomy, alarm: bool| {
        let rating = sovereign_credit_rating(economy, alarm).0;
        ORDER.iter().position(|step| *step == rating).unwrap()
    };
    // The same accounts, in proportion, on a small and on a large economy.
    let healthy = |iso: &str| {
        let mut nation = crate::economy::opening_nation_for(iso, iso).expect(iso);
        nation.debt_to_gdp_pct = 50.0;
        nation.spread_bps = 80.0;
        nation.gdp_growth_pct = 1.0;
        nation.treasury_b = 10.0;
        nation.monthly_balance_b = 0.0;
        nation
    };
    for iso in ["233", "840"] {
        let base = healthy(iso);
        assert_eq!(grade(&base, false), 5, "{iso}");
        let mut deficit = base.clone();
        deficit.monthly_balance_b = -base.gdp_b * 0.08 / 12.0;
        assert_eq!(grade(&deficit, false), 4, "{iso}");
        deficit.monthly_balance_b = -base.gdp_b * 0.12 / 12.0;
        assert_eq!(grade(&deficit, false), 3, "{iso}");

        let (hard_floor, _, _) = mandate::default_thresholds(base.gdp_b);
        let mut overdraft = base.clone();
        overdraft.treasury_b = hard_floor * 0.6;
        assert!(!mandate::default_alarm(
            &MandateState::default(),
            &overdraft
        ));
        assert!(grade(&overdraft, false) < 5, "{iso}");

        // The alarm wins over otherwise perfect numbers, until the cash is back.
        overdraft.treasury_b = hard_floor * 0.7;
        assert!(mandate::default_alarm(&MandateState::default(), &overdraft));
        assert!(grade(&overdraft, true) < 3, "{iso}");
        let warned = MandateState {
            last_default_warning_day: 30,
            ..Default::default()
        };
        overdraft.treasury_b = -0.1;
        assert!(mandate::default_alarm(&warned, &overdraft));
        assert!(!mandate::default_alarm(&warned, &base));

        // A default caps the rating for as long as it is remembered.
        let mut defaulted = base.clone();
        defaulted.recent_defaults = 1;
        defaulted.default_memory_until = vec![100];
        defaulted.refresh_default_memory(99);
        assert_eq!(grade(&defaulted, false), 2, "{iso}");
        defaulted.refresh_default_memory(100);
        assert_eq!(grade(&defaulted, false), 5, "{iso}");
    }
    // The playtest: Estonia, June 2034.
    let mut estonia = healthy("233");
    estonia.debt_to_gdp_pct = 102.0;
    estonia.spread_bps = 204.0;
    estonia.treasury_b = -6.03;
    estonia.monthly_balance_b = -0.31;
    estonia.recent_defaults = 3;
    assert!(grade(&estonia, false) < 3);
}

/// Issue #223: the lines of the draft, with the extra ones, add up to the total.
#[test]
fn maneuver_draft_lines_add_up_to_the_total() {
    let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let drafts: [&[(&str, f64)]; 5] = [
        &[("income", 1.0)],
        &[("income", 5.0), ("vat", 4.0)],
        &[("income", 25.0), ("vat", 10.0), ("corporate", 15.0)],
        &[("income", -15.0), ("vat", -10.0)],
        &[("welfare", -5.0), ("healthcare", -3.0)],
    ];
    let mut seen = [false; 3];
    for steps in drafts {
        let mut draft = crate::economy::TaxManeuverDraft::default();
        for (field, step) in steps {
            let current = crate::economy::tax_rate_of(&italy, field)
                .or_else(|| crate::economy::budget_rate_of(&italy, field))
                .unwrap();
            draft.set(field, current + step);
        }
        let changes = draft.changes(&italy);
        let forecast = crate::economy::forecast_maneuver(&italy, &changes);
        let balance: f64 = changes.iter().map(|c| c.preview.balance_delta_b).sum();
        let approval: f64 = changes.iter().map(|c| c.preview.approval_delta_pt).sum();
        assert!(
            (balance + forecast.shock_balance_b - forecast.balance_delta_b).abs() < 1e-6,
            "{steps:?} {forecast:?}"
        );
        assert!(
            (approval + forecast.approval_cap_cut_pt + forecast.shock_approval_pt
                - forecast.approval_delta_pt)
                .abs()
                < 1e-6,
            "{steps:?} {forecast:?}"
        );
        let text = maneuver_extra_lines(&forecast).join("\n");
        let capped = forecast.approval_cap_cut_pt != 0.0;
        assert_eq!(text.contains("Tetto di ±5 pt"), capped, "{text}");
        assert_eq!(
            text.contains("Effetto d’urto"),
            forecast.is_shock(),
            "{text}"
        );
        if forecast.is_shock() {
            assert!(text.contains(&format!("{:+.2}B/m", forecast.shock_balance_b)));
            assert!(text.contains(&format!("{:+.2}", forecast.shock_approval_pt)));
        }
        seen[0] |= capped;
        seen[1] |= forecast.is_shock() && !text.contains("(al tetto)");
        seen[2] |= text.contains("(al tetto)");
    }
    assert_eq!(seen, [true; 3]);
}

/// #201: a nearer deadline does not hide the treaty to sign.
#[test]
fn the_treaty_deadline_stays_beside_a_nearer_one() {
    let mut italy = crate::economy::economy_for("380").unwrap();
    italy.next_election_day = 12;
    let mut wars = ActiveWars::default();
    assert!(treaty_hud_deadline(10, "380", &wars, true).is_none());
    let war = &mut wars.fronts[0];
    war.attacker = "380".into();
    war.capitulated = true;
    war.winner = "380".into();
    war.capitulated_day = Some(8);
    let near = next_hud_deadline(
        10,
        &italy,
        &EventState::default(),
        &MandateState::default(),
        &wars,
        true,
    )
    .expect("election");
    assert_eq!(near.tab, UiTab::Politics);
    let treaty = treaty_hud_deadline(10, "380", &wars, true).expect("treaty");
    assert_eq!(treaty.tab, UiTab::War);
    assert!(treaty.days_left > near.days_left);
}

/// The figures and both deadlines end before the date, for every nation.
#[test]
fn the_top_bar_never_runs_over_the_date() {
    // From the right edge: margin, buttons, speeds and date, plus the gap before it.
    const RIGHT_SIDE: f32 = 658.0;
    let deadline = |label, detail: &str, days_left| HudDeadline {
        label,
        detail: detail.into(),
        days_left,
        tab: UiTab::War,
        politics_sub_tab: None,
        urgent: true,
        hint: None,
    };
    let treaty = deadline("Trattato", "30 giorni", 30);
    let alert = deadline("Allerta crisi", "Scatta tra 12g", 12);
    let election = deadline("Prossima scadenza", "Elezioni · 628g", 628);
    let cases = [
        vec![&election],
        vec![&treaty, &election],
        vec![&treaty, &alert],
    ];
    let nations: Vec<NationEconomy> = world_isos()
        .map(|iso| crate::economy::economy_for(iso).unwrap())
        .collect();
    let ctx = egui::Context::default();
    theme::apply_theme(&ctx);
    let mut over = Vec::new();
    for _ in 0..2 {
        over.clear();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for screen in [1600.0, 1920.0] {
                for nation in &nations {
                    let start = draw_hud_nation_chip(ui, nation, &CampaignState::default())
                        .rect
                        .width()
                        + 20.0
                        + 32.0;
                    let room = screen - RIGHT_SIDE - start;
                    for deadlines in &cases {
                        let rect =
                            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(room, 48.0));
                        let layout = egui::Layout::left_to_right(egui::Align::TOP);
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(rect).layout(layout),
                            |ui| {
                                let fit = hud_fit(ui, nation, 78.0, deadlines);
                                ui.spacing_mut().item_spacing.x = fit.gap;
                                for kpi in HudKpi::ALL {
                                    draw_hud_kpi_chip(
                                        ui,
                                        kpi,
                                        nation,
                                        78.0,
                                        false,
                                        false,
                                        fit.shows_extra(kpi),
                                    );
                                }
                                draw_hud_deadlines(ui, deadlines, fit);
                                let end = ui.min_rect().right();
                                if end > room + 0.5 {
                                    over.push((screen, nation.name.clone(), end - room, fit));
                                }
                                if screen > 1900.0 && nation.iso_num == "380" {
                                    assert_eq!(fit.dropped, 0, "Italy hides figures at 1920");
                                }
                            },
                        );
                    }
                }
            }
        });
        output.textures_delta.clear();
    }
    assert!(over.is_empty(), "{} over: {over:#?}", over.len());
}

/// Issue #192: default, crisis, red phone and report on the same day.
#[test]
fn issue192_one_decision_window_at_a_time_and_none_is_lost() {
    let mut nation = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let mut campaign = CampaignState::default();
    let mut mandate = MandateState::default();
    let day = (1..200)
        .find(|day| GameClock { day: *day }.is_quarter_end())
        .expect("quarter end");
    mandate::evaluate(&mut mandate, &nation, &campaign, &[], 0, false);
    nation.treasury_b = mandate::default_thresholds(nation.gdp_b).0 - 1.0;
    mandate.last_default_warning_day = 1;
    let news = NewsLog::default();
    mandate::evaluate_live(
        &mut mandate,
        &mut nation,
        &mut campaign,
        &[],
        &news,
        day,
        true,
        true,
    );
    assert_eq!(mandate.outcome.as_deref(), Some("Default sovrano"));
    mandate.council.open = true;
    let mut events = EventState {
        pending: Some(crate::events::PendingEvent {
            template_id: "test".into(),
            title: "Crisi".into(),
            description: String::new(),
            opposition: false,
            choices: Vec::new(),
        }),
        ..EventState::default()
    };
    let mut nexus = crate::nexus::NexusState {
        pending_call: Some(crate::nexus::build_spread_emergency_call(&nation)),
        ..Default::default()
    };
    let mut shown = Vec::new();
    while let Some(window) = next_decision(&events, &mandate, &nexus) {
        shown.push(window);
        match window {
            DecisionWindow::Outcome => {
                let choice = mandate::DebtCrisisChoice::DebtRestructuring;
                mandate::resolve_debt_crisis(&mut mandate, &mut nation, choice, day);
            }
            DecisionWindow::Crisis => events.pending = None,
            DecisionWindow::RedPhone => nexus.pending_call = None,
            DecisionWindow::QuarterlyReport => mandate::dismiss_quarterly_report(&mut mandate),
            DecisionWindow::Finale => {
                mandate.council.finales.remove(0);
            }
            DecisionWindow::BreakingNews => {
                events.breaking.dismiss_front();
            }
            DecisionWindow::Council => mandate.council.open = false,
        }
    }
    assert_eq!(
        shown,
        [
            DecisionWindow::Outcome,
            DecisionWindow::Crisis,
            DecisionWindow::RedPhone,
            DecisionWindow::QuarterlyReport,
            DecisionWindow::Council,
        ]
    );
}

/// Issue #195: outside the news, for as long as the treasury is in danger.
#[test]
fn issue195_default_risk_and_alerts_stay_in_the_hud() {
    let mut italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
    let mut events = EventState::default();
    let mandate = MandateState::default();
    let wars = ActiveWars::default();
    let floor = mandate::default_thresholds(italy.gdp_b).0;
    italy.treasury_b = floor * 0.7;
    // Two weeks apart, with no month end in between.
    for day in [40, 54] {
        let chip = next_hud_deadline(day, &italy, &events, &mandate, &wars, true).unwrap();
        assert_eq!(chip.label, "Rischio default");
        assert_eq!(chip.tab, UiTab::Economy);
        let hint = chip.hint.expect("explanation");
        for part in [
            format_billions(italy.treasury_b),
            format_billions(floor),
            "Troika".into(),
            "il governo cade".into(),
        ] {
            assert!(hint.contains(&part), "{part} missing in {hint}");
        }
    }
    // The opposition does not answer for the treasury.
    let other = next_hud_deadline(40, &italy, &events, &mandate, &wars, false).unwrap();
    assert_ne!(other.label, "Rischio default");
    italy.treasury_b = 50.0;
    italy.spread_bps = 200.0;
    events.alerts.push(crate::events::CrisisAlert {
        template_id: "gov_spread_storm".into(),
        since_day: 30,
        deadline: 60,
    });
    let chip = next_hud_deadline(40, &italy, &events, &mandate, &wars, true).unwrap();
    assert_eq!((chip.label, chip.tab), ("Allerta crisi", UiTab::Economy));
    assert!(chip
        .hint
        .unwrap()
        .contains("spread 200 pb (massimo 165 pb)"));
}

/// Issue #183: a law approved at home looked like a Ukrainian one.
#[test]
fn issue183_player_messages_stay_out_of_foreign_cards() {
    assert_eq!(notice_place(true, "380", "380"), NoticePlace::Drawer);
    assert_eq!(notice_place(true, "804", "380"), NoticePlace::Toast);
    assert_eq!(notice_place(false, "804", "380"), NoticePlace::Toast);
}

/// Issue #183: 512 bps in the summary and 508 in the explanation.
#[test]
fn issue183_explanation_and_summary_share_the_same_figures() {
    let mut ukraine = crate::economy::opening_nation_for("804", "380").expect("ukraine opening");
    let diplomacy = DiplomacyState::default();
    for spread in [508.0, 512.5] {
        ukraine.spread_bps = spread;
        let log = crate::economy::live_causal_log(&ukraine, &diplomacy, 45);
        let expected = format!("Spread a {:.0} pb", spread.round());
        assert!(
            log.iter().any(|item| item.headline.contains(&expected)),
            "{expected} missing in {log:?}"
        );
    }
}
