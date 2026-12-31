use super::*;
use crate::council::{self, Change, Decision};

fn text(ui: &mut egui::Ui, content: impl Into<String>, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(egui::RichText::new(content).size(size).color(color)).wrap());
}

fn dialog(ctx: &egui::Context, id: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let _ = crate::modals::backdrop(ctx, &format!("{id}-backdrop"), 185);
    egui::Window::new(id)
        .id(egui::Id::new(id))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, crate::skin::surface(egui::Margin::ZERO, add));
}

fn footer_button(ui: &mut egui::Ui, width: f32, hint: &str, label: &str) -> bool {
    let mut clicked = false;
    crate::modals::modal_footer(ui, width, |ui| {
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            ui.label(
                egui::RichText::new(hint)
                    .size(12.0)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                clicked = crate::theme::button_sized_surface(
                    ui,
                    label,
                    ButtonVariant::Primary,
                    ButtonSize::Medium,
                    egui::vec2(150.0, 32.0),
                    true,
                )
                .clicked();
            });
        });
    });
    clicked
}

/// Minister who backs the decision; the shadow cabinet speaks through the
/// first figures of the player's own party.
fn sponsor<'a>(
    nation: &'a NationEconomy,
    decision: &Decision,
    position: usize,
) -> Option<&'a crate::cabinet::Politician> {
    match decision.ministry {
        Some(ministry) => nation
            .politicians
            .iter()
            .find(|person| person.ministry == Some(ministry))
            .or_else(|| crate::cabinet::head_of_government(&nation.politicians)),
        None => {
            let party = nation.parties.iter().find(|party| party.is_player_party)?;
            let own: Vec<_> = nation
                .politicians
                .iter()
                .filter(|person| person.party_id == party.id)
                .collect();
            (!own.is_empty()).then(|| own[position % own.len()])
        }
    }
}

fn draw_proposal(
    ui: &mut egui::Ui,
    nation: &NationEconomy,
    decision: &Decision,
    position: usize,
    approved: bool,
) -> bool {
    let mut clicked = false;
    let person = sponsor(nation, decision, position);
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if let Some(person) = person {
                draw_politician_portrait_in_roster(
                    ui,
                    person,
                    &nation.politicians,
                    Some(&nation.iso_num),
                    64.0,
                );
            }
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 3.0;
                text(ui, decision.title, 15.0, crate::theme::TEXT_PRIMARY);
                if let Some(person) = person {
                    text(
                        ui,
                        format!("{} · {}", person.full_name(), person.role_title),
                        12.0,
                        crate::theme::TEXT_MUTED,
                    );
                }
                text(
                    ui,
                    format!("«{}»", decision.pitch),
                    13.0,
                    crate::theme::TEXT_SECONDARY,
                );
                ui.add_space(3.0);
                text(
                    ui,
                    format!("Costo certo: {}", decision.cost_text(nation)),
                    13.0,
                    crate::theme::TEXT_PRIMARY,
                );
                text(
                    ui,
                    format!(
                        "Effetto previsto tra {} giorni: {}",
                        decision.delay_days,
                        decision.forecast_text(nation)
                    ),
                    13.0,
                    crate::theme::TEXT_PRIMARY,
                );
                text(
                    ui,
                    format!("Incertezza {}", decision.uncertainty.label()),
                    12.0,
                    crate::theme::TEXT_MUTED,
                );
                ui.add_space(3.0);
                if approved {
                    text(ui, "Approvata", 13.0, crate::theme::TEXT_OK);
                    return;
                }
                let refusal = decision.refusal(nation);
                clicked = theme::button_enabled(
                    ui,
                    "Approva",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    refusal.is_none(),
                )
                .clicked();
                if let Some(refusal) = refusal {
                    text(ui, refusal, 12.0, crate::theme::TEXT_WARN);
                }
            });
        });
    });
    clicked
}

