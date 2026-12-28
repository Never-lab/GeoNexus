use super::*;

pub(crate) fn format_with_dots(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub(crate) fn draw_services_kpi(ui: &mut egui::Ui, economy: &NationEconomy) {
    let metrics = [
        ("Sanità", economy.healthcare_quality),
        ("Istruzione", economy.education_quality),
        ("Infrastr.", economy.infrastructure_quality),
        ("Difesa", economy.military_strength),
    ];
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.columns(4, |columns| {
                for (index, (label, value)) in metrics.iter().enumerate() {
                    let column = &mut columns[index];
                    column.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(*label)
                                .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!("{value:.0}"))
                                .font(crate::theme::font_ui_bold(ui.ctx(), 19.0))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        let width = (ui.available_width() - 4.0).max(1.0);
                        let (bar_rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, 4.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            bar_rect,
                            egui::CornerRadius::same(2),
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 46),
                        );
                        let fraction = (value / 100.0).clamp(0.0, 1.0) as f32;
                        let mut fill = bar_rect;
                        fill.set_width(bar_rect.width() * fraction);
                        let color = if *value > 65.0 {
                            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD)
                        } else if *value > 40.0 {
                            parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER)
                        } else {
                            parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON)
                        };
                        ui.painter()
                            .rect_filled(fill, egui::CornerRadius::same(2), color);
                    });
                }
            });
        });
}

pub(crate) fn draw_butterfly(ui: &mut egui::Ui, economy: &NationEconomy) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Effetto Farfalla — Perché sta cambiando?")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(egui::Color32::from_rgb(228, 224, 212)),
            );
            ui.add_space(5.0);
            if economy.causal_log.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Avvia la simulazione per osservare in tempo reale i legami causa-effetto tra energia, industria, fisco e consenso.",
                    )
                    .size(13.5)
                    .color(egui::Color32::from_rgb(138, 150, 162)),
                );
                return;
            }
            for item in &economy.causal_log {
                let (icon_color, border_color) = match item.impact {
                    crate::economy::CausalImpact::Positive => (
                        parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
                        egui::Color32::from_rgba_unmultiplied(110, 168, 125, 87),
                    ),
                    crate::economy::CausalImpact::Negative => (
                        parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
                        egui::Color32::from_rgba_unmultiplied(194, 93, 93, 97),
                    ),
                    crate::economy::CausalImpact::Neutral => (
                        parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 51),
                    ),
                };
                let response = egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 23, 173))
                    .stroke(egui::Stroke::new(1.0, border_color))
                    .corner_radius(egui::CornerRadius::same(5))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui.allocate_exact_size(
                                egui::vec2(13.0, 13.0),
                                egui::Sense::hover(),
                            );
                            let center = icon_rect.center();
                            match item.impact {
                                crate::economy::CausalImpact::Negative => {
                                    ui.painter().add(egui::Shape::convex_polygon(
                                        vec![
                                            egui::pos2(center.x, center.y - 5.5),
                                            egui::pos2(center.x + 5.5, center.y + 5.0),
                                            egui::pos2(center.x - 5.5, center.y + 5.0),
                                        ],
                                        icon_color,
                                        egui::Stroke::NONE,
                                    ));
                                }
                                _ => {
                                    ui.painter().circle_filled(center, 4.0, icon_color);
                                }
                            }
                            ui.label(
                                egui::RichText::new(&item.headline)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                        ui.label(
                            egui::RichText::new(&item.detail)
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                let rect = response.response.rect;
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(
                        rect.left_top(),
                        egui::pos2(rect.left() + 3.0, rect.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    icon_color,
                );
                ui.add_space(4.0);
            }
        });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_sparkline_card(
    ui: &mut egui::Ui,
    title: &str,
    values: &[f64],
    labels: &[String],
    color: egui::Color32,
    unit: &str,
    is_gdp: bool,
) {
    let safe_values: Vec<f64> = if values.len() >= 2 {
        values.to_vec()
    } else if values.len() == 1 {
        vec![values[0], values[0]]
    } else {
        vec![0.0, 0.0]
    };
    let min = safe_values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = safe_values
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);
    let span = if (max - min).abs() < 1e-12 {
        1.0
    } else {
        max - min
    };
    let w = 260.0f32;
    let h = 84.0f32;
    let pad_x = 6.0f32;
    let pad_y = 10.0f32;
    let latest = *safe_values.last().unwrap();
    let prev = safe_values
        .get(safe_values.len().saturating_sub(2))
        .copied()
        .unwrap_or(latest);
    let delta = latest - prev;
    let fmt = |value: f64| {
        if is_gdp {
            crate::economy::format_billions(value)
        } else {
            format!("{value:.1}{unit}")
        }
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            let avail = ui.available_width();
            let delta_text = format!("{}{delta:.1}{unit}", if delta >= 0.0 { "+" } else { "" });
            let delta_color = if delta >= 0.0 {
                parse_hex_color("#10b981", crate::theme::ACCENT_EMERALD)
            } else {
                parse_hex_color("#f43f5e", crate::theme::ACCENT_CRIMSON)
            };
            let value_galley = ui.painter().layout_no_wrap(
                fmt(latest),
                crate::theme::font_ui_regular(ui.ctx(), 14.0),
                crate::theme::TEXT_PRIMARY,
            );
            let delta_galley = ui.painter().layout_no_wrap(
                delta_text,
                crate::theme::font_ui_regular(ui.ctx(), 11.0),
                delta_color,
            );
            let right_w = value_galley.size().x + 6.0 + delta_galley.size().x;
            let title_galley = truncate_galley(
                ui,
                &title.to_uppercase(),
                11.0,
                crate::theme::TEXT_SECONDARY,
                (avail - right_w - 8.0).max(40.0),
            );
            let head_h = title_galley.size().y.max(value_galley.size().y);
            let (head_rect, head_response) =
                ui.allocate_exact_size(egui::vec2(avail, head_h), egui::Sense::hover());
            let painter = ui.painter();
            painter.galley(
                egui::pos2(
                    head_rect.left(),
                    head_rect.top() + (head_h - title_galley.size().y) * 0.5,
                ),
                title_galley,
                crate::theme::TEXT_SECONDARY,
            );
            let value_x = head_rect.right() - right_w;
            painter.galley(
                egui::pos2(
                    value_x,
                    head_rect.top() + (head_h - value_galley.size().y) * 0.5,
                ),
                value_galley,
                crate::theme::TEXT_PRIMARY,
            );
            painter.galley(
                egui::pos2(
                    head_rect.right() - delta_galley.size().x,
                    head_rect.top() + (head_h - delta_galley.size().y) * 0.5,
                ),
                delta_galley,
                delta_color,
            );
            head_response.on_hover_text(title);
            let plot_width = ui.available_width().max(60.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(plot_width, h), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let map_point = |index: usize, value: f64| -> egui::Pos2 {
                let x = pad_x
                    + (index as f32 / (safe_values.len().saturating_sub(1).max(1)) as f32)
                        * (w - pad_x * 2.0);
                let y = h - pad_y - (((value - min) / span) as f32) * (h - pad_y * 2.0);
                egui::pos2(
                    rect.left() + x / w * rect.width(),
                    rect.top() + y / h * rect.height(),
                )
            };
            let points: Vec<egui::Pos2> = safe_values
                .iter()
                .enumerate()
                .map(|(index, value)| map_point(index, *value))
                .collect();
            // Dashed center line.
            let center_y = rect.top() + (h / 2.0) / h * rect.height();
            let start_x = rect.left() + pad_x / w * rect.width();
            let end_x = rect.left() + (w - pad_x) / w * rect.width();
            let mut x = start_x;
            while x < end_x {
                let x2 = (x + rect.width() * (3.0 / w)).min(end_x);
                painter.line_segment(
                    [egui::pos2(x, center_y), egui::pos2(x2, center_y)],
                    egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(148, 163, 184, 31),
                    ),
                );
                x += rect.width() * (7.0 / w);
            }
            // Area fill as triangles between consecutive points and baseline
            // (web SparklineChart polygon fill; never a non-convex polygon).
            let bottom = rect.top() + (h - 2.0) / h * rect.height();
            let fill = egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 42);
            let mut mesh = egui::Mesh::default();
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let ba = egui::pos2(a.x, bottom);
                let bb = egui::pos2(b.x, bottom);
                let index = mesh.vertices.len() as u32;
                mesh.colored_vertex(a, fill);
                mesh.colored_vertex(b, fill);
                mesh.colored_vertex(bb, fill);
                mesh.colored_vertex(ba, fill);
                mesh.add_triangle(index, index + 1, index + 2);
                mesh.add_triangle(index, index + 2, index + 3);
            }
            if !mesh.is_empty() {
                painter.add(egui::Shape::mesh(mesh));
            }
            painter.add(egui::Shape::line(
                points.clone(),
                egui::Stroke::new(2.1, color),
            ));
            if let Some(last) = points.last() {
                painter.circle_filled(*last, 3.4, color);
                painter.circle_stroke(
                    *last,
                    3.4,
                    egui::Stroke::new(1.5, egui::Color32::from_rgb(5, 9, 20)),
                );
            }
            if labels.len() >= 2 {
                let label_w = ui.available_width();
                let (label_rect, _) =
                    ui.allocate_exact_size(egui::vec2(label_w, 13.0), egui::Sense::hover());
                let painter = ui.painter();
                let font = crate::theme::font_ui_regular(ui.ctx(), 10.0);
                let left = painter.layout_no_wrap(
                    labels[0].clone(),
                    font.clone(),
                    crate::theme::TEXT_MUTED,
                );
                let right = painter.layout_no_wrap(
                    labels[labels.len() - 1].clone(),
                    font.clone(),
                    crate::theme::TEXT_MUTED,
                );
                let mid_label = &labels[labels.len() / 2];
                let mid = painter.layout_no_wrap(mid_label.clone(), font, crate::theme::TEXT_MUTED);
                painter.galley(
                    egui::pos2(label_rect.left(), label_rect.top()),
                    left,
                    crate::theme::TEXT_MUTED,
                );
                painter.galley(
                    egui::pos2(label_rect.center().x - mid.size().x * 0.5, label_rect.top()),
                    mid,
                    crate::theme::TEXT_MUTED,
                );
                painter.galley(
                    egui::pos2(label_rect.right() - right.size().x, label_rect.top()),
                    right,
                    crate::theme::TEXT_MUTED,
                );
            }
        });
}

