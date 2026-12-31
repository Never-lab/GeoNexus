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

/// Sovereign credit rating & macro regime diagnostic for the redesigned
/// Ministry of Finance Economy dashboard. Balance and treasury weigh in proportion
/// to GDP. While markets remember a default (`DEFAULT_MEMORY_DAYS`) it stops at BBB,
/// and at BB while the treasury alarm is on (#220).
pub(crate) fn sovereign_credit_rating(
    economy: &NationEconomy,
    default_alarm: bool,
) -> (&'static str, egui::Color32, &'static str) {
    let balance_pct_gdp = economy.monthly_balance_b * 12.0 / economy.gdp_b.max(0.1) * 100.0;
    let (hard_floor, _, _) = mandate::default_thresholds(economy.gdp_b);
    let score = 100.0
        - (economy.debt_to_gdp_pct - 60.0).max(0.0) * 0.48
        - (economy.spread_bps - 75.0).max(0.0) * 0.16
        + economy.gdp_growth_pct * 5.0
        + balance_pct_gdp.clamp(-12.0, 4.0) * 4.0
        - (economy.treasury_b / hard_floor).clamp(0.0, 1.0) * 40.0;
    if default_alarm && score >= 26.0 {
        return (
            "BB",
            crate::theme::ACCENT_AMBER,
            "Allarme tesoreria attivo · rischio di default finché la cassa resta in rosso",
        );
    }
    if economy.recent_defaults > 0 && score >= 40.0 {
        return (
            "BBB",
            crate::theme::TEXT_WARN,
            "Un default recente limita il rating finché i mercati lo ricordano (10 anni)",
        );
    }
    if score >= 82.0 {
        (
            "AAA",
            crate::theme::TEXT_OK,
            "Solvibilità massima · rifinanziamento a basso costo",
        )
    } else if score >= 68.0 {
        (
            "AA",
            crate::theme::TEXT_OK,
            "Forte fiducia dei mercati · spread contenuto",
        )
    } else if score >= 54.0 {
        (
            "A",
            crate::theme::ACCENT_STEEL,
            "Stabile · vigilanza su deficit e riforme",
        )
    } else if score >= 40.0 {
        (
            "BBB",
            crate::theme::TEXT_WARN,
            "Investment grade sotto pressione · attenzione allo spread",
        )
    } else if score >= 26.0 {
        (
            "BB",
            crate::theme::ACCENT_AMBER,
            "Rischio speculativo · interessi elevati sul debito",
        )
    } else {
        (
            "CCC",
            crate::theme::TEXT_DANGER,
            "Allarme solvibilità · alto rischio crisi del debito",
        )
    }
}

pub(crate) fn macro_regime_diagnosis(economy: &NationEconomy) -> (&'static str, egui::Color32) {
    if economy.debt_to_gdp_pct > 155.0 && economy.spread_bps > 260.0 {
        ("Stress Fiscale", crate::theme::TEXT_DANGER)
    } else if economy.gdp_growth_pct < 0.0 && economy.inflation_pct >= 4.0 {
        ("Stagflazione", crate::theme::TEXT_DANGER)
    } else if economy.gdp_growth_pct < 0.0 {
        ("Recessione", crate::theme::ACCENT_CRIMSON)
    } else if economy.inflation_pct >= 4.5 {
        ("Surriscaldamento", crate::theme::TEXT_WARN)
    } else if economy.gdp_growth_pct >= 2.2 {
        ("Espansione", crate::theme::TEXT_OK)
    } else {
        ("Equilibrio", crate::theme::ACCENT_STEEL)
    }
}