/// Monthly council: up to three proposals, each with sponsor, sure cost,
/// expected effect and uncertainty (issue #90).
pub(crate) fn draw_council_modal(
    ctx: &egui::Context,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    sfx: &mut SfxRequests,
) {
    let player_iso = world.player.iso();
    // Emergencies and reports come first: the council waits for its turn.
    if !world.mandate.council.open
        || world.mandate.outcome.is_some()
        || world.mandate.pending_quarterly_report.is_some()
        || !world.mandate.council.finales.is_empty()
        || world.events.pending.is_some()
        || world.nexus.pending_call.is_some()
    {
        return;
    }
    let Some(nation) = player_nation(player_iso, economies) else {
        return;
    };
    let government = world.campaign.player_government;
    let proposals: Vec<&'static Decision> = world.mandate.council.proposals().collect();
    let width = 640.0_f32.min(ctx.viewport_rect().width() - 32.0).max(300.0);
    let height = (ctx.viewport_rect().height() - 210.0).max(160.0);
    let mut chosen: Option<&'static str> = None;
    let mut closed = false;
    dialog(ctx, "council-modal", width, |ui| {
        ui.set_width(width);
        crate::modals::modal_header(
            ui,
            width,
            if government {
                "Consiglio dei ministri"
            } else {
                "Governo ombra"
            },
            &format!(
                "Giorno {} · {:.0} CP · cassa {}",
                world.mandate.council.agenda_day,
                nation.political_capital.floor(),
                crate::economy::format_billions(nation.treasury_b)
            ),
            None,
        );
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| {
                        for (position, decision) in proposals.iter().enumerate() {
                            let approved = world.mandate.council.approved(decision.id);
                            if draw_proposal(ui, &nation, decision, position, approved) {
                                chosen = Some(decision.id);
                            }
                            ui.add_space(6.0);
                        }
                    });
            });
        closed = footer_button(
            ui,
            width,
            "Puoi riaprire la seduta dalla scheda Stato",
            "Chiudi seduta",
        );
    });
    if let Some(id) = chosen {
        sfx.play(SfxKind::UiClick);
        for (_, mut economy) in economies.iter_mut() {
            if economy.iso_num == nation.iso_num {
                notice.message = council::approve(
                    &mut world.mandate.council,
                    &mut economy,
                    &mut world.campaign,
                    clock.day,
                    id,
                )
                .unwrap_or_else(|refusal| refusal);
            }
        }
    }
    if closed || world.mandate.council.still_open() == 0 {
        world.mandate.council.open = false;
    }
}

/// Closing balance of a scenario or legislature; the game goes on afterwards.
pub(crate) fn draw_finale_modal(ctx: &egui::Context, world: &mut WorldResources) {
    if world.mandate.outcome.is_some() || world.mandate.pending_quarterly_report.is_some() {
        return;
    }
    let Some(finale) = world.mandate.council.finales.first().cloned() else {
        return;
    };
    let width = 600.0_f32.min(ctx.viewport_rect().width() - 32.0).max(300.0);
    let height = (ctx.viewport_rect().height() - 210.0).max(160.0);
    let mut closed = false;
    dialog(ctx, "finale-modal", width, |ui| {
        ui.set_width(width);
        crate::modals::modal_header(
            ui,
            width,
            &finale.title,
            &format!("Bilancio finale · giorno {}", finale.day),
            None,
        );
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(20, 16))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| {
                        text(
                            ui,
                            &finale.verdict,
                            14.0,
                            if finale.won {
                                crate::theme::TEXT_OK
                            } else {
                                crate::theme::TEXT_WARN
                            },
                        );
                        ui.add_space(10.0);
                        crate::theme::section_title(ui, "Dall’inizio alla fine");
                        for (label, from, to) in &finale.figures {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(label)
                                        .size(13.0)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                                ui.label(
                                    egui::RichText::new(format!("da {from} a {to}"))
                                        .size(13.0)
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                            });
                        }
                        ui.add_space(10.0);
                        crate::theme::section_title(ui, "Le tue scelte");
                        for line in &finale.story {
                            text(ui, line, 13.0, crate::theme::TEXT_SECONDARY);
                        }
                    });
            });
        closed = footer_button(
            ui,
            width,
            if world.mandate.council.scenario_won == Some(true) {
                "La partita prosegue: il nuovo traguardo è nella scheda Stato"
            } else {
                "La partita prosegue in modalità libera"
            },
            "Continua",
        );
    });
    if closed {
        world.mandate.council.finales.remove(0);
    }
}