pub(crate) fn draw_history_sparklines(ui: &mut egui::Ui, economy: &NationEconomy) {
    let history = &economy.history;
    let labels: Vec<String> = history.iter().map(|point| point.label.clone()).collect();
    let gdp: Vec<f64> = history.iter().map(|point| point.gdp_b).collect();
    let approval: Vec<f64> = history.iter().map(|point| point.approval_pct).collect();
    let energy: Vec<f64> = history.iter().map(|point| point.energy_ratio_pct).collect();
    let inflation: Vec<f64> = history.iter().map(|point| point.inflation_pct).collect();
    let cards: [(&str, &[f64], egui::Color32, &str, bool); 4] = [
        (
            "PIL ($ Mld)",
            &gdp,
            parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
            "",
            true,
        ),
        (
            "Consenso (%)",
            &approval,
            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            "%",
            false,
        ),
        (
            "Copertura Energia (%)",
            &energy,
            parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            "%",
            false,
        ),
        (
            "Inflazione (%)",
            &inflation,
            parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
            "%",
            false,
        ),
    ];
    if ui.available_width() > 560.0 {
        for chunk in cards.chunks(2) {
            ui.columns(2, |columns| {
                for (index, (title, values, color, unit, is_gdp)) in chunk.iter().enumerate() {
                    draw_sparkline_card(
                        &mut columns[index],
                        title,
                        values,
                        &labels,
                        *color,
                        unit,
                        *is_gdp,
                    );
                }
            });
            ui.add_space(6.0);
        }
    } else {
        for (title, values, color, unit, is_gdp) in cards {
            draw_sparkline_card(ui, title, values, &labels, color, unit, is_gdp);
            ui.add_space(6.0);
        }
    }
}