/// Apply a quick-package percentage delta with 0.1-point precision so deltas
/// like `+0.5%` on `2.6%` yield `3.1%` instead of rounding to `3.0%` (#133).
pub(crate) fn apply_quick_package_delta(current: f64, delta: f64, min: f64, max: f64) -> f64 {
    (((current + delta) * 10.0).round() / 10.0).clamp(min, max)
}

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
    let mut changed_now = false;
    let mut commit = false;
    // Always keep IDENTICAL padding, corner radius, and 1px stroke width whether
    // below or over the Laffer peak so the slider track width/Y-offset NEVER
    // jumps underneath the pointer while dragging across the threshold.
    crate::theme::row().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            if let Some(peak) = laffer_peak {
                let text = if metrics.over_laffer {
                    crate::theme::LAFFER_OVER_TEXT
                } else {
                    crate::theme::TEXT_MUTED
                };
                let badge_text = if metrics.over_laffer {
                    format!("Oltre Laffer ({peak:.0}%)")
                } else {
                    format!("Picco Laffer {peak:.0}%")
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
                let badge = crate::theme::tag_frame()
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(badge_text)
                                .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                                .color(text),
                        );
                    });
                badge.response.on_hover_text(tooltip);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(&value_text)
                        .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                        .color(value_color),
                );
            });
        });
        let mut slider_rect = egui::Rect::NOTHING;
        let mut slider_drag_stopped = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let avail = ui.available_width();
            let can_dec = enabled && next > min + 1e-9;
            if theme::button_sized_surface(
                ui,
                "−",
                ButtonVariant::Secondary,
                ButtonSize::Small,
                egui::vec2(26.0, 24.0),
                can_dec,
            )
            .on_hover_text("Diminuisci di 0.5%")
            .clicked()
                && can_dec
            {
                next = apply_quick_package_delta(next, -0.5, min, max);
                changed_now = true;
            }
            let slider_w = (avail - 134.0).max(150.0);
            let slider_resp = ui
                .scope(|ui| {
                    ui.spacing_mut().slider_width = slider_w;
                    ui.add_enabled(
                        enabled,
                        egui::Slider::new(&mut next, min..=max)
                            .step_by(0.1)
                            .show_value(false),
                    )
                })
                .inner;
            slider_rect = slider_resp.rect;
            if enabled && slider_resp.changed() {
                next = ((next * 10.0).round() / 10.0).clamp(min, max);
                changed_now = true;
            }
            if slider_resp.drag_stopped() {
                slider_drag_stopped = true;
            }
            let can_inc = enabled && next < max - 1e-9;
            if theme::button_sized_surface(
                ui,
                "+",
                ButtonVariant::Secondary,
                ButtonSize::Small,
                egui::vec2(26.0, 24.0),
                can_inc,
            )
            .on_hover_text("Aumenta di 0.5%")
            .clicked()
                && can_inc
            {
                next = apply_quick_package_delta(next, 0.5, min, max);
                changed_now = true;
            }
            let drag_resp = ui.add_enabled(
                enabled,
                egui::DragValue::new(&mut next)
                    .range(min..=max)
                    .speed(0.1)
                    .fixed_decimals(1)
                    .suffix("%"),
            );
            if enabled && drag_resp.changed() {
                next = ((next * 10.0).round() / 10.0).clamp(min, max);
                changed_now = true;
            }
            if drag_resp.lost_focus() {
                slider_drag_stopped = true;
            }
        });
        if let Some(preview) = preview {
            preview(ui, next);
        }
        if let Some(peak_pct) = metrics.peak_pct {
            let full_w = ui.available_width().max(1.0);
            let (alloc_rect, bar_response) =
                ui.allocate_exact_size(egui::vec2(full_w, 8.0), egui::Sense::hover());
            let (bar_left, bar_right) = if slider_rect.width() > 24.0 {
                (slider_rect.left(), slider_rect.right())
            } else {
                (alloc_rect.left(), alloc_rect.right())
            };
            let bar_rect = egui::Rect::from_min_max(
                egui::pos2(bar_left, alloc_rect.center().y - 2.0),
                egui::pos2(bar_right, alloc_rect.center().y + 2.0),
            );
            ui.painter().rect_filled(
                bar_rect,
                egui::CornerRadius::same(2),
                crate::theme::LAFFER_BAR_OK,
            );
            let peak_x =
                bar_rect.left() + bar_rect.width() * (peak_pct as f32 / 100.0).clamp(0.0, 1.0);
            if peak_x < bar_rect.right() {
                let red_rect =
                    egui::Rect::from_min_max(egui::pos2(peak_x, bar_rect.top()), bar_rect.max);
                ui.painter()
                    .rect_filled(red_rect, 2, crate::theme::LAFFER_BAR_OVER_END);
            }
            let tick = egui::Rect::from_center_size(
                egui::pos2(peak_x, alloc_rect.center().y),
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
        // Fixed single-height status slot so crossing Laffer NEVER shifts row Y
        // coordinates underneath the mouse pointer while dragging.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 20.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                if metrics.over_laffer {
                    crate::icons::icon(
                        ui,
                        Icon::AlertTriangle,
                        13.0,
                        crate::theme::LAFFER_WARNING_TEXT,
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "Oltre il picco di Laffer: resa effettiva {:.1}% ({}% di efficienza)",
                                metrics.effective, metrics.efficiency_pct
                            ))
                            .size(12.0)
                            .color(crate::theme::LAFFER_WARNING_TEXT),
                        )
                        .truncate(),
                    );
                } else {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(hint)
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        )
                        .truncate(),
                    );
                }
            },
        );
        commit = enabled && (changed_now || slider_drag_stopped);
    });
    if (commit || changed_now) && (next - value).abs() > 1e-9 {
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
    let player_iso = world.player.iso();
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso);
    if !is_player {
        match selected_economy {
            Some(economy) => {
                crate::theme::section().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, &economy.iso_num, 16.0);
                        crate::theme::section_title(
                            ui,
                            format!("Conti pubblici · {} (estera)", economy.name),
                        );
                    });
                    ui.add_space(4.0);
                    ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                    ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                    ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                    ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                    ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                    ui.label(format!("Spread {:.0} pb", economy.spread_bps));
                    ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                    ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
                    ui.label(format!(
                        "Entrate {:.2} mld $ · Spese {:.2} mld $ · Interessi {:.2} mld $",
                        economy.monthly_revenue_b,
                        economy.monthly_expense_b,
                        economy.monthly_interest_b
                    ));
                });
            }
            None => {
                ui.label("Dati economici non disponibili.");
            }
        }
        opposition_notice(ui, world.campaign.player_government);
        return;
    }
    let Some(economy) = selected_economy else {
        ui.label("Dati economici non disponibili.");
        return;
    };
    let read_only = !world.campaign.player_government;
    if economy_ui.sub_tab != EconomySubTab::Chains {
        // Ministry of Finance strategic overview: Sovereign Credit Rating,
        // Macro Regime, visual Entrate vs Spese+Interessi budget bar.
        let (rating, rating_color, rating_hint) =
            sovereign_credit_rating(economy, mandate::default_alarm(&world.mandate, economy));
        let (regime, regime_color) = macro_regime_diagnosis(economy);
        let total_out = economy.monthly_expense_b + economy.monthly_interest_b;
        let interest_share_pct = if total_out > 0.01 {
            (economy.monthly_interest_b / total_out * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        crate::theme::section().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::theme::section_title(ui, "Conti pubblici");
                for (text, color) in [
                    (format!("Rating {rating}"), rating_color),
                    (regime.to_string(), regime_color),
                ] {
                    crate::theme::tag_frame().show(ui, |ui| {
                        ui.label(egui::RichText::new(text).size(12.0).color(color));
                    });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Interessi {interest_share_pct:.0}% delle uscite"
                        ))
                        .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                        .color(if interest_share_pct >= 18.0 {
                            crate::theme::TEXT_DANGER
                        } else {
                            crate::theme::TEXT_SECONDARY
                        }),
                    );
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(rating_hint)
                    .size(12.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            ui.columns(3, |columns| {
                crate::theme::stat(
                    &mut columns[0],
                    "Entrate al mese",
                    &crate::economy::format_billions(economy.monthly_revenue_b),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
                crate::theme::stat(
                    &mut columns[1],
                    "Spese e interessi",
                    &crate::economy::format_billions(total_out),
                    crate::theme::TEXT_PRIMARY,
                    Some(&format!(
                        "di cui interessi {}",
                        crate::economy::format_billions(economy.monthly_interest_b)
                    )),
                );
                crate::theme::stat(
                    &mut columns[2],
                    "Saldo mensile",
                    &crate::economy::format_signed_billions(economy.monthly_balance_b),
                    if economy.monthly_balance_b >= 0.0 {
                        crate::theme::TEXT_PRIMARY
                    } else {
                        crate::theme::TEXT_DANGER
                    },
                    Some(&format!(
                        "Cassa {}",
                        crate::economy::format_billions(economy.treasury_b)
                    )),
                );
            });
            ui.add_space(4.0);
            draw_budget_bars(ui, economy, total_out);
        });
    }
    // -----------------------------------------------------------------------
    // Macro Decision Packages (one-click strategic fiscal maneuvers before the
    // granular 13-slider spreadsheet view).
    // -----------------------------------------------------------------------
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            crate::theme::section_title(ui, "Manovre rapide");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("Prepara una bozza da confermare")
                        .size(12.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            });
        });
        ui.add_space(5.0);
        struct MacroPkg {
            title: &'static str,
            desc: &'static str,
            deltas: &'static [(&'static str, f64, f64, f64)],
        }
        let packages = [
            MacroPkg {
                title: "Crescita e imprese",
                desc: "IRPEF -2%, Imprese -2%, Infrastr. +0.5%",
                deltas: &[
                    ("income", -2.0, 10.0, 55.0),
                    ("corporate", -2.0, 8.0, 45.0),
                    ("infrastructure", 0.5, 1.0, 9.0),
                ],
            },
            MacroPkg {
                title: "Scudo anti-spread",
                desc: "IVA +1%, Imprese +1%, Welfare -0.8%",
                deltas: &[
                    ("vat", 1.0, 5.0, 30.0),
                    ("corporate", 1.0, 8.0, 45.0),
                    ("welfare", -0.8, 3.0, 19.0),
                ],
            },
            MacroPkg {
                title: "Scudo bollette",
                desc: "Accise -5%, IVA -1%, Patrim. +1.5%",
                deltas: &[
                    ("excise", -5.0, 0.0, 45.0),
                    ("vat", -1.0, 5.0, 30.0),
                    ("wealth", 1.5, 0.0, 15.0),
                ],
            },
            MacroPkg {
                title: "Spinta AI e difesa",
                desc: "Ricerca +1.0%, Difesa +0.8%, Accise +2%",
                deltas: &[
                    ("research", 1.0, 0.5, 7.0),
                    ("defense", 0.8, 0.5, 10.0),
                    ("excise", 2.0, 0.0, 45.0),
                ],
            },
        ];
        let current_val = |field: &str| -> f64 {
            match field {
                "income" => economy.income_tax(),
                "corporate" => economy.corporate_tax(),
                "vat" => economy.vat_tax(),
                "excise" => economy.energy_excise(),
                "tariffs" => economy.tariffs(),
                "wealth" => economy.wealth_tax(),
                "healthcare" => economy.budget_healthcare(),
                "welfare" => economy.budget_welfare(),
                "education" => economy.budget_education(),
                "infrastructure" => economy.budget_infrastructure(),
                "defense" => economy.budget_defense(),
                "research" => economy.budget_research(),
                "security" => economy.budget_security_value(),
                _ => 0.0,
            }
        };
        for row in packages.chunks(2) {
            ui.columns(2, |cols| {
                for (idx, pkg) in row.iter().enumerate() {
                    let col = &mut cols[idx];
                    let width = col.available_width();
                    let (rect, resp) = crate::theme::tile(col, egui::vec2(width, 52.0));
                    let font = |size| crate::theme::font_ui_regular(col.ctx(), size);
                    col.painter().text(
                        rect.left_top() + egui::vec2(12.0, 8.0),
                        egui::Align2::LEFT_TOP,
                        pkg.title,
                        font(14.0),
                        crate::theme::TEXT_PRIMARY,
                    );
                    col.painter().text(
                        rect.left_bottom() + egui::vec2(12.0, -8.0),
                        egui::Align2::LEFT_BOTTOM,
                        pkg.desc,
                        font(12.0),
                        crate::theme::TEXT_SECONDARY,
                    );
                    if !read_only && resp.clicked() {
                        economy_ui.draft.clear();
                        for &(field, delta, min, max) in pkg.deltas {
                            let target =
                                apply_quick_package_delta(current_val(field), delta, min, max);
                            economy_ui.draft.set(field, target);
                        }
                        notice.message = format!(
                            "Pacchetto '{}' caricato in bozza: controlla l'impatto e conferma.",
                            pkg.title
                        );
                    }
                }
            });
            ui.add_space(4.0);
        }
    });
    ui.add_space(4.0);
    let adv_label = if economy_ui.show_advanced_sliders {
        "Chiudi tasse, spesa e filiere"
    } else {
        "Apri tasse, spesa e filiere"
    };
    if theme::button(ui, adv_label, ButtonVariant::Secondary, ButtonSize::Medium).clicked() {
        economy_ui.show_advanced_sliders = !economy_ui.show_advanced_sliders;
    }
    if economy_ui.show_advanced_sliders {
        ui.add_space(8.0);
        const LEDGERS: [EconomySubTab; 3] = [
            EconomySubTab::Taxes,
            EconomySubTab::Spend,
            EconomySubTab::Chains,
        ];
        let active = LEDGERS
            .iter()
            .position(|tab| *tab == economy_ui.sub_tab)
            .unwrap_or(0);
        if let Some(index) = theme::tab_bar(ui, &["Tasse", "Spesa", "Filiere"], active) {
            economy_ui.sub_tab = LEDGERS[index];
        }
    }
    if read_only && economy_ui.sub_tab != EconomySubTab::Chains {
        ui.label(
            egui::RichText::new(
                "Sei all’Opposizione: puoi monitorare i conti pubblici, ma solo il Governo può modificare tasse e spesa.",
            )
            .size(12.0)
            .color(crate::theme::ACCENT_AMBER),
        );
    }
    if economy_ui.show_advanced_sliders && economy_ui.sub_tab != EconomySubTab::Chains {
        crate::theme::section().show(ui, |ui| {
            ui.columns(3, |columns| {
                columns[0].label(
                    egui::RichText::new("Debito Pubblico / PIL")
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                columns[0].label(
                    egui::RichText::new(format!("{:.1}%", economy.debt_to_gdp_pct))
                        .size(16.0)
                        .color(if economy.debt_to_gdp_pct > 130.0 {
                            crate::theme::ACCENT_AMBER
                        } else {
                            crate::theme::TEXT_PRIMARY
                        }),
                );
                columns[1].label(
                    egui::RichText::new("Spread Titoli di Stato")
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                columns[1].label(
                    egui::RichText::new(format!("{:.0} pb", economy.spread_bps))
                        .size(16.0)
                        .color(if economy.spread_bps > 200.0 {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::ACCENT_STEEL
                        }),
                );
                columns[2].label(
                    egui::RichText::new("Bilancia Comm./mese")
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                columns[2].label(
                    egui::RichText::new(crate::economy::format_signed_billions(
                        economy.trade_balance_b,
                    ))
                    .size(15.0)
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
    if economy_ui.show_advanced_sliders {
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
                    let mut preview_cb = |ui: &mut egui::Ui, candidate: f64| {
                        let line = preview_tax_change(economy, field, candidate)
                            .map(|preview| {
                                format!(
                                "Gettito: {} · Saldo {:+.2}B/m · Consenso {:+.1} · Infl. {:+.2}",
                                format_billions(preview.revenue_b),
                                preview.balance_delta_b,
                                preview.approval_delta_pt,
                                preview.inflation_delta_pt,
                            )
                            })
                            .or_else(|| {
                                estimated_tax_revenue_b(economy, field).map(|revenue| {
                                    format!("Gettito stimato: {}", format_billions(revenue))
                                })
                            });
                        if let Some(line) = line {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(line)
                                        .size(12.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                )
                                .truncate(),
                            );
                        }
                    };
                    if let Some(updated) = economy_slider_row(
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
                    ) {
                        if !read_only {
                            economy_ui.draft.set(field, updated);
                        }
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
                    let mut preview_cb = |ui: &mut egui::Ui, candidate: f64| {
                        let text = if let Some(preview) =
                            crate::economy::preview_budget_change(economy, field, candidate)
                        {
                            if (candidate - current).abs() > 0.005 {
                                format!(
                                    "Costo stimato: {}/m · Saldo {:+.2}B/m · Consenso {:+.1}",
                                    format_billions(preview.revenue_b),
                                    preview.balance_delta_b,
                                    preview.approval_delta_pt
                                )
                            } else {
                                format!(
                                    "Spesa attuale: {}/m ({current:.1}% PIL)",
                                    format_billions(monthly_cost)
                                )
                            }
                        } else {
                            format!(
                                "Spesa attuale: {}/m ({current:.1}% PIL)",
                                format_billions(monthly_cost)
                            )
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .size(12.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            )
                            .truncate(),
                        );
                    };
                    if let Some(updated) = economy_slider_row(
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
                    ) {
                        if !read_only {
                            economy_ui.draft.set(field, updated);
                        }
                    }
                }
                // Issue #10: selectable active national research program card.
                ui.add_space(6.0);
                crate::theme::section().show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Programma di ricerca")
                            .size(12.0)
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.label(
                        egui::RichText::new(
                            "Solo il programma selezionato accumula punti ricerca ogni mese.",
                        )
                        .size(12.0)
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
                        crate::theme::row().selected(is_active).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(
                                            crate::economy::RESEARCH_PROGRAM_NAMES[idx],
                                        )
                                        .size(12.0)
                                        .color(
                                            if is_active {
                                                crate::theme::SELECTED_TEXT
                                            } else {
                                                crate::theme::TEXT_PRIMARY
                                            },
                                        ),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            crate::economy::RESEARCH_PROGRAM_EFFECTS[idx],
                                        )
                                        .size(12.0)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if done {
                                            ui.label(
                                                egui::RichText::new("Completato")
                                                    .size(12.0)
                                                    .color(crate::theme::ACCENT_EMERALD),
                                            );
                                        } else if is_active {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Attivo · {:.0}/{:.0}",
                                                    progress, thresh
                                                ))
                                                .size(12.0)
                                                .color(crate::theme::ACCENT_BRASS),
                                            );
                                        } else {
                                            let btn = theme::button_enabled(
                                                ui,
                                                &format!("Attiva ({:.0}/{:.0})", progress, thresh),
                                                ButtonVariant::Secondary,
                                                ButtonSize::Small,
                                                !read_only,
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
                            player_iso,
                            &mut nations,
                            next_idx,
                            world.campaign.player_government,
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
                .size(12.0)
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
                    let global = world.market.prices[res];
                    let ratio = if bal.demand > 0.0 {
                        bal.production / bal.demand
                    } else {
                        1.0
                    };
                    crate::theme::row().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            resource_dot(ui, meta.color);
                            ui.label(
                                egui::RichText::new(meta.name)
                                    .size(13.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Prezzo {:.0}",
                                            bal.local_price_idx.round()
                                        ))
                                        .size(12.0)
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
                                                "Carenza {:.0}%",
                                                bal.shortage_pct
                                            ))
                                            .size(12.0)
                                            .color(crate::theme::TEXT_CRITICAL),
                                        );
                                    } else if bal.net_export > 0.0 {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Export +{:.0}",
                                                bal.net_export
                                            ))
                                            .size(12.0)
                                            .color(crate::theme::TEXT_OK),
                                        );
                                    } else {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Import {:.0}",
                                                bal.net_export
                                            ))
                                            .size(12.0)
                                            .color(crate::theme::TEXT_SECONDARY),
                                        );
                                    }
                                },
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Prod: {:.0} / Dom: {:.0} {}",
                                    bal.production, bal.demand, meta.unit
                                ))
                                .size(12.0)
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Mercato globale: {:.0}",
                                            global
                                        ))
                                        .size(12.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                    );
                                },
                            );
                        });
                        let bar_width = (ui.available_width() - 2.0).max(1.0);
                        let (bar_rect, _) = ui
                            .allocate_exact_size(egui::vec2(bar_width, 5.0), egui::Sense::hover());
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
                            crate::theme::METER_NEUTRAL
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
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                    ui.add_space(4.0);
                }
            }
        }
    }
    let _ = (clock, notice, news);
}

