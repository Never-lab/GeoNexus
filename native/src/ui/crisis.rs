use super::*;

pub(crate) fn crisis_choice_button(
    ui: &mut egui::Ui,
    choice: &crate::events::PendingChoice,
    accent: egui::Color32,
) -> bool {
    let width = ui.available_width().max(220.0);
    let wrap = (width - 28.0).max(80.0);
    let painter = ui.painter();
    let label_galley = painter.layout(
        choice.label.clone(),
        crate::theme::font_ui_regular(ui.ctx(), 13.5),
        egui::Color32::from_rgb(243, 238, 226),
        wrap,
    );
    let desc_galley = painter.layout(
        choice.description.clone(),
        crate::theme::font_ui_regular(ui.ctx(), 12.0),
        egui::Color32::from_rgb(158, 168, 179),
        wrap,
    );
    let preview_galley = if choice.preview.is_empty() {
        None
    } else {
        Some(painter.layout(
            choice.preview.clone(),
            crate::theme::font_ui_regular(ui.ctx(), 11.0),
            accent,
            wrap,
        ))
    };
    let label_h = label_galley.size().y;
    let desc_h = desc_galley.size().y;
    let preview_h = preview_galley.as_ref().map_or(0.0, |g| 6.0 + g.size().y);
    let height = 12.0 + label_h + 3.0 + desc_h + preview_h + 12.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if hovered {
        egui::Color32::from_rgba_unmultiplied(36, 44, 54, 250)
    } else {
        egui::Color32::from_rgba_unmultiplied(27, 33, 41, 230)
    };
    let border = if hovered {
        crate::theme::ACCENT_BRASS
    } else {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 71)
    };
    let shift = if hovered { 2.0 } else { 0.0 };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_MD),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let x = rect.left() + 14.0 + shift;
    let mut y = rect.top() + 12.0;
    painter.galley(egui::pos2(x, y), label_galley, egui::Color32::PLACEHOLDER);
    y += label_h + 3.0;
    painter.galley(egui::pos2(x, y), desc_galley, egui::Color32::PLACEHOLDER);
    y += desc_h;
    if let Some(galley) = preview_galley {
        y += 6.0;
        painter.galley(egui::pos2(x, y), galley, egui::Color32::PLACEHOLDER);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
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
    } else if lower.contains("spread")
        || lower.contains("debito")
        || lower.contains("inflaz")
        || lower.contains("pil")
        || lower.contains("banca")
        || lower.contains("tass")
        || lower.contains("mercati")
    {
        Ministry::Economy
    } else if lower.contains("cyber")
        || lower.contains("spion")
        || lower.contains("sabotagg")
        || lower.contains("intel")
    {
        Ministry::Intelligence
    } else if lower.contains("ester")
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

/// Modale crisi in stile Sala Crisi / Suzerain: ritratto HD del Ministro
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
    let Some(pending) = world.6.pending.clone() else {
        return;
    };
    let player_econ = player_nation(economies);
    let briefing_ministry = crisis_briefing_ministry(&pending.title, &pending.description);
    let speaker = player_econ.as_ref().and_then(|econ| {
        econ.politicians
            .iter()
            .find(|p| p.ministry == Some(briefing_ministry))
            .or_else(|| crate::cabinet::head_of_government(&econ.politicians))
    });
    let _ = crate::modals::backdrop(ctx, "crisis-backdrop", 199);
    let accent = if pending.opposition {
        crate::theme::ACCENT_BRASS
    } else {
        crate::theme::ACCENT_AMBER
    };
    let border = if pending.opposition {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 140)
    } else {
        egui::Color32::from_rgba_unmultiplied(201, 157, 80, 148)
    };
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
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(23, 28, 34, 250),
            border,
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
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
                        } else {
                            let (icon_box, _) = ui
                                .allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                            ui.painter().rect(
                                icon_box,
                                egui::CornerRadius::same(8),
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 46),
                                egui::Stroke::new(1.0, border),
                                egui::StrokeKind::Inside,
                            );
                            let glyph_rect = egui::Rect::from_center_size(
                                icon_box.center(),
                                egui::vec2(22.0, 22.0),
                            );
                            crate::icons::paint(
                                ui.painter(),
                                Icon::AlertTriangle,
                                glyph_rect,
                                accent,
                            );
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            let kicker = if pending.opposition {
                                "SALA CRISI · DILEMMA DI OPPOSIZIONE"
                            } else {
                                "SALA CRISI · DECISIONE D'EMERGENZA"
                            };
                            ui.label(
                                egui::RichText::new(kicker)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                    .color(accent),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&pending.title)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 18.5))
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                            if let Some(person) = speaker {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Relatore: {} · {}",
                                        person.full_name(),
                                        person.role_title
                                    ))
                                    .size(12.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            }
                        });
                    });
                    ui.add_space(12.0);
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(15, 20, 26, 220))
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&pending.description)
                                        .size(13.5)
                                        .color(egui::Color32::from_rgb(212, 220, 228)),
                                )
                                .wrap(),
                            );
                        });
                    ui.add_space(14.0);
                    ui.spacing_mut().item_spacing.y = 9.0;
                    for choice in &pending.choices {
                        if crisis_choice_button(ui, choice, accent) {
                            chosen = Some(choice.id.clone());
                        }
                    }
                });
        });
    if let Some(choice_id) = chosen {
        run_pending_choice(world, clock, economies, &choice_id, news);
    }
}