pub(crate) fn draw_state_header_kpi(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    diplomacy: &DiplomacyState,
    government: bool,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 82),
        ))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&economy.name)
                                .size(18.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        let (bg, border, text) = if government {
                            (
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 41),
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 102),
                                parse_hex_color("#98c4a3", crate::theme::ACCENT_EMERALD),
                            )
                        } else {
                            (
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 46),
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 115),
                                parse_hex_color("#dec084", crate::theme::ACCENT_AMBER),
                            )
                        };
                        egui::Frame::new()
                            .fill(bg)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(if government {
                                        "Al Governo"
                                    } else {
                                        "All’Opposizione"
                                    })
                                    .size(10.0)
                                    .strong()
                                    .color(text),
                                );
                            });
                    });
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {} · Popolazione: {:.1}M",
                            economy.capital, economy.continent, economy.population_m
                        ))
                        .size(11.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("PIL pro capite")
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        let per_capita =
                            (economy.gdp_b * 1000.0 / economy.population_m.max(0.1)).round() as i64;
                        ui.label(
                            egui::RichText::new(format!("${}", format_with_dots(per_capita)))
                                .size(16.0)
                                .strong()
                                .color(egui::Color32::from_rgb(212, 189, 133)),
                        );
                    });
                });
            });
            if !economy.alliances.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for alliance in &economy.alliances {
                        ui.label(
                            egui::RichText::new(alliance)
                                .size(10.0)
                                .strong()
                                .color(egui::Color32::from_rgb(176, 198, 216)),
                        );
                    }
                    if diplomacy.eu_federated && economy.has_alliance("UE") {
                        ui.label(
                            egui::RichText::new("★ FEDERAZIONE EUROPEA")
                                .size(10.0)
                                .strong()
                                .color(egui::Color32::from_rgb(229, 207, 153)),
                        );
                    }
                });
            }
        });
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CausalChainNode {
    pub(crate) label: &'static str,
    pub(crate) value: String,
    pub(crate) level: CausalLevel,
    pub(crate) tab: UiTab,
    pub(crate) hint: String,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CausalInputs {
    pub(crate) energy_ratio: f64,
    pub(crate) oil_shortage_pct: f64,
    pub(crate) electricity_price_idx: f64,
    pub(crate) inflation_pct: f64,
    pub(crate) approval_pct: f64,
    pub(crate) unrest_pct: f64,
    pub(crate) active_strikes: usize,
    pub(crate) energy_supply_gw: f64,
    pub(crate) energy_demand_gw: f64,
    pub(crate) vat_tax: f64,
}

pub(crate) fn causal_inputs(economy: &NationEconomy) -> CausalInputs {
    CausalInputs {
        energy_ratio: economy.energy_reserve_ratio,
        oil_shortage_pct: economy.oil_shortage_pct(),
        electricity_price_idx: economy.electricity_price_idx,
        inflation_pct: economy.inflation_pct,
        approval_pct: economy.approval_pct,
        unrest_pct: economy.unrest_pct,
        active_strikes: economy.active_strikes().len(),
        energy_supply_gw: economy.energy_supply_gw(),
        energy_demand_gw: economy.energy_demand_gw(),
        vat_tax: economy.vat_tax(),
    }
}

/// Web `OverviewPanel.tsx:102-189` causal chain nodes (pure thresholds).
pub(crate) fn causal_chain_nodes(input: &CausalInputs) -> Vec<CausalChainNode> {
    let energy_pct = (input.energy_ratio * 100.0).round() as i64;
    let grid_level = if input.energy_ratio < 0.96 || input.oil_shortage_pct > 12.0 {
        CausalLevel::Critical
    } else if input.energy_ratio < 1.02 || input.oil_shortage_pct > 3.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };
    let grid_hint = format!(
        "Fornitura {:.1} / {:.1} GW{}",
        input.energy_supply_gw,
        input.energy_demand_gw,
        if input.oil_shortage_pct > 0.0 {
            format!(" · Carenza gas {}%", input.oil_shortage_pct.round() as i64)
        } else {
            String::new()
        }
    );

    let bill_idx = input.electricity_price_idx.round() as i64;
    let bill_level = if bill_idx >= 128 {
        CausalLevel::Critical
    } else if bill_idx >= 110 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let inflation_level = if input.inflation_pct >= 5.0 {
        CausalLevel::Critical
    } else if input.inflation_pct >= 3.2 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let family_level = if input.approval_pct < 42.0 {
        CausalLevel::Critical
    } else if input.approval_pct < 50.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let strike_level = if input.active_strikes > 0 || input.unrest_pct >= 50.0 {
        CausalLevel::Critical
    } else if input.unrest_pct >= 34.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };
    let strike_value = if input.active_strikes > 0 {
        format!(
            "{} attiv{}",
            input.active_strikes,
            if input.active_strikes == 1 { "o" } else { "i" }
        )
    } else {
        format!("{}%", input.unrest_pct.round() as i64)
    };

    vec![
        CausalChainNode {
            label: "Gas & Rete",
            value: format!("{energy_pct}%"),
            level: grid_level,
            tab: UiTab::Energy,
            hint: grid_hint,
        },
        CausalChainNode {
            label: "Bollette",
            value: format!("idx {bill_idx}"),
            level: bill_level,
            tab: UiTab::Energy,
            hint: format!("Indice prezzo elettricità {bill_idx} (base 100)"),
        },
        CausalChainNode {
            label: "Inflazione",
            value: format!("{:.1}%", input.inflation_pct),
            level: inflation_level,
            tab: UiTab::Economy,
            hint: format!(
                "Carovita annuo {:.1}% · IVA {:.0}%",
                input.inflation_pct, input.vat_tax
            ),
        },
        CausalChainNode {
            label: "Famiglie",
            value: format!("{}%", input.approval_pct.round() as i64),
            level: family_level,
            tab: UiTab::Politics,
            hint: format!("Consenso medio {:.1}%", input.approval_pct),
        },
        CausalChainNode {
            label: "Scioperi",
            value: strike_value,
            level: strike_level,
            tab: UiTab::Politics,
            hint: format!(
                "Tensioni sociali {}% · {} scioperi attivi",
                input.unrest_pct.round() as i64,
                input.active_strikes
            ),
        },
    ]
}

pub(crate) fn causal_bottlenecks(nodes: &[CausalChainNode]) -> Vec<&CausalChainNode> {
    nodes
        .iter()
        .filter(|node| node.level != CausalLevel::Ok)
        .collect()
}

