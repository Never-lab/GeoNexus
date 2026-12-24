use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    campaign::CampaignState,
    countries::Nation,
    diplomacy::DiplomacyState,
    economy::{advance_world, economy_for, world_isos, ClimateState, GlobalMarket, NationEconomy},
    economy::{player_iso, set_player_iso},
    events::{resolve_choice, EventState},
    game::{GameClock, MapView, PlayPhase, FEATURED_NATIONS},
    intel::IntelState,
    mandate::{self, MandateState},
    picking::{NationFocus, ShellPointerBlock, UiRect},
    save::{read_save, save_path, write_save, NativeSave, SaveNotice},
    war::ActiveWars,
};

pub struct NationUiPlugin;

impl Plugin for NationUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<GameClock>()
            .init_resource::<PlayPhase>()
            .init_resource::<MapView>()
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShellState<'w> {
    phase: ResMut<'w, PlayPhase>,
    view: ResMut<'w, MapView>,
    focus: ResMut<'w, NationFocus>,
}

type WorldResources<'w> = (
    ResMut<'w, GlobalMarket>,
    ResMut<'w, ClimateState>,
    ResMut<'w, ActiveWars>,
    ResMut<'w, IntelState>,
    ResMut<'w, DiplomacyState>,
    ResMut<'w, CampaignState>,
    ResMut<'w, EventState>,
    ResMut<'w, MandateState>,
);

