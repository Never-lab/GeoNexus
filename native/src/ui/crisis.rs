use super::*;

pub(crate) fn crisis_choice_button(
    ui: &mut egui::Ui,
    choice: &crate::events::PendingChoice,
) -> bool {
    crisis_choice_button_state(ui, choice, None)
}

pub(crate) fn crisis_choice_button_state(
    ui: &mut egui::Ui,
    choice: &crate::events::PendingChoice,
    player: Option<&NationEconomy>,
) -> bool {
    let borrowed_b = player.map_or(0.0, |nation| {
        crate::events::funding_for(nation, (-choice.treasury_delta_b).max(0.0)).borrowed_b
    });
    let mut warnings: Vec<(String, egui::Color32)> = Vec::new();
    if borrowed_b > 0.0 {
        let debt_note = format!(
            "Cassa insufficiente: {} saranno aggiunti al debito pubblico, senza passare dalla cassa.",
            crate::economy::format_billions(borrowed_b)
        );
        warnings.push((debt_note, crate::theme::TEXT_WARN));
    }

    let width = ui.available_width().max(220.0);
    let wrap = (width - 28.0).max(80.0);
    let mut lines: Vec<_> = [
        (&choice.label, 14.0, crate::theme::TEXT_PRIMARY),
        (&choice.description, 13.0, crate::theme::TEXT_SECONDARY),
        (&choice.preview, 12.0, crate::theme::TEXT_MUTED),
    ]
    .into_iter()
    .filter(|(text, _, _)| !text.is_empty())
    .map(|(text, size, color)| {
        let font = crate::theme::font_ui_regular(ui.ctx(), size);
        ui.painter().layout(text.clone(), font, color, wrap)
    })
    .collect();
    for (text, color) in &warnings {
        let font = crate::theme::font_ui_regular(ui.ctx(), 12.0);
        lines.push(ui.painter().layout(text.clone(), font, *color, wrap));
    }
    let height = 20.0 + lines.iter().map(|line| line.size().y + 4.0).sum::<f32>();
    let (rect, response) = theme::tile(ui, egui::vec2(width, height));
    let mut y = rect.top() + 12.0;
    for line in lines {
        let line_height = line.size().y;
        ui.painter().galley(
            egui::pos2(rect.left() + 14.0, y),
            line,
            crate::theme::TEXT_PRIMARY,
        );
        y += line_height + 4.0;
    }
    response.clicked()
}

/// Infers the most relevant cabinet ministry to brief the player on a crisis
/// so every crisis modal displays a real Minister's HD portrait in-character.
fn crisis_briefing_ministry(title: &str, desc: &str) -> Ministry {
    let lower = format!("{title} {desc}").to_lowercase();
    if lower.contains("energ")
        || lower.contains("blackout")
        || lower.contains("gas")
        || lower.contains("petrol")
        || lower.contains("elettric")
    {
        Ministry::Energy
    } else if lower.contains("guerra")
        || lower.contains("militar")
        || lower.contains("difesa")
        || lower.contains("missil")
        || lower.contains("stretto")
    {
        Ministry::Defense
    } else if lower.contains("affitt")
        || lower.contains("casa")
        || lower.contains("immobili")
        || lower.contains("spread")
        || lower.contains("debito")
        || lower.contains("inflaz")
        || lower.contains("pil")
        || lower.contains("banca")
        || lower.contains("tass")
        || lower.contains("mercati")
        || lower.contains("mutu")
    {
        Ministry::Economy
    } else if lower.contains("cyber")
        || lower.contains("spion")
        || lower.contains("sabotagg")
        || lower.contains("intel")
    {
        Ministry::Intelligence
    } else if lower.contains("affari esteri")
        || lower.contains("politica estera")
        || lower.contains("ministro degli esteri")
        || lower.contains("diplom")
        || lower.contains("sanzion")
        || lower.contains("alleanz")
        || lower.contains("trattat")
    {
        Ministry::Foreign
    } else if lower.contains("sanit") || lower.contains("pandem") || lower.contains("ospedal") {
        Ministry::Health
    } else if lower.contains("sciop") || lower.contains("piazza") || lower.contains("protest") {
        Ministry::Interior
    } else {
        Ministry::HeadOfGovernment
    }
}