pub(crate) fn causal_footer_text(nodes: &[CausalChainNode]) -> String {
    let active = causal_bottlenecks(nodes);
    if active.is_empty() {
        "Filiera nazionale in equilibrio: nessun collo di bottiglia critico rilevato.".to_string()
    } else {
        let parts: Vec<String> = active
            .iter()
            .map(|node| format!("{} ({})", node.label, node.value))
            .collect();
        format!("Pressione attiva su: {}", parts.join(" · "))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OverviewKpiCard {
    pub(crate) label: &'static str,
    pub(crate) value: String,
    pub(crate) color: egui::Color32,
    pub(crate) tab: UiTab,
    pub(crate) title: String,
}

pub(crate) fn overview_good_color() -> egui::Color32 {
    parse_hex_color("#98c4a3", crate::theme::TEXT_OK)
}

pub(crate) fn overview_warn_color() -> egui::Color32 {
    parse_hex_color("#dec084", crate::theme::TEXT_WARN)
}

pub(crate) fn overview_bad_color() -> egui::Color32 {
    parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
}

/// Web `OverviewPanel.tsx:286-374` macro strip: inflation, unemployment,
/// stability and monthly balance cards with click navigation.
pub(crate) fn overview_kpi_cards(economy: &NationEconomy) -> Vec<OverviewKpiCard> {
    let inflation_color = if economy.inflation_pct >= 5.0 {
        overview_bad_color()
    } else if economy.inflation_pct >= 3.2 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let unemployment_color = if economy.unemployment_pct >= 10.0 {
        overview_bad_color()
    } else if economy.unemployment_pct >= 7.5 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let stability_color = if economy.stability_pct < 45.0 {
        overview_bad_color()
    } else if economy.stability_pct < 65.0 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let balance_color = if economy.monthly_balance_b >= 0.0 {
        overview_good_color()
    } else if economy.monthly_balance_b < -5.0 {
        overview_bad_color()
    } else {
        overview_warn_color()
    };
    vec![
        OverviewKpiCard {
            label: "Inflazione",
            value: format!("{:.1}%", economy.inflation_pct),
            color: inflation_color,
            tab: UiTab::Economy,
            title: "Apri Economia — tasse, IVA e prezzi".into(),
        },
        OverviewKpiCard {
            label: "Disoccup.",
            value: format!("{:.1}%", economy.unemployment_pct),
            color: unemployment_color,
            tab: UiTab::Economy,
            title: "Apri Economia — crescita e occupazione".into(),
        },
        OverviewKpiCard {
            label: "Stabilità",
            value: format!("{:.0}%", economy.stability_pct.round()),
            color: stability_color,
            tab: UiTab::Politics,
            title: "Apri Politica — Aula, consenso e tensioni".into(),
        },
        OverviewKpiCard {
            label: "Saldo / mese",
            value: format_signed_billions(economy.monthly_balance_b),
            color: balance_color,
            tab: UiTab::Economy,
            title: format!(
                "Entrate +{} · Spese+Int -{}",
                format_billions(economy.monthly_revenue_b),
                format_billions(economy.monthly_expense_b + economy.monthly_interest_b)
            ),
        },
    ]
}

pub(crate) fn draw_overview_kpi_strip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let cards = overview_kpi_cards(economy);
    let gap = 7.0;
    let avail = ui.available_width();
    let card_w = ((avail - gap * 3.0) / 4.0).max(60.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for card in &cards {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(card_w, 58.0), egui::Sense::click());
            let painter = ui.painter();
            painter.rect(
                rect,
                egui::CornerRadius::same(8),
                if response.hovered() {
                    crate::theme::BG_CARD_HOVER
                } else {
                    crate::theme::BG_CARD
                },
                egui::Stroke::new(
                    1.1,
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 84),
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                egui::pos2(rect.left() + 10.0, rect.top() + 8.0),
                egui::Align2::LEFT_TOP,
                card.label.to_uppercase(),
                crate::theme::font_ui_bold(ui.ctx(), 11.0),
                parse_hex_color("#b4bec8", crate::theme::TEXT_SECONDARY),
            );
            painter.text(
                egui::pos2(rect.left() + 10.0, rect.top() + 25.0),
                egui::Align2::LEFT_TOP,
                &card.value,
                crate::theme::font_ui_bold(ui.ctx(), 17.5),
                card.color,
            );
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(&card.title);
            if response.clicked() {
                sfx.play(SfxKind::UiClick);
                *tab = card.tab;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(6.0);
}

pub(crate) fn draw_overview_quick_nav(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let energy_alert = economy.energy_reserve_ratio < 0.98;
    let items: [(&str, Icon, egui::Color32, UiTab, bool); 3] = [
        (
            "Economia",
            Icon::BarChart3,
            parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
            UiTab::Economy,
            false,
        ),
        (
            "Energia",
            Icon::Zap,
            if energy_alert {
                parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
            } else {
                parse_hex_color("#dec084", crate::theme::TEXT_WARN)
            },
            UiTab::Energy,
            energy_alert,
        ),
        (
            "Politica",
            Icon::Scale,
            parse_hex_color("#9bc0db", crate::theme::ACCENT_STEEL),
            UiTab::Politics,
            false,
        ),
    ];
    let gap = 7.0;
    let avail = ui.available_width();
    let button_w = ((avail - gap * 2.0) / 3.0).max(50.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (label, icon, icon_color, target, alert) in items {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(button_w, 32.0), egui::Sense::click());
            let hovered = response.hovered();
            let painter = ui.painter();
            let border = if alert {
                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 128)
            } else {
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 87)
            };
            painter.rect(
                rect,
                egui::CornerRadius::same(crate::theme::RADIUS_XS),
                if hovered {
                    crate::theme::BG_CARD_HOVER
                } else {
                    egui::Color32::from_rgba_unmultiplied(28, 35, 44, 240)
                },
                egui::Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 16.0, rect.center().y),
                egui::vec2(13.0, 13.0),
            );
            crate::icons::paint(painter, icon, icon_rect, icon_color);
            painter.text(
                egui::pos2(rect.left() + 27.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                crate::theme::font_ui_bold(ui.ctx(), 13.5),
                crate::theme::TEXT_PRIMARY,
            );
            let chevron_rect = egui::Rect::from_center_size(
                egui::pos2(rect.right() - 13.0, rect.center().y),
                egui::vec2(12.0, 12.0),
            );
            crate::icons::paint(
                painter,
                Icon::ChevronRight,
                chevron_rect,
                parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED),
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Apri scheda {label}"))
                .clicked()
            {
                sfx.play(SfxKind::UiClick);
                *tab = target;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(6.0);
}

pub(crate) fn draw_causal_chain_card(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let nodes = causal_chain_nodes(&causal_inputs(economy));
    let has_critical = nodes.iter().any(|node| node.level == CausalLevel::Critical);
    let footer = causal_footer_text(&nodes);
    let footer_color = if causal_bottlenecks(&nodes).is_empty() {
        parse_hex_color("#8fd1a0", crate::theme::TEXT_OK)
    } else {
        parse_hex_color("#dec084", crate::theme::TEXT_WARN)
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(
            1.0,
            if has_critical {
                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 107)
            } else {
                crate::theme::BORDER_SUBTLE
            },
        ))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let icon_rect = egui::Rect::from_center_size(
                    ui.cursor().min + egui::vec2(6.5, 7.0),
                    egui::vec2(13.0, 13.0),
                );
                crate::icons::paint(
                    ui.painter(),
                    Icon::Activity,
                    icon_rect,
                    parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
                );
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("CATENA CAUSA-EFFETTO")
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                        .color(parse_hex_color("#e0dcd0", crate::theme::TEXT_PRIMARY)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("Clicca un nodo per intervenire")
                            .size(12.0)
                            .color(parse_hex_color("#a9b4bf", crate::theme::TEXT_MUTED)),
                    );
                });
            });
            ui.add_space(8.0);
            let avail = ui.available_width();
            let arrow_w = 14.0;
            let node_w = ((avail - arrow_w * (nodes.len().saturating_sub(1) as f32))
                / nodes.len() as f32)
                .max(48.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (index, node) in nodes.iter().enumerate() {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(node_w, 50.0), egui::Sense::click());
                    let color = node.level.color();
                    let border_color =
                        egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 112);
                    let hovered = response.hovered();
                    let painter = ui.painter();
                    painter.rect(
                        rect,
                        egui::CornerRadius::same(6),
                        node.level.bg(),
                        egui::Stroke::new(1.0, if hovered { color } else { border_color }),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        egui::pos2(rect.center().x, rect.top() + 7.0),
                        egui::Align2::CENTER_TOP,
                        node.label,
                        crate::theme::font_ui_bold(ui.ctx(), 11.5),
                        parse_hex_color("#d7dfe7", crate::theme::TEXT_PRIMARY),
                    );
                    painter.text(
                        egui::pos2(rect.center().x, rect.top() + 26.0),
                        egui::Align2::CENTER_TOP,
                        &node.value,
                        crate::theme::font_ui_bold(ui.ctx(), 13.5),
                        color,
                    );
                    let response = response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(format!("{} — Clicca per aprire la scheda", node.hint));
                    if response.clicked() {
                        sfx.play(SfxKind::UiClick);
                        *tab = node.tab;
                        overlay.drawer_open = true;
                    }
                    if index + 1 < nodes.len() {
                        let (arrow_rect, _) =
                            ui.allocate_exact_size(egui::vec2(arrow_w, 42.0), egui::Sense::hover());
                        let icon_rect = egui::Rect::from_center_size(
                            arrow_rect.center(),
                            egui::vec2(12.0, 12.0),
                        );
                        crate::icons::paint(
                            ui.painter(),
                            Icon::ArrowRight,
                            icon_rect,
                            node.level.arrow_color(),
                        );
                    }
                }
            });
            ui.add_space(7.0);
            ui.add(
                egui::Label::new(egui::RichText::new(footer).size(13.0).color(footer_color)).wrap(),
            );
        });
    ui.add_space(6.0);
}

