use super::*;

pub(crate) fn career_rank_title(rank: crate::campaign::CareerRank) -> &'static str {
    use crate::campaign::CareerRank;
    match rank {
        CareerRank::Activist => "Attivista",
        CareerRank::Deputy => "Deputato",
        CareerRank::PartyLeader => "Capo Partito",
        CareerRank::OppositionChief => "Capo Opposizione",
        CareerRank::HeadOfGovernment => "Capo del Governo",
        CareerRank::Statesman => "Statista",
    }
}

/// Clickable HUD nation chip: name + role (Governo / Carriera / Opposizione).
pub(crate) fn draw_hud_nation_chip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    campaign: &CampaignState,
) -> egui::Response {
    let (role, role_color) = if campaign.player_government {
        (
            "Governo".to_string(),
            parse_hex_color("#74a882", crate::theme::ACCENT_EMERALD),
        )
    } else if campaign.active {
        (
            format!("Carriera · {}", career_rank_title(campaign.rank)).to_uppercase(),
            parse_hex_color("#c9a359", crate::theme::ACCENT_AMBER),
        )
    } else {
        (
            "Opposizione".to_string(),
            parse_hex_color("#c9a359", crate::theme::ACCENT_AMBER),
        )
    };
    let title_color = crate::theme::TEXT_PRIMARY;
    let name = truncate_galley(ui, &economy.name, 13.5, title_color, 150.0);
    let role_galley = truncate_galley(ui, &role, 9.5, role_color, 150.0);
    let pad_x = 10.0;
    let pad_y = 4.0;
    let content_w = name.size().x.max(role_galley.size().x);
    let width = content_w + pad_x * 2.0;
    let height = name.size().y + 1.0 + role_galley.size().y + pad_y * 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered() || response.has_focus();
    let (fill, border) = if hovered {
        (crate::theme::BG_CARD_HOVER, crate::theme::BORDER_STRONG)
    } else {
        (crate::theme::BG_CARD, crate::theme::BORDER_SUBTLE)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(rect.left() + pad_x, rect.top() + pad_y),
        name.clone(),
        title_color,
    );
    painter.galley(
        egui::pos2(
            rect.left() + pad_x,
            rect.top() + pad_y + 1.0 + name.size().y,
        ),
        role_galley,
        role_color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Centra la mappa sulla tua nazione")
}

/// HUD KPI chip content (main value + optional coloured sub-value).
pub(crate) fn hud_kpi_content(
    kpi: HudKpi,
    economy: &NationEconomy,
) -> (String, Option<(String, egui::Color32)>) {
    match kpi {
        HudKpi::Gdp => {
            let growth = economy.gdp_growth_pct;
            let growth_text = format!("{}{:.1}%", if growth >= 0.0 { "+" } else { "" }, growth);
            let growth_color = if growth >= 0.0 {
                parse_hex_color("#74a882", crate::theme::ACCENT_EMERALD)
            } else {
                parse_hex_color("#c76868", crate::theme::ACCENT_CRIMSON)
            };
            (
                format_billions(economy.gdp_b),
                Some((growth_text, growth_color)),
            )
        }
        HudKpi::Treasury => (format_billions(economy.treasury_b), None),
        HudKpi::DebtSpread => {
            let spread_color = if economy.spread_bps > 200.0 {
                parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
            } else {
                parse_hex_color("#9bc0db", crate::theme::ACCENT_STEEL)
            };
            (
                format!("{:.0}%", economy.debt_to_gdp_pct),
                Some((format!("{:.0}", economy.spread_bps.round()), spread_color)),
            )
        }
        HudKpi::Energy => (
            format!("{:.0}%", (economy.energy_reserve_ratio * 100.0).round()),
            None,
        ),
        HudKpi::Approval => (format!("{:.0}%", economy.approval_pct.round()), None),
    }
}

pub(crate) fn hud_chip_palette(state: HudChipState) -> (egui::Color32, egui::Color32) {
    match state {
        HudChipState::Neutral => (crate::theme::HUD_CHIP_BG, crate::theme::BORDER_SUBTLE),
        HudChipState::Ok => (crate::theme::HUD_CHIP_BG, crate::theme::HUD_CHIP_OK_BORDER),
        HudChipState::Warn => (
            crate::theme::HUD_CHIP_WARN_BG,
            crate::theme::HUD_CHIP_WARN_BORDER,
        ),
        HudChipState::Danger => (
            crate::theme::HUD_CHIP_DANGER_BG,
            crate::theme::HUD_CHIP_DANGER_BORDER,
        ),
    }
}

/// Clickable HUD KPI chip (web `.hud-kpi-chip.clickable`), state ring + hover
/// highlight; the breakdown popover is drawn separately for the hovered chip.
pub(crate) fn draw_hud_kpi_chip(
    ui: &mut egui::Ui,
    kpi: HudKpi,
    economy: &NationEconomy,
    inspected: bool,
) -> egui::Response {
    let state = hud_chip_state(kpi, economy);
    let (main, extra) = hud_kpi_content(kpi, economy);
    let label_galley = ui.painter().layout_no_wrap(
        kpi.label().to_string(),
        egui::FontId::proportional(9.5),
        crate::theme::TEXT_MUTED,
    );
    let main_galley = ui.painter().layout_no_wrap(
        main,
        egui::FontId::proportional(13.5),
        crate::theme::TEXT_PRIMARY,
    );
    let extra_galley = extra.map(|(text, color)| {
        ui.painter()
            .layout_no_wrap(text, egui::FontId::proportional(10.5), color)
    });
    let value_w = main_galley.size().x
        + extra_galley
            .as_ref()
            .map_or(0.0, |galley| 4.0 + galley.size().x);
    let pad_x = 10.0;
    let pad_y = 4.0;
    let width = label_galley.size().x.max(value_w) + pad_x * 2.0;
    let width = width.max(82.0);
    let height = label_galley.size().y + 1.0 + main_galley.size().y + pad_y * 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let (mut fill, mut border) = hud_chip_palette(state);
    if response.hovered() || inspected {
        fill = crate::theme::BG_CARD_HOVER;
        border = crate::theme::BORDER_STRONG;
    }
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(rect.left() + pad_x, rect.top() + pad_y),
        label_galley.clone(),
        crate::theme::TEXT_MUTED,
    );
    let value_y = rect.top() + pad_y + label_galley.size().y + 1.0;
    painter.galley(
        egui::pos2(rect.left() + pad_x, value_y),
        main_galley.clone(),
        crate::theme::TEXT_PRIMARY,
    );
    if let Some(extra_galley) = extra_galley {
        let extra_y = value_y + (main_galley.size().y - extra_galley.size().y) * 0.5;
        painter.galley(
            egui::pos2(rect.left() + pad_x + main_galley.size().x + 4.0, extra_y),
            extra_galley,
            crate::theme::TEXT_SECONDARY,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// HUD date + hour box `.hud-date-box`: `01 Gen 2026 · 14:00`, amber paused state + IN PAUSA pill.
pub(crate) fn draw_hud_date_box(
    ui: &mut egui::Ui,
    day: u32,
    hour: u8,
    speed: GameSpeed,
) -> egui::Response {
    let paused = speed == GameSpeed::Paused;
    let clamped_hour = hour.min(23);
    let date_text = format_sim_date(day);
    let hour_text = format!("{clamped_hour:02}:00");
    let date_galley = ui.painter().layout_no_wrap(
        date_text,
        egui::FontId::proportional(12.5),
        crate::theme::TEXT_PRIMARY,
    );
    let hour_color = if paused {
        crate::theme::TEXT_SECONDARY
    } else {
        crate::theme::ACCENT_BRASS
    };
    let hour_galley =
        ui.painter()
            .layout_no_wrap(hour_text.clone(), egui::FontId::monospace(12.0), hour_color);
    let pill_galley = ui.painter().layout_no_wrap(
        "IN PAUSA".to_string(),
        egui::FontId::proportional(9.0),
        crate::theme::HUD_PAUSE_PILL_TEXT,
    );
    let pill_size = egui::vec2(pill_galley.size().x + 10.0, pill_galley.size().y + 2.0);
    let hour_gap = 7.0;
    let pill_gap = if paused { 7.0 } else { 0.0 };
    let content_w = date_galley.size().x
        + hour_gap
        + hour_galley.size().x
        + pill_gap
        + if paused { pill_size.x } else { 0.0 };
    let width = (content_w + 20.0).max(138.0);
    let height = date_galley
        .size()
        .y
        .max(hour_galley.size().y)
        .max(pill_size.y)
        + 10.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        if paused {
            crate::theme::HUD_PAUSED_BG
        } else {
            crate::theme::HUD_DATE_BOX_BG
        },
        egui::Stroke::new(
            1.0,
            if paused {
                crate::theme::HUD_PAUSED_BORDER
            } else {
                crate::theme::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );
    let start_x = rect.left() + (rect.width() - content_w) * 0.5;
    painter.galley(
        egui::pos2(start_x, rect.center().y - date_galley.size().y * 0.5),
        date_galley.clone(),
        crate::theme::TEXT_PRIMARY,
    );
    let hour_x = start_x + date_galley.size().x + hour_gap;
    painter.galley(
        egui::pos2(hour_x, rect.center().y - hour_galley.size().y * 0.5),
        hour_galley.clone(),
        hour_color,
    );
    if paused {
        // Pillola: dimensioni + padding orizzontale per hit area coerente.
        let pill_min_x = hour_x + hour_galley.size().x + pill_gap;
        // Assicuriamo che la pillola stia dentro il rect del contenuto.
        let pill_clamped_x = pill_min_x.max(rect.left()).min(rect.right() - pill_size.x);
        let pill_rect = egui::Rect::from_min_size(
            egui::pos2(pill_clamped_x, rect.center().y - pill_size.y * 0.5),
            pill_size,
        );
        painter.rect_filled(
            pill_rect,
            egui::CornerRadius::same(crate::theme::RADIUS_XS),
            crate::theme::HUD_PAUSE_PILL_BG,
        );
        painter.galley(
            pill_rect.center() - pill_galley.size() * 0.5,
            pill_galley,
            crate::theme::HUD_PAUSE_PILL_TEXT,
        );
        // Hit area: estendiamo la sensitivity della risposta della pillola
        // per coprire l'intera larghezza visiva (eventuale spillover DPI/font).
        let _pill_resp = ui.interact(
            egui::Rect::from_min_size(
                egui::pos2(pill_min_x, rect.top() - 4.0),
                egui::vec2(pill_size.x + 8.0, rect.height() + 8.0),
            ),
            egui::Id::new("hud_pause_pill"),
            egui::Sense::click(),
        );
    }
    response.on_hover_text(if paused {
        format!("Simulazione in pausa alle {hour_text} — premi Play o Spazio per riprendere")
    } else {
        format!(
            "Velocità {} attiva · ore {hour_text} (24 ore = 1 giorno)",
            speed.label()
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpeedButtonStyle {
    Idle,
    Active,
    PausedMain,
    SelectedPaused,
}

/// `.speed-btn` HUD speed/pause button with the web active / selected-paused /
/// paused styles driven by theme tokens.
pub(crate) fn speed_button(
    ui: &mut egui::Ui,
    label: Option<&str>,
    glyph: Option<Icon>,
    style: SpeedButtonStyle,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
    let hovered = response.hovered() || response.has_focus();
    let pressed = response.is_pointer_button_down_on();
    let (fill, content_color, border) = match style {
        SpeedButtonStyle::PausedMain => (
            crate::theme::SPEED_PAUSED_BG,
            crate::theme::SPEED_PAUSED_TEXT,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::Active => (
            crate::theme::SPEED_ACTIVE_BG,
            crate::theme::SPEED_ACTIVE_TEXT,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::SelectedPaused => (
            crate::theme::SPEED_SELECTED_PAUSED_BG,
            crate::theme::SPEED_SELECTED_PAUSED_TEXT,
            crate::theme::SPEED_SELECTED_PAUSED_BORDER,
        ),
        SpeedButtonStyle::Idle if hovered => (
            crate::theme::SPEED_HOVER_BG,
            crate::theme::TEXT_PRIMARY,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::Idle => (
            egui::Color32::TRANSPARENT,
            crate::theme::TEXT_SECONDARY,
            egui::Color32::TRANSPARENT,
        ),
    };
    let painter = ui.painter();
    if border != egui::Color32::TRANSPARENT {
        painter.rect(
            rect,
            egui::CornerRadius::same(4),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
    } else if fill != egui::Color32::TRANSPARENT {
        painter.rect_filled(rect, egui::CornerRadius::same(4), fill);
    }
    // Pressed (#52): darken the surface while the pointer is down; the 1px
    // content shift of `theme::paint_button` is not applied to these compact
    // icon buttons. Focus: brass outline inside the rect.
    if pressed {
        painter.rect_filled(
            rect,
            egui::CornerRadius::same(4),
            crate::theme::BUTTON_BG_PRESSED,
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            egui::CornerRadius::same(4),
            egui::Stroke::new(1.0, crate::theme::SELECTED_BORDER),
            egui::StrokeKind::Inside,
        );
    }
    if let Some(glyph) = glyph {
        let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0));
        crate::icons::paint(painter, glyph, icon_rect, content_color);
    }
    if let Some(text) = label {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(11.0),
            content_color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Web `.speed-controls` / `.speed-btn` HUD cluster: pause/play icon button,
/// 1x/2x/4x/8x labels, green active speed and amber paused preselection.
pub(crate) fn draw_speed_controls(
    ui: &mut egui::Ui,
    time_speed: &mut ClockSpeed,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let paused = time_speed.speed == GameSpeed::Paused;
    let border = if paused {
        crate::theme::SPEED_CONTROLS_PAUSED_BORDER
    } else {
        crate::theme::BORDER_SUBTLE
    };
    egui::Frame::new()
        .fill(crate::theme::SPEED_BG)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            // The HUD right slot is laid out right-to-left: children added
            // first end up on the right, so add 8x..1x then the pause button
            // to display pause, 1x, 2x, 4x, 8x left-to-right.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 0.0);
                for candidate in GameSpeed::ALL
                    .into_iter()
                    .filter(|candidate| *candidate != GameSpeed::Paused)
                    .rev()
                {
                    let label = candidate.label();
                    let preselected = paused && overlay.pause_last_running_speed == candidate;
                    let active = !paused && time_speed.speed == candidate;
                    let style = if preselected {
                        SpeedButtonStyle::SelectedPaused
                    } else if active {
                        SpeedButtonStyle::Active
                    } else {
                        SpeedButtonStyle::Idle
                    };
                    let tooltip = if paused {
                        format!(
                            "Preseleziona velocità {label} (resta in pausa finché non premi Play o Spazio)"
                        )
                    } else {
                        format!("Velocità {label}")
                    };
                    if speed_button(ui, Some(label), None, style, &tooltip).clicked() {
                        overlay.select_speed(time_speed, candidate, sfx);
                    }
                }
                let pause_style = if paused {
                    SpeedButtonStyle::PausedMain
                } else {
                    SpeedButtonStyle::Idle
                };
                let pause_clicked = speed_button(
                    ui,
                    None,
                    Some(if paused { Icon::Play } else { Icon::Pause }),
                    pause_style,
                    if paused {
                        "Riprendi simulazione"
                    } else {
                        "Metti in pausa"
                    },
                )
                .clicked();
                if pause_clicked {
                    overlay.toggle_pause(time_speed, sfx);
                }
            });
        });
}

pub(crate) fn kpi_tone_color(tone: KpiTone) -> egui::Color32 {
    match tone {
        KpiTone::Positive => crate::theme::TEXT_OK,
        KpiTone::Negative => crate::theme::TEXT_DANGER,
        KpiTone::Neutral => crate::theme::TEXT_WARN,
    }
}

/// Hover/focus breakdown popover (web `.hud-kpi-popover`): dark surface, brass
/// border, title/summary header, subtitle, factor rows with tone deltas, foot.
pub(crate) fn draw_hud_kpi_popover(
    ctx: &egui::Context,
    anchor: egui::Rect,
    breakdown: &KpiBreakdown,
    screen: egui::Rect,
) -> egui::Rect {
    const WIDTH: f32 = 268.0;
    let x = (anchor.center().x - WIDTH * 0.5).clamp(
        screen.left() + 8.0,
        (screen.right() - 8.0 - WIDTH).max(screen.left() + 8.0),
    );
    let y = anchor.bottom() + 7.0;
    let title_color = parse_hex_color("#e5cf99", crate::theme::ACCENT_BRASS);
    let subtitle_color = parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED);
    let label_color = parse_hex_color("#cfd7df", crate::theme::TEXT_PRIMARY);
    let foot_color = parse_hex_color("#7d8a96", crate::theme::TEXT_MUTED);
    let response = egui::Area::new(egui::Id::new("hud-kpi-popover"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(egui::pos2(x, y))
        .default_width(WIDTH)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::BG_POPOVER)
                .stroke(egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 122),
                ))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .shadow(egui::Shadow {
                    offset: [0, 14],
                    blur: 34,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(3, 6, 10, 184),
                })
                .show(ui, |ui| {
                    let inner_w = WIDTH - 24.0;
                    ui.set_width(inner_w);
                    let summary_galley = ui.painter().layout_no_wrap(
                        breakdown.summary_value.clone(),
                        egui::FontId::proportional(12.5),
                        crate::theme::TEXT_PRIMARY,
                    );
                    let title_max = (inner_w - summary_galley.size().x - 8.0).max(40.0);
                    let title_galley = truncate_galley(
                        ui,
                        &breakdown.title.to_uppercase(),
                        11.0,
                        title_color,
                        title_max,
                    );
                    let head_h = title_galley.size().y.max(summary_galley.size().y);
                    let (head_rect, head_resp) =
                        ui.allocate_exact_size(egui::vec2(inner_w, head_h), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.galley(
                        egui::pos2(head_rect.left(), head_rect.top()),
                        title_galley,
                        title_color,
                    );
                    painter.galley(
                        egui::pos2(
                            head_rect.right() - summary_galley.size().x,
                            head_rect.top() + (head_h - summary_galley.size().y) * 0.5,
                        ),
                        summary_galley,
                        crate::theme::TEXT_PRIMARY,
                    );
                    head_resp.on_hover_text(format!(
                        "{} — {}",
                        breakdown.title, breakdown.summary_value
                    ));
                    if !breakdown.subtitle.is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&breakdown.subtitle)
                                    .size(10.5)
                                    .color(subtitle_color),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(4.0);
                    let (sep_rect, _) =
                        ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        sep_rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                    );
                    ui.add_space(5.0);
                    for (index, factor) in breakdown.factors.iter().enumerate() {
                        let row_w = ui.available_width();
                        let delta_galley = ui.painter().layout_no_wrap(
                            factor.formatted.clone(),
                            egui::FontId::proportional(11.0),
                            kpi_tone_color(factor.tone),
                        );
                        let label_max = (row_w - delta_galley.size().x - 8.0).max(60.0);
                        let label_galley = ui.painter().layout(
                            factor.label.clone(),
                            egui::FontId::proportional(11.0),
                            label_color,
                            label_max,
                        );
                        let row_h = label_galley.size().y.max(delta_galley.size().y);
                        let (row_rect, _) =
                            ui.allocate_exact_size(egui::vec2(row_w, row_h), egui::Sense::hover());
                        let painter = ui.painter();
                        painter.galley(
                            egui::pos2(row_rect.left(), row_rect.top()),
                            label_galley,
                            label_color,
                        );
                        painter.galley(
                            egui::pos2(
                                row_rect.right() - delta_galley.size().x,
                                row_rect.top() + (row_h - delta_galley.size().y) * 0.5,
                            ),
                            delta_galley,
                            kpi_tone_color(factor.tone),
                        );
                        if index + 1 < breakdown.factors.len() {
                            ui.add_space(4.0);
                        }
                    }
                    ui.add_space(5.0);
                    let (sep2_rect, _) =
                        ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        sep2_rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 31),
                    );
                    ui.add_space(4.0);
                    let foot_galley = ui.painter().layout_no_wrap(
                        "Clicca per aprire la scheda".to_string(),
                        egui::FontId::proportional(9.5),
                        foot_color,
                    );
                    let (foot_rect, _) = ui.allocate_exact_size(
                        egui::vec2(inner_w, foot_galley.size().y),
                        egui::Sense::hover(),
                    );
                    ui.painter().galley(
                        egui::pos2(foot_rect.right() - foot_galley.size().x, foot_rect.top()),
                        foot_galley,
                        foot_color,
                    );
                });
        });
    response.response.rect
}
