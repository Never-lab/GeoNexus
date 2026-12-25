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
    let max_text_w = (width - 20.0).max(30.0);
    let name_galley = truncate_galley(ui, &brief.name, 12.5, theme::TEXT_PRIMARY, max_text_w);
    let meta = crate::economy::format_billions(brief.gdp_b);
    let meta_galley = ui.painter().layout_no_wrap(
        meta,
        egui::FontId::proportional(10.5),
        theme::TEXT_SECONDARY,
    );
    painter.galley(
        egui::pos2(rect.left() + 10.0, rect.top() + 8.0),
        name_galley,
        theme::TEXT_PRIMARY,
    );
    painter.galley(
        egui::pos2(rect.left() + 10.0, rect.top() + 25.0),
        meta_galley,
        theme::TEXT_SECONDARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn role_card(
    ui: &mut egui::Ui,
    width: f32,
    active: bool,
    glyph: Icon,
    title: &str,
    desc: &str,
) -> egui::Response {
    let text_x_offset = 13.0 + 14.0 + 6.0;
    let wrap_title = (width - text_x_offset - 13.0).max(40.0);
    let wrap_desc = (width - 26.0).max(40.0);
    let title_galley = {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            title,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(13.0),
                color: theme::TEXT_PRIMARY,
                ..Default::default()
            },
        );
        job.wrap.max_width = wrap_title;
        ui.painter().layout_job(job)
    };
    let desc_galley = ui.painter().layout(
        desc.to_string(),
        egui::FontId::proportional(11.5),
        theme::TEXT_SECONDARY,
        wrap_desc,
    );
    let height = 11.0 + title_galley.size().y.max(14.0) + 4.0 + desc_galley.size().y + 11.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_MD);
    if active {
        painter.rect_stroke(
            rect.expand(1.0),
            egui::CornerRadius::same(theme::RADIUS_MD + 1),
            egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 89),
            ),
            egui::StrokeKind::Outside,
        );
    }
    let fill = if active {
        theme::BRASS_SOFT
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        egui::Color32::from_rgba_unmultiplied(24, 30, 38, 235)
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
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 13.0, rect.top() + 11.0),
        egui::vec2(14.0, 14.0),
    );
    crate::icons::paint(&painter, glyph, icon_rect, theme::ACCENT_BRASS);
    let title_height = title_galley.size().y.max(14.0);
    painter.galley(
        egui::pos2(rect.left() + text_x_offset, rect.top() + 11.0),
        title_galley,
        theme::TEXT_PRIMARY,
    );
    let desc_y = rect.top() + 11.0 + title_height + 4.0;
    painter.galley(
        egui::pos2(rect.left() + 13.0, desc_y),
        desc_galley,
        theme::TEXT_SECONDARY,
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
    let count_galley =
        painter.layout_no_wrap(count_text, egui::FontId::proportional(11.0), count_color);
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
        13.5,
        theme::TEXT_PRIMARY,
        max_text_w,
    );
    let subtitle = truncate_galley(ui, latest_hint, 10.5, theme::TEXT_MUTED, max_text_w);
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
                    ui.spacing_mut().item_spacing.x = 10.0;
                    draw_politician_portrait(ui, head, 46.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let mut role_job = egui::text::LayoutJob::default();
                        role_job.append(
                            &head.role_title.to_uppercase(),
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(9.5),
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
                                    13.5,
                                    theme::TEXT_PRIMARY,
                                    0.0,
                                ),
                                (
                                    &format!("({} anni)", head.age),
                                    11.0,
                                    theme::TEXT_MUTED,
                                    0.0,
                                ),
                            ],
                        );
                        let wrap = (ui.available_width() - 4.0).max(60.0);
                        let ideology = truncate_galley(
                            ui,
                            &head.ideology_label,
                            10.5,
                            theme::TEXT_MUTED,
                            wrap,
                        );
                        ui.painter()
                            .galley(ui.cursor().min, ideology.clone(), theme::TEXT_MUTED);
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
                    .size(9.5)
                    .strong()
                    .color(theme::ACCENT_BRASS),
                );
                for promise in &promises {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "• {}: {}",
                                promise.title, promise.summary
                            ))
                            .size(10.5)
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
) {
    let viewport = ctx.viewport_rect();
    egui::Area::new(egui::Id::new("start-main-scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(viewport.min)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(viewport.size(), egui::Sense::hover());
            crate::theme::paint_horizontal_stops(
                ui.painter(),
                rect,
                egui::CornerRadius::ZERO,
                &[
                    (0.0, egui::Color32::from_rgba_unmultiplied(11, 15, 20, 230)),
                    (0.36, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 168)),
                    (0.68, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 0)),
                    (1.0, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 0)),
                ],
            );
        });
    let pad_x = (viewport.width() * 0.045).clamp(20.0, 56.0);
    let panel_w = (viewport.width() - 32.0).clamp(280.0, 436.0);
    let latest_hint = latest_save_hint(overlay);
    let saves_count = overlay.save_slots.len();
    egui::Area::new(egui::Id::new("start-main-panel"))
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
                                    13.0,
                                    theme::ACCENT_BRASS,
                                );
                                let mut job = egui::text::LayoutJob::default();
                                job.append(
                                    "COMANDO STRATEGICO · 1 GENNAIO 2026",
                                    0.0,
                                    egui::TextFormat {
                                        font_id: egui::FontId::proportional(10.5),
                                        color: theme::ACCENT_BRASS,
                                        extra_letter_spacing: 1.58,
                                        ..Default::default()
                                    },
                                );
                                ui.label(job);
                            });
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                let (crest, _) = ui.allocate_exact_size(
                                    egui::vec2(52.0, 52.0),
                                    egui::Sense::hover(),
                                );
                                crate::icons::paint_war_room_crest(
                                    ui.painter(),
                                    crest,
                                    theme::ACCENT_BRASS,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    rich_label(
                                        ui,
                                        &[
                                            ("GeoNexus ", 31.0, theme::TEXT_PRIMARY, 0.6),
                                            ("2026", 31.0, theme::ACCENT_BRASS, 0.6),
                                        ],
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Simulatore Geopolitico, Economico e Parlamentare",
                                        )
                                        .size(12.5)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                            });
                            ui.add_space(14.0);
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(13, 17, 22, 199))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                                ))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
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
                                        let nations = crate::economy::world_briefs().len();
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{nations} Nazioni Sovrane"
                                            ))
                                            .size(11.0)
                                            .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.label(
                                            egui::RichText::new("·")
                                                .size(11.0)
                                                .color(theme::TEXT_SECONDARY)
                                                .weak(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Mappa Tattica 2D & Globo 3D")
                                                .size(11.0)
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
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_start_new_game(
    ctx: &egui::Context,
    focus: &mut NationFocus,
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
) {
    let viewport = ctx.viewport_rect();
    let panel_w = viewport.width().clamp(300.0, 476.0);
    egui::Area::new(egui::Id::new("start-newgame-panel"))
        .order(egui::Order::Middle)
        .fixed_pos(viewport.min)
        .show(ctx, |ui| {
            ui.set_width(panel_w);
            // The panel scrolls: give the auto-sized Area the full viewport
            // height so the inner ScrollArea does not lock to a tiny initial
            // available height from the Area sizing pass.
            ui.set_max_height(viewport.height());
            let bg_rect =
                egui::Rect::from_min_size(viewport.min, egui::vec2(panel_w, viewport.height()));
            crate::theme::paint_horizontal_stops(
                ui.painter(),
                bg_rect,
                egui::CornerRadius::ZERO,
                &[
                    (0.0, egui::Color32::from_rgba_unmultiplied(14, 18, 22, 247)),
                    (0.88, egui::Color32::from_rgba_unmultiplied(18, 22, 27, 237)),
                    (1.0, egui::Color32::from_rgba_unmultiplied(18, 22, 27, 0)),
                ],
            );
            egui::ScrollArea::vertical()
                .id_salt("start-newgame-scroll")
                .max_height(viewport.height())
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 22,
                            right: 26,
                            top: 16,
                            bottom: 18,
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
                                                font_id: egui::FontId::proportional(10.5),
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
                                .max_height(205.0)
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    let grid_w = ui.available_width();
                                    let col_w = ((grid_w - 6.0) * 0.5).max(90.0);
                                    for row in displayed.chunks(2) {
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
                                focus.selected = Some(iso);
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
                            // 2. Role
                            section_heading(ui, "2. COME VUOI INIZIARE?");
                            let role_w = ((content_w - 8.0) * 0.5).max(120.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if role_card(
                                    ui,
                                    role_w,
                                    menu.role_government,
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
                            // Primary start + load actions
                            let saves_count = overlay.save_slots.len();
                            let load_label = format!("Continua / Carica Partita ({saves_count})");
                            let load_size = theme::button_auto_size(
                                ui,
                                &load_label,
                                Some(Icon::FolderOpen),
                                ButtonSize::Medium,
                            );
                            let total_w = ui.available_width();
                            let start_w = if total_w >= 420.0 {
                                (total_w - load_size.x - 8.0).max(0.0)
                            } else {
                                0.0
                            };
                            let mut start_clicked = false;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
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
                                    // Web handleStartGame: fresh world running at 1x,
                                    // overlays closed, drawer open on initial tab.
                                    overlay.close_all_overlays();
                                    overlay.drawer_open = true;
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
                            // Secondary tools: settings / controls / mute
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                let imp_size = theme::button_auto_size(
                                    ui,
                                    "Impostazioni",
                                    Some(Icon::Sliders),
                                    ButtonSize::Medium,
                                );
                                let ctrl_size = theme::button_auto_size(
                                    ui,
                                    "Comandi",
                                    Some(Icon::Keyboard),
                                    ButtonSize::Medium,
                                );
                                let muted = settings.audio.muted;
                                let (mute_label, mute_icon) = if muted {
                                    ("Muto", Icon::Mute)
                                } else {
                                    ("Audio", Icon::Volume)
                                };
                                let mute_size = theme::button_auto_size(
                                    ui,
                                    mute_label,
                                    Some(mute_icon),
                                    ButtonSize::Medium,
                                );
                                if theme::button_with_icon_sized(
                                    ui,
                                    "Impostazioni",
                                    Icon::Sliders,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                    egui::vec2(imp_size.x, 34.0),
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
                                    ButtonSize::Medium,
                                    egui::vec2(ctrl_size.x, 34.0),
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
                                    ButtonSize::Medium,
                                    egui::vec2(mute_size.x, 34.0),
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
                            });
                            ui.label(
                                egui::RichText::new(latest_save_hint(overlay))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                            if overlay.menu_confirm_quit {
                                quit_confirm_box(ui, overlay, sfx, app_exit);
                            } else if CommandButton::new("Esci dal Gioco", ButtonVariant::Danger)
                                .surface(ButtonSurface::Standard)
                                .icon(Icon::Power)
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = true;
                            }
                            if !notice.message.is_empty() {
                                ui.label(
                                    egui::RichText::new(&notice.message)
                                        .size(11.5)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            }
                        });
                });
        });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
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
) {
    match menu.view {
        StartMenuView::Main => {
            draw_start_main_panel(ctx, overlay, settings, sfx, menu, app_exit);
        }
        StartMenuView::NewGame => {
            draw_start_new_game(
                ctx,
                focus,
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
            );
        }
    }
}