/// Modale crisi in stile Sala Crisi: ritratto HD del Ministro
/// relatore, titolo, descrizione e scelte cliccabili con preview effetti.
/// Niente `.open(..)`: finche' `pending` esiste la modale resta.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_crisis_modal(
    ctx: &egui::Context,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
) {
    let player_iso = world.player.iso();
    let Some(pending) = world.events.pending.clone() else {
        return;
    };
    let player_econ = player_nation(player_iso, economies);
    let briefing_ministry = crisis_briefing_ministry(&pending.title, &pending.description);
    let speaker = player_econ.as_ref().and_then(|econ| {
        econ.politicians
            .iter()
            .find(|p| p.ministry == Some(briefing_ministry))
            .or_else(|| crate::cabinet::head_of_government(&econ.politicians))
    });
    let _ = crate::modals::backdrop(ctx, "crisis-backdrop", 199);
    let width = 640.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
    let mut chosen: Option<String> = None;
    egui::Window::new("Crisi")
        .id(egui::Id::new("crisis-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(22, 20))
                    .show(ui, |ui| {
                        ui.set_width(width - 44.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            if let (Some(person), Some(econ)) = (speaker, player_econ.as_ref()) {
                                draw_politician_portrait_in_roster(
                                    ui,
                                    person,
                                    &econ.politicians,
                                    Some(&econ.iso_num),
                                    92.0,
                                );
                            }
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                let kicker = if pending.opposition {
                                    "Dilemma di opposizione"
                                } else {
                                    "Decisione urgente"
                                };
                                ui.label(
                                    egui::RichText::new(kicker)
                                        .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                                        .color(crate::theme::TEXT_MUTED),
                                );
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&pending.title)
                                            .font(crate::theme::font_title(ui.ctx(), 22.0))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                                if let Some(person) = speaker {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {}",
                                            person.full_name(),
                                            person.role_title
                                        ))
                                        .size(13.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                    );
                                }
                            });
                        });
                        ui.add_space(12.0);
                        crate::theme::section().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&pending.description)
                                        .size(14.0)
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                        });
                        ui.add_space(14.0);
                        ui.spacing_mut().item_spacing.y = 9.0;
                        for choice in &pending.choices {
                            if crisis_choice_button_state(ui, choice, player_econ.as_ref()) {
                                chosen = Some(choice.id.clone());
                            }
                        }
                    });
            }),
        );
    if let Some(choice_id) = chosen {
        run_pending_choice(world, clock, economies, &choice_id, news);
    }
}