/// Council and deadline summary at the top of the State overview.
pub(crate) fn draw_council_strip(ui: &mut egui::Ui, world: &mut WorldResources, day: u32) {
    let scenario = world.nexus.scenario;
    let council = &mut world.mandate.council;
    let deadline = match council.scenario_won {
        Some(true) => match council.hold_days_left(scenario, day) {
            Some(days) => format!("Nuovo traguardo raggiunto: tienilo per {days} giorni"),
            None => "Scenario vinto · nuovo traguardo in corso".to_string(),
        },
        Some(false) => "Scenario perso · modalità libera".to_string(),
        None if council.scenario_deadline == 0 => String::new(),
        None => match council.hold_days_left(scenario, day) {
            Some(days) => format!("Obiettivo raggiunto: tienilo per {days} giorni"),
            None => format!(
                "Scenario: {} giorni alla scadenza",
                council.scenario_deadline.saturating_sub(day)
            ),
        },
    };
    let waiting = council.still_open();
    let agenda = if council.proposals.is_empty() {
        "La prossima seduta è a fine mese.".to_string()
    } else {
        let left = match waiting {
            0 => "tutto deciso".to_string(),
            1 => "resta una proposta da decidere".to_string(),
            _ => format!("{waiting} proposte da decidere"),
        };
        format!("Seduta del giorno {}: {left}.", council.agenda_day)
    };
    let mut open = false;
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::theme::section_title_with(ui, "Consiglio mensile", deadline);
        text(ui, agenda, 13.0, crate::theme::TEXT_SECONDARY);
        let pending: Vec<_> = council
            .records
            .iter()
            .filter(|record| record.outcome.is_none())
            .collect();
        for record in pending.iter().rev().take(4) {
            text(
                ui,
                format!(
                    "«{}»: effetti tra {} giorni",
                    record.title(),
                    record.due_day.saturating_sub(day)
                ),
                12.0,
                crate::theme::TEXT_MUTED,
            );
        }
        if waiting > 0 {
            open = theme::button(
                ui,
                "Apri la seduta",
                ButtonVariant::Secondary,
                ButtonSize::Small,
            )
            .clicked();
        }
    });
    if open {
        council.open = true;
    }
}

fn draw_change(ui: &mut egui::Ui, change: &Change) {
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let movement = match change.direction {
            0 => format!("stabile a {}", change.to),
            _ => format!("da {} a {}", change.from, change.to),
        };
        crate::theme::section_title_with(ui, change.kpi.label(), movement);
        for cause in &change.causes {
            text(ui, cause, 13.0, crate::theme::TEXT_PRIMARY);
        }
        if !change.decisions.is_empty() {
            ui.add_space(3.0);
            text(ui, "Decisioni collegate", 12.0, crate::theme::TEXT_MUTED);
            for decision in &change.decisions {
                text(ui, decision, 13.0, crate::theme::TEXT_SECONDARY);
            }
        }
    });
}

/// "Perché è cambiato": the five figures, their main causes and the decisions
/// behind them on one screen.
pub(crate) fn draw_changes(
    ui: &mut egui::Ui,
    clock: &GameClock,
    world: &WorldResources,
    economies: &Query<(&Nation, &mut NationEconomy)>,
) {
    let player_iso = world.player.iso();
    let Some(before) = council::reference_snapshot(&world.mandate.council) else {
        text(
            ui,
            "Il primo confronto arriva a fine mese: servono due momenti per spiegare un cambiamento.",
            13.0,
            crate::theme::TEXT_SECONDARY,
        );
        return;
    };
    // The figures move once a day: rebuild the report only when they do.
    let key = egui::Id::new("council-changes");
    // Cash and political capital also tell apart two loaded games.
    let Some(purse) = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso)
        .map(|(_, economy)| {
            (
                economy.treasury_b.to_bits(),
                economy.political_capital.to_bits(),
            )
        })
    else {
        return;
    };
    let stamp = (clock.day, purse, player_iso.to_string());
    type Cached = ((u32, (u64, u64), String), std::sync::Arc<Vec<Change>>);
    let cached = ui.data(|data| data.get_temp::<Cached>(key));
    let changes = match cached {
        Some((old, changes)) if old == stamp => changes,
        _ => {
            let nations: Vec<NationEconomy> = economies
                .iter()
                .map(|(_, economy)| economy.clone())
                .collect();
            let Some(nation) = nations.iter().find(|nation| nation.iso_num == stamp.2) else {
                return;
            };
            let choices = council::all_choices(
                nation,
                &world.campaign,
                &crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy),
            );
            let now = council::snapshot(
                nation,
                &nations,
                &world.wars,
                &world.diplomacy,
                &choices,
                clock.day,
            );
            let changes = std::sync::Arc::new(council::explain(
                &world.mandate.council,
                before,
                &now,
                &choices,
            ));
            ui.data_mut(|data| data.insert_temp::<Cached>(key, (stamp, changes.clone())));
            changes
        }
    };
    ui.add_space(8.0);
    text(
        ui,
        format!("Confronto tra il giorno {} e oggi.", before.day),
        12.0,
        crate::theme::TEXT_MUTED,
    );
    for change in changes.iter() {
        draw_change(ui, change);
        ui.add_space(6.0);
    }
}
