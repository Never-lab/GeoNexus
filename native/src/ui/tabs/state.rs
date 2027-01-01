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
        ("Infrastrutture", economy.infrastructure_quality),
        ("Difesa", economy.military_strength),
    ];
    crate::theme::section().show(ui, |ui| {
        crate::theme::section_title(ui, "Servizi pubblici");
        ui.add_space(4.0);
        ui.spacing_mut().item_spacing.x = 16.0;
        let per_row = if ui.available_width() < 480.0 { 2 } else { 4 };
        for row in metrics.chunks(per_row) {
            ui.columns(per_row, |columns| {
                for (column, (label, value)) in columns.iter_mut().zip(row) {
                    crate::theme::stat_meter(column, label, *value);
                }
            });
        }
    });
}

/// Risk of default and crisis alert, visible while they last (#195).
fn draw_active_alerts(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    world: &WorldResources,
    day: u32,
    tab: &mut UiTab,
    sfx: &mut SfxRequests,
) {
    let mut cards = Vec::new();
    if world.campaign.player_government {
        if let Some(text) = mandate::default_risk_text(economy, day) {
            let title = "Rischio default sovrano".to_string();
            cards.push((title, text, UiTab::Economy, theme::ACCENT_CRIMSON));
        }
    }
    if let Some(alert) = world.events.alerts.first() {
        if let Some((title, text)) = alert.brief(economy, day) {
            cards.push((title, text, alert_tab(alert), theme::ACCENT_AMBER));
        }
    }
    for (title, text, target, color) in cards {
        crate::theme::notice(color).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for (line, size, color) in [
                (title, 15.0, theme::TEXT_PRIMARY),
                (text, 13.0, theme::TEXT_SECONDARY),
            ] {
                ui.add(egui::Label::new(egui::RichText::new(line).size(size).color(color)).wrap());
            }
            let label = format!("Apri {}", target.title());
            if theme::button(ui, &label, ButtonVariant::Secondary, ButtonSize::Small).clicked() {
                sfx.play(SfxKind::UiClick);
                *tab = target;
            }
        });
        ui.add_space(6.0);
    }
}