/// "Telefono Rosso" portrait crisis / direct diplomatic call modal.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_red_phone_modal(
    ctx: &egui::Context,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) {
    let player_iso = world.player.iso();
    let Some(call) = world.nexus.pending_call.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "red-phone-backdrop", 204);
    let speaker_econ = economies
        .iter()
        .find(|(n, _)| n.iso_num == call.speaker_iso)
        .map(|(_, e)| e.clone());
    let speaker = speaker_econ
        .as_ref()
        .and_then(|econ| match call.speaker_ministry {
            Some(min) => econ
                .politicians
                .iter()
                .find(|p| p.ministry == Some(min))
                .or_else(|| crate::cabinet::head_of_government(&econ.politicians)),
            None => crate::cabinet::head_of_government(&econ.politicians),
        });
    let is_foreign = call.speaker_iso != player_iso;
    let player_econ = player_nation(player_iso, economies);
    let accent = if is_foreign {
        crate::theme::ACCENT_BRASS
    } else {
        crate::theme::ACCENT_CRIMSON
    };
    let width = 660.0_f32.min(ctx.viewport_rect().width() - 32.0).max(300.0);
    let mut chosen: Option<String> = None;
    let mut dismiss = false;

    egui::Window::new("Telefono Rosso")
        .id(egui::Id::new("red-phone-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(22, 20))
                    .show(ui, |ui| {
                        ui.set_width(width - 44.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 16.0;
                            if let (Some(person), Some(econ)) = (speaker, speaker_econ.as_ref()) {
                                draw_politician_portrait_in_roster(
                                    ui,
                                    person,
                                    &econ.politicians,
                                    Some(&econ.iso_num),
                                    114.0,
                                );
                            }
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.horizontal(|ui| {
                                    let (flag_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(26.0, 17.0),
                                        egui::Sense::hover(),
                                    );
                                    crate::flags::paint_flag(
                                        ui.painter(),
                                        flag_rect,
                                        &call.speaker_iso,
                                    );
                                    ui.label(
                                        egui::RichText::new(&call.kicker)
                                            .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                                            .color(accent),
                                    );
                                });
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&call.title)
                                            .font(crate::theme::font_title(ui.ctx(), 22.0))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                                if let Some(person) = speaker {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {}",
                                            person.full_name(),
                                            person.role_title
                                        ))
                                        .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                                        .color(crate::theme::TEXT_SECONDARY),
                                    );
                                }
                                if is_foreign {
                                    let mem = world.nexus.memory_for(&call.speaker_iso);
                                    let mem_color = if mem.trust >= 10.0 {
                                        crate::theme::ACCENT_EMERALD
                                    } else if mem.trust <= -10.0 {
                                        crate::theme::ACCENT_CRIMSON
                                    } else {
                                        crate::theme::TEXT_SECONDARY
                                    };
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Memoria diplomatica: {} ({:+.0})",
                                            mem.stance_label(),
                                            mem.trust
                                        ))
                                        .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                                        .color(mem_color),
                                    );
                                }
                            });
                        });
                        ui.add_space(12.0);
                        crate::theme::section().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!("«{}»", call.quote))
                                        .size(14.0)
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&call.context)
                                        .size(13.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        });
                        ui.add_space(14.0);
                        ui.spacing_mut().item_spacing.y = 9.0;
                        for choice in &call.choices {
                            let refusal = if world.campaign.player_government {
                                player_econ.as_ref().and_then(|economy| {
                                    crate::nexus::red_phone_refusal(
                                        &world.nexus,
                                        economy,
                                        &choice.id,
                                    )
                                })
                            } else {
                                Some("Decide il Governo in carica.".to_string())
                            };
                            let pending_choice = crate::events::PendingChoice {
                                id: choice.id.clone(),
                                label: choice.label.clone(),
                                description: choice.description.clone(),
                                preview: refusal.as_ref().map_or_else(
                                    || choice.preview.clone(),
                                    |refusal| format!("{} — {refusal}", choice.preview),
                                ),
                                required_cp: 0.0,
                                treasury_delta_b: 0.0,
                                creates_debt: false,
                            };
                            let clicked = ui
                                .add_enabled_ui(refusal.is_none(), |ui| {
                                    crisis_choice_button(ui, &pending_choice)
                                })
                                .inner;
                            if clicked && refusal.is_none() {
                                chosen = Some(choice.id.clone());
                            }
                        }
                        ui.add_space(4.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::button(
                                ui,
                                "Chiudi linea",
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                dismiss = true;
                            }
                        });
                    });
            }),
        );

    if let Some(choice_id) = chosen {
        sfx.play(SfxKind::UiClick);
        let mut nations = nation_slice(economies);
        let government = world.campaign.player_government;
        let result = if call.id == crate::initiative::ULTIMATUM_CALL {
            crate::nexus::resolve_ultimatum_choice(
                player_iso,
                &mut world.nexus,
                &mut world.wars,
                &mut world.diplomacy,
                &mut nations,
                &mut world.intel,
                government,
                clock.day,
                &choice_id,
            )
        } else {
            crate::nexus::resolve_red_phone_choice(
                player_iso,
                &mut world.nexus,
                &mut nations,
                &mut world.intel,
                government,
                clock.day,
                &choice_id,
            )
        };
        match result {
            Ok((msg, draft)) => {
                write_back(economies, &nations);
                notice.message = msg;
                news.push_draft(&draft);
            }
            Err(message) => notice.message = message,
        }
    } else if dismiss {
        sfx.play(SfxKind::UiClick);
        world.nexus.pending_call = None;
    }
}