#[allow(clippy::too_many_arguments)]
fn draw_nation_panel(
    mut contexts: EguiContexts,
    mut clock: ResMut<GameClock>,
    mut world: WorldResources,
    nations: Query<(Entity, &Nation)>,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut notice: ResMut<SaveNotice>,
    mut shell: ShellState,
    mut block: ResMut<ShellPointerBlock>,
) -> Result {
    // §4: apply egui style each frame before panels
    let ctx = contexts.ctx_mut()?;
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        // spacing button_padding = (13,8), item_spacing.x = 7
        style.spacing.button_padding = egui::vec2(13.0, 8.0);
        style.spacing.item_spacing = egui::vec2(7.0, 4.0);
        // visuals.widgets inativa/hovered/active = base .btn
        // fill/border/text + corner_radius = 5
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 38, 47);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_premultiplied(42, 51, 62, 245);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(22, 27, 34);
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(154, 165, 177, 43));
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(170, 180, 192, 71));
        style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(200, 174, 116, 115));
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(5);
        style.visuals.panel_fill = egui::Color32::from_rgb(25, 31, 39);
        style.visuals.window_fill = egui::Color32::from_rgb(18, 23, 29);
        style.visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(200, 174, 116, 46);
        style.visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 174, 116));
    });
    // ensure z-order: hud 20, drawer 25 (set via block rects below)
    let phase = &mut shell.phase;
    let view = &mut shell.view;
    let focus = &mut shell.focus;
    let selected = focus.selected.as_deref().and_then(|iso| {
        nations
            .iter()
            .find(|(_, nation)| nation.iso_num == iso)
            .map(|(_, nation)| nation)
    });
    let selected_economy = focus.selected.as_deref().and_then(|iso| {
        economies
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| economy.clone())
    });
    let hovered = focus.hovered.as_deref().and_then(|iso| {
        nations
            .iter()
            .find(|(_, nation)| nation.iso_num == iso)
            .map(|(_, nation)| nation)
    });
    let (year, month, day) = clock.date_parts();
    if **phase == PlayPhase::Running && world.7.objectives.is_empty() {
        if let Some(nation) = player_nation(&economies) {
            mandate::evaluate(
                &mut world.7,
                &nation,
                &world.5,
                clock.day,
                clock.is_month_end(),
            );
        }
    }

    let ctx = contexts.ctx_mut()?;
    if **phase == PlayPhase::Menu {
        *block = ShellPointerBlock::default();
        draw_menu(
            ctx,
            focus,
            phase,
            view,
            &mut clock,
            &mut world,
            &mut economies,
            &mut notice,
        );
        return Ok(());
    }

    let player = player_nation(&economies);
    let mut root = egui::Ui::new(
        ctx.clone(),
        "shell".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    let hud = egui::Panel::top("hud")
        .min_size(58.0)
        .max_size(58.0)
        .show(&mut root, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{year:04}-{month:02}-{day:02}"));
            if let Some(economy) = &player {
                ui.separator();
                ui.label(economy.name.as_str());
                ui.label(format!("PIL {:.0}", economy.gdp_b));
                ui.label(format!("Cassa {:.1}", economy.treasury_b));
                ui.label(format!(
                    "Energia {:.0}%",
                    economy.energy_reserve_ratio * 100.0
                ));
                ui.label(format!("Spread {:.0}", economy.spread_bps));
            }
        });
    });
    let dock = egui::Panel::bottom("dock")
        .min_size(72.0)
        .max_size(72.0)
        .show(&mut root, |ui| {
        ui.horizontal(|ui| {
            if ui
                .selectable_label(**view == MapView::Map, "Mappa")
                .clicked()
            {
                **view = MapView::Map;
            }
            if ui
                .selectable_label(**view == MapView::Globe, "Globo")
                .clicked()
            {
                **view = MapView::Globe;
            }
            if let Some(nation) = hovered {
                ui.separator();
                ui.label(&nation.name);
            }
        });
    });
    let panel = egui::Panel::left("command")
        .min_size(500.0)
        .max_size(500.0)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if ui.button("La tua nazione").clicked() {
                    focus.selected = Some(player_iso().to_string());
                }
                match selected {
                    Some(nation) => {
                        ui.label(format!("{} ({})", nation.name, nation.iso_num));
                        match selected_economy {
                            Some(economy) => {
                                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                                ui.label(format!(
                                    "Disoccupazione {:.2}%",
                                    economy.unemployment_pct
                                ));
                                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                                ui.label(format!(
                                    "Saldo mese {:.2} mld $",
                                    economy.monthly_balance_b
                                ));
                                ui.label(format!(
                                    "Riserva energia {:.2}",
                                    economy.energy_reserve_ratio
                                ));
                                ui.label(format!(
                                    "Prezzo elettricità {:.2}",
                                    economy.electricity_price_idx
                                ));
                                ui.label(format!("Logoramento {:.2}", economy.war_exhaustion));
                                ui.label(format!(
                                    "Forze {:.2} / {:.2} / {:.2}",
                                    economy.forces.land, economy.forces.air, economy.forces.sea
                                ));
                                if economy.occupied {
                                    ui.label(format!("Occupata da {}", economy.controller_iso));
                                }
                                ui.label(format!(
                                    "Ricerca {:.1} / {:.1} / {:.1}",
                                    economy.research[0], economy.research[1], economy.research[2]
                                ));
                                if economy.building_plants() > 0 {
                                    ui.label(format!("Cantieri {}", economy.building_plants()));
                                }
                                if let Some(bloc) = economy.bloc {
                                    ui.label(format!("Blocco {}", bloc.label()));
                                }
                                if nation.iso_num != player_iso() {
                                    ui.label(format!(
                                        "Relazioni {:.0}",
                                        world.3.relation(player_iso(), &nation.iso_num)
                                    ));
                                }
                                if let Some(war) = world.2.involves(&nation.iso_num) {
                                    let foe = if war.attacker == nation.iso_num {
                                        war.defender.as_str()
                                    } else {
                                        war.attacker.as_str()
                                    };
                                    ui.label(format!(
                                        "Fronte vs {foe}: {:.2}  intensità {:.2}",
                                        war.attacker_progress, war.intensity
                                    ));
                                }
                            }
                            None => {
                                ui.label("Economia non ancora portata");
                            }
                        }
                    }
                    None => {
                        ui.label("Nessuna nazione selezionata");
                    }
                }
                if let Some(nation) = hovered {
                    ui.label(format!("Hover: {}", nation.name));
                }
                if let Some(outcome) = world.7.outcome.clone() {
                    ui.separator();
                    ui.label(&outcome);
                    if ui.button("Continua").clicked() {
                        acknowledge_player(&mut world.7, &mut economies);
                    }
                } else if !world.7.objectives.is_empty() {
                    ui.separator();
                    for objective in &world.7.objectives {
                        let mark = if objective.done {
                            "ok"
                        } else if objective.failed {
                            "no"
                        } else {
                            ".."
                        };
                        ui.label(format!(
                            "{mark} {} {:.0}/{:.0} {}%",
                            objective.title,
                            objective.current,
                            objective.target,
                            objective.progress
                        ));
                    }
                }
                let incoming: Vec<_> = world
                    .4
                    .proposals
                    .iter()
                    .filter(|proposal| proposal.to_iso == player_iso())
                    .cloned()
                    .collect();
                if !incoming.is_empty() {
                    ui.separator();
                    for proposal in incoming {
                        ui.label(&proposal.title);
                        ui.horizontal(|ui| {
                            if ui
                                .button(format!("Accetta {}", proposal.from_iso))
                                .clicked()
                            {
                                answer_proposal(
                                    &mut world.4,
                                    &mut world.3,
                                    &world.2,
                                    &world.5,
                                    &clock,
                                    &mut economies,
                                    &proposal.id,
                                    true,
                                );
                            }
                            if ui
                                .button(format!("Rifiuta {}", proposal.from_iso))
                                .clicked()
                            {
                                answer_proposal(
                                    &mut world.4,
                                    &mut world.3,
                                    &world.2,
                                    &world.5,
                                    &clock,
                                    &mut economies,
                                    &proposal.id,
                                    false,
                                );
                            }
                        });
                    }
                }
                if world.5.player_government
                    && selected.is_some_and(|nation| nation.iso_num != player_iso())
                {
                    ui.separator();
                    let target = selected
                        .map(|nation| nation.iso_num.clone())
                        .unwrap_or_default();
                    for action in crate::foreign::ForeignAction::ALL {
                        if ui.button(action.title()).clicked() {
                            notice.message = run_foreign_action(
                                &mut world.3,
                                &mut world.2,
                                &mut world.4,
                                &world.5,
                                &mut economies,
                                &target,
                                action,
                            );
                        }
                    }
                    ui.horizontal(|ui| {
                        for kind in crate::intel::OpKind::ALL {
                            if ui.button(kind.label()).clicked() {
                                notice.message = run_intel_op(
                                    &mut world.3,
                                    &world.2,
                                    &world.5,
                                    &clock,
                                    &mut economies,
                                    &target,
                                    kind,
                                );
                            }
                        }
                    });
                    let ready = world
                        .3
                        .agency(player_iso())
                        .map(|agency| agency.ready_agent_ids())
                        .unwrap_or_default();
                    ui.horizontal(|ui| {
                        for id in ready {
                            if ui.button(format!("Assegna {id}")).clicked() {
                                notice.message = run_intel_assign(
                                    &mut world.3,
                                    &world.5,
                                    &economies,
                                    &target,
                                    &id,
                                );
                            }
                        }
                        if ui.button("Ripiega rete").clicked() {
                            notice.message =
                                run_intel_exfil(&mut world.3, &world.5, &economies, &target);
                        }
                    });
                }
                if selected.is_some_and(|nation| nation.iso_num == player_iso()) {
                    ui.separator();
                    ui.label(format!(
                        "Campagna slancio {:.1} fondi {:.1} cred {:.0}",
                        world.5.momentum, world.5.funds_m, world.5.credibility
                    ));
                    for action in crate::campaign::CampaignAction::ALL {
                        if ui.button(action.title()).clicked() {
                            notice.message =
                                run_campaign_action(&mut world.5, &clock, &mut economies, action);
                        }
                    }
                    if world.5.player_government && ui.button("Elezioni anticipate").clicked() {
                        notice.message = run_snap_election(&mut world.5, &clock, &mut economies);
                    }
                    if !world.5.player_government {
                        for action in crate::politics::OppositionAction::ALL {
                            if ui.button(action.title()).clicked() {
                                notice.message = run_opposition_action(
                                    &mut world.5,
                                    &clock,
                                    &mut economies,
                                    action,
                                );
                            }
                        }
                    }
                    if world.5.player_government {
                        if let Some(agency) = world.3.agency(player_iso()) {
                            ui.separator();
                            ui.label(format!(
                                "Intelligence {:.0} IP  agenti {}  {}  {}",
                                agency.intel_points(),
                                agency.agent_count(),
                                agency.budget_level.label(),
                                agency.posture.label()
                            ));
                            ui.horizontal(|ui| {
                                for level in crate::intel::BudgetLevel::ALL {
                                    if ui.button(level.label()).clicked() {
                                        notice.message = run_intel_budget(
                                            &mut world.3,
                                            &world.5,
                                            &economies,
                                            level,
                                        );
                                    }
                                }
                            });
                            ui.horizontal(|ui| {
                                for posture in crate::intel::Posture::ALL {
                                    if ui.button(posture.label()).clicked() {
                                        notice.message = run_intel_posture(
                                            &mut world.3,
                                            &world.5,
                                            &economies,
                                            posture,
                                        );
                                    }
                                }
                                if ui.button("Rastrella").clicked() {
                                    notice.message = run_intel_sweep(
                                        &mut world.3,
                                        &world.5,
                                        &clock,
                                        &mut economies,
                                    );
                                }
                                if ui.button("Recluta").clicked() {
                                    notice.message = run_intel_recruit(
                                        &mut world.3,
                                        &world.5,
                                        &clock,
                                        &mut economies,
                                    );
                                }
                            });
                        }
                        if let Some(economy) = player_nation(&economies) {
                            for ministry in [
                                crate::cabinet::Ministry::Economy,
                                crate::cabinet::Ministry::Foreign,
                                crate::cabinet::Ministry::Defense,
                                crate::cabinet::Ministry::Interior,
                                crate::cabinet::Ministry::Energy,
                                crate::cabinet::Ministry::Health,
                                crate::cabinet::Ministry::Justice,
                                crate::cabinet::Ministry::Intelligence,
                            ] {
                                let holder = economy
                                    .politicians
                                    .iter()
                                    .find(|person| person.ministry == Some(ministry))
                                    .map(|person| person.id.clone())
                                    .unwrap_or_else(|| "vacante".into());
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}: {holder}", ministry.label()));
                                    if ui.button(format!("Revoca {}", ministry.label())).clicked() {
                                        notice.message = run_cabinet(
                                            &world.5,
                                            &mut economies,
                                            Some(ministry),
                                            None,
                                        );
                                    }
                                });
                            }
                            let reserves: Vec<String> = economy
                                .politicians
                                .iter()
                                .filter(|person| person.ministry.is_none())
                                .map(|person| person.id.clone())
                                .collect();
                            for id in reserves {
                                ui.label(&id);
                                ui.horizontal(|ui| {
                                    for ministry in [
                                        crate::cabinet::Ministry::Economy,
                                        crate::cabinet::Ministry::Foreign,
                                        crate::cabinet::Ministry::Defense,
                                        crate::cabinet::Ministry::Interior,
                                        crate::cabinet::Ministry::Energy,
                                        crate::cabinet::Ministry::Health,
                                        crate::cabinet::Ministry::Justice,
                                        crate::cabinet::Ministry::Intelligence,
                                    ] {
                                        if ui.button(ministry.label()).clicked() {
                                            notice.message = run_cabinet(
                                                &world.5,
                                                &mut economies,
                                                Some(ministry),
                                                Some(id.clone()),
                                            );
                                        }
                                    }
                                });
                            }
                        }
                        ui.horizontal(|ui| {
                            if ui.button("IRPEF +1").clicked() {
                                notice.message = run_fiscal(
                                    &world.0,
                                    &world.2,
                                    &world.4,
                                    &world.5,
                                    &clock,
                                    &mut economies,
                                    "income",
                                    1.0,
                                    true,
                                );
                            }
                            if ui.button("Sanita +0.2").clicked() {
                                notice.message = run_fiscal(
                                    &world.0,
                                    &world.2,
                                    &world.4,
                                    &world.5,
                                    &clock,
                                    &mut economies,
                                    "healthcare",
                                    0.2,
                                    false,
                                );
                            }
                            for (label, kind) in [
                                ("Solare", "solar"),
                                ("Eolico", "wind"),
                                ("Gas", "gas"),
                                ("Idro", "hydro"),
                                ("Carbone", "coal"),
                                ("Nucleare", "nuclear"),
                            ] {
                                if ui.button(label).clicked() {
                                    notice.message = run_plant(
                                        &world.0,
                                        &world.2,
                                        &world.4,
                                        &world.5,
                                        &clock,
                                        &mut economies,
                                        kind,
                                    );
                                }
                            }
                        });
                        if let Some(economy) = player_nation(&economies) {
                            let lines = economy.plant_lines();
                            for (index, line) in lines.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(line);
                                    if ui.button(format!("Dismetti {index}")).clicked() {
                                        notice.message = run_decommission(
                                            &world.0,
                                            &world.2,
                                            &world.4,
                                            &world.5,
                                            &clock,
                                            &mut economies,
                                            index,
                                        );
                                    }
                                });
                            }
                        }
                        ui.separator();
                        let active = player_nation(&economies)
                            .map(|nation| nation.law_ids.clone())
                            .unwrap_or_default();
                        for law in crate::laws::catalog() {
                            if active.iter().any(|id| id == law.id) {
                                ui.label(format!("In vigore: {}", law.title));
                                continue;
                            }
                            if ui.button(format!("Proponi {}", law.title)).clicked() {
                                propose_player_law(&world.5, &mut economies, law.id);
                                if let Some(nation) = player_nation(&economies) {
                                    mandate::evaluate(
                                        &mut world.7,
                                        &nation,
                                        &world.5,
                                        clock.day,
                                        clock.is_month_end(),
                                    );
                                }
                            }
                        }
                    }
                }
                if let Some(pending) = world.6.pending.clone() {
                    ui.separator();
                    ui.label(&pending.title);
                    ui.label(&pending.description);
                    for choice in &pending.choices {
                        if ui.button(&choice.label).clicked() {
                            let mut nations: Vec<NationEconomy> = economies
                                .iter()
                                .map(|(_, economy)| economy.clone())
                                .collect();
                            resolve_choice(
                                &mut world.6,
                                &mut nations,
                                &mut world.5,
                                &mut world.3,
                                &world.0,
                                &world.2,
                                &world.4,
                                clock.day,
                                &choice.id,
                            );
                            for (_, mut economy) in economies.iter_mut() {
                                if let Some(next) = nations
                                    .iter()
                                    .find(|nation| nation.iso_num == economy.iso_num)
                                {
                                    *economy = next.clone();
                                }
                            }
                            if let Some(nation) = player_nation(&economies) {
                                mandate::evaluate(
                                    &mut world.7,
                                    &nation,
                                    &world.5,
                                    clock.day,
                                    clock.is_month_end(),
                                );
                            }
                        }
                        ui.label(&choice.preview);
                    }
                }
                ui.horizontal(|ui| {
                    let blocked = world.6.pending.is_some() || world.7.outcome.is_some();
                    if ui.button("Avanza giorno").clicked() && !blocked {
                        advance_live(
                            &mut clock,
                            &mut world.0,
                            &mut world.1,
                            &mut world.2,
                            &mut world.3,
                            &mut world.4,
                            &mut world.5,
                            &mut world.6,
                            &mut economies,
                        );
                        if let Some(nation) = player_nation(&economies) {
                            mandate::evaluate(
                                &mut world.7,
                                &nation,
                                &world.5,
                                clock.day,
                                clock.is_month_end(),
                            );
                        }
                    }
                    if ui.button("Avanza mese").clicked() && !blocked {
                        loop {
                            advance_live(
                                &mut clock,
                                &mut world.0,
                                &mut world.1,
                                &mut world.2,
                                &mut world.3,
                                &mut world.4,
                                &mut world.5,
                                &mut world.6,
                                &mut economies,
                            );
                            if let Some(nation) = player_nation(&economies) {
                                mandate::evaluate(
                                    &mut world.7,
                                    &nation,
                                    &world.5,
                                    clock.day,
                                    clock.is_month_end(),
                                );
                            }
                            if clock.is_month_end()
                                || world.6.pending.is_some()
                                || world.7.outcome.is_some()
                            {
                                break;
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("Salva").clicked() {
                        let snapshot = NativeSave::capture(
                            &clock, &world.0, &world.1, &world.2, &world.3, &world.4, &world.5,
                            &world.6, &world.7, &economies,
                        );
                        notice.message = match write_save(&save_path(), &snapshot) {
                            Ok(()) => "Salvato".into(),
                            Err(err) => format!("Salvataggio fallito: {err}"),
                        };
                    }
                    if ui.button("Carica").clicked() {
                        notice.message = match read_save(&save_path()) {
                            Ok(save) => {
                                match save.apply(
                                    &mut clock,
                                    &mut world.0,
                                    &mut world.1,
                                    &mut world.2,
                                    &mut world.3,
                                    &mut world.4,
                                    &mut world.5,
                                    &mut world.6,
                                    &mut world.7,
                                    &mut economies,
                                ) {
                                    Ok(()) => "Caricato".into(),
                                    Err(err) => format!("Caricamento fallito: {err}"),
                                }
                            }
                            Err(err) => format!("Caricamento fallito: {err}"),
                        };
                    }
                });
                if !notice.message.is_empty() {
                    ui.label(&notice.message);
                }
            });
        });
    block.hud = Some(ui_rect(hud.response.rect));
    block.dock = Some(ui_rect(dock.response.rect));
    block.panel = Some(ui_rect(panel.response.rect));
    Ok(())
}

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect {
        min: Vec2::new(rect.min.x, rect.min.y),
        max: Vec2::new(rect.max.x, rect.max.y),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    egui::Window::new("Nuova partita")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading("GeoNexus 2026");
            ui.label("Scegli la nazione sul globo o dalla lista, poi avvia.");
            ui.separator();
            for iso in FEATURED_NATIONS {
                let name = crate::economy::nation_name(iso).unwrap_or(iso);
                let selected = focus.selected.as_deref() == Some(iso);
                if ui.selectable_label(selected, name).clicked() {
                    focus.selected = Some(iso.to_string());
                }
            }
            ui.separator();
            let picked = focus.selected.clone();
            match picked.as_deref() {
                Some(iso) => {
                    let economy = economies
                        .iter()
                        .find(|(nation, _)| nation.iso_num == iso)
                        .map(|(_, economy)| economy.clone())
                        .or_else(|| economy_for(iso));
                    if let Some(economy) = economy {
                        ui.label(format!(
                            "{}  debito {:.1}%  energia {:.0}%  spread {:.0}",
                            economy.name,
                            economy.debt_to_gdp_pct,
                            economy.energy_reserve_ratio * 100.0,
                            economy.spread_bps
                        ));
                    }
                    if ui.button("Inizia").clicked() {
                        begin_run(iso, focus, phase, view, world, economies);
                    }
                }
                None => {
                    ui.label("Nessuna nazione selezionata");
                }
            }
            if save_path().exists() && ui.button("Carica").clicked() {
                notice.message = match read_save(&save_path()) {
                    Ok(save) => match save.apply(
                        clock,
                        &mut world.0,
                        &mut world.1,
                        &mut world.2,
                        &mut world.3,
                        &mut world.4,
                        &mut world.5,
                        &mut world.6,
                        &mut world.7,
                        economies,
                    ) {
                        Ok(()) => {
                            *phase = PlayPhase::Running;
                            *view = MapView::Map;
                            focus.selected = Some(player_iso().to_string());
                            "Caricato".into()
                        }
                        Err(err) => format!("Caricamento fallito: {err}"),
                    },
                    Err(err) => format!("Caricamento fallito: {err}"),
                };
            }
            if !notice.message.is_empty() {
                ui.label(&notice.message);
            }
        });
}

