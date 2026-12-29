use super::*;

pub(crate) fn nation_pick_card(
    ui: &mut egui::Ui,
    brief: &crate::economy::NationBrief,
    active: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 46.0), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_SM);
    if active {
        painter.add(
            egui::Shadow {
                offset: [0, 0],
                blur: 14,
                spread: 0,
                color: egui::Color32::from_rgba_unmultiplied(200, 174, 116, 56),
            }
            .as_shape(rect, radius),
        );
    }
    let fill = if active {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41)
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        egui::Color32::from_rgba_unmultiplied(24, 30, 38, 230)
    };
    let border = if active {
        theme::ACCENT_BRASS
    } else if hovered {
        theme::BORDER_MEDIUM
    } else {
        theme::BORDER_SUBTLE
    };
    painter.rect(
        rect,
        radius,
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let flag_h = 18.0;
    let flag_w = flag_h * 1.5;
    let flag_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 9.0, rect.center().y - flag_h * 0.5),
        egui::vec2(flag_w, flag_h),
    );
    crate::flags::paint_flag(&painter, flag_rect, &brief.iso_num);
    let text_x = flag_rect.right() + 8.0;
    let max_text_w = (rect.right() - text_x - 8.0).max(30.0);
    let name_galley = truncate_galley(ui, &brief.name, 14.0, theme::TEXT_PRIMARY, max_text_w);
    let meta = crate::economy::format_billions(brief.gdp_b);
    let meta_galley = ui.painter().layout_no_wrap(
        meta,
        crate::theme::font_ui_regular(ui.ctx(), 12.0),
        theme::TEXT_SECONDARY,
    );
    painter.galley(
        egui::pos2(text_x, rect.top() + 7.0),
        name_galley,
        theme::TEXT_PRIMARY,
    );
    painter.galley(
        egui::pos2(text_x, rect.top() + 26.0),
        meta_galley,
        theme::TEXT_SECONDARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn role_card(
    ui: &mut egui::Ui,
    width: f32,
    active: bool,
    photo: crate::artwork::ArtKey,
    glyph: Icon,
    title: &str,
    desc: &str,
) -> egui::Response {
    let photo_h = 84.0;
    let text_x_offset = 13.0 + 15.0 + 6.0;
    let wrap_title = (width - text_x_offset - 13.0).max(40.0);
    let wrap_desc = (width - 26.0).max(40.0);
    let title_galley = {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            title,
            0.0,
            egui::TextFormat {
                font_id: crate::theme::font_ui_bold(ui.ctx(), 13.5),
                color: theme::TEXT_PRIMARY,
                ..Default::default()
            },
        );
        job.wrap.max_width = wrap_title;
        ui.painter().layout_job(job)
    };
    let desc_galley = ui.painter().layout(
        desc.to_string(),
        crate::theme::font_ui_regular(ui.ctx(), 11.5),
        theme::TEXT_SECONDARY,
        wrap_desc,
    );
    let height =
        photo_h + 10.0 + title_galley.size().y.max(15.0) + 4.0 + desc_galley.size().y + 11.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_MD);
    if active {
        painter.rect_stroke(
            rect.expand(1.0),
            egui::CornerRadius::same(theme::RADIUS_MD + 1),
            egui::Stroke::new(
                1.4,
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 130),
            ),
            egui::StrokeKind::Outside,
        );
    }
    let fill = if active {
        theme::BRASS_SOFT
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        egui::Color32::from_rgba_unmultiplied(22, 28, 36, 238)
    };
    let border = if active {
        theme::ACCENT_BRASS
    } else if hovered {
        theme::BORDER_MEDIUM
    } else {
        theme::BORDER_SUBTLE
    };
    painter.rect(
        rect,
        radius,
        fill,
        egui::Stroke::new(1.1, border),
        egui::StrokeKind::Inside,
    );
    // Crisp HD cover-cropped photo header on top of the role card.
    let img_rect = egui::Rect::from_min_size(rect.min, egui::vec2(width, photo_h));
    crate::artwork::paint_art_cover(
        ui.ctx(),
        &painter,
        photo,
        img_rect,
        egui::CornerRadius {
            nw: theme::RADIUS_MD,
            ne: theme::RADIUS_MD,
            sw: 0,
            se: 0,
        },
    );
    painter.add(theme::vertical_gradient_shape(
        egui::Rect::from_min_max(
            egui::pos2(img_rect.left(), img_rect.top() + photo_h * 0.45),
            img_rect.max,
        ),
        egui::CornerRadius::ZERO,
        egui::Color32::from_rgba_unmultiplied(12, 16, 22, 10),
        egui::Color32::from_rgba_unmultiplied(16, 21, 28, 215),
    ));
    painter.hline(
        img_rect.x_range(),
        img_rect.bottom(),
        egui::Stroke::new(1.0, border),
    );
    let body_top = rect.top() + photo_h + 10.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 13.0, body_top),
        egui::vec2(15.0, 15.0),
    );
    crate::icons::paint(&painter, glyph, icon_rect, theme::ACCENT_BRASS);
    let title_height = title_galley.size().y.max(15.0);
    painter.galley(
        egui::pos2(rect.left() + text_x_offset, body_top),
        title_galley,
        theme::TEXT_PRIMARY,
    );
    let desc_y = body_top + title_height + 4.0;
    painter.galley(
        egui::pos2(rect.left() + 13.0, desc_y),
        desc_galley,
        theme::TEXT_SECONDARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Visual photo-backed card for each playable 2026 Scenario in Nuova Partita.
pub(crate) fn scenario_photo_card(
    ui: &mut egui::Ui,
    width: f32,
    sc: crate::nexus::ScenarioId,
    active: bool,
) -> egui::Response {
    let height = 94.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_MD);
    crate::artwork::paint_art_cover(
        ui.ctx(),
        &painter,
        crate::artwork::ArtKey::for_scenario(sc),
        rect,
        radius,
    );
    painter.add(theme::vertical_gradient_shape(
        rect,
        radius,
        egui::Color32::from_rgba_unmultiplied(10, 14, 20, if active { 40 } else { 78 }),
        egui::Color32::from_rgba_unmultiplied(8, 12, 18, 232),
    ));
    let border = if active {
        theme::ACCENT_BRASS
    } else if hovered {
        theme::BORDER_STRONG
    } else {
        theme::BORDER_SUBTLE
    };
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(if active { 1.8 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );
    // Tag pill top-left
    let tag_galley = painter.layout_no_wrap(
        sc.short_tag().to_string(),
        theme::font_ui_bold(ui.ctx(), 9.5),
        if active {
            theme::ACCENT_BRASS
        } else {
            theme::TEXT_SECONDARY
        },
    );
    let pill = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 7.0, rect.top() + 7.0),
        tag_galley.size() + egui::vec2(10.0, 4.0),
    );
    painter.rect(
        pill,
        egui::CornerRadius::same(4),
        egui::Color32::from_rgba_unmultiplied(12, 16, 22, 220),
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        pill.center() - tag_galley.size() * 0.5,
        tag_galley,
        theme::ACCENT_BRASS,
    );
    // Bold scenario title at bottom-left
    let title_galley = painter.layout(
        sc.title().to_string(),
        theme::font_ui_bold(ui.ctx(), 12.5),
        theme::TEXT_PRIMARY,
        (width - 14.0).max(60.0),
    );
    painter.galley(
        egui::pos2(
            rect.left() + 8.0,
            rect.bottom() - title_galley.size().y - 7.0,
        ),
        title_galley,
        theme::TEXT_PRIMARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn start_load_button(
    ui: &mut egui::Ui,
    saves_count: usize,
    latest_hint: &str,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click());
    let hovered = response.hovered();
    let palette = theme::button_palette(ButtonVariant::Secondary, ButtonSurface::MainMenu, hovered);
    let radius = egui::CornerRadius::same(theme::RADIUS_SM);
    let painter = ui.painter().clone();
    if hovered {
        painter.add(
            egui::Shadow {
                offset: [0, 3],
                blur: 12,
                spread: 0,
                color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 89),
            }
            .as_shape(rect, radius),
        );
    }
    painter.rect(
        rect,
        radius,
        palette.fill,
        egui::Stroke::new(1.0, palette.border),
        egui::StrokeKind::Inside,
    );
    let pad_x = 15.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + pad_x, rect.center().y - 8.0),
        egui::vec2(16.0, 16.0),
    );
    crate::icons::paint(&painter, Icon::FolderOpen, icon_rect, theme::ACCENT_BRASS);
    let count_text = saves_count.to_string();
    let count_color = if saves_count > 0 {
        theme::SELECTED_TEXT
    } else {
        theme::TEXT_SECONDARY
    };
    let count_galley = painter.layout_no_wrap(
        count_text,
        crate::theme::font_ui_regular(ui.ctx(), 11.0),
        count_color,
    );
    let pill = egui::vec2((count_galley.size().x + 16.0).max(22.0), 20.0);
    let pill_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - pad_x - pill.x * 0.5, rect.center().y),
        pill,
    );
    painter.rect(
        pill_rect,
        egui::CornerRadius::same(theme::RADIUS_PILL),
        if saves_count > 0 {
            theme::BRASS_SOFT
        } else {
            egui::Color32::from_rgba_unmultiplied(30, 41, 59, 179)
        },
        egui::Stroke::new(
            1.0,
            if saves_count > 0 {
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 107)
            } else {
                theme::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        pill_rect.center() - count_galley.size() * 0.5,
        count_galley,
        count_color,
    );
    let text_x = rect.left() + pad_x + 16.0 + 10.0;
    let max_text_w = (pill_rect.left() - 10.0 - text_x).max(60.0);
    let title = truncate_galley(
        ui,
        "Continua / Carica Partita",
        15.0,
        theme::TEXT_PRIMARY,
        max_text_w,
    );
    let subtitle = truncate_galley(ui, latest_hint, 12.0, theme::TEXT_MUTED, max_text_w);
    let title_h = title.size().y;
    let total_h = title_h + 2.0 + subtitle.size().y;
    let y0 = rect.center().y - total_h * 0.5;
    painter.galley(egui::pos2(text_x, y0), title, theme::TEXT_PRIMARY);
    painter.galley(
        egui::pos2(text_x, y0 + title_h + 2.0),
        subtitle,
        theme::TEXT_MUTED,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn latest_save_hint(overlay: &UiOverlayState) -> String {
    match overlay.save_slots.first() {
        Some(latest) => {
            let nation = if latest.meta.nation_name.is_empty() {
                latest.slot.as_str()
            } else {
                latest.meta.nation_name.as_str()
            };
            let date = if latest.meta.date_str.is_empty() {
                String::new()
            } else {
                format!(" · {}", latest.meta.date_str)
            };
            format!("Ultima: {nation}{date}")
        }
        None => "Nessun salvataggio locale presente".into(),
    }
}

pub(crate) fn quit_confirm_box(
    ui: &mut egui::Ui,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(194, 93, 93, 36))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 128),
        ))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                crate::icons::paint(
                    ui.painter(),
                    Icon::AlertTriangle,
                    icon_rect,
                    theme::ACCENT_CRIMSON,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("Chiudere GeoNexus 2026?")
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let total = ui.available_width();
                let cancel_w = theme::button_auto_size(ui, "Annulla", None, ButtonSize::Medium).x;
                let confirm_w = (total - cancel_w - 8.0).max(90.0);
                if theme::button_sized_surface(
                    ui,
                    "Conferma Uscita",
                    ButtonVariant::Danger,
                    ButtonSize::Medium,
                    egui::vec2(confirm_w, 30.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    app_exit.write(AppExit::Success);
                }
                if theme::button_sized_surface(
                    ui,
                    "Annulla",
                    ButtonVariant::Ghost,
                    ButtonSize::Medium,
                    egui::vec2(cancel_w, 30.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    overlay.menu_confirm_quit = false;
                }
            });
        });
}