pub(crate) fn draw_butterfly(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    diplomacy: &DiplomacyState,
    day: u32,
) {
    crate::theme::section().show(ui, |ui| {
        crate::theme::section_title(ui, "Perché sta cambiando");
        for item in &crate::economy::live_causal_log(economy, diplomacy, day) {
            let color = match item.impact {
                crate::economy::CausalImpact::Positive => crate::theme::ACCENT_EMERALD,
                crate::economy::CausalImpact::Negative => crate::theme::ACCENT_CRIMSON,
                crate::economy::CausalImpact::Neutral => crate::theme::METER_NEUTRAL,
            };
            crate::theme::row().show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 18.0), egui::Sense::hover());
                    ui.painter().circle_filled(
                        egui::pos2(dot.left() + 3.5, dot.center().y),
                        3.5,
                        color,
                    );
                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&item.headline)
                                    .size(14.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&item.detail)
                                    .size(13.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                    });
                });
            });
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
    crate::theme::section().show(ui, |ui| {
        let avail = ui.available_width();
        let delta_text = format!("{}{delta:.1}{unit}", if delta >= 0.0 { "+" } else { "" });
        let delta_color = crate::theme::TEXT_MUTED;
        let value_galley = ui.painter().layout_no_wrap(
            fmt(latest),
            crate::theme::font_ui_regular(ui.ctx(), 14.0),
            crate::theme::TEXT_PRIMARY,
        );
        let delta_galley = ui.painter().layout_no_wrap(
            delta_text,
            crate::theme::font_ui_regular(ui.ctx(), 12.0),
            delta_color,
        );
        let right_w = value_galley.size().x + 6.0 + delta_galley.size().x;
        let title_galley = truncate_galley(
            ui,
            title,
            13.0,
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
            let font = crate::theme::font_ui_regular(ui.ctx(), 12.0);
            let left =
                painter.layout_no_wrap(labels[0].clone(), font.clone(), crate::theme::TEXT_MUTED);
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
        ("PIL", &gdp, crate::theme::ACCENT_STEEL, "", true),
        (
            "Consenso",
            &approval,
            crate::theme::ACCENT_STEEL,
            "%",
            false,
        ),
        (
            "Copertura energia",
            &energy,
            crate::theme::ACCENT_STEEL,
            "%",
            false,
        ),
        (
            "Inflazione",
            &inflation,
            crate::theme::ACCENT_STEEL,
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
    let per_capita = (economy.gdp_b * 1000.0 / economy.population_m.max(0.1)).round() as i64;
    crate::theme::section().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(&economy.name)
                    .size(18.0)
                    .color(crate::theme::TEXT_PRIMARY),
            );
            crate::theme::tag_frame().show(ui, |ui| {
                ui.label(
                    egui::RichText::new(if government {
                        "Al governo"
                    } else {
                        "All’opposizione"
                    })
                    .size(12.0)
                    .color(crate::theme::TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("${}", format_with_dots(per_capita)))
                        .size(18.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
            });
        });
        let mut place = format!(
            "{} · {} · {:.1}M abitanti",
            economy.capital, economy.continent, economy.population_m
        );
        if !economy.alliances.is_empty() {
            place.push_str(" · ");
            place.push_str(&economy.alliances.join(", "));
        }
        if diplomacy.eu_federated && economy.has_alliance("UE") {
            place.push_str(" · Federazione europea");
        }
        crate::theme::title_with_status(
            ui,
            &place,
            12.0,
            "PIL pro capite",
            crate::theme::TEXT_MUTED,
        );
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
        energy_supply_gw: economy.energy_available_gw(),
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
            value: format!("Indice {bill_idx}"),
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
        crate::theme::TEXT_PRIMARY
    };
    let unemployment_color = if economy.unemployment_pct >= 10.0 {
        overview_bad_color()
    } else if economy.unemployment_pct >= 7.5 {
        overview_warn_color()
    } else {
        crate::theme::TEXT_PRIMARY
    };
    let stability_color = if economy.stability_pct < 45.0 {
        overview_bad_color()
    } else if economy.stability_pct < 65.0 {
        overview_warn_color()
    } else {
        crate::theme::TEXT_PRIMARY
    };
    let balance_color = if economy.monthly_balance_b >= 0.0 {
        crate::theme::TEXT_PRIMARY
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
    ui.columns(cards.len(), |columns| {
        for (column, card) in columns.iter_mut().zip(&cards) {
            let response = column
                .scope(|ui| {
                    crate::theme::stat(ui, card.label, &card.value, card.color, None);
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(&card.title);
            if response.clicked() {
                sfx.play(SfxKind::UiClick);
                *tab = card.tab;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(12.0);
}

pub(crate) fn draw_overview_quick_nav(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let energy_alert = economy.energy_reserve_ratio < 0.98;
    let items = [
        ("Economia", Icon::BarChart3, UiTab::Economy, false),
        ("Energia", Icon::Zap, UiTab::Energy, energy_alert),
        ("Politica", Icon::Scale, UiTab::Politics, false),
    ];
    ui.columns(items.len(), |columns| {
        for (column, (label, icon, target, alert)) in columns.iter_mut().zip(items) {
            let width = column.available_width();
            let (rect, response) = crate::theme::tile(column, egui::vec2(width, 36.0));
            let painter = column.painter();
            let glyph = |x: f32| {
                egui::Rect::from_center_size(egui::pos2(x, rect.center().y), egui::vec2(14.0, 14.0))
            };
            crate::icons::paint(
                painter,
                icon,
                glyph(rect.left() + 19.0),
                if alert {
                    crate::theme::TEXT_DANGER
                } else {
                    crate::theme::TEXT_MUTED
                },
            );
            painter.text(
                egui::pos2(rect.left() + 34.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                crate::theme::font_ui_regular(column.ctx(), 13.0),
                crate::theme::TEXT_PRIMARY,
            );
            crate::icons::paint(
                painter,
                Icon::ChevronRight,
                glyph(rect.right() - 16.0),
                crate::theme::TEXT_MUTED,
            );
            if response
                .on_hover_text(format!("Apri scheda {label}"))
                .clicked()
            {
                sfx.play(SfxKind::UiClick);
                *tab = target;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(12.0);
}

pub(crate) fn draw_causal_chain_card(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    const NODE_HEIGHT: f32 = 48.0;
    const ARROW_WIDTH: f32 = 20.0;
    let nodes = causal_chain_nodes(&causal_inputs(economy));
    let footer_color = if causal_bottlenecks(&nodes).is_empty() {
        crate::theme::TEXT_SECONDARY
    } else {
        crate::theme::TEXT_WARN
    };
    crate::theme::section().show(ui, |ui| {
        crate::theme::section_title_with(
            ui,
            "Catena causa-effetto",
            "Ogni voce apre la sua scheda",
        );
        ui.add_space(4.0);
        let gaps = ARROW_WIDTH * nodes.len().saturating_sub(1) as f32;
        let node_w = ((ui.available_width() - gaps) / nodes.len() as f32).max(48.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, node) in nodes.iter().enumerate() {
                let (rect, response) = crate::theme::tile(ui, egui::vec2(node_w, NODE_HEIGHT));
                let painter = ui.painter();
                painter.text(
                    egui::pos2(rect.center().x, rect.top() + 7.0),
                    egui::Align2::CENTER_TOP,
                    node.label,
                    crate::theme::font_ui_regular(ui.ctx(), 12.0),
                    crate::theme::TEXT_SECONDARY,
                );
                painter.text(
                    egui::pos2(rect.center().x, rect.top() + 24.0),
                    egui::Align2::CENTER_TOP,
                    &node.value,
                    crate::theme::font_ui_regular(ui.ctx(), 14.0),
                    node.level.color(),
                );
                if response.on_hover_text(&node.hint).clicked() {
                    sfx.play(SfxKind::UiClick);
                    *tab = node.tab;
                    overlay.drawer_open = true;
                }
                if index + 1 < nodes.len() {
                    let (arrow, _) = ui.allocate_exact_size(
                        egui::vec2(ARROW_WIDTH, NODE_HEIGHT),
                        egui::Sense::hover(),
                    );
                    crate::icons::paint(
                        ui.painter(),
                        Icon::ChevronRight,
                        egui::Rect::from_center_size(arrow.center(), egui::vec2(12.0, 12.0)),
                        crate::theme::TEXT_MUTED,
                    );
                }
            }
        });
        ui.add_space(4.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(causal_footer_text(&nodes))
                    .size(13.0)
                    .color(footer_color),
            )
            .wrap(),
        );
    });
}

pub(crate) fn draw_mandate_objectives(ui: &mut egui::Ui, objectives: &[crate::mandate::Objective]) {
    crate::theme::section().show(ui, |ui| {
        crate::theme::section_title(ui, "Obiettivi di mandato");
        for objective in objectives {
            let (status, color, bar) = if objective.done {
                (
                    "Completato",
                    crate::theme::TEXT_OK,
                    crate::theme::ACCENT_EMERALD,
                )
            } else if objective.failed {
                (
                    "Fallito",
                    crate::theme::TEXT_DANGER,
                    crate::theme::ACCENT_CRIMSON,
                )
            } else {
                (
                    "In corso",
                    crate::theme::TEXT_MUTED,
                    crate::theme::METER_NEUTRAL,
                )
            };
            draw_progress_row(
                ui,
                &objective.title,
                (status, color),
                None,
                objective.progress as f32 / 100.0,
                bar,
                &format!("{:.0} di {:.0}", objective.current, objective.target),
            );
        }
    });
}

/// Promises of the open mandate with live progress, deadline and what is at
/// stake: credibility and polls (#60). Shared by the State and Government panels.
/// `briefing` tells whether the quarterly report is enabled in the settings.
pub(crate) fn draw_promises(
    ui: &mut egui::Ui,
    mandate: &MandateState,
    campaign: &CampaignState,
    economy: &NationEconomy,
    day: u32,
    briefing: bool,
) {
    if mandate.promises.is_empty() {
        return;
    }
    crate::theme::section().show(ui, |ui| {
        let report = if briefing {
            format!(
                "Prossimo rapporto tra {}g",
                crate::mandate::days_to_quarterly_report(day)
            )
        } else {
            "Rapporto trimestrale disattivato".to_string()
        };
        crate::theme::section_title_with(ui, "Promesse di legislatura", report);
        ui.label(
            egui::RichText::new("Come si mantengono e cosa cambiano")
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
        )
        .on_hover_cursor(egui::CursorIcon::Help)
        .on_hover_text(crate::mandate::promise_rules());
        ui.add_space(8.0);
        let polls = crate::mandate::poll_summary(economy);
        let party = |entry: Option<(String, f64)>| match entry {
            Some((name, support)) => (format!("{support:.1}%"), name),
            None => ("-".to_string(), String::new()),
        };
        let (own, own_name) = party(polls.player);
        let rival = polls
            .opposition_leader
            .map(|(name, support)| format!("Primo: {name} {support:.1}%"))
            .unwrap_or_default();
        let neutral = crate::campaign::NEUTRAL_CREDIBILITY;
        let credible = campaign.credibility >= neutral;
        let figures = [
            (
                "La tua credibilità",
                format!("{:.0}/100", campaign.credibility),
                if credible {
                    format!("Sopra {neutral:.0} aiuta al voto")
                } else {
                    format!("Sotto {neutral:.0} penalizza")
                },
                if credible {
                    crate::theme::TEXT_PRIMARY
                } else {
                    crate::theme::TEXT_WARN
                },
            ),
            ("Il tuo partito", own, own_name, crate::theme::TEXT_PRIMARY),
            (
                "Maggioranza",
                format!("{:.1}%", polls.coalition),
                "Sondaggi".to_string(),
                crate::theme::TEXT_PRIMARY,
            ),
            (
                "Opposizione",
                format!("{:.1}%", polls.opposition),
                rival,
                crate::theme::TEXT_PRIMARY,
            ),
        ];
        ui.columns(4, |columns| {
            for (column, (label, value, note, color)) in columns.iter_mut().zip(&figures) {
                crate::theme::stat(column, label, value, *color, Some(note));
            }
        });
        for promise in &mandate.promises {
            let (color, bar) = match promise.status {
                crate::mandate::PromiseStatus::Kept => {
                    (crate::theme::TEXT_OK, crate::theme::ACCENT_EMERALD)
                }
                crate::mandate::PromiseStatus::Broken => {
                    (crate::theme::TEXT_DANGER, crate::theme::ACCENT_CRIMSON)
                }
                crate::mandate::PromiseStatus::Active => {
                    (crate::theme::TEXT_MUTED, crate::theme::METER_NEUTRAL)
                }
            };
            let formula_tip = match promise.metric.as_str() {
                "promise_energy" => {
                    format!(
                        "Formula: 75% copertura rete (da 90% a {:.0}%) + 25% se indice bollette <= 114.",
                        promise.target
                    )
                }
                "promise_energy_invest" => {
                    format!(
                        "Formula: 70% nuove centrali ({:.0} richieste) + 15% se rete >= 106% + 15% se bollette <= 114.",
                        promise.target
                    )
                }
                "promise_fiscal" => {
                    format!(
                        "Formula: 60% discesa spread (target {:.0} pb) + 40% saldo mensile verso il pareggio.",
                        promise.target
                    )
                }
                "promise_growth" => {
                    format!(
                        "Formula: 70% crescita PIL (target {:+.1}%) + 30% se la disoccupazione scende di 0.4 pt.",
                        promise.target
                    )
                }
                _ => {
                    format!(
                        "Avanzamento verso la soglia target ({:.1}) da mantenere per {} giorni.",
                        promise.target,
                        crate::mandate::PROMISE_HOLD_DAYS
                    )
                }
            };
            let row_resp = ui.vertical(|ui| {
                draw_progress_row(
                    ui,
                    &promise.title,
                    (&promise_status_text(promise, day), color),
                    Some(if promise.completion_reason.is_empty() {
                        &promise.summary
                    } else {
                        &promise.completion_reason
                    }),
                    promise.progress as f32 / 100.0,
                    bar,
                    &if promise.hold_days > 0
                        && promise.status == crate::mandate::PromiseStatus::Active
                    {
                        format!(
                            "Regge da {}/{} g",
                            promise.hold_days,
                            crate::mandate::PROMISE_HOLD_DAYS
                        )
                    } else {
                        format!("{}%", promise.progress)
                    },
                );
            });
            row_resp
                .response
                .on_hover_cursor(egui::CursorIcon::Help)
                .on_hover_text(formula_tip);
        }
    });
}

/// State of a promise, with the days left while it is open.
pub(crate) fn promise_status_text(
    promise: &crate::mandate::LegislaturePromise,
    day: u32,
) -> String {
    let label = promise.status.label();
    if promise.status != crate::mandate::PromiseStatus::Active {
        return label.to_string();
    }
    match promise.deadline_day.saturating_sub(day) {
        0 => format!("{label} · in scadenza"),
        left => format!("{label} · {left}g alla scadenza"),
    }
}

/// Ledger row shared by objectives and promises: title and state, optional
/// summary, then the meter with its figure in a fixed right column.
fn draw_progress_row(
    ui: &mut egui::Ui,
    title: &str,
    (status, status_color): (&str, egui::Color32),
    summary: Option<&str>,
    progress: f32,
    bar: egui::Color32,
    figure: &str,
) {
    const FIGURE_WIDTH: f32 = 72.0;
    crate::theme::row().show(ui, |ui| {
        crate::theme::title_with_status(ui, title, 14.0, status, status_color);
        if let Some(summary) = summary {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(summary)
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        }
        ui.horizontal(|ui| {
            let width = (ui.available_width() - FIGURE_WIDTH).max(40.0);
            crate::theme::meter(ui, progress, bar, width, crate::theme::METER_HEIGHT);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(figure)
                        .size(12.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            });
        });
    });
}

pub(crate) fn switch_map_view(
    view: &mut NextState<MapView>,
    next: MapView,
    focus: &mut NationFocus,
) {
    view.set_if_different(next);
    crate::picking::clear_map_hover(focus);
}

/// GeoNexus 2026 Overview Banner: Scenario progress, Active Doctrine,
/// Sovereign AI Compute Index, and instant "Telefono rosso" War-Room call.
#[allow(clippy::too_many_arguments)]
fn draw_nexus_overview_strip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    clock: &GameClock,
    world: &mut WorldResources,
    state_ui: &mut StateUiState,
    sfx: &mut SfxRequests,
) {
    let progress = crate::nexus::evaluate_scenario_progress(
        &world.nexus,
        &world.mandate.council,
        economy,
        clock.day,
    );
    let hold = world
        .mandate
        .council
        .hold_days_left(world.nexus.scenario, clock.day);
    let active_alerts = world.nexus.active_chokepoint_alerts();
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(progress.title)
                            .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    if progress.completed {
                        ui.label(
                            egui::RichText::new(match hold {
                                Some(days) => format!("Raggiunto: tienilo per {days} giorni"),
                                None => "Obiettivo raggiunto".to_string(),
                            })
                            .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                            .color(crate::theme::ACCENT_EMERALD),
                        );
                    }
                });
                ui.label(
                    egui::RichText::new(&progress.goal_text)
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let government = world.campaign.player_government;
                let refusal =
                    crate::nexus::council_call_refusal(&world.nexus, government, clock.day);
                let wait = crate::nexus::council_call_days_left(&world.nexus, clock.day);
                let label = if government && wait > 0 {
                    format!("Telefono rosso · {wait}g")
                } else {
                    "Telefono rosso".to_string()
                };
                // An ultimatum left unanswered can always be reopened.
                let ultimatum = crate::initiative::open_ultimatum(&world.wars, &economy.iso_num)
                    .filter(|_| government && world.nexus.pending_call.is_none())
                    .cloned();
                if let Some(crisis) = ultimatum {
                    if theme::button(
                        ui,
                        "Rispondi all’ultimatum",
                        ButtonVariant::Danger,
                        ButtonSize::Small,
                    )
                    .clicked()
                    {
                        sfx.play(SfxKind::Alert);
                        world.nexus.pending_call = Some(crate::initiative::build_ultimatum_call(
                            &crisis,
                            &world.diplomacy.initiative,
                            economy,
                            clock.day,
                        ));
                    }
                    return;
                }
                let response = theme::button_enabled(
                    ui,
                    &label,
                    ButtonVariant::Danger,
                    ButtonSize::Small,
                    refusal.is_none(),
                );
                let response = match &refusal {
                    Some(reason) => response.on_disabled_hover_text(reason),
                    None => response
                        .on_hover_text("Apri subito la Sala Crisi / Consiglio con i tuoi ministri"),
                };
                if response.clicked()
                    && crate::nexus::open_council_red_phone(
                        &mut world.nexus,
                        economy,
                        None,
                        None,
                        government,
                        clock.day,
                    )
                    .is_ok()
                {
                    sfx.play(SfxKind::Alert);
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
            crate::theme::METER_HEIGHT,
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 5.0);
            let doc_label = match world.nexus.active_doctrine {
                Some(path) => format!(
                    "Dottrina: {} ({}/3)",
                    path.title(),
                    world.nexus.unlocked_doctrines.len()
                ),
                None => "Scegli una dottrina".into(),
            };
            if theme::button(ui, &doc_label, ButtonVariant::Secondary, ButtonSize::Small).clicked()
            {
                sfx.play(SfxKind::UiClick);
                state_ui.tab = StateSubTab::Doctrine;
            }
            let cp_label = if active_alerts > 0 {
                format!("Stretti in allerta: {active_alerts}")
            } else {
                "Stretti regolari".into()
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
                    world.nexus.ai_compute_index,
                    world.nexus.active_ai_power_gw().abs()
                ))
                .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                .color(crate::theme::TEXT_MUTED),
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
    let player_iso = world.player.iso();
    let Some(player) = player_nation(player_iso, economies) else {
        return;
    };
    let government = world.campaign.player_government;
    crate::theme::section()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::theme::section_title(ui, "Dottrina nazionale 2026–2040");
            ui.add(
                egui::Label::new(
                    egui::RichText::new(match world.nexus.active_doctrine {
                        Some(path) => format!(
                            "Percorso attivo: {} — completa i 3 livelli per plasmare la tua nazione.",
                            path.title()
                        ),
                        None => "Scegli una sola dottrina tra cinque: il livello 1 definisce la partita e sblocca i livelli 2 e 3.".into(),
                    })
                    .size(13.0)
                    .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
    ui.add_space(6.0);

    let mut chosen_node: Option<&'static str> = None;
    for path in crate::nexus::DoctrinePath::ALL {
        let is_chosen = world.nexus.active_doctrine == Some(path);
        let is_locked_out = world.nexus.active_doctrine.is_some_and(|p| p != path);
        crate::theme::section().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(path.title())
                        .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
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
                        ("Attiva", crate::theme::ACCENT_EMERALD)
                    } else if is_locked_out {
                        ("Esclusa", crate::theme::TEXT_MUTED)
                    } else {
                        ("Disponibile", crate::theme::TEXT_MUTED)
                    };
                    ui.label(
                        egui::RichText::new(status.0)
                            .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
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
                let unlocked = world.nexus.has_doctrine(node.id);
                let check =
                    crate::nexus::can_unlock_doctrine(&world.nexus, &player, government, node.id);
                let can_buy = check.is_ok();
                crate::theme::row().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{}. {}", node.tier, node.title))
                                .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                                .color(if unlocked {
                                    crate::theme::ACCENT_EMERALD
                                } else if is_locked_out {
                                    crate::theme::TEXT_MUTED
                                } else {
                                    crate::theme::TEXT_PRIMARY
                                }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if unlocked {
                                ui.label(
                                    egui::RichText::new("Sbloccata")
                                        .size(12.0)
                                        .color(crate::theme::ACCENT_EMERALD),
                                );
                            } else {
                                let label = format!(
                                    "Adotta (${:.1}B)",
                                    crate::nexus::doctrine_cost_b(node, player.gdp_b)
                                );
                                let btn = theme::button_enabled(
                                    ui,
                                    &label,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Small,
                                    can_buy,
                                );
                                let btn = if let Err(reason) = &check {
                                    btn.on_disabled_hover_text(reason).on_hover_text(reason)
                                } else {
                                    btn
                                };
                                if btn.clicked() && can_buy {
                                    chosen_node = Some(node.id);
                                }
                            }
                        });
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
                            .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                });
                ui.add_space(4.0);
            }
        });
        ui.add_space(6.0);
    }

    if let Some(node_id) = chosen_node {
        for (nation, mut econ) in economies.iter_mut() {
            if nation.iso_num == player_iso {
                match crate::nexus::unlock_doctrine(
                    &mut world.nexus,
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

/// Global Strategic Chokepoints & Diplomatic Leader Memory ("Telefono rosso" dialer).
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
    let player_iso = world.player.iso();
    let Some(player) = player_nation(player_iso, economies) else {
        return;
    };
    let government = world.campaign.player_government;
    let progress = crate::nexus::evaluate_scenario_progress(
        &world.nexus,
        &world.mandate.council,
        &player,
        clock.day,
    );

    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let next_goal = world.mandate.council.scenario_won == Some(true);
        crate::theme::section_title(ui, format!("Scenario: {}", progress.title));
        ui.add(
            egui::Label::new(
                egui::RichText::new(if next_goal {
                    format!(
                        "Scenario vinto. Raggiungi il nuovo traguardo e tienilo per {} giorni: poi ne arriva un altro.",
                        crate::council::NEXT_GOAL_HOLD_DAYS
                    )
                } else {
                    world.nexus.scenario.summary().to_string()
                })
                    .size(13.0)
                    .color(crate::theme::TEXT_SECONDARY),
            )
            .wrap(),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&progress.goal_text)
                .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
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
            crate::theme::METER_HEIGHT,
        );
    });
    ui.add_space(7.0);

    let mut escort_target: Option<crate::nexus::ChokepointId> = None;
    let chokepoints_snap = world.nexus.chokepoints.clone();
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::theme::section_title(ui, "Stretti marittimi e corridoi energetici");
        ui.add_space(5.0);
        for cp in &chokepoints_snap {
            let status_color = match cp.status {
                crate::nexus::ChokepointStatus::Open => crate::theme::TEXT_MUTED,
                crate::nexus::ChokepointStatus::Tension => crate::theme::TEXT_WARN,
                crate::nexus::ChokepointStatus::Blockaded => crate::theme::TEXT_DANGER,
            };
            crate::theme::row().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(cp.id.name())
                            .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(if cp.persistent {
                            format!("{} · finché non intervieni", cp.status.label_it())
                        } else if cp.days_left > 0 {
                            format!("{} · {}g", cp.status.label_it(), cp.days_left)
                        } else {
                            cp.status.label_it().to_string()
                        })
                        .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                        .color(status_color),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if cp.status != crate::nexus::ChokepointStatus::Open
                            && !cp.convoys
                            && theme::button_enabled(
                                ui,
                                "Invia scorta navale",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                                government,
                            )
                            .clicked()
                            && government
                        {
                            escort_target = Some(cp.id);
                        }
                    });
                });
                ui.label(
                    egui::RichText::new(format!("{} · {}", cp.id.strategic_role(), cp.cause))
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
            ui.add_space(4.0);
        }
    });

    if let Some(cp_id) = escort_target {
        for (nation, mut econ) in economies.iter_mut() {
            if nation.iso_num == player_iso {
                match crate::nexus::escort_chokepoint(
                    &mut world.nexus,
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
    crate::theme::section()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::theme::section_title(ui, "Telefono rosso");
            ui.label(
                egui::RichText::new(
                    "I capi di stato ricordano patti mantenuti, crisi e attacchi: la fiducia pesa su trattati, vertici e crisi, e ogni mese le relazioni si adeguano. Apri una linea diretta per negoziare o rassicurare una cancelleria.",
                )
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add_space(5.0);
            for iso in major_isos {
                if iso == player_iso {
                    continue;
                }
                let name = crate::economy::nation_name(iso).unwrap_or(iso);
                let mem = world.nexus.memory_for(iso);
                let mem_color = if mem.trust >= 10.0 {
                    crate::theme::ACCENT_EMERALD
                } else if mem.trust <= -10.0 {
                    crate::theme::ACCENT_CRIMSON
                } else {
                    crate::theme::TEXT_PRIMARY
                };
                crate::theme::row()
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
                                    .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
                                    .color(mem_color),
                                );
                                ui.label(
                                    egui::RichText::new(crate::nexus::trust_effects(mem.trust))
                                        .size(12.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                if !mem.last_note.is_empty() {
                                    ui.label(
                                        egui::RichText::new(&mem.last_note)
                                            .size(12.0)
                                            .color(crate::theme::TEXT_MUTED),
                                    );
                                }
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let refusal = crate::nexus::council_call_refusal(
                                        &world.nexus, government, clock.day,
                                    );
                                    let response = theme::button_enabled(
                                        ui,
                                        "Chiama",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        refusal.is_none(),
                                    );
                                    let response = match &refusal {
                                        Some(reason) => response.on_disabled_hover_text(reason),
                                        None => response,
                                    };
                                    if response.clicked() && refusal.is_none() {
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
        let _ = crate::nexus::open_council_red_phone(
            &mut world.nexus,
            &player,
            Some(&iso),
            Some(&name),
            government,
            clock.day,
        );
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
    briefing: bool,
) {
    let player_iso = world.player.iso();
    let active = StateSubTab::ALL
        .iter()
        .position(|sub| *sub == state_ui.tab)
        .unwrap_or(0);
    if let Some(index) = theme::tab_bar(ui, &StateSubTab::ALL.map(StateSubTab::label), active) {
        sfx.play(SfxKind::UiClick);
        state_ui.tab = StateSubTab::ALL[index];
    }

    match state_ui.tab {
        StateSubTab::Doctrine => {
            draw_doctrine_tree(ui, clock, world, economies, notice, news, sfx);
            return;
        }
        StateSubTab::Chokepoints => {
            draw_chokepoints_and_memory(ui, clock, world, economies, notice, news, sfx);
            return;
        }
        StateSubTab::Changes => {
            draw_changes(ui, clock, world, economies);
            return;
        }
        StateSubTab::Overview => {}
    }

    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso);
    match selected {
        Some(nation) if nation.iso_num != player_iso => {
            crate::theme::section().show(ui, |ui| {
                ui.horizontal(|ui| {
                    crate::flags::draw_flag(ui, &nation.iso_num, 16.0);
                    ui.label(format!(
                        "{}: i dettagli esteri sono nella scheda a destra.",
                        nation.name
                    ));
                });
                if theme::button(
                    ui,
                    "Torna alla tua nazione",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                )
                .clicked()
                {
                    focus.selected = Some(player_iso.to_string());
                }
            });
        }
        Some(nation) => {
            if let Some(economy) = selected_economy {
                draw_nexus_overview_strip(ui, economy, clock, world, state_ui, sfx);
                draw_active_alerts(ui, economy, world, clock.day, tab, sfx);
                draw_council_strip(ui, world, economy, clock.day);
                ui.add_space(6.0);
                // Main objective (Promesse di legislatura) visible on the first screen (#140).
                draw_promises(
                    ui,
                    &world.mandate,
                    &world.campaign,
                    economy,
                    clock.day,
                    briefing,
                );
                if !world.mandate.objectives.is_empty() {
                    draw_mandate_objectives(ui, &world.mandate.objectives);
                }
                ui.add_space(6.0);
                draw_state_header_kpi(
                    ui,
                    economy,
                    &world.diplomacy,
                    world.campaign.player_government,
                );
                ui.add_space(6.0);
            } else {
                ui.label(format!("{} ({})", nation.name, nation.iso_num));
                ui.label("Dati economici non disponibili.");
            }
        }
        None => {
            ui.label("Dati della nazione non disponibili.");
        }
    }
    // Quick government overview strip for the player nation (web OverviewPanel:504-553).
    if is_player {
        if let Some(economy) = selected_economy {
            draw_overview_kpi_strip(ui, economy, tab, overlay, sfx);
            let mods = cabinet::compute_modifiers(economy);
            let head = cabinet::head_of_government(&economy.politicians);
            crate::theme::section().show(ui, |ui| {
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
                                    .size(12.0)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(person.full_name())
                                    .size(18.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(&person.ideology_label)
                                    .size(14.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.horizontal(|ui| {
                                let summary = if mods.active_scandals > 0 {
                                    format!("Scandali in corso: {}", mods.active_scandals)
                                } else {
                                    format!(
                                        "{}/{} ministri",
                                        mods.filled_ministries, mods.total_ministries
                                    )
                                };
                                ui.label(
                                    egui::RichText::new(summary)
                                        .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
                                        .color(if mods.active_scandals > 0 {
                                            crate::theme::ACCENT_CRIMSON
                                        } else {
                                            crate::theme::TEXT_SECONDARY
                                        }),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "· Competenza squadra {}/100",
                                        mods.avg_competence.round() as i32
                                    ))
                                    .size(13.0)
                                    .color(crate::theme::TEXT_MUTED),
                                );
                            });
                            if theme::button(
                                ui,
                                "Apri governo",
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
    if !is_player {
        if let Some((_, economy)) = economies
            .iter()
            .find(|(nation, _)| nation.iso_num == player_iso)
        {
            draw_promises(
                ui,
                &world.mandate,
                &world.campaign,
                economy,
                clock.day,
                briefing,
            );
        }
        if !world.mandate.objectives.is_empty() {
            draw_mandate_objectives(ui, &world.mandate.objectives);
        }
    }
    if let Some(closed) = &world.mandate.last_closed_mandate {
        crate::theme::section().show(ui, |ui| {
            crate::theme::section_title(ui, "Ultimo mandato concluso");
            ui.add(
                egui::Label::new(
                    egui::RichText::new(closed)
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        });
    }
    if let Some(economy) = selected_economy {
        draw_services_kpi(ui, economy);
        ui.add_space(6.0);
        draw_butterfly(ui, economy, &world.diplomacy, clock.day);
        ui.add_space(6.0);
        draw_history_sparklines(ui, economy);
    }
}
