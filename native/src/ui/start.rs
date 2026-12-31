use super::*;

pub(crate) fn nation_pick_card(
    ui: &mut egui::Ui,
    brief: &crate::economy::NationBrief,
    active: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = theme::choice_tile(ui, egui::vec2(width, 46.0), active);
    let painter = ui.painter().clone();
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
    title: &str,
    desc: &str,
) -> egui::Response {
    const PHOTO_HEIGHT: f32 = 84.0;
    let title = truncate_galley(ui, title, 14.0, theme::TEXT_PRIMARY, width - 24.0);
    let desc = ui.painter().layout(
        desc.to_string(),
        theme::font_ui_regular(ui.ctx(), 12.0),
        theme::TEXT_SECONDARY,
        (width - 24.0).max(40.0),
    );
    let height = PHOTO_HEIGHT + 34.0 + desc.size().y.max(32.0) + 10.0;
    let (rect, response) = theme::choice_tile(ui, egui::vec2(width, height), active);
    let photo_rect = egui::Rect::from_min_size(rect.min, egui::vec2(width, PHOTO_HEIGHT));
    crate::artwork::paint_art_cover(
        ui.ctx(),
        ui.painter(),
        photo,
        photo_rect.shrink(1.0),
        egui::CornerRadius {
            nw: theme::RADIUS_SM,
            ne: theme::RADIUS_SM,
            sw: 0,
            se: 0,
        },
    );
    let text = egui::pos2(rect.left() + 12.0, photo_rect.bottom() + 10.0);
    ui.painter().galley(text, title, theme::TEXT_PRIMARY);
    ui.painter()
        .galley(text + egui::vec2(0.0, 22.0), desc, theme::TEXT_SECONDARY);
    response
}

/// Visual photo-backed card for each playable 2026 Scenario in Nuova Partita.
pub(crate) fn scenario_photo_card(
    ui: &mut egui::Ui,
    width: f32,
    sc: crate::nexus::ScenarioId,
    active: bool,
) -> egui::Response {
    const PHOTO_HEIGHT: f32 = 60.0;
    let title = truncate_galley(ui, sc.title(), 13.0, theme::TEXT_PRIMARY, width - 20.0);
    let (rect, response) = theme::choice_tile(ui, egui::vec2(width, PHOTO_HEIGHT + 32.0), active);
    let photo_rect = egui::Rect::from_min_size(rect.min, egui::vec2(width, PHOTO_HEIGHT));
    crate::artwork::paint_art_cover(
        ui.ctx(),
        ui.painter(),
        crate::artwork::ArtKey::for_scenario(sc),
        photo_rect.shrink(1.0),
        egui::CornerRadius {
            nw: theme::RADIUS_SM,
            ne: theme::RADIUS_SM,
            sw: 0,
            se: 0,
        },
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 10.0, photo_rect.bottom() + 8.0),
        title,
        theme::TEXT_PRIMARY,
    );
    response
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
    let mut cancel = false;
    if crate::modals::confirm_box(
        ui,
        theme::ACCENT_CRIMSON,
        "Chiudere GeoNexus 2026?",
        "Esci",
        sfx,
        &mut cancel,
    ) {
        app_exit.write(AppExit::Success);
    }
    if cancel {
        overlay.menu_confirm_quit = false;
    }
}

/// Data-driven starting difficulty label and colour for a nation in Nuova partita (#147).
pub(crate) fn nation_difficulty(
    economy: &crate::economy::NationEconomy,
    in_war: bool,
) -> (&'static str, egui::Color32) {
    let mut score: i32 = 0;
    if economy.gdp_b < 80.0 {
        score += 3;
    } else if economy.gdp_b < 400.0 {
        score += 2;
    } else if economy.gdp_b < 1_500.0 {
        score += 1;
    }
    if economy.debt_to_gdp_pct > 130.0 {
        score += 2;
    } else if economy.debt_to_gdp_pct > 90.0 {
        score += 1;
    }
    if economy.energy_reserve_ratio < 0.90 {
        score += 2;
    } else if economy.energy_reserve_ratio < 0.98 {
        score += 1;
    }
    if economy.spread_bps > 300.0 {
        score += 2;
    } else if economy.spread_bps > 150.0 {
        score += 1;
    }
    if in_war {
        score += 3;
    }
    if score >= 7 {
        ("Estrema", theme::TEXT_DANGER)
    } else if score >= 5 {
        ("Alta", theme::TEXT_WARN)
    } else if score >= 3 {
        ("Media", theme::ACCENT_BRASS)
    } else {
        ("Facile", theme::TEXT_OK)
    }
}