/// Modale esito mandato / Crisi del Debito / Caduta del Governo (Issue #38).
/// `true` quando il giocatore chiude la partita e torna al menu.
pub(crate) fn draw_outcome_modal(
    ctx: &egui::Context,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    tab: &mut UiTab,
) -> bool {
    let player_iso = world.player.iso();
    let Some(outcome) = world.mandate.outcome.clone() else {
        return false;
    };
    let is_occupied = outcome == mandate::OUTCOME_OCCUPIED;
    let is_annexed = outcome == mandate::OUTCOME_ANNEXED;
    let holder = if is_occupied || is_annexed {
        player_nation(player_iso, economies)
            .and_then(|nation| crate::economy::nation_name(&nation.controller_iso))
            .unwrap_or("una potenza straniera")
    } else {
        ""
    };
    let mut menu_clicked = false;
    let is_debt_crisis = outcome == "Default sovrano";
    let is_gov_fall = outcome == "Caduta del governo";
    let _ = crate::modals::backdrop(ctx, "outcome-backdrop", 199);
    let width = if is_debt_crisis { 580.0_f32 } else { 520.0_f32 }
        .min(ctx.viewport_rect().width() - 32.0)
        .max(280.0);
    let mut continue_clicked = false;
    let mut chosen_debt: Option<mandate::DebtCrisisChoice> = None;
    let player = economies
        .iter()
        .map(|(_, economy)| economy)
        .find(|economy| economy.iso_num == player_iso);
    egui::Window::new("Esito mandato")
        .id(egui::Id::new("outcome-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, crate::skin::surface(egui::Margin::ZERO, |ui| {
            ui.set_width(width);
            let caption = if is_debt_crisis {
                "Crisi del debito e commissariamento"
            } else if is_gov_fall {
                "Sfiducia parlamentare"
            } else if is_occupied || is_annexed {
                "Guerra perduta"
            } else {
                "Esito del mandato"
            };
            crate::modals::modal_header(ui, width, &outcome, caption, None);
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    let occupation_text = if is_annexed {
                        format!("La nazione non esiste più: territorio, economia e istituzioni passano a {holder}. La partita finisce qui.")
                    } else {
                        format!(
                            "{holder} occupa il Paese. Dichiarazioni di guerra, leggi e dottrine sono sospese. Puoi continuare come governo in esilio: la resistenza libera il Paese in {} giorni, o in metà tempo se l’occupante è in guerra, logorato o instabile.",
                            mandate::LIBERATION_POINTS
                        )
                    };
                    let crisis_text = match player {
                        Some(nation) if is_debt_crisis => format!(
                            "I mercati hanno chiuso l'accesso al rifinanziamento: scegli una manovra d'emergenza per evitare il collasso finanziario dello Stato.\n\n{}",
                            mandate::default_memory_notice(nation, clock.day)
                        ),
                        Some(nation) if is_gov_fall => {
                            mandate::government_fall_notice(nation, world.mandate.fall_cause, clock.day)
                        }
                        _ => String::new(),
                    };
                    let is_mandate_done = outcome == "Mandato compiuto";
                    let done_text = if is_mandate_done {
                        "Tutti gli obiettivi iniziali sono stati completati. La partita continua fino alle prossime elezioni con nuovi obiettivi di consolidamento.".to_string()
                    } else {
                        String::new()
                    };
                    let detail = if is_occupied || is_annexed {
                        occupation_text.as_str()
                    } else if is_debt_crisis || is_gov_fall {
                        crisis_text.as_str()
                    } else if is_mandate_done {
                        done_text.as_str()
                    } else {
                        outcome.as_str()
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(detail)
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    if is_mandate_done && !world.mandate.objectives.is_empty() {
                        ui.add_space(10.0);
                        for obj in &world.mandate.objectives {
                            ui.label(
                                egui::RichText::new(format!(
                                    "• {} — {:.1} / {:.1} ({})",
                                    obj.title,
                                    obj.current,
                                    obj.target,
                                    if obj.done { "raggiunto" } else { "in corso" }
                                ))
                                .size(12.5)
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                        }
                    }
                    if is_debt_crisis {
                        ui.add_space(12.0);
                        ui.spacing_mut().item_spacing.y = 8.0;
                        for choice in mandate::DebtCrisisChoice::ALL {
                            let pending_choice = crate::events::PendingChoice {
                                id: String::new(),
                                label: choice.label().into(),
                                description: choice.description().into(),
                                preview: player.map(|nation| choice.preview(nation)).unwrap_or_default(),
                                required_cp: 0.0,
                                treasury_delta_b: 0.0,
                                creates_debt: false,
                            };
                            if crisis_choice_button(ui, &pending_choice)
                            {
                                chosen_debt = Some(choice);
                            }
                        }
                    }
                });
            if !is_debt_crisis {
                crate::modals::modal_footer(ui, width, |ui| {
                        ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn_label = if is_gov_fall {
                                "Passa all’opposizione"
                            } else if is_occupied {
                                "Governo in esilio"
                            } else if is_annexed {
                                "Torna al menu"
                            } else {
                                "Continua"
                            };
                            if crate::theme::button_sized_surface(
                                ui,
                                btn_label,
                                crate::theme::ButtonVariant::Primary,
                                crate::theme::ButtonSize::Medium,
                                egui::vec2(180.0, 34.0),
                                true,
                            )
                            .clicked()
                            {
                                if is_annexed {
                                    menu_clicked = true;
                                } else {
                                    continue_clicked = true;
                                }
                            }
                            if is_occupied
                                && crate::theme::button_sized_surface(
                                    ui,
                                    "Termina la partita",
                                    crate::theme::ButtonVariant::Secondary,
                                    crate::theme::ButtonSize::Medium,
                                    egui::vec2(160.0, 34.0),
                                    true,
                                )
                                .clicked()
                            {
                                menu_clicked = true;
                            }
                        });
                        });
                    });
            }
        }));
    if let Some(choice) = chosen_debt {
        resolve_player_debt_crisis(world, economies, choice, clock.day, news);
    } else if continue_clicked {
        acknowledge_player_transition(world, economies, clock.day, news, tab);
    }
    menu_clicked
}

