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
        egui::FontId::proportional(13.5),
        egui::Color32::from_rgb(243, 238, 226),
        wrap,
    );
    let desc_galley = painter.layout(
        choice.description.clone(),
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(158, 168, 179),
        wrap,
    );
    let preview_galley = if choice.preview.is_empty() {
        None
    } else {
        Some(painter.layout(
            choice.preview.clone(),
            egui::FontId::proportional(11.0),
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

/// Modale crisi in stile `.modal-dialog` / `.crisis-choice-btn`: header con
/// icona e titolo, descrizione, scelte cliccabili con preview effetti brass.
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
    let width = 600.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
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
                        ui.spacing_mut().item_spacing.x = 11.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            egui::CornerRadius::same(8),
                            if pending.opposition {
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41)
                            } else {
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 46)
                            },
                            egui::Stroke::new(1.0, border),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(20.0, 20.0));
                        crate::icons::paint(
                            ui.painter(),
                            if pending.opposition {
                                Icon::Shield
                            } else {
                                Icon::AlertTriangle
                            },
                            glyph_rect,
                            accent,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let kicker = if pending.opposition {
                                "DILEMMA DI OPPOSIZIONE"
                            } else {
                                "CRISI & DECISIONE STRATEGICA"
                            };
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                kicker,
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(10.0),
                                    color: accent,
                                    extra_letter_spacing: 0.8,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&pending.title)
                                        .size(17.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                        });
                    });
                    ui.add_space(12.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&pending.description)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(196, 205, 214)),
                        )
                        .wrap(),
                    );
                    ui.add_space(16.0);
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

/// Modale esito mandato in stile `.modal-dialog` con header, body e footer.
/// Come sopra, niente `.open(..)` => niente pulsante di chiusura.
pub(crate) fn draw_outcome_modal(
    ctx: &egui::Context,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    let Some(outcome) = world.7.outcome.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "outcome-backdrop", 199);
    let width = 520.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
    let mut continue_clicked = false;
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
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 148),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header (.modal-header band with a subtle brass tint)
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
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41),
                            egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 148),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(24.0, 24.0));
                        crate::icons::paint(
                            ui.painter(),
                            Icon::Award,
                            glyph_rect,
                            crate::theme::ACCENT_BRASS,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                "ESITO DEL MANDATO",
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(10.5),
                                    color: crate::theme::ACCENT_BRASS,
                                    extra_letter_spacing: 0.84,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.label(
                                egui::RichText::new("Esito mandato")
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
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28),
                    egui::Color32::from_rgba_unmultiplied(18, 23, 29, 13),
                ),
            );
            ui.painter().hline(
                header_rect.x_range(),
                header_rect.bottom() - 0.5,
                egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            );
            // Body (.modal-body)
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&outcome)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(203, 213, 225)),
                        )
                        .wrap(),
                    );
                });
            // Footer (.modal-footer)
            let footer_idx = ui.painter().add(egui::Shape::Noop);
            let footer = egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 12))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::theme::button_sized_surface(
                            ui,
                            "Continua",
                            crate::theme::ButtonVariant::Primary,
                            crate::theme::ButtonSize::Medium,
                            egui::vec2(140.0, 34.0),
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
        });
    if continue_clicked {
        acknowledge_player(&mut world.7, economies);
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
            clock.is_month_end(),
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}