pub(crate) fn draw_mandate_objectives(ui: &mut egui::Ui, objectives: &[crate::mandate::Objective]) {
    for objective in objectives {
        let (status, status_color) = if objective.done {
            (
                "Completato",
                parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            )
        } else if objective.failed {
            (
                "Fallito",
                parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
            )
        } else {
            (
                "In corso",
                parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            )
        };
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&objective.title)
                            .size(12.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(crate::theme::with_opacity(status_color, 0.16))
                            .stroke(egui::Stroke::new(
                                1.0,
                                crate::theme::with_opacity(status_color, 0.45),
                            ))
                            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_XS))
                            .inner_margin(egui::Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(status.to_uppercase())
                                        .size(9.5)
                                        .strong()
                                        .color(status_color),
                                );
                            });
                    });
                });
                ui.add_space(4.0);
                let progress_text = format!(
                    "{:.0}/{:.0} {}%",
                    objective.current, objective.target, objective.progress
                );
                let painter = ui.painter();
                let text_galley = painter.layout_no_wrap(
                    progress_text,
                    crate::theme::font_ui_regular(ui.ctx(), 10.5),
                    crate::theme::TEXT_MUTED,
                );
                let meter_w = (ui.available_width() - text_galley.size().x - 8.0).max(40.0);
                ui.horizontal(|ui| {
                    crate::theme::meter(
                        ui,
                        objective.progress as f32 / 100.0,
                        status_color,
                        meter_w,
                        5.0,
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{:.0}/{:.0} {}%",
                            objective.current, objective.target, objective.progress
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                });
            });
        ui.add_space(5.0);
    }
}

pub(crate) fn switch_map_view(view: &mut MapView, next: MapView, focus: &mut NationFocus) {
    *view = next;
    crate::picking::clear_map_hover(focus);
}