pub(crate) fn draw_start_dossier(
    ui: &mut egui::Ui,
    economy: &crate::economy::NationEconomy,
    role_government: bool,
    in_war: bool,
) {
    let (diff_label, diff_color) = nation_difficulty(economy, in_war);
    theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            crate::flags::draw_flag(ui, &economy.iso_num, 26.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    egui::RichText::new(&economy.name)
                        .size(18.0)
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(format!("{} · {}", economy.capital, economy.continent))
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(
                        diff_color.r(),
                        diff_color.g(),
                        diff_color.b(),
                        28,
                    ))
                    .stroke(egui::Stroke::new(1.0, diff_color))
                    .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!("Difficoltà: {diff_label}"))
                                .size(12.0)
                                .color(diff_color),
                        );
                    });
            });
        });
        ui.add_space(10.0);
        let debt_color = if economy.debt_to_gdp_pct > 120.0 {
            theme::TEXT_WARN
        } else {
            theme::TEXT_PRIMARY
        };
        let energy_color = if economy.energy_reserve_ratio < 0.96 {
            theme::TEXT_DANGER
        } else {
            theme::TEXT_PRIMARY
        };
        ui.columns(4, |columns| {
            let figures = [
                (
                    "PIL",
                    crate::economy::format_billions(economy.gdp_b),
                    theme::TEXT_PRIMARY,
                ),
                (
                    "Debito/PIL",
                    format!("{:.0}%", economy.debt_to_gdp_pct),
                    debt_color,
                ),
                (
                    "Energia",
                    format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                    energy_color,
                ),
                (
                    "Spread",
                    format!("{:.0} pb", economy.spread_bps),
                    theme::TEXT_PRIMARY,
                ),
            ];
            for (column, (label, value, color)) in columns.iter_mut().zip(figures) {
                theme::stat(column, label, &value, color, None);
            }
        });
        if let Some(head) = cabinet::head_of_government(&economy.politicians) {
            ui.add_space(12.0);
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
                    for (text, size, color) in [
                        (head.role_title.clone(), 12.0, theme::TEXT_MUTED),
                        (head.full_name(), 18.0, theme::TEXT_PRIMARY),
                        (
                            format!("{} · {} anni", head.ideology_label, head.age),
                            13.0,
                            theme::TEXT_SECONDARY,
                        ),
                    ] {
                        ui.add(
                            egui::Label::new(egui::RichText::new(text).size(size).color(color))
                                .truncate(),
                        );
                    }
                });
            });
        }
        let promises = crate::mandate::preview_opening_promises(economy, role_government);
        if !promises.is_empty() {
            ui.add_space(8.0);
            theme::section_title(
                ui,
                if role_government {
                    "Promesse di legislatura"
                } else {
                    "Obiettivi di opposizione"
                },
            );
            for promise in &promises {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("{}: {}", promise.title, promise.summary))
                            .size(13.0)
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
            crate::modals::modal_frame().show(
                ui,
                crate::skin::surface(egui::Margin::ZERO, |ui| {
                    ui.set_width(panel_w);
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 28,
                            bottom: 8,
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                let (crest, _) = ui.allocate_exact_size(
                                    egui::vec2(56.0, 56.0),
                                    egui::Sense::hover(),
                                );
                                crate::skin::image(
                                    ui.painter(),
                                    crate::skin::Skin::Crest,
                                    crest,
                                    egui::Rect::from_min_max(
                                        egui::Pos2::ZERO,
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    egui::Color32::WHITE,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(
                                        egui::RichText::new("GeoNexus 2026")
                                            .font(theme::font_carto_country(ui.ctx(), 38.0))
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Simulatore geopolitico, economico e parlamentare",
                                        )
                                        .size(14.0)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                            });
                        });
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
                            if CommandButton::new("Nuova partita", ButtonVariant::Primary)
                                .icon(Icon::Play)
                                .hint("Scegli nazione")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                menu.view = StartMenuView::NewGame;
                            }
                            let saves_hint = match saves_count {
                                0 => "Nessun salvataggio".to_string(),
                                1 => "1 salvataggio".to_string(),
                                count => format!("{count} salvataggi"),
                            };
                            if CommandButton::new("Carica partita", ButtonVariant::Secondary)
                                .icon(Icon::FolderOpen)
                                .hint(&saves_hint)
                                .show(ui)
                                .on_hover_text(&latest_hint)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_save_load();
                            }
                            if CommandButton::new("Impostazioni", ButtonVariant::Secondary)
                                .icon(Icon::Sliders)
                                .hint("Audio e grafica")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Audio);
                            }
                            if CommandButton::new("Comandi", ButtonVariant::Secondary)
                                .icon(Icon::Keyboard)
                                .hint("Tasti e mappa")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Controls);
                            }
                            if CommandButton::new("Crediti", ButtonVariant::Secondary)
                                .icon(Icon::FileText)
                                .hint("Autori e licenze")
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
                            } else if CommandButton::new("Esci dal gioco", ButtonVariant::Danger)
                                .icon(Icon::Power)
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = true;
                            }
                        });
                    // Footer
                    crate::modals::modal_footer(ui, panel_w, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Edizione Desktop v{} · Offline",
                                    env!("CARGO_PKG_VERSION")
                                ))
                                .size(12.0)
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
                }),
            );
        });
    area.response.rect
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_start_new_game(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    camera_focus: &mut CameraFocus,
    phase: &mut NextState<PlayPhase>,
    view: &mut NextState<MapView>,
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
    let player_iso = world.player.iso();
    let viewport = ctx.viewport_rect();
    let pad = 22.0;
    let two_col = viewport.width() >= 900.0;
    let panel_w = if two_col {
        (viewport.width() - pad * 2.0).clamp(760.0, 960.0)
    } else {
        (viewport.width() - pad * 2.0).clamp(360.0, 650.0)
    };
    let panel_h = (viewport.height() - pad * 2.0).max(360.0);
    let area = egui::Area::new(egui::Id::new("start-newgame-panel"))
        .order(egui::Order::Middle)
        .fixed_pos(egui::pos2(viewport.min.x + pad, viewport.min.y + pad))
        .show(ctx, |ui| {
            crate::modals::modal_frame().show(ui, crate::skin::surface(egui::Margin::ZERO, |ui| {
                    ui.set_width(panel_w);
                    ui.set_max_height(panel_h);
                    let footer_reserve = if overlay.menu_confirm_quit {
                        204.0
                    } else {
                        158.0
                    };
                    let body_h = (panel_h - footer_reserve).max(200.0);
                    let briefs = crate::economy::world_briefs();
                    let displayed = filter_menu_nations(&briefs, &menu.search);
                    let mut chosen_nation: Option<String> = None;
                    let picked = focus.selected.clone();
                    let picked_economy = picked.as_deref().and_then(|iso| {
                        economies
                            .iter()
                            .find(|(nation, _)| nation.iso_num == iso)
                            .map(|(_, economy)| economy.clone())
                            .or_else(|| crate::economy::opening_nation_for(player_iso, iso))
                    });
                    let picked_in_war = picked.as_deref().is_some_and(|iso| {
                        world
                            .wars
                            .fronts
                            .iter()
                            .any(|front| front.attacker == iso || front.defender == iso)
                    });

                    // Top header bar (non-scrolling)
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 20,
                            right: 20,
                            top: 14,
                            bottom: 8,
                        })
                        .show(ui, |ui| {
                            ui.set_width(panel_w - 40.0);
                            ui.horizontal(|ui| {
                                if theme::button_with_icon_colored(
                                    ui,
                                    "Menu",
                                    Icon::ArrowLeft,
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                    theme::TEXT_SECONDARY,
                                    theme::TEXT_SECONDARY,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.view = StartMenuView::Main;
                                }
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new("Nuova partita")
                                        .font(theme::font_title(ui.ctx(), 24.0))
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new("1 gennaio 2026")
                                                .size(12.0)
                                                .color(theme::TEXT_MUTED),
                                        );
                                    },
                                );
                            });
                            ui.label(
                                egui::RichText::new(
                                    "Scegli una nazione dalla lista o sulla mappa, poi ruolo, leader e scenario.",
                                )
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                            );
                        });

                    let body_avail_h = (body_h - 62.0).max(160.0);
                    if two_col {
                        // Two columns, exactly ONE vertical ScrollArea per column (no nested scroll, #147).
                        let left_w = ((panel_w - 48.0) * 0.39).clamp(270.0, 360.0);
                        let right_w = (panel_w - 48.0 - left_w - 16.0).max(320.0);
                        egui::Frame::new()
                            .inner_margin(egui::Margin {
                                left: 20,
                                right: 20,
                                top: 2,
                                bottom: 8,
                            })
                            .show(ui, |ui| {
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = 16.0;
                                    // Left column: Nation search + single scroll list
                                    ui.vertical(|ui| {
                                        ui.set_width(left_w);
                                        theme::section_title(
                                            ui,
                                            format!("Nazione ({})", displayed.len()),
                                        );
                                        theme::text_input(
                                            ui,
                                            "menu-search",
                                            &mut menu.search,
                                            "Cerca nazione, capitale o continente",
                                            0.0,
                                            34.0,
                                            Some(Icon::Search),
                                        );
                                        ui.add_space(6.0);
                                        let list_h = (body_avail_h - 62.0).max(120.0);
                                        egui::ScrollArea::vertical()
                                            .id_salt("menu_nations_col")
                                            .max_height(list_h)
                                            .auto_shrink([false, false])
                                            .show(ui, |ui| {
                                                ui.spacing_mut().item_spacing.y = 6.0;
                                                let grid_w = ui.available_width();
                                                let cols = if grid_w >= 310.0 { 2 } else { 1 };
                                                let col_w = ((grid_w
                                                    - 6.0 * (cols - 1) as f32)
                                                    / cols as f32)
                                                    .max(90.0);
                                                for row in displayed.chunks(cols) {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;
                                                        for brief in row {
                                                            let active =
                                                                focus.selected.as_deref()
                                                                    == Some(brief.iso_num.as_str());
                                                            if nation_pick_card(
                                                                ui, brief, active, col_w,
                                                            )
                                                            .clicked()
                                                            {
                                                                chosen_nation =
                                                                    Some(brief.iso_num.clone());
                                                            }
                                                        }
                                                    });
                                                }
                                            });
                                    });
                                    // Right column: Dossier + Role + Leader + Scenario (single scroll)
                                    ui.vertical(|ui| {
                                        ui.set_width(right_w);
                                        egui::ScrollArea::vertical()
                                            .id_salt("start-config-scroll")
                                            .max_height(body_avail_h)
                                            .auto_shrink([false, false])
                                            .show(ui, |ui| {
                                                let content_w = ui.available_width().max(220.0);
                                                ui.set_width(content_w);
                                                ui.spacing_mut().item_spacing.y = 10.0;
                                                match picked_economy.as_ref() {
                                                    Some(economy) => {
                                                        draw_start_dossier(
                                                            ui,
                                                            economy,
                                                            menu.role_government,
                                                            picked_in_war,
                                                        );
                                                    }
                                                    None => {
                                                        theme::section().show(ui, |ui| {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Nessuna nazione selezionata",
                                                                )
                                                                .size(13.0)
                                                                .color(theme::TEXT_MUTED),
                                                            );
                                                        });
                                                    }
                                                }
                                                // 2. Role
                                                theme::section_title(ui, "Ruolo");
                                                let role_w =
                                                    ((content_w - 10.0) * 0.5).max(140.0);
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 10.0;
                                                    if role_card(
                                                        ui,
                                                        role_w,
                                                        menu.role_government,
                                                        crate::artwork::ArtKey::RoleGovernment,
                                                        "Governo",
                                                        "Guidi subito l’esecutivo: bilancio, tasse, energia, leggi e guerra.",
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
                                                        "Opposizione",
                                                        "Costruisci consenso, gestisci la campagna e vinci le elezioni.",
                                                    )
                                                    .clicked()
                                                    {
                                                        sfx.play(SfxKind::UiClick);
                                                        menu.role_government = false;
                                                    }
                                                });
                                                ui.add_space(4.0);
                                                // 3. Custom leader & party
                                                theme::section_title(ui, "Leader e partito");
                                                theme::section().show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            egui::RichText::new(
                                                                "Crea il tuo leader",
                                                            )
                                                            .size(13.0)
                                                            .color(theme::TEXT_PRIMARY),
                                                        );
                                                        if theme::switch(
                                                            ui,
                                                            menu.custom_leader.enabled,
                                                        )
                                                        .clicked()
                                                        {
                                                            sfx.play(SfxKind::UiClick);
                                                            menu.custom_leader.enabled =
                                                                !menu.custom_leader.enabled;
                                                        }
                                                    });
                                                    if menu.custom_leader.enabled {
                                                        ui.add_space(8.0);
                                                        let assets =
                                                            &crate::portraits::PORTRAIT_ASSETS;
                                                        let p_idx =
                                                            menu.custom_leader.portrait_index
                                                                % assets.len();
                                                        let p_key = assets[p_idx].key;
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 12.0;
                                                            ui.vertical(|ui| {
                                                                if let Some(tex) =
                                                                    crate::portraits::texture_for_size(
                                                                        ui.ctx(),
                                                                        p_key,
                                                                        76.0,
                                                                    )
                                                                {
                                                                    let (prect, _) = ui
                                                                        .allocate_exact_size(
                                                                            egui::vec2(76.0, 76.0),
                                                                            egui::Sense::hover(),
                                                                        );
                                                                    let _ = ui.put(
                                                                        prect,
                                                                        egui::Image::new((
                                                                            tex.id(),
                                                                            egui::vec2(76.0, 76.0),
                                                                        ))
                                                                        .corner_radius(
                                                                            egui::CornerRadius::same(
                                                                                8,
                                                                            ),
                                                                        ),
                                                                    );
                                                                    ui.painter().rect_stroke(
                                                                        prect,
                                                                        egui::CornerRadius::same(8),
                                                                        egui::Stroke::new(
                                                                            1.0,
                                                                            theme::BORDER_MEDIUM,
                                                                        ),
                                                                        egui::StrokeKind::Inside,
                                                                    );
                                                                }
                                                                ui.horizontal(|ui| {
                                                                    ui.spacing_mut()
                                                                        .item_spacing
                                                                        .x = 4.0;
                                                                    if theme::icon_button(
                                                                        ui,
                                                                        Icon::ArrowLeft,
                                                                        ButtonVariant::Secondary,
                                                                        ButtonSize::Small,
                                                                        Some("Ritratto precedente"),
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        sfx.play(SfxKind::UiClick);
                                                                        menu.custom_leader
                                                                            .portrait_index =
                                                                            (p_idx + assets.len()
                                                                                - 1)
                                                                                % assets.len();
                                                                    }
                                                                    if theme::icon_button(
                                                                        ui,
                                                                        Icon::ArrowRight,
                                                                        ButtonVariant::Secondary,
                                                                        ButtonSize::Small,
                                                                        Some("Ritratto successivo"),
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        sfx.play(SfxKind::UiClick);
                                                                        menu.custom_leader
                                                                            .portrait_index =
                                                                            (p_idx + 1)
                                                                                % assets.len();
                                                                    }
                                                                });
                                                            });
                                                            ui.vertical(|ui| {
                                                                ui.spacing_mut().item_spacing.y =
                                                                    6.0;
                                                                ui.columns(2, |cols| {
                                                                    cols[0].label(
                                                                        egui::RichText::new("Nome")
                                                                            .size(12.0)
                                                                            .color(
                                                                                theme::TEXT_MUTED,
                                                                            ),
                                                                    );
                                                                    theme::text_input(
                                                                        &mut cols[0],
                                                                        "leader-first_name",
                                                                        &mut menu
                                                                            .custom_leader
                                                                            .first_name,
                                                                        "Nome",
                                                                        0.0,
                                                                        30.0,
                                                                        None,
                                                                    );
                                                                    cols[1].label(
                                                                        egui::RichText::new(
                                                                            "Cognome",
                                                                        )
                                                                        .size(12.0)
                                                                        .color(theme::TEXT_MUTED),
                                                                    );
                                                                    theme::text_input(
                                                                        &mut cols[1],
                                                                        "leader-last_name",
                                                                        &mut menu
                                                                            .custom_leader
                                                                            .last_name,
                                                                        "Cognome",
                                                                        0.0,
                                                                        30.0,
                                                                        None,
                                                                    );
                                                                });
                                                                ui.columns(3, |cols| {
                                                                    cols[0].label(
                                                                        egui::RichText::new(
                                                                            "Partito",
                                                                        )
                                                                        .size(12.0)
                                                                        .color(theme::TEXT_MUTED),
                                                                    );
                                                                    theme::text_input(
                                                                        &mut cols[0],
                                                                        "leader-party_name",
                                                                        &mut menu
                                                                            .custom_leader
                                                                            .party_name,
                                                                        "Partito",
                                                                        0.0,
                                                                        30.0,
                                                                        None,
                                                                    );
                                                                    cols[1].label(
                                                                        egui::RichText::new(
                                                                            "Sigla",
                                                                        )
                                                                        .size(12.0)
                                                                        .color(theme::TEXT_MUTED),
                                                                    );
                                                                    theme::text_input(
                                                                        &mut cols[1],
                                                                        "leader-party_short",
                                                                        &mut menu
                                                                            .custom_leader
                                                                            .party_short,
                                                                        "Es. AC26",
                                                                        0.0,
                                                                        30.0,
                                                                        None,
                                                                    );
                                                                    cols[2].label(
                                                                        egui::RichText::new(
                                                                            "Età leader",
                                                                        )
                                                                        .size(12.0)
                                                                        .color(theme::TEXT_MUTED),
                                                                    );
                                                                    cols[2].horizontal(|ui| {
                                                                        ui.spacing_mut()
                                                                            .item_spacing
                                                                            .x = 6.0;
                                                                        let avail =
                                                                            ui.available_width();
                                                                        ui.spacing_mut()
                                                                            .slider_width =
                                                                            (avail - 64.0)
                                                                                .max(70.0);
                                                                        ui.add(
                                                                            egui::Slider::new(
                                                                                &mut menu
                                                                                    .custom_leader
                                                                                    .age,
                                                                                32..=78,
                                                                            )
                                                                            .show_value(false),
                                                                        );
                                                                        ui.add(
                                                                            egui::DragValue::new(
                                                                                &mut menu
                                                                                    .custom_leader
                                                                                    .age,
                                                                            )
                                                                            .range(32..=78)
                                                                            .suffix(" anni"),
                                                                        );
                                                                    });
                                                                });
                                                            });
                                                        });
                                                        ui.add_space(6.0);
                                                        ui.label(
                                                            egui::RichText::new("Orientamento")
                                                                .size(12.0)
                                                                .color(theme::TEXT_MUTED),
                                                        );
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.spacing_mut().item_spacing =
                                                                egui::vec2(5.0, 5.0);
                                                            for (idx, &(label, _, _, _)) in
                                                                CUSTOM_IDEOLOGIES.iter().enumerate()
                                                            {
                                                                if theme::segmented_button(
                                                                    ui,
                                                                    label,
                                                                    menu.custom_leader
                                                                        .ideology_index
                                                                        == idx,
                                                                    true,
                                                                )
                                                                .clicked()
                                                                {
                                                                    sfx.play(SfxKind::UiClick);
                                                                    menu.custom_leader
                                                                        .ideology_index = idx;
                                                                }
                                                            }
                                                        });
                                                    }
                                                });
                                                ui.add_space(4.0);
                                                // 4. Scenario
                                                theme::section_title(ui, "Scenario");
                                                let sc_cols =
                                                    if content_w >= 480.0 { 3 } else { 2 };
                                                let sc_w = ((content_w - 8.0 * (sc_cols - 1) as f32)
                                                    / sc_cols as f32)
                                                    .max(120.0);
                                                for row in
                                                    crate::nexus::ScenarioId::ALL.chunks(sc_cols)
                                                {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 8.0;
                                                        for &sc in row {
                                                            if scenario_photo_card(
                                                                ui,
                                                                sc_w,
                                                                sc,
                                                                menu.scenario == sc,
                                                            )
                                                            .clicked()
                                                            {
                                                                sfx.play(SfxKind::UiClick);
                                                                menu.scenario = sc;
                                                            }
                                                        }
                                                    });
                                                }
                                                theme::section().show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.label(
                                                        egui::RichText::new(menu.scenario.title())
                                                            .font(theme::font_ui_regular(
                                                                ui.ctx(),
                                                                13.0,
                                                            ))
                                                            .color(theme::TEXT_PRIMARY),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(
                                                                menu.scenario.summary(),
                                                            )
                                                            .size(12.0)
                                                            .color(theme::TEXT_SECONDARY),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                            });
                                    });
                                });
                            });
                    } else {
                        // Narrow fallback: single scroll area, NO nested scroll area.
                        egui::ScrollArea::vertical()
                            .id_salt("start-newgame-scroll")
                            .max_height(body_avail_h)
                            .show(ui, |ui| {
                                egui::Frame::new()
                                    .inner_margin(egui::Margin {
                                        left: 20,
                                        right: 12,
                                        top: 4,
                                        bottom: 10,
                                    })
                                    .show(ui, |ui| {
                                        let content_w = ui.available_width().max(220.0);
                                        ui.set_width(content_w);
                                        ui.spacing_mut().item_spacing.y = 8.0;
                                        theme::section_title(ui, "Nazione");
                                        theme::text_input(
                                            ui,
                                            "menu-search",
                                            &mut menu.search,
                                            "Cerca nazione, capitale o continente",
                                            0.0,
                                            34.0,
                                            Some(Icon::Search),
                                        );
                                        let cols = if content_w >= 460.0 { 2 } else { 1 };
                                        let col_w = ((content_w - 6.0 * (cols - 1) as f32)
                                            / cols as f32)
                                            .max(90.0);
                                        for row in displayed.iter().take(12).collect::<Vec<_>>().chunks(cols) {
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
                                        if let Some(economy) = picked_economy.as_ref() {
                                            draw_start_dossier(
                                                ui,
                                                economy,
                                                menu.role_government,
                                                picked_in_war,
                                            );
                                        }
                                    });
                            });
                    }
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
                    // Pinned sticky footer with live selection summary right above Start (#147).
                    let mut start_clicked = false;
                    crate::modals::modal_footer(ui, panel_w, |ui| {
                            ui.spacing_mut().item_spacing.y = 7.0;
                            let summary_line = {
                                let nation_part = picked_economy
                                    .as_ref()
                                    .map(|e| {
                                        let (d, _) = nation_difficulty(e, picked_in_war);
                                        format!("{} ({d})", e.name)
                                    })
                                    .unwrap_or_else(|| "Nessuna nazione".into());
                                let role_part = if menu.role_government {
                                    "Governo"
                                } else {
                                    "Opposizione"
                                };
                                let leader_part = if menu.custom_leader.enabled {
                                    let fn_ = menu.custom_leader.first_name.trim();
                                    let ln_ = menu.custom_leader.last_name.trim();
                                    if !fn_.is_empty() || !ln_.is_empty() {
                                        format!("{fn_} {ln_}").trim().to_string()
                                    } else {
                                        "Leader personalizzato".into()
                                    }
                                } else {
                                    picked_economy
                                        .as_ref()
                                        .and_then(|e| cabinet::head_of_government(&e.politicians))
                                        .map(|h| h.full_name())
                                        .unwrap_or_else(|| "Leader di default".into())
                                };
                                format!(
                                    "{nation_part} · {role_part} · {leader_part} · {}",
                                    menu.scenario.title()
                                )
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(summary_line)
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .truncate(),
                            );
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
                                    "Inizia la partita",
                                    Icon::Play,
                                    ButtonVariant::Primary,
                                    ButtonSize::Medium,
                                    egui::vec2(start_w, 40.0),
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
                                    overlay.own_slots.clear();
                                    // Start with unobstructed 2.5D strategic map view.
                                    overlay.drawer_open = false;
                                    overlay.pause_last_running_speed = GameSpeed::X1;
                                    overlay.refresh_saves();
                                    focus.hovered = None;
                                    focus.hovered_province = None;
                                    // Start paused with a clear invite to begin (#136).
                                    time_speed.set_speed(GameSpeed::Paused);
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
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            }
                        });
            }));
        });
    area.response.rect
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    camera_focus: &mut CameraFocus,
    phase: &mut NextState<PlayPhase>,
    view: &mut NextState<MapView>,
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