/// Suzerain-style "Telefono Rosso" portrait crisis / direct diplomatic call modal.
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
    let Some(call) = world.8.pending_call.clone() else {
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
    let is_foreign = call.speaker_iso != player_iso();
    let accent = if is_foreign {
        crate::theme::ACCENT_BRASS
    } else {
        crate::theme::ACCENT_CRIMSON
    };
    let border = crate::theme::with_opacity(accent, 0.72);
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
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(18, 22, 28, 252),
            border,
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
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
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                        .color(accent),
                                );
                            });
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&call.title)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 20.0))
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                            if let Some(person) = speaker {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} — {}",
                                        person.full_name(),
                                        person.role_title
                                    ))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                    .color(crate::theme::ACCENT_BRASS),
                                );
                            }
                            if is_foreign {
                                let mem = world.8.memory_for(&call.speaker_iso);
                                let mem_color = if mem.trust >= 10.0 {
                                    crate::theme::ACCENT_EMERALD
                                } else if mem.trust <= -10.0 {
                                    crate::theme::ACCENT_CRIMSON
                                } else {
                                    crate::theme::ACCENT_STEEL
                                };
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Memoria Diplomatica: {} ({:+.0})",
                                        mem.stance_label(),
                                        mem.trust
                                    ))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                                    .color(mem_color),
                                );
                            }
                        });
                    });
                    ui.add_space(12.0);
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(28, 22, 24, 215))
                        .stroke(egui::Stroke::new(
                            1.1,
                            crate::theme::with_opacity(accent, 0.48),
                        ))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!("«{}»", call.quote))
                                        .size(14.5)
                                        .italics()
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&call.context)
                                        .size(12.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        });
                    ui.add_space(14.0);
                    ui.spacing_mut().item_spacing.y = 9.0;
                    for choice in &call.choices {
                        let pending_choice = crate::events::PendingChoice {
                            id: choice.id.clone(),
                            label: choice.label.clone(),
                            description: choice.description.clone(),
                            preview: choice.preview.clone(),
                        };
                        if crisis_choice_button(ui, &pending_choice, accent) {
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
        });

    if let Some(choice_id) = chosen {
        sfx.play(SfxKind::UiClick);
        let mut nations = nation_slice(economies);
        if let Some((msg, draft)) = crate::nexus::resolve_red_phone_choice(
            &mut world.8,
            &mut nations,
            clock.day,
            &choice_id,
        ) {
            write_back(economies, &nations);
            notice.message = msg;
            news.push_draft(&draft);
        }
    } else if dismiss {
        sfx.play(SfxKind::UiClick);
        world.8.pending_call = None;
    }
}