/// GeoNexus 2026 Overview Banner: Scenario progress, Active Doctrine,
/// Sovereign AI Compute Index, and instant "Telefono Rosso" War-Room call.
#[allow(clippy::too_many_arguments)]
fn draw_nexus_overview_strip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    clock: &GameClock,
    world: &mut WorldResources,
    state_ui: &mut StateUiState,
    sfx: &mut SfxRequests,
) {
    let progress = crate::nexus::evaluate_scenario_progress(&world.8, economy, clock.day);
    let active_alerts = world.8.active_chokepoint_alerts();
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(18, 25, 34, 240))
        .stroke(egui::Stroke::new(
            1.2,
            if active_alerts > 0 {
                crate::theme::ACCENT_AMBER
            } else {
                crate::theme::ACCENT_BRASS
            },
        ))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(world.8.scenario.short_tag())
                                .font(crate::theme::font_ui_bold(ui.ctx(), 10.5))
                                .color(crate::theme::ACCENT_BRASS),
                        );
                        ui.label(
                            egui::RichText::new(progress.title)
                                .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        if progress.completed {
                            ui.label(
                                egui::RichText::new("OBIETTIVO COMPLETATO")
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                    .color(crate::theme::ACCENT_EMERALD),
                            );
                        }
                    });
                    ui.label(
                        egui::RichText::new(&progress.goal_text)
                            .size(12.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::button(
                        ui,
                        "Telefono Rosso",
                        ButtonVariant::Danger,
                        ButtonSize::Small,
                    )
                    .on_hover_text("Apri subito la Sala Crisi / Consiglio con i tuoi ministri")
                    .clicked()
                    {
                        sfx.play(SfxKind::Alert);
                        crate::nexus::open_council_red_phone(&mut world.8, economy, None, None);
                    }
                });
            });
            ui.add_space(4.0);
            crate::theme::meter(
                ui,
                progress.progress_pct,
                if progress.completed {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_BRASS
                },
                ui.available_width().max(60.0),
                6.0,
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 5.0);
                let doc_label = match world.8.active_doctrine {
                    Some(path) => format!(
                        "Dottrina: {} ({}/3)",
                        path.title(),
                        world.8.unlocked_doctrines.len()
                    ),
                    None => "Dottrina: Scegli percorso →".into(),
                };
                if theme::button(ui, &doc_label, ButtonVariant::Secondary, ButtonSize::Small)
                    .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    state_ui.tab = StateSubTab::Doctrine;
                }
                let cp_label = if active_alerts > 0 {
                    format!("Stretti: {active_alerts} ALLERTE!")
                } else {
                    "Stretti Globali: OK".into()
                };
                if theme::button(
                    ui,
                    &cp_label,
                    if active_alerts > 0 {
                        ButtonVariant::Danger
                    } else {
                        ButtonVariant::Ghost
                    },
                    ButtonSize::Small,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    state_ui.tab = StateSubTab::Chokepoints;
                }
                ui.label(
                    egui::RichText::new(format!(
                        "Indice AI: {:.0}/100 ({:.1} GW)",
                        world.8.ai_compute_index,
                        world.8.active_ai_power_gw()
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                    .color(crate::theme::ACCENT_VIOLET),
                );
            });
        });
}

/// Interactive 5-Path Exclusive National Doctrine Focus Tree (Tier 1 -> Tier 2 -> Tier 3).
#[allow(clippy::too_many_arguments)]
fn draw_doctrine_tree(
    ui: &mut egui::Ui,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) {
    let Some(player) = player_nation(economies) else {
        return;
    };
    let government = world.5.player_government;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("DOTTRINA STRATEGICA NAZIONALE (2026–2040)")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::ACCENT_BRASS),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(match world.8.active_doctrine {
                        Some(path) => format!(
                            "Percorso attivo: {} — completa i 3 livelli per plasmare la tua nazione.",
                            path.title()
                        ),
                        None => "Scegli UNA dottrina esclusiva tra 5 grandi strategie: il Livello 1 definisce l'identità della partita e sblocca i Livelli 2 e 3.".into(),
                    })
                    .size(12.5)
                    .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
    ui.add_space(6.0);

    let mut chosen_node: Option<&'static str> = None;
    for path in crate::nexus::DoctrinePath::ALL {
        let is_chosen = world.8.active_doctrine == Some(path);
        let is_locked_out = world.8.active_doctrine.is_some_and(|p| p != path);
        let border = if is_chosen {
            crate::theme::ACCENT_BRASS
        } else if is_locked_out {
            crate::theme::BORDER_SUBTLE
        } else {
            crate::theme::BORDER_MEDIUM
        };
        let fill = if is_chosen {
            egui::Color32::from_rgba_unmultiplied(36, 33, 24, 232)
        } else if is_locked_out {
            egui::Color32::from_rgba_unmultiplied(15, 18, 22, 165)
        } else {
            crate::theme::BG_CARD
        };
        egui::Frame::new()
            .fill(fill)
            .stroke(egui::Stroke::new(if is_chosen { 1.4 } else { 1.0 }, border))
            .corner_radius(egui::CornerRadius::same(9))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(path.title())
                            .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                            .color(if is_locked_out {
                                crate::theme::TEXT_MUTED
                            } else if is_chosen {
                                crate::theme::ACCENT_BRASS
                            } else {
                                crate::theme::TEXT_PRIMARY
                            }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status = if is_chosen {
                            ("ATTIVA", crate::theme::ACCENT_EMERALD)
                        } else if is_locked_out {
                            ("ESCLUSA", crate::theme::TEXT_MUTED)
                        } else {
                            ("DISPONIBILE", crate::theme::ACCENT_BRASS)
                        };
                        ui.label(
                            egui::RichText::new(status.0)
                                .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                .color(status.1),
                        );
                    });
                });
                ui.label(
                    egui::RichText::new(path.subtitle())
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                ui.add_space(6.0);
                for node in crate::nexus::DOCTRINE_NODES
                    .iter()
                    .filter(|n| n.path == path)
                {
                    let unlocked = world.8.has_doctrine(node.id);
                    let check =
                        crate::nexus::can_unlock_doctrine(&world.8, &player, government, node.id);
                    let can_buy = check.is_ok();
                    let row_bg = if unlocked {
                        egui::Color32::from_rgba_unmultiplied(24, 42, 32, 220)
                    } else {
                        crate::theme::ROW_DARK_BG
                    };
                    let row_border = if unlocked {
                        crate::theme::ACCENT_EMERALD
                    } else if can_buy {
                        crate::theme::ACCENT_BRASS
                    } else {
                        crate::theme::ROW_DARK_BORDER
                    };
                    egui::Frame::new()
                        .fill(row_bg)
                        .stroke(egui::Stroke::new(1.0, row_border))
                        .corner_radius(egui::CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("T{} · {}", node.tier, node.title))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                        .color(if unlocked {
                                            crate::theme::ACCENT_EMERALD
                                        } else if is_locked_out {
                                            crate::theme::TEXT_MUTED
                                        } else {
                                            crate::theme::TEXT_PRIMARY
                                        }),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if unlocked {
                                            ui.label(
                                                egui::RichText::new("SBLOCCATA")
                                                    .font(crate::theme::font_ui_bold(
                                                        ui.ctx(),
                                                        11.5,
                                                    ))
                                                    .color(crate::theme::ACCENT_EMERALD),
                                            );
                                        } else {
                                            let label = format!(
                                                "Adotta ({:.0} CP · ${:.1}B)",
                                                node.cp_cost, node.treasury_cost_b
                                            );
                                            let btn = theme::button_enabled(
                                                ui,
                                                &label,
                                                ButtonVariant::Primary,
                                                ButtonSize::Small,
                                                can_buy,
                                            );
                                            let btn = if let Err(reason) = &check {
                                                btn.on_disabled_hover_text(reason)
                                                    .on_hover_text(reason)
                                            } else {
                                                btn
                                            };
                                            if btn.clicked() && can_buy {
                                                chosen_node = Some(node.id);
                                            }
                                        }
                                    },
                                );
                            });
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(node.description)
                                        .size(12.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                            ui.label(
                                egui::RichText::new(node.effects_summary)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.5))
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                        });
                    ui.add_space(4.0);
                }
            });
        ui.add_space(6.0);
    }

    if let Some(node_id) = chosen_node {
        for (nation, mut econ) in economies.iter_mut() {
            if nation.iso_num == player_iso() {
                match crate::nexus::unlock_doctrine(
                    &mut world.8,
                    &mut econ,
                    government,
                    clock.day,
                    node_id,
                ) {
                    Ok((msg, draft)) => {
                        sfx.play(SfxKind::LawPassed);
                        notice.message = msg;
                        news.push_draft(&draft);
                    }
                    Err(err) => notice.message = err,
                }
                break;
            }
        }
    }
}