fn begin_run(
    iso: &str,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    if !set_player_iso(iso) {
        return;
    }
    for (_, mut economy) in economies.iter_mut() {
        crate::economy::reseat_player_party(&mut economy, iso);
    }
    let nations: Vec<NationEconomy> = if economies.iter().next().is_some() {
        economies
            .iter()
            .map(|(_, economy)| economy.clone())
            .collect()
    } else {
        world_isos().filter_map(economy_for).collect()
    };
    crate::diplomacy::reseat_opening(&mut world.4, &world.3, &world.2, &nations);
    focus.selected = Some(iso.to_string());
    *phase = PlayPhase::Running;
    // Wave 2: start on globe with ships visible (per spec visualization)
    *view = MapView::Globe;
}

fn player_nation(economies: &Query<(&Nation, &mut NationEconomy)>) -> Option<NationEconomy> {
    economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso())
        .map(|(_, economy)| economy.clone())
}

#[allow(clippy::too_many_arguments)]
fn answer_proposal(
    diplomacy: &mut crate::diplomacy::DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    proposal_id: &str,
    accept: bool,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let _ = crate::diplomacy::respond(
        diplomacy,
        intel,
        wars,
        &mut nations,
        clock.day,
        campaign.player_government,
        proposal_id,
        accept,
    );
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

fn nation_slice(economies: &Query<(&Nation, &mut NationEconomy)>) -> Vec<NationEconomy> {
    economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect()
}

fn run_intel_budget(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    level: crate::intel::BudgetLevel,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_budget_level(intel, &nations, campaign.player_government, level) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_posture(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    posture: crate::intel::Posture,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_posture(intel, &nations, campaign.player_government, posture) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_sweep(
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::player_sweep(
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn run_intel_recruit(
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::recruit_agent(
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn run_intel_assign(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    agent_id: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::assign_agent(
        intel,
        &nations,
        campaign.player_government,
        target,
        agent_id,
    ) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_exfil(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::exfiltrate_network(intel, &nations, campaign.player_government, target) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_op(
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    kind: crate::intel::OpKind,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::launch_player_op(
        intel,
        &mut nations,
        wars,
        clock.day,
        campaign.player_government,
        target,
        kind,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn run_foreign_action(
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    action: crate::foreign::ForeignAction,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::foreign::act(
        action,
        intel,
        wars,
        diplomacy,
        &mut nations,
        target,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

#[allow(clippy::too_many_arguments)]
fn run_fiscal(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    field: &str,
    delta: f64,
    tax: bool,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let result = if tax {
        crate::economy::nudge_player_tax(
            &mut nations,
            market,
            wars,
            diplomacy,
            clock.day,
            field,
            delta,
            campaign.player_government,
        )
    } else {
        crate::economy::nudge_player_budget(
            &mut nations,
            market,
            wars,
            diplomacy,
            clock.day,
            field,
            delta,
            campaign.player_government,
        )
    };
    write_back(economies, &nations);
    match result {
        Ok(()) => "Bilancio aggiornato".into(),
        Err(message) => message,
    }
}

fn run_plant(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: &str,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::build_player_plant(
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        kind,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

fn write_back(economies: &mut Query<(&Nation, &mut NationEconomy)>, nations: &[NationEconomy]) {
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

fn run_campaign_action(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    action: crate::campaign::CampaignAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::campaign::execute(campaign, &mut economy, clock.day, action) {
                Ok(message) | Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_cabinet(
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    ministry: Option<crate::cabinet::Ministry>,
    politician_id: Option<String>,
) -> String {
    let Some(ministry) = ministry else {
        return "Dicastero assente".into();
    };
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            let result = if let Some(id) = politician_id {
                crate::cabinet::appoint(&mut economy, ministry, &id, campaign.player_government)
            } else {
                crate::cabinet::dismiss(&mut economy, ministry, campaign.player_government)
            };
            return match result {
                Ok(message) | Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_decommission(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    index: usize,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::decommission_player_plant(
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        index,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

fn run_opposition_action(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    action: crate::politics::OppositionAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::politics::perform_opposition(
                &mut economy,
                campaign,
                clock.day,
                action,
            ) {
                Ok(message) | Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_snap_election(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::campaign::call_snap_election(campaign, &mut economy, clock.day) {
                Ok(()) => "Elezioni anticipate convocate".into(),
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn propose_player_law(
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    law_id: &str,
) {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            let _ = crate::laws::propose(&mut economy, campaign.player_government, law_id, false);
            break;
        }
    }
}

fn acknowledge_player(
    mandate: &mut MandateState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            mandate::acknowledge(mandate, &mut economy);
            break;
        }
    }
}

fn live_roll() -> f64 {
    // shortcut: the live roll is not saved, so a load starts a new sequence
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0xA5A5_1F3C_9E37_79B9);
    let mut state = STATE.load(Ordering::Relaxed);
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    STATE.store(state, Ordering::Relaxed);
    (state >> 11) as f64 / ((1u64 << 53) as f64)
}

#[allow(clippy::too_many_arguments)]
fn advance_live(
    clock: &mut GameClock,
    market: &mut GlobalMarket,
    climate: &mut ClimateState,
    wars: &mut ActiveWars,
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    campaign: &mut CampaignState,
    events: &mut EventState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    advance_world(
        clock,
        market,
        climate,
        wars,
        &mut nations,
        intel,
        diplomacy,
        campaign,
        events,
        &mut live_roll,
    );
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}
