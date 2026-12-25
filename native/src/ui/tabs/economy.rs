use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn resource_dot(ui: &mut egui::Ui, color: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same(3),
        parse_hex_color(color, crate::theme::TEXT_SECONDARY),
    );
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LafferMetrics {
    pub(crate) over_laffer: bool,
    pub(crate) effective: f64,
    pub(crate) efficiency_pct: i32,
    pub(crate) peak_pct: Option<f64>,
}

/// Web `EconomyPanel.tsx` Laffer metrics for one tax slider. `peak == None`
/// (energy excise) leaves the slider plain: effective = value, no peak bar.
pub(crate) fn laffer_row_metrics(
    value: f64,
    min: f64,
    max: f64,
    peak: Option<f64>,
) -> LafferMetrics {
    match peak {
        Some(peak) => {
            let over_laffer = value > peak;
            let effective = laffer_rate(value, peak);
            let efficiency_pct = if value > 0.0 {
                (effective / value * 100.0).round() as i32
            } else {
                100
            };
            let span = max - min;
            let peak_pct = if span > 0.0 {
                (((peak - min) / span) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            LafferMetrics {
                over_laffer,
                effective,
                efficiency_pct,
                peak_pct: Some(peak_pct),
            }
        }
        None => LafferMetrics {
            over_laffer: false,
            effective: value,
            efficiency_pct: 100,
            peak_pct: None,
        },
    }
}

type SliderPreview<'a> = &'a mut dyn FnMut(&mut egui::Ui, f64);

#[allow(clippy::too_many_arguments)]
pub(crate) fn economy_slider_row(
    ui: &mut egui::Ui,
    label: &str,
    hint: &str,
    value: f64,
    min: f64,
    max: f64,
    enabled: bool,
    value_text: String,
    value_color: egui::Color32,
    laffer_peak: Option<f64>,
    preview: Option<SliderPreview<'_>>,
) -> Option<f64> {
    let metrics = laffer_row_metrics(value, min, max, laffer_peak);
    let mut next = value;
    let mut commit = false;
    let mut frame = egui::Frame::new();
    if metrics.over_laffer {
        frame = frame
            .fill(crate::theme::LAFFER_ROW_OVER_BG)
            .stroke(egui::Stroke::new(1.0, crate::theme::LAFFER_ROW_OVER_BORDER))
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(9, 7));
    }
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(12.5)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            if let Some(peak) = laffer_peak {
                let (bg, border, text) = if metrics.over_laffer {
                    (
                        crate::theme::LAFFER_OVER_BG,
                        crate::theme::LAFFER_OVER_BORDER,
                        crate::theme::LAFFER_OVER_TEXT,
                    )
                } else {
                    (
                        crate::theme::LAFFER_OK_BG,
                        crate::theme::LAFFER_OK_BORDER,
                        crate::theme::LAFFER_OK_TEXT,
                    )
                };
                let badge_text = if metrics.over_laffer {
                    format!("Oltre Laffer ({peak:.0}%)")
                } else {
                    format!("Picco Laffer {peak:.0}%)")
                };
                let tooltip = if metrics.over_laffer {
                    format!(
                        "Aliquota oltre la soglia Laffer ({peak:.0}%): resa fiscale effettiva {:.1}% ({}%)",
                        metrics.effective, metrics.efficiency_pct
                    )
                } else {
                    format!(
                        "Soglia curva di Laffer: oltre il {peak:.0}% crescono evasione ed erosione della base imponibile"
                    )
                };
                let badge = egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(badge_text)
                                .size(9.5)
                                .strong()
                                .color(text),
                        );
                    });
                badge.response.on_hover_text(tooltip);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(&value_text)
                        .size(11.5)
                        .strong()
                        .color(value_color),
                );
            });
        });
        let response = ui.add_enabled(
            enabled,
            egui::Slider::new(&mut next, min..=max)
                .step_by(0.5)
                .show_value(false),
        );
        if let Some(preview) = preview {
            preview(ui, next);
        }
        if let Some(peak_pct) = metrics.peak_pct {
            let width = ui.available_width().max(1.0);
            let (track_rect, bar_response) =
                ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
            let bar_rect = egui::Rect::from_min_max(
                egui::pos2(track_rect.left(), track_rect.center().y - 2.0),
                egui::pos2(track_rect.right(), track_rect.center().y + 2.0),
            );
            ui.painter().rect_filled(
                bar_rect,
                egui::CornerRadius::same(2),
                crate::theme::LAFFER_BAR_OK,
            );
            let peak_x = bar_rect.left() + bar_rect.width() * (peak_pct as f32 / 100.0).clamp(0.0, 1.0);
            if peak_x < bar_rect.right() {
                let red_rect =
                    egui::Rect::from_min_max(egui::pos2(peak_x, bar_rect.top()), bar_rect.max);
                let shape = theme::horizontal_stops_shape(
                    red_rect,
                    egui::CornerRadius {
                        nw: 0,
                        sw: 0,
                        ne: 2,
                        se: 2,
                    },
                    &[
                        (0.0, crate::theme::LAFFER_BAR_OVER_START),
                        (1.0, crate::theme::LAFFER_BAR_OVER_END),
                    ],
                );
                ui.painter().add(shape);
            }
            let tick = egui::Rect::from_center_size(
                egui::pos2(peak_x, track_rect.center().y),
                egui::vec2(2.0, 8.0),
            );
            ui.painter().rect_filled(
                tick,
                egui::CornerRadius::same(1),
                crate::theme::LAFFER_BAR_TICK,
            );
            let peak_label = laffer_peak.unwrap_or(0.0);
            bar_response.on_hover_text(format!(
                "Zona ottimale fino al {peak_label:.0}% · Rendimenti decrescenti oltre {peak_label:.0}%"
            ));
        }
        if metrics.over_laffer {
            ui.horizontal(|ui| {
                crate::icons::icon(
                    ui,
                    Icon::AlertTriangle,
                    12.0,
                    crate::theme::LAFFER_WARNING_TEXT,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Oltre il picco di Laffer: resa effettiva {:.1}% ({}% di efficienza) — evasione, contrazione economica e proteste.",
                            metrics.effective, metrics.efficiency_pct
                        ))
                        .size(11.0)
                        .color(crate::theme::LAFFER_WARNING_TEXT),
                    )
                    .wrap(),
                );
            });
        } else {
            ui.label(
                egui::RichText::new(hint)
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
            );
        }
        commit = enabled && ((response.changed() && !response.dragged()) || response.drag_stopped());
    });
    if commit && (next - value).abs() > 1e-9 {
        Some(next)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_economy(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    economy_ui: &mut EconomyUiState,
) {
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    if !is_player {
        match selected_economy {
            Some(economy) => {
                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
                ui.label(format!(
                    "Entrate {:.2} mld $ · Spese {:.2} mld $ · Interessi {:.2} mld $",
                    economy.monthly_revenue_b,
                    economy.monthly_expense_b,
                    economy.monthly_interest_b
                ));
            }
            None => {
                ui.label("Economia non ancora portata");
            }
        }
        opposition_notice(ui, world.5.player_government);
        return;
    }
    let Some(economy) = selected_economy else {
        ui.label("Economia non ancora portata");
        return;
    };
    let read_only = !world.5.player_government;
    if economy_ui.sub_tab != EconomySubTab::Chains {
        // Fiscal summary header (web EconomyPanel:71-114).
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.columns(3, |columns| {
                    columns[0].label(
                        egui::RichText::new("Entrate / mese")
                            .size(10.0)
                            .strong()
                            .color(crate::theme::TEXT_MUTED),
                    );
                    columns[0].label(
                        egui::RichText::new(format!(
                            "+{}",
                            crate::economy::format_billions(economy.monthly_revenue_b)
                        ))
                        .size(15.0)
                        .strong()
                        .color(crate::theme::ACCENT_EMERALD),
                    );
                    columns[1].label(
                        egui::RichText::new("Spese + Interessi")
                            .size(10.0)
                            .strong()
                            .color(crate::theme::TEXT_MUTED),
                    );
                    columns[1].label(
                        egui::RichText::new(format!(
                            "-{}",
                            crate::economy::format_billions(
                                economy.monthly_expense_b + economy.monthly_interest_b
                            )
                        ))
                        .size(15.0)
                        .strong()
                        .color(crate::theme::ACCENT_CRIMSON),
                    );
                    columns[1].label(
                        egui::RichText::new(format!(
                            "di cui interessi {}",
                            crate::economy::format_billions(economy.monthly_interest_b)
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                    columns[2].label(
                        egui::RichText::new("Saldo Mensile")
                            .size(10.0)
                            .strong()
                            .color(crate::theme::TEXT_MUTED),
                    );
                    columns[2].label(
                        egui::RichText::new(crate::economy::format_signed_billions(
                            economy.monthly_balance_b,
                        ))
                        .size(15.0)
                        .strong()
                        .color(if economy.monthly_balance_b >= 0.0 {
                            crate::theme::ACCENT_EMERALD
                        } else {
                            crate::theme::ACCENT_CRIMSON
                        }),
                    );
                    columns[2].label(
                        egui::RichText::new(format!(
                            "Cassa: {}",
                            crate::economy::format_billions(economy.treasury_b)
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                });
            });
        ui.add_space(4.0);
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        for (tab, label) in [
            (EconomySubTab::Taxes, "Tasse"),
            (EconomySubTab::Spend, "Spesa"),
            (EconomySubTab::Chains, "Filiere"),
        ] {
            if theme::segmented_button(ui, label, economy_ui.sub_tab == tab, true).clicked() {
                economy_ui.sub_tab = tab;
            }
        }
    });
    if read_only && economy_ui.sub_tab != EconomySubTab::Chains {
        ui.label(
            egui::RichText::new(
                "Sei all’Opposizione: puoi monitorare i conti pubblici, ma solo il Governo può modificare tasse e spesa.",
            )
            .size(11.5)
            .color(crate::theme::ACCENT_AMBER),
        );
    }
    if economy_ui.sub_tab != EconomySubTab::Chains {
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.columns(3, |columns| {
                    columns[0].label(
                        egui::RichText::new("Debito Pubblico / PIL")
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    columns[0].label(
                        egui::RichText::new(format!("{:.1}%", economy.debt_to_gdp_pct))
                            .size(16.0)
                            .strong()
                            .color(if economy.debt_to_gdp_pct > 130.0 {
                                crate::theme::ACCENT_AMBER
                            } else {
                                crate::theme::TEXT_PRIMARY
                            }),
                    );
                    columns[1].label(
                        egui::RichText::new("Spread Titoli di Stato")
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    columns[1].label(
                        egui::RichText::new(format!("{:.0} bps", economy.spread_bps))
                            .size(16.0)
                            .strong()
                            .color(if economy.spread_bps > 200.0 {
                                crate::theme::ACCENT_CRIMSON
                            } else {
                                crate::theme::ACCENT_STEEL
                            }),
                    );
                    columns[2].label(
                        egui::RichText::new("Bilancia Comm./mese")
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    columns[2].label(
                        egui::RichText::new(crate::economy::format_signed_billions(
                            economy.trade_balance_b,
                        ))
                        .size(15.0)
                        .strong()
                        .color(if economy.trade_balance_b >= 0.0 {
                            crate::theme::ACCENT_EMERALD
                        } else {
                            crate::theme::ACCENT_CRIMSON
                        }),
                    );
                });
            });
        ui.add_space(4.0);
    }
    match economy_ui.sub_tab {
        EconomySubTab::Taxes => {
            let rows: [(&str, &str, f64, f64, f64, &str, &str); 6] = [
                (
                    "IRPEF / Redditi",
                    "Colpisce Ceto Medio e Operai; principale fonte di gettito.",
                    economy.income_tax(),
                    10.0,
                    55.0,
                    "income",
                    "",
                ),
                (
                    "Imposte Imprese",
                    "Impatta Imprenditori, investimenti e crescita del PIL.",
                    economy.corporate_tax(),
                    8.0,
                    45.0,
                    "corporate",
                    "",
                ),
                (
                    "IVA / Consumi",
                    "Aumenta subito i prezzi (inflazione) e pesa sulle famiglie.",
                    economy.vat_tax(),
                    5.0,
                    30.0,
                    "vat",
                    "",
                ),
                (
                    "Accise Energia",
                    "Frena CO2 ma rincara bollette, trasporti e agricoltura.",
                    economy.energy_excise(),
                    0.0,
                    45.0,
                    "excise",
                    "",
                ),
                (
                    "Dazi Doganali",
                    "Protegge agricoltori e fabbriche locali ma aumenta inflazione.",
                    economy.tariffs(),
                    0.0,
                    40.0,
                    "tariffs",
                    "",
                ),
                (
                    "Patrimoniale Grandi Capitali",
                    "Gradita a Operai/Giovani, malvista dalla Finanza.",
                    economy.wealth_tax(),
                    0.0,
                    15.0,
                    "wealth",
                    "",
                ),
            ];
            for (label, hint, current, min, max, field, _) in rows {
                let laffer_peak = LAFFER_PEAKS.for_key(field);
                let shown = economy_ui
                    .draft
                    .target(field)
                    .map(|value| value.clamp(min, max))
                    .unwrap_or(current);
                let over = laffer_row_metrics(shown, min, max, laffer_peak).over_laffer;
                let value_text = if (shown - current).abs() > 0.005 {
                    format!("{shown:.1}% (bozza)")
                } else {
                    format!("{current:.1}%")
                };
                let mut draft = economy_ui.draft.clone();
                let mut preview_cb = |ui: &mut egui::Ui, candidate: f64| {
                    if !read_only {
                        draft.set(field, candidate);
                    }
                    let line = preview_tax_change(economy, field, candidate)
                        .map(|preview| {
                            format!(
                                "Gettito stimato: {} | Saldo {:+.2} mld $/mese | Consenso {:+.1} pt | Inflazione {:+.2} pt{}",
                                format_billions(preview.revenue_b),
                                preview.balance_delta_b,
                                preview.approval_delta_pt,
                                preview.inflation_delta_pt,
                                if preview.over_laffer {
                                    " | oltre soglia Laffer"
                                } else {
                                    ""
                                }
                            )
                        })
                        .or_else(|| {
                            estimated_tax_revenue_b(economy, field).map(|revenue| {
                                format!("Gettito stimato: {}", format_billions(revenue))
                            })
                        });
                    if let Some(line) = line {
                        ui.label(
                            egui::RichText::new(line)
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                    }
                };
                let _ = economy_slider_row(
                    ui,
                    label,
                    hint,
                    shown,
                    min,
                    max,
                    !read_only,
                    value_text,
                    if over {
                        crate::theme::LAFFER_OVER_VALUE
                    } else {
                        crate::theme::LAFFER_OK_VALUE
                    },
                    laffer_peak,
                    Some(&mut preview_cb),
                );
                if !read_only {
                    economy_ui.draft = draft;
                }
            }
        }
        EconomySubTab::Spend => {
            let rows: [(&str, &str, f64, f64, f64, &str); 7] = [
                (
                    "Sanità Pubblica",
                    "Qualità ospedali, consenso Pensionati e Famiglie.",
                    economy.budget_healthcare(),
                    2.0,
                    13.0,
                    "healthcare",
                ),
                (
                    "Pensioni & Welfare",
                    "Rete sociale, consenso Pensionati e Operai.",
                    economy.budget_welfare(),
                    3.0,
                    19.0,
                    "welfare",
                ),
                (
                    "Istruzione & Università",
                    "Produttività futura, consenso Giovani.",
                    economy.budget_education(),
                    1.5,
                    9.0,
                    "education",
                ),
                (
                    "Infrastrutture & Trasporti",
                    "Moltiplicatore crescita PIL e logistica.",
                    economy.budget_infrastructure(),
                    1.0,
                    9.0,
                    "infrastructure",
                ),
                (
                    "Difesa & Sicurezza Nazionale",
                    "Forza militare, impegni NATO e industria difesa.",
                    economy.budget_defense(),
                    0.5,
                    10.0,
                    "defense",
                ),
                (
                    "Ricerca, Chip & Transizione Verde",
                    "Spinta Alta Tecnologia, tagli CO2 e Ambientalisti.",
                    economy.budget_research(),
                    0.5,
                    7.0,
                    "research",
                ),
                (
                    "Ordine Pubblico & Giustizia",
                    "Riduce disordini e stabilizza le istituzioni.",
                    economy.budget_security_value(),
                    0.5,
                    5.0,
                    "security",
                ),
            ];
            for (label, hint, current, min, max, field) in rows {
                let shown = economy_ui
                    .draft
                    .target(field)
                    .map(|value| value.clamp(min, max))
                    .unwrap_or(current);
                let monthly_cost = (economy.gdp_b * (shown / 100.0)) / 12.0;
                let value_text = if (shown - current).abs() > 0.005 {
                    format!(
                        "{shown:.1}% ({}/m · bozza)",
                        crate::economy::format_billions(monthly_cost)
                    )
                } else {
                    format!(
                        "{current:.1}% ({}/m)",
                        crate::economy::format_billions(monthly_cost)
                    )
                };
                let mut draft = economy_ui.draft.clone();
                let mut preview_cb = |ui: &mut egui::Ui, candidate: f64| {
                    if !read_only {
                        draft.set(field, candidate);
                    }
                    if let Some(preview) =
                        crate::economy::preview_budget_change(economy, field, candidate)
                    {
                        if (candidate - current).abs() > 0.005 {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Costo stimato: {}/m | Saldo {:+.2} mld $/mese | Consenso {:+.1} pt",
                                    format_billions(preview.revenue_b),
                                    preview.balance_delta_b,
                                    preview.approval_delta_pt
                                ))
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        }
                    }
                };
                let _ = economy_slider_row(
                    ui,
                    label,
                    hint,
                    shown,
                    min,
                    max,
                    !read_only,
                    value_text,
                    crate::theme::ACCENT_EMERALD,
                    None,
                    Some(&mut preview_cb),
                );
                if !read_only {
                    economy_ui.draft = draft;
                }
            }
            // Issue #10: selectable active national research program card.
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_LG))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("PROGRAMMA DI RICERCA ATTIVO")
                            .size(10.5)
                            .strong()
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.label(
                        egui::RichText::new(
                            "Solo il programma selezionato accumula punti ricerca ogni mese.",
                        )
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);
                    let active_idx = economy.effective_active_research();
                    let mut chosen_research: Option<usize> = None;
                    for idx in 0..3 {
                        let done = economy.research_done[idx];
                        let is_active = !done && active_idx == Some(idx);
                        let progress = economy.research[idx];
                        let thresh = crate::economy::RESEARCH_THRESHOLDS[idx];
                        let frac = (progress / thresh).clamp(0.0, 1.0) as f32;
                        egui::Frame::new()
                            .fill(if is_active {
                                crate::theme::SELECTED_BG
                            } else {
                                crate::theme::BG_INPUT_DARK
                            })
                            .stroke(egui::Stroke::new(
                                1.0,
                                if is_active {
                                    crate::theme::SELECTED_BORDER
                                } else {
                                    crate::theme::BORDER_SUBTLE
                                },
                            ))
                            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                crate::economy::RESEARCH_PROGRAM_NAMES[idx],
                                            )
                                            .size(11.5)
                                            .strong()
                                            .color(if is_active {
                                                crate::theme::SELECTED_TEXT
                                            } else {
                                                crate::theme::TEXT_PRIMARY
                                            }),
                                        );
                                        ui.label(
                                            egui::RichText::new(
                                                crate::economy::RESEARCH_PROGRAM_EFFECTS[idx],
                                            )
                                            .size(10.0)
                                            .color(crate::theme::TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if done {
                                                ui.label(
                                                    egui::RichText::new("Completato")
                                                        .size(10.5)
                                                        .strong()
                                                        .color(crate::theme::ACCENT_EMERALD),
                                                );
                                            } else if is_active {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "Attivo · {:.0}/{:.0}",
                                                        progress, thresh
                                                    ))
                                                    .size(10.5)
                                                    .strong()
                                                    .color(crate::theme::ACCENT_BRASS),
                                                );
                                            } else {
                                                let btn = ui
                                                    .add_enabled(
                                                        !read_only,
                                                        egui::Button::new(format!(
                                                            "Attiva ({:.0}/{:.0})",
                                                            progress, thresh
                                                        )),
                                                    )
                                                    .on_disabled_hover_text(
                                                        "Solo il Governo può cambiare programma di ricerca",
                                                    );
                                                if btn.clicked() {
                                                    chosen_research = Some(idx);
                                                }
                                            }
                                        },
                                    );
                                });
                                ui.add_space(3.0);
                                theme::meter(
                                    ui,
                                    frac,
                                    if done {
                                        crate::theme::ACCENT_EMERALD
                                    } else if is_active {
                                        crate::theme::ACCENT_BRASS
                                    } else {
                                        crate::theme::ACCENT_STEEL
                                    },
                                    0.0,
                                    4.0,
                                );
                            });
                        ui.add_space(3.0);
                    }
                    if let Some(next_idx) = chosen_research {
                        let mut nations = nation_slice(economies);
                        match crate::economy::set_player_active_research(
                            &mut nations,
                            next_idx,
                            world.5.player_government,
                        ) {
                            Ok(msg) => {
                                write_back(economies, &nations);
                                notice.message = msg;
                            }
                            Err(err) => {
                                notice.message = err;
                            }
                        }
                    }
                });
        }
        EconomySubTab::Chains => {
            ui.label(
                egui::RichText::new(
                    "Le filiere sono interconnesse: la carenza di Energia o Gas & Petrolio riduce la produzione di Manifattura, Chip e Servizi e fa salire i prezzi.",
                )
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
            let input_names = |res: usize| -> String {
                crate::economy::RESOURCE_META[res]
                    .inputs
                    .iter()
                    .map(|(input, _)| crate::economy::RESOURCE_META[*input].name)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            for res in crate::economy::RESOURCE_ORDER {
                let meta = &crate::economy::RESOURCE_META[res];
                let bal = economy.resource(res);
                let global = world.0.prices[res];
                let ratio = if bal.demand > 0.0 {
                    bal.production / bal.demand
                } else {
                    1.0
                };
                let frame = egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if bal.shortage_pct > 8.0 {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_LG))
                    .inner_margin(egui::Margin::symmetric(10, 8));
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        resource_dot(ui, meta.color);
                        ui.label(
                            egui::RichText::new(meta.name)
                                .size(12.5)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Prezzo {:.0}",
                                    bal.local_price_idx.round()
                                ))
                                .size(11.0)
                                .color(
                                    if bal.local_price_idx > 115.0 {
                                        crate::theme::ACCENT_CRIMSON
                                    } else {
                                        crate::theme::TEXT_SECONDARY
                                    },
                                ),
                            );
                            if bal.shortage_pct > 5.0 {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "CARENZA -{:.0}%",
                                        bal.shortage_pct
                                    ))
                                    .size(10.0)
                                    .strong()
                                    .color(crate::theme::TEXT_CRITICAL),
                                );
                            } else if bal.net_export > 0.0 {
                                ui.label(
                                    egui::RichText::new(format!("EXPORT +{:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::TEXT_OK),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!("IMPORT {:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Prod: {:.0} / Dom: {:.0} {}",
                                bal.production, bal.demand, meta.unit
                            ))
                            .size(11.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("Mercato globale: {:.0}", global))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    });
                    let bar_width = (ui.available_width() - 2.0).max(1.0);
                    let (bar_rect, _) =
                        ui.allocate_exact_size(egui::vec2(bar_width, 5.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        bar_rect,
                        egui::CornerRadius::same(2),
                        egui::Color32::from_rgba_unmultiplied(148, 163, 184, 40),
                    );
                    let fraction = (ratio * 80.0).clamp(4.0, 100.0) / 100.0;
                    let mut fill = bar_rect;
                    fill.set_width(bar_rect.width() * fraction as f32);
                    let fill_color = if bal.shortage_pct > 8.0 {
                        crate::theme::ACCENT_CRIMSON
                    } else {
                        parse_hex_color(meta.color, crate::theme::ACCENT_BRASS)
                    };
                    ui.painter()
                        .rect_filled(fill, egui::CornerRadius::same(2), fill_color);
                    let names = input_names(res);
                    let text = if names.is_empty() {
                        meta.description.to_string()
                    } else {
                        format!("Richiede: {names} · {}", meta.description)
                    };
                    ui.label(
                        egui::RichText::new(text)
                            .size(11.0)
                            .color(crate::theme::TEXT_MUTED),
                    );
                });
                ui.add_space(4.0);
            }
        }
    }
    // Unified Budget Maneuver confirmation card (visible across Taxes & Spend).
    if economy_ui.sub_tab != EconomySubTab::Chains {
        let changes = if economy_ui.draft.is_empty() {
            Vec::new()
        } else {
            economy_ui.draft.changes(economy)
        };
        if !changes.is_empty() {
            let cp_cost = maneuver_cp_cost(changes.len());
            let total_balance: f64 = changes
                .iter()
                .map(|change| change.preview.balance_delta_b)
                .sum();
            let total_approval: f64 = changes
                .iter()
                .map(|change| change.preview.approval_delta_pt)
                .sum();
            let total_inflation: f64 = changes
                .iter()
                .map(|change| change.preview.inflation_delta_pt)
                .sum();
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Bozza Manovra di Bilancio (Tasse & Spesa)")
                            .size(12.0)
                            .strong()
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    for change in &changes {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {:.1}% -> {:.1}% · Saldo {:+.2} mld $/mese · Consenso {:+.1} pt{}",
                                change.label,
                                change.from,
                                change.to,
                                change.preview.balance_delta_b,
                                change.preview.approval_delta_pt,
                                if change.preview.inflation_delta_pt.abs() > 0.005 {
                                    format!(" · Inflazione {:+.2} pt", change.preview.inflation_delta_pt)
                                } else {
                                    String::new()
                                }
                            ))
                            .size(10.5)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    }
                    ui.label(
                        egui::RichText::new(format!(
                            "Totale: Saldo {:+.2} mld $/mese · Consenso {:+.1} pt · Inflazione {:+.2} pt · Costo {:.0} CP",
                            total_balance, total_approval, total_inflation, cp_cost
                        ))
                        .size(11.0)
                        .color(crate::theme::TEXT_PRIMARY),
                    );
                    let can_confirm = !read_only && economy.political_capital >= cp_cost;
                    ui.horizontal(|ui| {
                        if theme::button_enabled(
                            ui,
                            "Conferma Manovra",
                            ButtonVariant::Primary,
                            ButtonSize::Small,
                            can_confirm,
                        )
                        .clicked()
                            && can_confirm
                        {
                            let mut nations = nation_slice(economies);
                            match confirm_tax_maneuver(
                                &mut nations,
                                &world.0,
                                &world.2,
                                &world.4,
                                clock.day,
                                &economy_ui.draft,
                                !read_only,
                            ) {
                                Ok(outcome) => {
                                    news.push_draft(&outcome.news);
                                    write_back(economies, &nations);
                                    economy_ui.draft.clear();
                                    notice.message = outcome.message;
                                    evaluate_mandate_after_fiscal(world, economies, clock, news);
                                }
                                Err(message) => notice.message = message,
                            }
                        }
                        if theme::button(
                            ui,
                            "Annulla bozza",
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            economy_ui.draft.clear();
                            notice.message = "Bozza della Manovra annullata.".into();
                        }
                    });
                });
        }
    }
}