pub(crate) fn draw_start_dossier(
    ui: &mut egui::Ui,
    economy: &crate::economy::NationEconomy,
    role_government: bool,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(22, 27, 34, 240))
        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                crate::flags::draw_flag(ui, &economy.iso_num, 26.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        egui::RichText::new(&economy.name)
                            .size(18.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(format!("{} · {}", economy.capital, economy.continent))
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            egui::RichText::new("PIL 2026")
                                .size(10.0)
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(
                            egui::RichText::new(crate::economy::format_billions(economy.gdp_b))
                                .size(16.0)
                                .strong()
                                .color(egui::Color32::from_rgb(212, 189, 133)),
                        );
                    });
                });
            });
            ui.add_space(10.0);
            let box_w = ((ui.available_width() - 12.0) / 3.0).max(50.0);
            let debt_color = if economy.debt_to_gdp_pct > 120.0 {
                egui::Color32::from_rgb(201, 163, 89)
            } else {
                egui::Color32::from_rgb(221, 225, 230)
            };
            let energy_color = if economy.energy_reserve_ratio < 0.96 {
                egui::Color32::from_rgb(199, 104, 104)
            } else {
                egui::Color32::from_rgb(116, 168, 130)
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                mini_stat(
                    ui,
                    box_w,
                    "Debito/PIL",
                    format!("{:.0}%", economy.debt_to_gdp_pct),
                    debt_color,
                );
                mini_stat(
                    ui,
                    box_w,
                    "Energia",
                    format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                    energy_color,
                );
                mini_stat(
                    ui,
                    box_w,
                    "Spread",
                    format!("{:.0}", economy.spread_bps),
                    egui::Color32::from_rgb(154, 180, 200),
                );
            });
            if let Some(head) = cabinet::head_of_government(&economy.politicians) {
                ui.add_space(8.0);
                let (line_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(
                    line_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(155, 166, 178, 36),
                );
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    draw_politician_portrait_in_roster(
                        ui,
                        head,
                        &economy.politicians,
                        Some(&economy.iso_num),
                        82.0,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let mut role_job = egui::text::LayoutJob::default();
                        role_job.append(
                            &head.role_title.to_uppercase(),
                            0.0,
                            egui::TextFormat {
                                font_id: theme::font_ui_bold(ui.ctx(), 12.0),
                                color: theme::ACCENT_BRASS,
                                extra_letter_spacing: 0.57,
                                ..Default::default()
                            },
                        );
                        role_job.wrap.max_width = (ui.available_width() - 4.0).max(60.0);
                        ui.label(role_job);
                        rich_label(
                            ui,
                            &[
                                (
                                    &format!("{} ", head.full_name()),
                                    17.0,
                                    theme::TEXT_PRIMARY,
                                    0.0,
                                ),
                                (
                                    &format!("({} anni)", head.age),
                                    13.0,
                                    theme::TEXT_MUTED,
                                    0.0,
                                ),
                            ],
                        );
                        let wrap = (ui.available_width() - 4.0).max(60.0);
                        let ideology = truncate_galley(
                            ui,
                            &head.ideology_label,
                            13.0,
                            theme::TEXT_SECONDARY,
                            wrap,
                        );
                        ui.painter().galley(
                            ui.cursor().min,
                            ideology.clone(),
                            theme::TEXT_SECONDARY,
                        );
                        ui.allocate_exact_size(ideology.size(), egui::Sense::hover());
                    });
                });
            }
            let promises = crate::mandate::preview_opening_promises(economy, role_government);
            if !promises.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(if role_government {
                        "CONTRATTO DI LEGISLATURA · 3 PROMESSE"
                    } else {
                        "PROGRAMMA DI OPPOSIZIONE · 3 OBIETTIVI"
                    })
                    .font(theme::font_ui_bold(ui.ctx(), 12.0))
                    .color(theme::ACCENT_BRASS),
                );
                for promise in &promises {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "• {}: {}",
                                promise.title, promise.summary
                            ))
                            .size(12.5)
                            .color(theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                }
            }
        });
}