/// Modale esito mandato / Crisi del Debito / Caduta del Governo (Issue #38).
pub(crate) fn draw_outcome_modal(
    ctx: &egui::Context,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    tab: &mut UiTab,
) {
    let Some(outcome) = world.7.outcome.clone() else {
        return;
    };
    let is_debt_crisis = outcome == "Default sovrano";
    let is_gov_fall = outcome == "Caduta del governo";
    let _ = crate::modals::backdrop(ctx, "outcome-backdrop", 199);
    let width = if is_debt_crisis { 580.0_f32 } else { 520.0_f32 }
        .min(ctx.viewport_rect().width() - 32.0)
        .max(280.0);
    let mut continue_clicked = false;
    let mut chosen_debt: Option<mandate::DebtCrisisChoice> = None;
    let accent = if is_debt_crisis || is_gov_fall {
        crate::theme::ACCENT_CRIMSON
    } else {
        crate::theme::ACCENT_BRASS
    };
    egui::Window::new("Esito mandato")
        .id(egui::Id::new("outcome-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(22, 27, 33, 250),
            crate::theme::with_opacity(accent, 0.62),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let header = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 16,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            egui::CornerRadius::same(9),
                            crate::theme::with_opacity(accent, 0.16),
                            egui::Stroke::new(1.0, crate::theme::with_opacity(accent, 0.58)),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(24.0, 24.0));
                        crate::icons::paint(
                            ui.painter(),
                            if is_debt_crisis || is_gov_fall {
                                Icon::AlertTriangle
                            } else {
                                Icon::Award
                            },
                            glyph_rect,
                            accent,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let kicker = if is_debt_crisis {
                                "CRISI DEL DEBITO & COMMISSARIAMENTO"
                            } else if is_gov_fall {
                                "SFIDUCIA PARLAMENTARE"
                            } else {
                                "ESITO DEL MANDATO"
                            };
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                kicker,
                                0.0,
                                egui::TextFormat {
                                    font_id: crate::theme::font_ui_regular(ui.ctx(), 10.5),
                                    color: accent,
                                    extra_letter_spacing: 0.84,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.label(
                                egui::RichText::new(&outcome)
                                    .size(19.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                    });
                });
            let header_rect = header.response.rect;
            ui.painter().set(
                bg_idx,
                crate::theme::vertical_gradient_shape(
                    header_rect,
                    egui::CornerRadius {
                        nw: 8,
                        ne: 8,
                        sw: 0,
                        se: 0,
                    },
                    crate::theme::with_opacity(accent, 0.14),
                    egui::Color32::from_rgba_unmultiplied(18, 23, 29, 13),
                ),
            );
            ui.painter().hline(
                header_rect.x_range(),
                header_rect.bottom() - 0.5,
                egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            );
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    let detail = if is_debt_crisis {
                        "I mercati hanno chiuso l'accesso al rifinanziamento: scegli una manovra d'emergenza per evitare il collasso finanziario dello Stato."
                    } else if is_gov_fall {
                        "La tua maggioranza è crollata tra sfiducia e tensioni. Si insedia un governo rivale: passi all'Opposizione con 180 giorni per preparare la rivincita alle urne."
                    } else {
                        outcome.as_str()
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(detail)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(203, 213, 225)),
                        )
                        .wrap(),
                    );
                    if is_debt_crisis {
                        ui.add_space(12.0);
                        ui.spacing_mut().item_spacing.y = 8.0;
                        for choice in mandate::DebtCrisisChoice::ALL {
                            let pending_choice = crate::events::PendingChoice {
                                id: String::new(),
                                label: choice.label().into(),
                                description: choice.description().into(),
                                preview: choice.preview().into(),
                            };
                            if crisis_choice_button(ui, &pending_choice, crate::theme::ACCENT_AMBER)
                            {
                                chosen_debt = Some(choice);
                            }
                        }
                    }
                });
            if !is_debt_crisis {
                let footer_idx = ui.painter().add(egui::Shape::Noop);
                let footer = egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn_label = if is_gov_fall {
                                "Passa all'Opposizione"
                            } else {
                                "Continua"
                            };
                            if crate::theme::button_sized_surface(
                                ui,
                                btn_label,
                                crate::theme::ButtonVariant::Primary,
                                crate::theme::ButtonSize::Medium,
                                egui::vec2(180.0, 34.0),
                                crate::theme::ButtonSurface::Standard,
                                true,
                            )
                            .clicked()
                            {
                                continue_clicked = true;
                            }
                        });
                    });
                let footer_rect = footer.response.rect;
                ui.painter().set(
                    footer_idx,
                    egui::Shape::rect_filled(
                        footer_rect,
                        egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: 8,
                            se: 8,
                        },
                        egui::Color32::from_rgba_unmultiplied(7, 12, 24, 217),
                    ),
                );
                ui.painter().hline(
                    footer_rect.x_range(),
                    footer_rect.top() + 0.5,
                    egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
                );
            }
        });
    if let Some(choice) = chosen_debt {
        resolve_player_debt_crisis(world, economies, choice, clock.day, news);
    } else if continue_clicked {
        acknowledge_player_transition(world, economies, clock.day, news, tab);
    }
}