/// What the maneuver does beyond the sum of its lines, so the total adds up (#223).
pub(crate) fn maneuver_extra_lines(forecast: &crate::economy::ManeuverForecast) -> Vec<String> {
    let mut lines = Vec::new();
    if forecast.approval_cap_cut_pt != 0.0 {
        lines.push(format!(
            "Tetto di ±{:.0} pt al consenso delle voci: {:+.2}",
            crate::economy::MANEUVER_APPROVAL_CAP,
            forecast.approval_cap_cut_pt
        ));
    }
    if forecast.is_shock() {
        let cap = crate::economy::MANEUVER_SHOCK_APPROVAL_CAP;
        lines.push(format!(
            "Effetto d’urto (proteste, evasione, interessi): Saldo {:+.2}B/m · Consenso {:+.2}{}",
            forecast.shock_balance_b,
            forecast.shock_approval_pt,
            if forecast.shock_approval_pt <= -cap {
                " (al tetto)"
            } else {
                ""
            }
        ));
    }
    lines
}

/// Pinned Economy maneuver confirmation dock rendered above the drawer footer
/// whenever the player has staged fiscal draft changes, so the summary, CP cost,
/// and confirm button stay reachable while scrolling through all 13 levers (#133).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_economy_maneuver_dock(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    economy_ui: &mut EconomyUiState,
) {
    let player_iso = world.player.iso();
    let changes = economy_ui.draft.changes(economy);
    if changes.is_empty() {
        return;
    }
    let read_only = !world.campaign.player_government;
    let recent = economy.recent_maneuvers(clock.day);
    let cp_cost = maneuver_cp_cost(changes.len(), recent);
    let forecast = crate::economy::forecast_maneuver(economy, &changes);
    let committed_cp = crate::laws::committed_bill_cp(economy);
    let free_cp = (economy.political_capital - committed_cp).max(0.0);
    let cp_note = if committed_cp > 0.0 {
        format!(" · {committed_cp:.0} CP iter ({free_cp:.0} liberi)")
    } else {
        format!(" · hai {:.0} CP", economy.political_capital)
    };
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Bozza della manovra ({})", changes.len()))
                .size(12.0)
                .color(crate::theme::ACCENT_BRASS),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("Costo {:.0} CP{cp_note}", cp_cost))
                    .size(12.0)
                    .color(if economy.political_capital < cp_cost {
                        crate::theme::TEXT_DANGER
                    } else if committed_cp > 0.0 && free_cp < cp_cost {
                        crate::theme::TEXT_WARN
                    } else {
                        crate::theme::TEXT_PRIMARY
                    }),
            );
        });
    });
    egui::ScrollArea::vertical()
        .id_salt("economy_maneuver_dock_changes")
        .max_height(46.0)
        .show(ui, |ui| {
            for change in &changes {
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {:.1}% → {:.1}% · Saldo {:+.2}B/m · Consenso {:+.2}{}",
                        change.label,
                        change.from,
                        change.to,
                        change.preview.balance_delta_b,
                        change.preview.approval_delta_pt,
                        if change.preview.inflation_delta_pt.abs() > 0.005 {
                            format!(" · Infl. {:+.2}", change.preview.inflation_delta_pt)
                        } else {
                            String::new()
                        }
                    ))
                    .size(11.5)
                    .color(crate::theme::TEXT_SECONDARY),
                );
            }
        });
    for line in maneuver_extra_lines(&forecast) {
        ui.label(
            egui::RichText::new(line)
                .size(11.5)
                .color(crate::theme::TEXT_WARN),
        );
    }
    let mut total = format!(
        "Totale: Saldo {:+.2}B/m · Consenso {:+.2} pt · Inflazione {:+.2} pt",
        forecast.balance_delta_b, forecast.approval_delta_pt, forecast.inflation_delta_pt
    );
    if forecast.is_shock() {
        total.push_str(&format!(
            " · Tensioni {:+.1} · Stabilità {:+.1}",
            forecast.unrest_delta_pt, forecast.stability_delta_pt
        ));
    }
    ui.label(
        egui::RichText::new(total)
            .size(12.0)
            .color(if forecast.is_shock() {
                crate::theme::TEXT_WARN
            } else {
                crate::theme::TEXT_PRIMARY
            }),
    );
    if forecast.shock_months > 0 {
        ui.label(
            egui::RichText::new(format!(
                "Stangata: per circa {} mesi, in calo, crescita fino a {:+.2}% e consenso fino a {:+.1} pt",
                forecast.shock_months, forecast.lasting_growth_pt, forecast.lasting_approval_pt
            ))
            .size(12.0)
            .color(crate::theme::TEXT_WARN),
        );
    }
    let window = crate::economy::MANEUVER_WINDOW_DAYS;
    ui.label(
        egui::RichText::new(if recent > 0 {
            format!(
                "Manovre negli ultimi {window} giorni: {recent}. Questa costa {} volte i CP normali.",
                recent + 1
            )
        } else {
            format!("Un’altra manovra entro {window} giorni costerà il doppio dei CP.")
        })
        .size(12.0)
        .color(if recent > 0 {
            crate::theme::TEXT_WARN
        } else {
            crate::theme::TEXT_MUTED
        }),
    );
    let can_confirm = !read_only && economy.political_capital >= cp_cost;
    ui.horizontal(|ui| {
        if theme::button_enabled(
            ui,
            "Conferma manovra",
            ButtonVariant::Primary,
            ButtonSize::Small,
            can_confirm,
        )
        .clicked()
            && can_confirm
        {
            let mut nations = nation_slice(economies);
            match confirm_tax_maneuver(
                player_iso,
                &mut nations,
                &world.market,
                &world.wars,
                &world.diplomacy,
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
}

/// Revenue against spending on one scale; interest is the darker tail.
fn draw_budget_bars(ui: &mut egui::Ui, economy: &NationEconomy, total_out: f64) {
    const HEIGHT: f32 = 6.0;
    let max_b = economy.monthly_revenue_b.max(total_out).max(1.0);
    let width = ui.available_width().max(100.0);
    let bars = [
        [
            (economy.monthly_revenue_b, crate::theme::ACCENT_STEEL),
            (0.0, crate::theme::ACCENT_STEEL),
        ],
        [
            (economy.monthly_expense_b, crate::theme::METER_NEUTRAL),
            (economy.monthly_interest_b, crate::theme::ACCENT_AMBER),
        ],
    ];
    for parts in bars {
        let (track, _) = ui.allocate_exact_size(egui::vec2(width, HEIGHT), egui::Sense::hover());
        ui.painter().rect_filled(track, 2.0, crate::theme::BG_INPUT);
        let mut left = track.left();
        for (value, color) in parts {
            let part = track.width() * (value / max_b).clamp(0.0, 1.0) as f32;
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(left, track.top()),
                    egui::vec2(part.min(track.right() - left), HEIGHT),
                ),
                2.0,
                color,
            );
            left += part;
        }
    }
}