/// Says why the quarterly report is waiting, what it is for and what it
/// changes, before the player opens or skips it (#60).
fn draw_quarterly_intro(
    ctx: &egui::Context,
    report: &mandate::QuarterlyReport,
    opened: &mut bool,
    sfx: &mut SfxRequests,
) -> bool {
    let width = 460.0_f32.min(ctx.viewport_rect().width() - 32.0).max(300.0);
    let mut skipped = false;
    egui::Window::new("Rapporto trimestrale pronto")
        .id(egui::Id::new("quarterly-intro-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                crate::modals::modal_header(
                    ui,
                    width,
                    "Rapporto trimestrale pronto",
                    &report.nation_name,
                    None,
                );
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 16))
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0);
                        for (title, text) in mandate::quarterly_report_intro(report) {
                            crate::theme::section_title(ui, title);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(text)
                                        .size(13.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                        }
                    });
                crate::modals::modal_footer(ui, width, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::button(
                            ui,
                            "Apri rapporto",
                            ButtonVariant::Primary,
                            ButtonSize::Medium,
                        )
                        .clicked()
                        {
                            sfx.play(SfxKind::UiClick);
                            *opened = true;
                        }
                        if theme::button(ui, "Salta", ButtonVariant::Ghost, ButtonSize::Medium)
                            .clicked()
                        {
                            sfx.play(SfxKind::UiClick);
                            skipped = true;
                        }
                    });
                });
            }),
        );
    skipped
}