pub(crate) fn draw_start_main_panel(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    menu: &mut StartMenuState,
    app_exit: &mut MessageWriter<AppExit>,
) -> egui::Rect {
    let viewport = ctx.viewport_rect();
    // Keep the menu floating cleanly inside the live map/globe viewport
    // without covering Europe with a dark full-screen scrim.
    let pad_x = (viewport.width() * 0.030).clamp(20.0, 42.0);
    let panel_w = (viewport.width() - 32.0).clamp(340.0, 476.0);
    let latest_hint = latest_save_hint(overlay);
    let saves_count = overlay.save_slots.len();
    let area = egui::Area::new(egui::Id::new("start-main-panel"))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::LEFT_CENTER, [pad_x, 0.0])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::BG_PANEL)
                .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_XL))
                .inner_margin(egui::Margin::same(0))
                .shadow(egui::Shadow {
                    offset: [0, 24],
                    blur: 64,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 184),
                })
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    // Crown accent strip
                    let (strip_rect, _) =
                        ui.allocate_exact_size(egui::vec2(panel_w, 3.0), egui::Sense::hover());
                    crate::theme::paint_horizontal_stops(
                        ui.painter(),
                        strip_rect,
                        egui::CornerRadius {
                            nw: 10,
                            ne: 10,
                            sw: 0,
                            se: 0,
                        },
                        &[
                            (
                                0.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 64),
                            ),
                            (0.5, theme::ACCENT_BRASS),
                            (
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 64),
                            ),
                        ],
                    );
                    // Header
                    let header_bg = ui.painter().add(egui::Shape::Noop);
                    let header = egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 22,
                            bottom: 18,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let _ = crate::icons::icon(
                                    ui,
                                    Icon::Compass,
                                    15.0,
                                    theme::ACCENT_BRASS,
                                );
                                let mut job = egui::text::LayoutJob::default();
                                job.append(
                                    "COMANDO STRATEGICO · 1 GENNAIO 2026",
                                    0.0,
                                    egui::TextFormat {
                                        font_id: crate::theme::font_ui_bold(ui.ctx(), 12.0),
                                        color: theme::ACCENT_BRASS,
                                        extra_letter_spacing: 1.58,
                                        ..Default::default()
                                    },
                                );
                                ui.label(job);
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                let (crest, _) = ui.allocate_exact_size(
                                    egui::vec2(64.0, 64.0),
                                    egui::Sense::hover(),
                                );
                                crate::icons::paint_war_room_crest(
                                    ui.painter(),
                                    crest,
                                    theme::ACCENT_BRASS,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    // Bold large 3D embossed metallic title plaque.
                                    let (title_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(336.0, 48.0),
                                        egui::Sense::hover(),
                                    );
                                    let painter = ui.painter();
                                    let font = theme::font_carto_country(ui.ctx(), 41.0);
                                    let base_pos =
                                        egui::pos2(title_rect.left(), title_rect.top() + 2.0);
                                    for (dx, dy, a) in
                                        [(3.5, 4.0, 185u8), (2.2, 2.6, 205), (1.1, 1.3, 230)]
                                    {
                                        painter.text(
                                            base_pos + egui::vec2(dx, dy),
                                            egui::Align2::LEFT_TOP,
                                            "GEONEXUS 2026",
                                            font.clone(),
                                            egui::Color32::from_rgba_unmultiplied(6, 8, 12, a),
                                        );
                                    }
                                    painter.text(
                                        base_pos + egui::vec2(-0.8, -0.8),
                                        egui::Align2::LEFT_TOP,
                                        "GEONEXUS 2026",
                                        font.clone(),
                                        egui::Color32::from_rgba_unmultiplied(255, 245, 210, 180),
                                    );
                                    let g_main = painter.layout_no_wrap(
                                        "GEONEXUS ".to_string(),
                                        font.clone(),
                                        theme::TEXT_PRIMARY,
                                    );
                                    let main_w = g_main.size().x;
                                    painter.galley(base_pos, g_main, theme::TEXT_PRIMARY);
                                    painter.text(
                                        base_pos + egui::vec2(main_w, 0.0),
                                        egui::Align2::LEFT_TOP,
                                        "2026",
                                        font,
                                        egui::Color32::from_rgb(236, 198, 114),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Simulatore Geopolitico, Economico e Parlamentare",
                                        )
                                        .size(15.0)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                            });
                            ui.add_space(16.0);
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(13, 17, 22, 199))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                                ))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let (globe, _) = ui.allocate_exact_size(
                                            egui::vec2(15.0, 15.0),
                                            egui::Sense::hover(),
                                        );
                                        crate::icons::paint(
                                            ui.painter(),
                                            Icon::Globe,
                                            globe,
                                            theme::ACCENT_BRASS,
                                        );
                                        let nations = crate::economy::world_briefs().len();
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{nations} Nazioni Sovrane"
                                            ))
                                            .size(12.5)
                                            .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.label(
                                            egui::RichText::new("·")
                                                .size(12.5)
                                                .color(theme::TEXT_SECONDARY)
                                                .weak(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Mappa Tattica 2.5D & Globo 3D")
                                                .size(12.5)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                    });
                                });
                        });
                    let header_rect = header.response.rect;
                    ui.painter().set(
                        header_bg,
                        theme::vertical_gradient_shape(
                            header_rect,
                            egui::CornerRadius {
                                nw: 10,
                                ne: 10,
                                sw: 0,
                                se: 0,
                            },
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 23),
                            egui::Color32::from_rgba_unmultiplied(18, 23, 29, 0),
                        ),
                    );
                    ui.painter().hline(
                        header_rect.x_range(),
                        header_rect.bottom() - 0.5,
                        egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 51),
                        ),
                    );
                    // Primary command buttons
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 18,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.set_width(panel_w - 48.0);
                            ui.spacing_mut().item_spacing.y = 9.0;
                            if CommandButton::new("Nuova Partita", ButtonVariant::Primary)
                                .large()
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Play)
                                .hint("Scegli Nazione")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                menu.view = StartMenuView::NewGame;
                            }
                            if start_load_button(ui, saves_count, &latest_hint).clicked() {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_save_load();
                            }
                            if CommandButton::new("Impostazioni", ButtonVariant::Secondary)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Sliders)
                                .hint("Audio & Grafica")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Audio);
                            }
                            if CommandButton::new("Comandi", ButtonVariant::Secondary)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Keyboard)
                                .hint("Tasti & Mappa")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Controls);
                            }
                            if CommandButton::new("Crediti", ButtonVariant::Secondary)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::FileText)
                                .hint("Autori & Licenze")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Credits);
                            }
                            ui.add_space(4.0);
                            let (divider_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(divider_rect, 0.0, theme::BORDER_SUBTLE);
                            ui.add_space(4.0);
                            if overlay.menu_confirm_quit {
                                quit_confirm_box(ui, overlay, sfx, app_exit);
                            } else if CommandButton::new("Esci dal Gioco", ButtonVariant::Danger)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Power)
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = true;
                            }
                        });
                    // Footer
                    let footer_bg = ui.painter().add(egui::Shape::Noop);
                    let footer = egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(20, 10))
                        .show(ui, |ui| {
                            ui.set_width(panel_w - 40.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Edizione Desktop v{} · Offline",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(11.0)
                                    .color(theme::TEXT_MUTED),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let muted = settings.audio.muted;
                                        let (label, glyph) = if muted {
                                            ("Muto", Icon::Mute)
                                        } else {
                                            ("Audio", Icon::Volume)
                                        };
                                        if theme::button_with_icon(
                                            ui,
                                            label,
                                            glyph,
                                            ButtonVariant::Ghost,
                                            ButtonSize::Small,
                                        )
                                        .on_hover_text(if muted {
                                            "Riattiva audio"
                                        } else {
                                            "Silenzia audio"
                                        })
                                        .clicked()
                                        {
                                            settings.audio.muted = !muted;
                                            if !settings.audio.muted {
                                                sfx.play_delayed(SfxKind::UiClick, 0.02);
                                            }
                                        }
                                    },
                                );
                            });
                        });
                    let footer_rect = footer.response.rect;
                    ui.painter().set(
                        footer_bg,
                        egui::Shape::rect_filled(
                            footer_rect,
                            egui::CornerRadius {
                                nw: 0,
                                ne: 0,
                                sw: 10,
                                se: 10,
                            },
                            theme::ROW_DARK_BG_DEEP,
                        ),
                    );
                    ui.painter().hline(
                        footer_rect.x_range(),
                        footer_rect.top() + 0.5,
                        egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                        ),
                    );
                });
        });
    area.response.rect
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_start_new_game(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    camera_focus: &mut CameraFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    menu: &mut StartMenuState,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) -> egui::Rect {
    let viewport = ctx.viewport_rect();
    let pad = 22.0;
    let panel_w = (viewport.width() - pad * 2.0).clamp(360.0, 650.0);
    let panel_h = (viewport.height() - pad * 2.0).max(360.0);
    let area = egui::Area::new(egui::Id::new("start-newgame-panel"))
        .order(egui::Order::Middle)
        .fixed_pos(egui::pos2(viewport.min.x + pad, viewport.min.y + pad))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(16, 21, 27, 238))
                .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_XL))
                .shadow(theme::shadow_glass())
                .inner_margin(egui::Margin::same(0))
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    ui.set_max_height(panel_h);
                    let footer_reserve = if overlay.menu_confirm_quit {
                        178.0
                    } else {
                        132.0
                    };
                    let scroll_h = (panel_h - footer_reserve).max(180.0);
                    egui::ScrollArea::vertical()
                        .id_salt("start-newgame-scroll")
                        .max_height(scroll_h)
                        .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 22,
                            right: 26,
                            top: 16,
                            bottom: 10,
                        })
                        .show(ui, |ui| {
                            let content_w = ui.available_width().max(220.0);
                            ui.set_width(content_w);
                            ui.spacing_mut().item_spacing.y = 10.0;
                            // Back bar + date
                            ui.horizontal(|ui| {
                                if theme::button_with_icon_colored(
                                    ui,
                                    "Menu Principale",
                                    Icon::ArrowLeft,
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                    ButtonSurface::Standard,
                                    theme::SELECTED_TEXT,
                                    theme::SELECTED_TEXT,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.view = StartMenuView::Main;
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let (globe, _) = ui.allocate_exact_size(
                                            egui::vec2(13.0, 13.0),
                                            egui::Sense::hover(),
                                        );
                                        crate::icons::paint(
                                            ui.painter(),
                                            Icon::Globe,
                                            globe,
                                            theme::ACCENT_BRASS,
                                        );
                                        let mut job = egui::text::LayoutJob::default();
                                        job.append(
                                            "1 GENNAIO 2026",
                                            0.0,
                                            egui::TextFormat {
                                                font_id: crate::theme::font_ui_regular(ui.ctx(), 10.5),
                                                color: theme::ACCENT_BRASS,
                                                extra_letter_spacing: 1.26,
                                                ..Default::default()
                                            },
                                        );
                                        ui.label(job);
                                    },
                                );
                            });
                            // Title
                            rich_label(
                                ui,
                                &[
                                    ("Nuova Partita · ", 25.0, theme::TEXT_PRIMARY, 0.5),
                                    ("GeoNexus 2026", 25.0, theme::ACCENT_BRASS, 0.5),
                                ],
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "Seleziona una nazione dalla lista o cliccandola direttamente sulla mappa, poi scegli il ruolo.",
                                    )
                                    .size(12.0)
                                    .color(theme::TEXT_MUTED),
                                )
                                .wrap(),
                            );
                            // 1. Nation picker
                            section_heading(ui, "1. NAZIONE");
                            theme::text_input(
                                ui,
                                "menu-search",
                                &mut menu.search,
                                "Cerca nazione, capitale o continente...",
                                0.0,
                                34.0,
                                Some(Icon::Search),
                            );
                            let briefs = crate::economy::world_briefs();
                            let displayed = filter_menu_nations(&briefs, &menu.search);
                            let mut chosen_nation: Option<String> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("menu_nations")
                                .max_height(168.0)
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    let grid_w = ui.available_width();
                                    let cols = if grid_w >= 500.0 { 3 } else { 2 };
                                    let col_w =
                                        ((grid_w - 6.0 * (cols - 1) as f32) / cols as f32).max(90.0);
                                    for row in displayed.chunks(cols) {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            for brief in row {
                                                let active = focus.selected.as_deref()
                                                    == Some(brief.iso_num.as_str());
                                                if nation_pick_card(ui, brief, active, col_w)
                                                    .clicked()
                                                {
                                                    chosen_nation = Some(brief.iso_num.clone());
                                                }
                                            }
                                        });
                                    }
                                });
                            if let Some(iso) = chosen_nation {
                                sfx.play(SfxKind::NationSelect);
                                focus.selected = Some(iso.clone());
                                if let Some((_, econ)) =
                                    economies.iter().find(|(nation, _)| nation.iso_num == iso)
                                {
                                    let (lat, lon, dist) = crate::camera::nation_focus_target(
                                        &iso,
                                        econ.lat as f32,
                                        econ.lon as f32,
                                    );
                                    camera_focus.lat = lat;
                                    camera_focus.lon = lon;
                                    camera_focus.distance = dist;
                                    camera_focus.nonce = camera_focus.nonce.wrapping_add(1).max(1);
                                }
                            }
                            let picked = focus.selected.clone();
                            match picked.as_deref() {
                                Some(iso) => {
                                    let economy = economies
                                        .iter()
                                        .find(|(nation, _)| nation.iso_num == iso)
                                        .map(|(_, economy)| economy.clone())
                                        .or_else(|| {
                                            crate::economy::opening_nation_for(player_iso(), iso)
                                        });
                                    if let Some(economy) = economy {
                                        draw_start_dossier(ui, &economy, menu.role_government);
                                    }
                                }
                                None => {
                                    egui::Frame::new()
                                        .fill(egui::Color32::from_rgba_unmultiplied(22, 27, 34, 240))
                                        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                                        .corner_radius(egui::CornerRadius::same(8))
                                        .inner_margin(egui::Margin::symmetric(14, 12))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new("Nessuna nazione selezionata")
                                                    .size(12.5)
                                                    .color(theme::TEXT_MUTED),
                                            );
                                        });
                                }
                            }
                            // 2. Role (with crisp HD photography above each choice)
                            section_heading(ui, "2. COME VUOI INIZIARE?");
                            let role_w = ((content_w - 10.0) * 0.5).max(140.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                if role_card(
                                    ui,
                                    role_w,
                                    menu.role_government,
                                    crate::artwork::ArtKey::RoleGovernment,
                                    Icon::Shield,
                                    "Governo Subito",
                                    "Comandi subito l’esecutivo: bilancio, tasse, energia, leggi e guerra.",
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.role_government = true;
                                }
                                if role_card(
                                    ui,
                                    role_w,
                                    !menu.role_government,
                                    crate::artwork::ArtKey::RoleOpposition,
                                    Icon::Award,
                                    "All’Opposizione · Carriera da Politico",
                                    "Parti all’Opposizione: costruisci consenso, gestisci la campagna e vinci le elezioni!",
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.role_government = false;
                                }
                            });
                            ui.add_space(4.0);
                            // 3. Custom President / Leader & Party Creator
                            section_heading(ui, "3. CREA IL TUO PRESIDENTE & PARTITO");
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(18, 24, 32, 232))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    if menu.custom_leader.enabled {
                                        theme::ACCENT_BRASS
                                    } else {
                                        theme::BORDER_SUBTLE
                                    },
                                ))
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if theme::segmented_button(
                                            ui,
                                            if menu.custom_leader.enabled {
                                                "Leader Personalizzato: ATTIVO"
                                            } else {
                                                "Usa Leader Storico (clicca per creare il tuo)"
                                            },
                                            menu.custom_leader.enabled,
                                            true,
                                        )
                                        .clicked()
                                        {
                                            sfx.play(SfxKind::UiClick);
                                            menu.custom_leader.enabled = !menu.custom_leader.enabled;
                                        }
                                    });
                                    if menu.custom_leader.enabled {
                                        ui.add_space(8.0);
                                        let assets = &crate::portraits::PORTRAIT_ASSETS;
                                        let p_idx = menu.custom_leader.portrait_index % assets.len();
                                        let p_key = assets[p_idx].key;
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 12.0;
                                            ui.vertical(|ui| {
                                                if let Some(tex) =
                                                    crate::portraits::texture_for_size(ui.ctx(), p_key, 76.0)
                                                {
                                                    let (prect, _) = ui.allocate_exact_size(
                                                        egui::vec2(76.0, 76.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    let _ = ui.put(
                                                        prect,
                                                        egui::Image::new((
                                                            tex.id(),
                                                            egui::vec2(76.0, 76.0),
                                                        ))
                                                        .corner_radius(egui::CornerRadius::same(8)),
                                                    );
                                                    ui.painter().rect_stroke(
                                                        prect,
                                                        egui::CornerRadius::same(8),
                                                        egui::Stroke::new(1.4, theme::ACCENT_BRASS),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                }
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    if theme::button(
                                                        ui,
                                                        "◀",
                                                        ButtonVariant::Secondary,
                                                        ButtonSize::Small,
                                                    )
                                                    .clicked()
                                                    {
                                                        sfx.play(SfxKind::UiClick);
                                                        menu.custom_leader.portrait_index =
                                                            (p_idx + assets.len() - 1) % assets.len();
                                                    }
                                                    if theme::button(
                                                        ui,
                                                        "▶",
                                                        ButtonVariant::Secondary,
                                                        ButtonSize::Small,
                                                    )
                                                    .clicked()
                                                    {
                                                        sfx.play(SfxKind::UiClick);
                                                        menu.custom_leader.portrait_index =
                                                            (p_idx + 1) % assets.len();
                                                    }
                                                });
                                            });
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 6.0;
                                                ui.columns(2, |cols| {
                                                    cols[0].label(
                                                        egui::RichText::new("Nome Presidente")
                                                            .size(11.0)
                                                            .color(theme::TEXT_MUTED),
                                                    );
                                                    cols[0].add(
                                                        egui::TextEdit::singleline(
                                                            &mut menu.custom_leader.first_name,
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .hint_text("Nome"),
                                                    );
                                                    cols[1].label(
                                                        egui::RichText::new("Cognome")
                                                            .size(11.0)
                                                            .color(theme::TEXT_MUTED),
                                                    );
                                                    cols[1].add(
                                                        egui::TextEdit::singleline(
                                                            &mut menu.custom_leader.last_name,
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .hint_text("Cognome"),
                                                    );
                                                });
                                                ui.columns(3, |cols| {
                                                    cols[0].label(
                                                        egui::RichText::new("Nome Partito")
                                                            .size(11.0)
                                                            .color(theme::TEXT_MUTED),
                                                    );
                                                    cols[0].add(
                                                        egui::TextEdit::singleline(
                                                            &mut menu.custom_leader.party_name,
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .hint_text("Partito"),
                                                    );
                                                    cols[1].label(
                                                        egui::RichText::new("Sigla")
                                                            .size(11.0)
                                                            .color(theme::TEXT_MUTED),
                                                    );
                                                    cols[1].add(
                                                        egui::TextEdit::singleline(
                                                            &mut menu.custom_leader.party_short,
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .hint_text("Es. AC26"),
                                                    );
                                                    cols[2].label(
                                                        egui::RichText::new(format!(
                                                            "Età: {} anni",
                                                            menu.custom_leader.age
                                                        ))
                                                        .size(11.0)
                                                        .color(theme::TEXT_MUTED),
                                                    );
                                                    cols[2].add(
                                                        egui::Slider::new(
                                                            &mut menu.custom_leader.age,
                                                            32..=78,
                                                        )
                                                        .show_value(false),
                                                    );
                                                });
                                            });
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            egui::RichText::new("Orientamento / Ideologia")
                                                .size(11.0)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                            for (idx, &(label, _, _, _)) in
                                                CUSTOM_IDEOLOGIES.iter().enumerate()
                                            {
                                                if theme::segmented_button(
                                                    ui,
                                                    label,
                                                    menu.custom_leader.ideology_index == idx,
                                                    true,
                                                )
                                                .clicked()
                                                {
                                                    sfx.play(SfxKind::UiClick);
                                                    menu.custom_leader.ideology_index = idx;
                                                }
                                            }
                                        });
                                    }
                                });
                            ui.add_space(4.0);
                            // 4. Playable Scenarios 2026 with crisp HD photos on every card
                            section_heading(ui, "4. SCEGLI LO SCENARIO 2026");
                            let sc_cols = if content_w >= 520.0 { 3 } else { 2 };
                            let sc_w = ((content_w - 8.0 * (sc_cols - 1) as f32) / sc_cols as f32)
                                .max(140.0);
                            for row in crate::nexus::ScenarioId::ALL.chunks(sc_cols) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    for &sc in row {
                                        if scenario_photo_card(ui, sc_w, sc, menu.scenario == sc)
                                            .clicked()
                                        {
                                            sfx.play(SfxKind::UiClick);
                                            menu.scenario = sc;
                                        }
                                    }
                                });
                            }
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(18, 24, 32, 232))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 82),
                                ))
                                .corner_radius(egui::CornerRadius::same(7))
                                .inner_margin(egui::Margin::symmetric(11, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(menu.scenario.short_tag())
                                                .font(theme::font_ui_bold(ui.ctx(), 10.5))
                                                .color(theme::ACCENT_BRASS),
                                        );
                                        ui.label(
                                            egui::RichText::new(menu.scenario.title())
                                                .font(theme::font_ui_bold(ui.ctx(), 13.0))
                                                .color(theme::TEXT_PRIMARY),
                                        );
                                    });
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(menu.scenario.summary())
                                                .size(12.0)
                                                .color(theme::TEXT_SECONDARY),
                                        )
                                        .wrap(),
                                    );
                                });
                        });
                });
                    // Pinned sticky footer: primary CTA always visible at 1080p/900p without scrolling.
                    let picked = focus.selected.clone();
                    let mut start_clicked = false;
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(13, 18, 24, 248))
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: theme::RADIUS_XL,
                            se: theme::RADIUS_XL,
                        })
                        .inner_margin(egui::Margin::symmetric(20, 10))
                        .show(ui, |ui| {
                            ui.set_width((panel_w - 40.0).max(200.0));
                            ui.spacing_mut().item_spacing.y = 7.0;
                            let saves_count = overlay.save_slots.len();
                            let load_label = format!("Carica ({saves_count})");
                            let load_size = theme::button_auto_size(
                                ui,
                                &load_label,
                                Some(Icon::FolderOpen),
                                ButtonSize::Medium,
                            );
                            let total_w = ui.available_width();
                            let start_w = (total_w - load_size.x - 8.0).max(160.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let can_start = picked.is_some();
                                let start_response = theme::button_with_icon_sized(
                                    ui,
                                    "Inizia Simulazione 2026",
                                    Icon::Play,
                                    ButtonVariant::Primary,
                                    ButtonSize::Medium,
                                    egui::vec2(start_w, 40.0),
                                    ButtonSurface::Standard,
                                    can_start,
                                );
                                let start_response = if can_start {
                                    start_response
                                } else {
                                    start_response
                                        .on_disabled_hover_text("Seleziona una nazione")
                                        .on_hover_text("Seleziona una nazione")
                                };
                                if start_response.clicked() && can_start {
                                    start_clicked = true;
                                }
                                if theme::button_with_icon_sized(
                                    ui,
                                    &load_label,
                                    Icon::FolderOpen,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                    egui::vec2(load_size.x, 40.0),
                                    ButtonSurface::Standard,
                                    true,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    overlay.open_save_load();
                                }
                            });
                            if start_clicked {
                                if let Some(iso) = picked.as_deref() {
                                    sfx.play(SfxKind::UiClick);
                                    begin_run(
                                        iso,
                                        menu.role_government,
                                        menu.scenario,
                                        &menu.custom_leader,
                                        focus,
                                        phase,
                                        view,
                                        world,
                                        economies,
                                        news,
                                        politics_ui,
                                        economy_ui,
                                        world_ui,
                                        tab,
                                        inspector_tab,
                                        clock,
                                        time_speed,
                                    );
                                    overlay.close_all_overlays();
                                    // Start with unobstructed 2.5D strategic map view.
                                    overlay.drawer_open = false;
                                    overlay.pause_last_running_speed = GameSpeed::X1;
                                    overlay.refresh_saves();
                                    focus.hovered = None;
                                    focus.hovered_province = None;
                                    time_speed.set_speed(GameSpeed::X1);
                                    menu.view = StartMenuView::Main;
                                    menu.search.clear();
                                }
                                return;
                            }
                            if overlay.menu_confirm_quit {
                                quit_confirm_box(ui, overlay, sfx, app_exit);
                            } else {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let muted = settings.audio.muted;
                                    let (mute_label, mute_icon) = if muted {
                                        ("Muto", Icon::Mute)
                                    } else {
                                        ("Audio", Icon::Volume)
                                    };
                                    if theme::button_with_icon_sized(
                                        ui,
                                        "Impostazioni",
                                        Icon::Sliders,
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        egui::vec2(0.0, 28.0),
                                        ButtonSurface::Standard,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        overlay.open_settings(SettingsTab::Audio);
                                    }
                                    if theme::button_with_icon_sized(
                                        ui,
                                        "Comandi",
                                        Icon::Keyboard,
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        egui::vec2(0.0, 28.0),
                                        ButtonSurface::Standard,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        overlay.open_settings(SettingsTab::Controls);
                                    }
                                    if theme::button_with_icon_sized(
                                        ui,
                                        mute_label,
                                        mute_icon,
                                        ButtonVariant::Ghost,
                                        ButtonSize::Small,
                                        egui::vec2(0.0, 28.0),
                                        ButtonSurface::Standard,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        settings.audio.muted = !muted;
                                        if !settings.audio.muted {
                                            sfx.play_delayed(SfxKind::UiClick, 0.02);
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if theme::button_with_icon_sized(
                                                ui,
                                                "Esci",
                                                Icon::Power,
                                                ButtonVariant::Danger,
                                                ButtonSize::Small,
                                                egui::vec2(0.0, 28.0),
                                                ButtonSurface::Standard,
                                                true,
                                            )
                                            .clicked()
                                            {
                                                sfx.play(SfxKind::UiClick);
                                                overlay.menu_confirm_quit = true;
                                            }
                                        },
                                    );
                                });
                            }
                            if !notice.message.is_empty() {
                                ui.label(
                                    egui::RichText::new(&notice.message)
                                        .size(11.0)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            }
                        });
            });
        });
    area.response.rect
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    camera_focus: &mut CameraFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    menu: &mut StartMenuState,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) -> egui::Rect {
    match menu.view {
        StartMenuView::Main => draw_start_main_panel(ctx, overlay, settings, sfx, menu, app_exit),
        StartMenuView::NewGame => draw_start_new_game(
            ctx,
            focus,
            camera_focus,
            phase,
            view,
            clock,
            time_speed,
            world,
            economies,
            notice,
            news,
            menu,
            politics_ui,
            economy_ui,
            world_ui,
            tab,
            inspector_tab,
            overlay,
            settings,
            sfx,
            app_exit,
        ),
    }
}