/// Optional Quarterly Briefing modal every 90 days (Issue #38).
pub(crate) fn draw_quarterly_report_modal(ctx: &egui::Context, world: &mut WorldResources) {
    let Some(report) = world.7.pending_quarterly_report.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "quarterly-backdrop", 172);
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
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(20, 25, 31, 250),
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 148),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "RAPPORTO TRIMESTRALE · Q{} (Giorni {}–{})",
                            report.quarter_number, report.start_day, report.end_day
                        ))
                        .size(10.5)
                        .strong()
                        .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "Bilancio Strategico — {}",
                            report.nation_name
                        ))
                        .size(18.0)
                        .strong()
                        .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.add_space(10.0);
                    ui.columns(2, |cols| {
                        cols[0].label(
                            egui::RichText::new(format!(
                                "PIL: {} ({:+.2}%)",
                                crate::economy::format_billions(report.gdp_b),
                                report.gdp_delta_pct
                            ))
                            .size(12.5)
                            .strong()
                            .color(if report.gdp_delta_pct >= 0.0 {
                                crate::theme::ACCENT_EMERALD
                            } else {
                                crate::theme::ACCENT_CRIMSON
                            }),
                        );
                        cols[0].label(
                            egui::RichText::new(format!(
                                "Debito/PIL: {:.1}% ({:+.1} pp)",
                                report.debt_to_gdp_pct, report.debt_delta_pt
                            ))
                            .size(12.0)
                            .color(if report.debt_delta_pt <= 0.0 {
                                crate::theme::ACCENT_EMERALD
                            } else {
                                crate::theme::ACCENT_AMBER
                            }),
                        );
                        cols[0].label(
                            egui::RichText::new(format!(
                                "Spread: {:.0} bps ({:+.0})",
                                report.spread_bps, report.spread_delta_bps
                            ))
                            .size(12.0)
                            .color(
                                if report.spread_delta_bps <= 0.0 {
                                    crate::theme::ACCENT_EMERALD
                                } else {
                                    crate::theme::ACCENT_AMBER
                                },
                            ),
                        );
                        cols[1].label(
                            egui::RichText::new(format!(
                                "Consenso: {:.1}% ({:+.1} pt)",
                                report.approval_pct, report.approval_delta_pt
                            ))
                            .size(12.5)
                            .strong()
                            .color(
                                if report.approval_delta_pt >= 0.0 {
                                    crate::theme::ACCENT_EMERALD
                                } else {
                                    crate::theme::ACCENT_CRIMSON
                                },
                            ),
                        );
                        cols[1].label(
                            egui::RichText::new(format!(
                                "Rete Elettrica: {:.0}% · Credibilità: {:.0}/100",
                                report.energy_ratio_pct, report.credibility
                            ))
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                        cols[1].label(
                            egui::RichText::new(format!(
                                "Promesse: {} mantenute · {} in corso · {} disattese",
                                report.promises_kept,
                                report.promises_active,
                                report.promises_broken
                            ))
                            .size(11.5)
                            .color(crate::theme::ACCENT_BRASS),
                        );
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Eventi principali del trimestre")
                            .size(11.5)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    for item in &report.highlights {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!("• {item}"))
                                    .size(11.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Disattivabile in Impostazioni → Grafica & FPS")
                                .size(10.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::theme::button_sized_surface(
                                ui,
                                "Chiudi Rapporto",
                                crate::theme::ButtonVariant::Primary,
                                crate::theme::ButtonSize::Medium,
                                egui::vec2(150.0, 32.0),
                                crate::theme::ButtonSurface::Standard,
                                true,
                            )
                            .clicked()
                            {
                                dismissed = true;
                            }
                        });
                    });
                });
        });
    if dismissed {
        mandate::dismiss_quarterly_report(&mut world.7);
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
    if let Some(outcome) = &world.7.outcome {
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
    // Titolo/label clonati prima della risoluzione, che svuota `pending`.
    let pending_title = world.6.pending.as_ref().map(|p| p.title.clone());
    let choice_label = world.6.pending.as_ref().and_then(|pending| {
        pending
            .choices
            .iter()
            .find(|choice| choice.id == choice_id)
            .map(|choice| choice.label.clone())
    });
    let had_outcome = world.7.outcome.is_some();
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
        choice_id,
    );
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
    if let Some(nation) = player_nation(economies) {
        mandate::evaluate(
            &mut world.7,
            &nation,
            &world.5,
            clock.day,
            // Month-end defeat checks belong to the daily tick: repeating them
            // here would count the same month twice in the crisis streak.
            false,
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}