/// Global Strategic Chokepoints & Diplomatic Leader Memory ("Telefono Rosso" dialer).
#[allow(clippy::too_many_arguments)]
fn draw_chokepoints_and_memory(
    ui: &mut egui::Ui,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) {
    let Some(player) = player_nation(economies) else {
        return;
    };
    let government = world.5.player_government;
    let progress = crate::nexus::evaluate_scenario_progress(&world.8, &player, clock.day);

    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.1, crate::theme::ACCENT_BRASS))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(format!("SCENARIO ATTIVO: {}", progress.title))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::ACCENT_BRASS),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(world.8.scenario.summary())
                        .size(12.5)
                        .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(&progress.goal_text)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                    .color(if progress.completed {
                        crate::theme::ACCENT_EMERALD
                    } else {
                        crate::theme::TEXT_PRIMARY
                    }),
            );
            crate::theme::meter(
                ui,
                progress.progress_pct,
                if progress.completed {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_BRASS
                },
                ui.available_width().max(60.0),
                6.0,
            );
        });
    ui.add_space(7.0);

    let mut escort_target: Option<crate::nexus::ChokepointId> = None;
    let chokepoints_snap = world.8.chokepoints.clone();
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_MEDIUM))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("STRETTI MARITTIMI & CORRIDOI ENERGIA (MAPPA VIVA)")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(5.0);
            for cp in &chokepoints_snap {
                let (status_color, border) = match cp.status {
                    crate::nexus::ChokepointStatus::Open => {
                        (crate::theme::ACCENT_EMERALD, crate::theme::ROW_DARK_BORDER)
                    }
                    crate::nexus::ChokepointStatus::Tension => {
                        (crate::theme::ACCENT_AMBER, crate::theme::ACCENT_AMBER)
                    }
                    crate::nexus::ChokepointStatus::Blockaded => {
                        (crate::theme::ACCENT_CRIMSON, crate::theme::ACCENT_CRIMSON)
                    }
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(cp.id.name())
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(if cp.days_left > 0 {
                                    format!("[{} · {}g]", cp.status.label_it(), cp.days_left)
                                } else {
                                    format!("[{}]", cp.status.label_it())
                                })
                                .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                                .color(status_color),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if cp.status != crate::nexus::ChokepointStatus::Open
                                        && theme::button_enabled(
                                            ui,
                                            "Invia Scorta Navale",
                                            ButtonVariant::Primary,
                                            ButtonSize::Small,
                                            government,
                                        )
                                        .clicked()
                                        && government
                                    {
                                        escort_target = Some(cp.id);
                                    }
                                },
                            );
                        });
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {}",
                                cp.id.strategic_role(),
                                cp.cause
                            ))
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                ui.add_space(4.0);
            }
        });

    if let Some(cp_id) = escort_target {
        for (nation, mut econ) in economies.iter_mut() {
            if nation.iso_num == player_iso() {
                match crate::nexus::escort_chokepoint(
                    &mut world.8,
                    &mut econ,
                    government,
                    clock.day,
                    cp_id,
                ) {
                    Ok((msg, draft)) => {
                        sfx.play(SfxKind::UiClick);
                        notice.message = msg;
                        news.push_draft(&draft);
                    }
                    Err(err) => notice.message = err,
                }
                break;
            }
        }
    }

    ui.add_space(7.0);
    // Diplomatic Leader Memory + Direct Telefono Rosso Calls
    let major_isos = ["840", "250", "276", "826", "643", "156", "792"];
    let mut dial_leader: Option<(String, String)> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_MEDIUM))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("TELEFONO ROSSO & MEMORIA DEI LEADER MONDIALI")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                    .color(crate::theme::ACCENT_BRASS),
            );
            ui.label(
                egui::RichText::new(
                    "I capi di stato ricordano patti mantenuti, crisi e attacchi. Apri una linea diretta per negoziare o rassicurare una cancelleria.",
                )
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add_space(5.0);
            for iso in major_isos {
                if iso == player_iso() {
                    continue;
                }
                let name = crate::economy::nation_name(iso).unwrap_or(iso);
                let mem = world.8.memory_for(iso);
                let mem_color = if mem.trust >= 10.0 {
                    crate::theme::ACCENT_EMERALD
                } else if mem.trust <= -10.0 {
                    crate::theme::ACCENT_CRIMSON
                } else {
                    crate::theme::ACCENT_STEEL
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(9, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (flag_rect, _) = ui.allocate_exact_size(
                                egui::vec2(24.0, 16.0),
                                egui::Sense::hover(),
                            );
                            crate::flags::paint_flag(ui.painter(), flag_rect, iso);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{name} · {} ({:+.0})",
                                        mem.stance_label(),
                                        mem.trust
                                    ))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                    .color(mem_color),
                                );
                                if !mem.last_note.is_empty() {
                                    ui.label(
                                        egui::RichText::new(&mem.last_note)
                                            .size(11.5)
                                            .color(crate::theme::TEXT_MUTED),
                                    );
                                }
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button_enabled(
                                        ui,
                                        "Chiama",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        government,
                                    )
                                    .clicked()
                                        && government
                                    {
                                        dial_leader = Some((iso.to_string(), name.to_string()));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(3.0);
            }
        });
    if let Some((iso, name)) = dial_leader {
        sfx.play(SfxKind::UiClick);
        crate::nexus::open_council_red_phone(&mut world.8, &player, Some(&iso), Some(&name));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_state(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    state_ui: &mut StateUiState,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::StartBanner,
        112.0,
        "GEONEXUS 2026 — SALA STRATEGICA",
        "Panoramica, Dottrina Nazionale, Scenari e Stretti Globali",
        crate::theme::ACCENT_BRASS,
    );
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for sub in StateSubTab::ALL {
            if theme::segmented_button(ui, sub.label(), state_ui.tab == sub, true).clicked() {
                sfx.play(SfxKind::UiClick);
                state_ui.tab = sub;
            }
        }
        if theme::button(
            ui,
            "La tua nazione",
            ButtonVariant::Ghost,
            ButtonSize::Small,
        )
        .clicked()
        {
            focus.selected = Some(player_iso().to_string());
        }
    });
    ui.separator();

    match state_ui.tab {
        StateSubTab::Doctrine => {
            draw_doctrine_tree(ui, clock, world, economies, notice, news, sfx);
            return;
        }
        StateSubTab::Chokepoints => {
            draw_chokepoints_and_memory(ui, clock, world, economies, notice, news, sfx);
            return;
        }
        StateSubTab::Overview => {}
    }

    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    match selected {
        Some(nation) if nation.iso_num != player_iso() => {
            ui.label(format!("{} ({})", nation.name, nation.iso_num));
            ui.label("Dettagli nell'inspector a destra.");
        }
        Some(nation) => {
            if let Some(economy) = selected_economy {
                draw_nexus_overview_strip(ui, economy, clock, world, state_ui, sfx);
                ui.add_space(6.0);
                draw_state_header_kpi(ui, economy, &world.4, world.5.player_government);
                ui.add_space(6.0);
            } else {
                ui.label(format!("{} ({})", nation.name, nation.iso_num));
                ui.label("Economia non ancora portata");
            }
        }
        None => {
            ui.label("Nessuna nazione selezionata");
        }
    }
    // Quick government overview strip for the player nation (web OverviewPanel:504-553).
    if is_player {
        if let Some(economy) = selected_economy {
            draw_overview_kpi_strip(ui, economy, tab, overlay, sfx);
            let mods = cabinet::compute_modifiers(economy);
            let head = cabinet::head_of_government(&economy.politicians);
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.1, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(11, 9))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if let Some(person) = head {
                            draw_politician_portrait_in_roster(
                                ui,
                                person,
                                &economy.politicians,
                                Some(&economy.iso_num),
                                90.0,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.label(
                                    egui::RichText::new(&person.role_title)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 19.0))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(&person.ideology_label)
                                        .size(13.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                ui.horizontal(|ui| {
                                    let summary = if mods.active_scandals > 0 {
                                        format!("{} SCANDALO", mods.active_scandals)
                                    } else {
                                        format!(
                                            "{}/{} Ministri",
                                            mods.filled_ministries, mods.total_ministries
                                        )
                                    };
                                    ui.label(
                                        egui::RichText::new(summary)
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                            .color(if mods.active_scandals > 0 {
                                                crate::theme::ACCENT_CRIMSON
                                            } else {
                                                crate::theme::TEXT_SECONDARY
                                            }),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "· Comp. squadra {}/100",
                                            mods.avg_competence.round() as i32
                                        ))
                                        .size(13.0)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                });
                                if theme::button(
                                    ui,
                                    "Apri Governo",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Small,
                                )
                                .clicked()
                                {
                                    *tab = UiTab::Government;
                                }
                            });
                        }
                    });
                });
            ui.add_space(6.0);
            draw_overview_quick_nav(ui, economy, tab, overlay, sfx);
            draw_causal_chain_card(ui, economy, tab, overlay, sfx);
        }
    }
    if !world.7.promises.is_empty() {
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("CONTRATTO DI LEGISLATURA · PROMESSE")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                    .color(crate::theme::ACCENT_BRASS),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cred = world.5.credibility;
                let cred_color = if cred >= 70.0 {
                    crate::theme::ACCENT_EMERALD
                } else if cred >= 45.0 {
                    crate::theme::ACCENT_AMBER
                } else {
                    crate::theme::ACCENT_CRIMSON
                };
                ui.label(
                    egui::RichText::new(format!("Credibilità: {cred:.0}/100"))
                        .size(10.5)
                        .strong()
                        .color(cred_color),
                );
            });
        });
        ui.add_space(4.0);
        for promise in &world.7.promises {
            let color = match promise.status {
                crate::mandate::PromiseStatus::Kept => crate::theme::ACCENT_EMERALD,
                crate::mandate::PromiseStatus::Broken => crate::theme::ACCENT_CRIMSON,
                crate::mandate::PromiseStatus::Active => crate::theme::ACCENT_BRASS,
            };
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&promise.title)
                                .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(promise.status.label().to_uppercase())
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                    .color(color),
                            );
                        });
                    });
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&promise.summary)
                                .size(12.5)
                                .color(crate::theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                    let meter_w = (ui.available_width() - 42.0).max(40.0);
                    ui.horizontal(|ui| {
                        crate::theme::meter(
                            ui,
                            promise.progress as f32 / 100.0,
                            color,
                            meter_w,
                            4.5,
                        );
                        ui.label(
                            egui::RichText::new(format!("{}%", promise.progress))
                                .size(10.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                });
            ui.add_space(4.0);
        }
    }
    if !world.7.objectives.is_empty() {
        ui.separator();
        draw_mandate_objectives(ui, &world.7.objectives);
    }
    if let Some(economy) = selected_economy {
        ui.add_space(6.0);
        draw_services_kpi(ui, economy);
        ui.add_space(6.0);
        draw_butterfly(ui, economy);
        ui.add_space(6.0);
        draw_history_sparklines(ui, economy);
    }
}