/// Optional Quarterly Briefing modal every 90 days (Issue #38).
pub(crate) fn draw_quarterly_report_modal(
    ctx: &egui::Context,
    world: &mut WorldResources,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let Some(report) = world.mandate.pending_quarterly_report.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "quarterly-backdrop", 172);
    if !overlay.quarterly_opened {
        if draw_quarterly_intro(ctx, &report, &mut overlay.quarterly_opened, sfx) {
            mandate::dismiss_quarterly_report(&mut world.mandate);
        }
        return;
    }
    let width = 560.0_f32.min(ctx.viewport_rect().width() - 32.0).max(300.0);
    let mut dismissed = false;
    egui::Window::new("Rapporto Trimestrale")
        .id(egui::Id::new("quarterly-report-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, crate::skin::surface(egui::Margin::ZERO, |ui| {
            ui.set_width(width);
            crate::modals::modal_header(
                ui,
                width,
                "Rapporto trimestrale",
                &format!(
                    "{} · trimestre {}, giorni {}–{}",
                    report.nation_name, report.quarter_number, report.start_day, report.end_day
                ),
                None,
            );
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    let flag = |ok: bool, color| if ok { crate::theme::TEXT_PRIMARY } else { color };
                    let figures = [
                        (
                            "PIL",
                            crate::economy::format_billions(report.gdp_b),
                            format!("{:+.1}%", report.gdp_delta_pct),
                            flag(report.gdp_delta_pct >= 0.0, crate::theme::TEXT_DANGER),
                        ),
                        (
                            "Debito/PIL",
                            format!("{:.0}%", report.debt_to_gdp_pct),
                            format!("{:+.1} punti", report.debt_delta_pt),
                            flag(report.debt_delta_pt <= 0.0, crate::theme::TEXT_WARN),
                        ),
                        (
                            "Spread",
                            format!("{:.0} pb", report.spread_bps),
                            format!("{:+.0} pb", report.spread_delta_bps),
                            flag(report.spread_delta_bps <= 0.0, crate::theme::TEXT_WARN),
                        ),
                        (
                            "Consenso",
                            format!("{:.0}%", report.approval_pct),
                            format!("{:+.1} punti", report.approval_delta_pt),
                            flag(report.approval_delta_pt >= 0.0, crate::theme::TEXT_DANGER),
                        ),
                    ];
                    ui.columns(4, |columns| {
                        for (column, (label, value, delta, color)) in
                            columns.iter_mut().zip(&figures)
                        {
                            crate::theme::stat(column, label, value, *color, Some(delta));
                        }
                    });
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "Rete elettrica {:.0}% · credibilità {:.0}/100 · promesse: {} mantenute, {} in corso, {} disattese",
                            report.energy_ratio_pct,
                            report.credibility,
                            report.promises_kept,
                            report.promises_active,
                            report.promises_broken
                        ))
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                    ui.add_space(12.0);
                    crate::theme::section_title(ui, "Eventi principali");
                    for item in &report.highlights {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(item)
                                    .size(13.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    }
                });
            crate::modals::modal_footer(ui, width, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_height(32.0);
                        ui.label(
                            egui::RichText::new("Disattivabile in Impostazioni, scheda Grafica")
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::theme::button_sized_surface(
                                ui,
                                "Chiudi",
                                crate::theme::ButtonVariant::Primary,
                                crate::theme::ButtonSize::Medium,
                                egui::vec2(150.0, 32.0),
                                true,
                            )
                            .clicked()
                            {
                                dismissed = true;
                            }
                        });
                    });
            });
        }));
    if dismissed {
        mandate::dismiss_quarterly_report(&mut world.mandate);
    }
}

/// Push dell'esito solo sulla transizione None -> Some catturata dal
/// chiamante prima di `mandate::evaluate`: un push per percorso.
pub(crate) fn push_outcome_if_new(
    news: &mut NewsLog,
    world: &WorldResources,
    had_outcome: bool,
    day: u32,
) {
    if had_outcome {
        return;
    }
    if let Some(outcome) = &world.mandate.outcome {
        let outcome = outcome.clone();
        news.push(day, outcome);
    }
}

/// Handler scelta evento, estratto verbatim dal blocco inline del tab Politica.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_pending_choice(
    world: &mut WorldResources,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    choice_id: &str,
    news: &mut NewsLog,
) {
    let player_iso = world.player.iso();
    // Titolo/label clonati prima della risoluzione, che svuota `pending`.
    let pending_title = world.events.pending.as_ref().map(|p| p.title.clone());
    let choice_label = world.events.pending.as_ref().and_then(|pending| {
        pending
            .choices
            .iter()
            .find(|choice| choice.id == choice_id)
            .map(|choice| choice.label.clone())
    });
    let had_outcome = world.mandate.outcome.is_some();
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    if let Err(err) = resolve_choice(
        player_iso,
        &mut world.events,
        &mut nations,
        &mut world.campaign,
        &mut world.intel,
        &world.market,
        &world.wars,
        &world.diplomacy,
        clock.day,
        choice_id,
    ) {
        news.push(clock.day, err);
        return;
    }
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    if let (Some(title), Some(label)) = (pending_title, choice_label) {
        news.push(clock.day, format!("{title} — scelta: {label}"));
    }
    if let Some(nation) = player_nation(player_iso, economies) {
        mandate::evaluate(
            &mut world.mandate,
            &nation,
            &world.campaign,
            &crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy),
            clock.day,
            // Month-end defeat checks belong to the daily tick: repeating them
            // here would count the same month twice in the crisis streak.
            false,
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}
