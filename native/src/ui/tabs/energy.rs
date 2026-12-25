use super::*;

/// Plant construction metadata mirrored from web `PLANT_BLUEPRINTS` (same
/// values as `economy.rs::plant_blueprint`, which is private to that module).
pub(crate) struct PlantBuildOption {
    pub(crate) kind: &'static str,
    pub(crate) name: &'static str,
    pub(crate) capacity_gw: f64,
    pub(crate) cost_b: f64,
    pub(crate) build_days: u32,
    pub(crate) co2_per_gw: f64,
    pub(crate) color: &'static str,
    pub(crate) needs_fuel: bool,
    pub(crate) description: &'static str,
}

pub(crate) const PLANT_BUILD_OPTIONS: [PlantBuildOption; 6] = [
    PlantBuildOption {
        kind: "nuclear",
        name: "Centrale Nucleare SMR / Gen-IV",
        capacity_gw: 3.2,
        cost_b: 11.5,
        build_days: 420,
        co2_per_gw: 0.1,
        color: "#38bdf8",
        needs_fuel: false,
        description:
            "Altissima potenza stabile 24/7, zero emissioni, costo iniziale e tempi elevati.",
    },
    PlantBuildOption {
        kind: "solar",
        name: "Parco Fotovoltaico + Batterie",
        capacity_gw: 1.2,
        cost_b: 2.2,
        build_days: 90,
        co2_per_gw: 0.15,
        color: "#facc15",
        needs_fuel: false,
        description:
            "Veloce da installare, bassi costi operativi e apprezzata dagli ambientalisti.",
    },
    PlantBuildOption {
        kind: "wind",
        name: "Parco Eolico Offshore",
        capacity_gw: 1.6,
        cost_b: 3.4,
        build_days: 150,
        co2_per_gw: 0.12,
        color: "#34d399",
        needs_fuel: false,
        description: "Ottima capacità rinnovabile costante in mare aperto, zero carburante.",
    },
    PlantBuildOption {
        kind: "hydro",
        name: "Impianto Idroelettrico & Pompaggio",
        capacity_gw: 2.0,
        cost_b: 5.5,
        build_days: 240,
        co2_per_gw: 0.08,
        color: "#60a5fa",
        needs_fuel: false,
        description: "Energia pulita modulabile che stabilizza la rete elettrica nazionale.",
    },
    PlantBuildOption {
        kind: "gas",
        name: "Centrale a Ciclo Combinato (Gas)",
        capacity_gw: 1.8,
        cost_b: 2.8,
        build_days: 140,
        co2_per_gw: 3.4,
        color: "#fb923c",
        needs_fuel: true,
        description: "Costruzione rapida ed erogazione flessibile, ma esposta al prezzo del gas.",
    },
    PlantBuildOption {
        kind: "coal",
        name: "Centrale Termoelettrica a Carbone",
        capacity_gw: 2.2,
        cost_b: 2.0,
        build_days: 120,
        co2_per_gw: 7.8,
        color: "#94a3b8",
        needs_fuel: true,
        description:
            "Economica e potente, ma molto inquinante e osteggiata da giovani e ambientalisti.",
    },
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlantLineInfo {
    pub(crate) index: usize,
    pub(crate) kind: String,
    pub(crate) capacity_gw: f64,
    pub(crate) build_days_left: Option<u32>,
    pub(crate) label: String,
}

/// Parses the `plant_lines()` string format (`{index} {kind} {gw} GW
/// [cantiere {days}g]`) into a readable label for the Energy list and mix.
pub(crate) fn parse_plant_line(line: &str) -> Option<PlantLineInfo> {
    let mut parts = line.split_whitespace();
    let index = parts.next()?.parse::<usize>().ok()?;
    let kind = parts.next()?.to_string();
    let capacity_gw = parts.next()?.parse::<f64>().ok()?;
    let unit = parts.next()?;
    if unit != "GW" {
        return None;
    }
    let rest: Vec<&str> = parts.collect();
    let build_days_left = if rest.first() == Some(&"cantiere") {
        rest.get(1)?
            .strip_suffix('g')
            .and_then(|days| days.parse::<u32>().ok())
    } else {
        None
    };
    let kind_name = plant_kind_name(&kind);
    let label = match build_days_left {
        Some(days) => format!("{kind_name} · {capacity_gw:.1} GW · cantiere {days}g"),
        None => format!("{kind_name} · {capacity_gw:.1} GW"),
    };
    Some(PlantLineInfo {
        index,
        kind,
        capacity_gw,
        build_days_left,
        label,
    })
}

pub(crate) fn plant_kind_name(kind: &str) -> &'static str {
    match kind {
        "solare" => "Parco Solare",
        "eolico" => "Parco Eolico",
        "gas" => "Centrale a Gas",
        "idro" => "Impianto Idroelettrico",
        "carbone" => "Centrale a Carbone",
        "nucleare" => "Centrale Nucleare",
        _ => "Impianto",
    }
}

pub(crate) fn plant_kind_color(kind: &str) -> egui::Color32 {
    let hex = PLANT_BUILD_OPTIONS
        .iter()
        .find(|option| option.kind == kind)
        .map(|option| option.color)
        .unwrap_or("#94a3b8");
    parse_hex_color(hex, crate::theme::TEXT_MUTED)
}

/// Operational capacity per plant kind (building sites excluded), sorted by
/// capacity descending. Feeds the energy mix bar.
pub(crate) fn energy_mix(lines: &[String]) -> Vec<(String, f64)> {
    let mut totals: Vec<(String, f64)> = Vec::new();
    for line in lines {
        let Some(info) = parse_plant_line(line) else {
            continue;
        };
        if info.build_days_left.is_some() {
            continue;
        }
        if let Some(entry) = totals.iter_mut().find(|(kind, _)| *kind == info.kind) {
            entry.1 += info.capacity_gw;
        } else {
            totals.push((info.kind.clone(), info.capacity_gw));
        }
    }
    totals.sort_by(|left, right| right.1.total_cmp(&left.1));
    totals
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnergyStats {
    pub(crate) coverage_pct: i32,
    pub(crate) supply_gw: f64,
    pub(crate) demand_gw: f64,
    pub(crate) margin_gw: f64,
    pub(crate) price_idx: f64,
}

pub(crate) fn energy_stats(economy: &NationEconomy) -> EnergyStats {
    let supply_gw = economy.energy_supply_gw();
    let demand_gw = economy.energy_demand_gw();
    EnergyStats {
        coverage_pct: (economy.energy_reserve_ratio * 100.0).round() as i32,
        supply_gw,
        demand_gw,
        margin_gw: supply_gw - demand_gw,
        price_idx: economy.electricity_price_idx,
    }
}

pub(crate) fn energy_stat_tile(
    ui: &mut egui::Ui,
    label: &str,
    value: String,
    color: egui::Color32,
) {
    egui::Frame::new()
        .fill(crate::theme::ROW_DARK_BG)
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(10.5)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(egui::RichText::new(value).size(14.0).strong().color(color));
        });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_energy(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    let government = world.5.player_government;
    let Some(economy) = selected_economy else {
        if selected.is_some() {
            ui.label("Economia non ancora portata");
        } else {
            ui.label("Nessuna nazione selezionata");
        }
        opposition_notice(ui, government);
        return;
    };
    let stats = energy_stats(economy);
    let coverage_color = if stats.coverage_pct < 96 {
        crate::theme::TEXT_DANGER
    } else if stats.coverage_pct < 104 {
        crate::theme::TEXT_WARN
    } else {
        crate::theme::TEXT_OK
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Zap, 18.0, crate::theme::ACCENT_AMBER);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Rete Elettrica Nazionale")
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    let detail = if stats.margin_gw >= 0.0 {
                        format!("Margine di riserva sicuro (+{:.1} GW)", stats.margin_gw)
                    } else {
                        format!(
                            "ATTENZIONE: Deficit di {:.1} GW — le industrie stanno rallentando!",
                            stats.margin_gw.abs()
                        )
                    };
                    ui.label(
                        egui::RichText::new(detail)
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{}%", stats.coverage_pct))
                                .size(20.0)
                                .strong()
                                .color(coverage_color),
                        );
                        ui.label(
                            egui::RichText::new("COPERTURA")
                                .size(10.0)
                                .strong()
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                });
            });
            ui.add_space(6.0);
            ui.columns(3, |columns| {
                energy_stat_tile(
                    &mut columns[0],
                    "Produzione",
                    format!("{:.1} GW", stats.supply_gw),
                    crate::theme::TEXT_OK,
                );
                energy_stat_tile(
                    &mut columns[1],
                    "Domanda Rete",
                    format!("{:.1} GW", stats.demand_gw),
                    crate::theme::TEXT_WARN,
                );
                energy_stat_tile(
                    &mut columns[2],
                    "Prezzo Elettricità",
                    format!("idx {:.0}", stats.price_idx),
                    crate::theme::TEXT_PRIMARY,
                );
            });
            let buildings = economy.building_plants();
            if buildings > 0 {
                ui.label(
                    egui::RichText::new(format!("Cantieri energetici attivi: {buildings}"))
                        .size(11.0)
                        .color(crate::theme::TEXT_WARN),
                );
            }
            let lines = economy.plant_lines();
            let mix = energy_mix(&lines);
            if !mix.is_empty() {
                let total: f64 = mix.iter().map(|(_, gw)| *gw).sum();
                if total > 0.0 {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Mix energetico operativo")
                            .size(10.0)
                            .strong()
                            .color(crate::theme::TEXT_MUTED),
                    );
                    let width = ui.available_width().max(40.0);
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
                    let mut x = rect.left();
                    for (kind, gw) in &mix {
                        let segment = (rect.width() * (*gw as f32 / total as f32)).max(1.0);
                        let seg_rect = egui::Rect::from_min_max(
                            egui::pos2(x, rect.top()),
                            egui::pos2((x + segment).min(rect.right()), rect.bottom()),
                        );
                        ui.painter().rect_filled(
                            seg_rect,
                            egui::CornerRadius::same(2),
                            plant_kind_color(kind),
                        );
                        x += segment;
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (kind, gw) in &mix {
                            let name = plant_kind_name(kind);
                            let (dot_rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                3.5,
                                plant_kind_color(kind),
                            );
                            ui.label(
                                egui::RichText::new(format!("{name} {gw:.1} GW"))
                                    .size(10.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        }
                    });
                    let intermittent_gw: f64 = mix
                        .iter()
                        .filter(|(k, _)| matches!(k.as_str(), "solare" | "eolico"))
                        .map(|(_, gw)| *gw)
                        .sum();
                    let intermittent_share = intermittent_gw / total;
                    let baseload_pct = ((1.0 - intermittent_share) * 100.0).round() as i32;
                    let intermittent_pct = (intermittent_share * 100.0).round() as i32;
                    let has_storage = economy.has_law("green_grid_act") || economy.research_done[0];
                    let (derate, surcharge) =
                        crate::economy::intermittent_grid_penalty(intermittent_share, has_storage);
                    ui.label(
                        egui::RichText::new(format!(
                            "Carico base (Nucleare/Idro/Gas/Carbone): {baseload_pct}% · Intermittenti (Solare/Eolico): {intermittent_pct}%"
                        ))
                        .size(10.0)
                        .color(crate::theme::TEXT_MUTED),
                    );
                    if derate < 0.999 {
                        let loss_pct = ((1.0 - derate) * 100.0).round() as i32;
                        ui.label(
                            egui::RichText::new(format!(
                                "Attenzione intermittenza rete (-{loss_pct}% resa, +{surcharge:.0} pt prezzo): aggiungi Nucleare SMR/Idro oppure approva Transizione Verde/Smart Grid."
                            ))
                            .size(10.0)
                            .color(crate::theme::ACCENT_AMBER),
                        );
                    }
                    let all_nations = nation_slice(economies);
                    let (partner_rel, distressed) =
                        crate::economy::compute_partner_energy_reliability(
                            economy,
                            &all_nations,
                            &world.2,
                        );
                    let rel_pct = (partner_rel * 100.0).round() as i32;
                    let rel_color = if partner_rel >= 0.90 {
                        crate::theme::ACCENT_EMERALD
                    } else if partner_rel >= 0.72 {
                        crate::theme::ACCENT_AMBER
                    } else {
                        crate::theme::ACCENT_CRIMSON
                    };
                    let partner_count = economy.energy_partner_isos().len();
                    ui.label(
                        egui::RichText::new(if distressed > 0 {
                            format!(
                                "Fornitori energetici ({partner_count}): affidabilità {rel_pct}% · {distressed} partner in guerra/sanzioni/instabili!"
                            )
                        } else if partner_count == 0 {
                            format!(
                                "Nessun fornitore energetico dedicato (affidabilità mercato spot {rel_pct}%)."
                            )
                        } else {
                            format!(
                                "Fornitori energetici ({partner_count}): affidabilità {rel_pct}% (forniture stabili)"
                            )
                        })
                        .size(10.0)
                        .color(rel_color),
                    );
                }
            }
        });
    ui.add_space(6.0);
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    opposition_notice(ui, government);
    if !(government && is_player) {
        return;
    }
    let Some(player) = player_nation(economies) else {
        return;
    };
    let nuclear_locked = player_iso() == "380" && !player.has_law("nuclear_revival");
    let mut build_kind: Option<&'static str> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Costruisci Nuove Centrali (Visibili su Mappa e Globo)")
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            for option in &PLANT_BUILD_OPTIONS {
                let locked = option.kind == "nuclear" && nuclear_locked;
                let treasury_blocked = player.treasury_b <= -30.0;
                let enabled = !locked && !treasury_blocked;
                let border = if option.kind == "nuclear" && nuclear_locked {
                    crate::theme::OPPOSITION_BORDER
                } else {
                    crate::theme::ROW_DARK_BORDER
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) = ui.allocate_exact_size(
                                egui::vec2(9.0, 9.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                4.5,
                                parse_hex_color(option.color, crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(option.name)
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let reason = if locked || treasury_blocked {
                                        if locked {
                                            "Approva prima la legge sul nucleare (Piano Nucleare SMR)"
                                        } else {
                                            "Cassa oltre il limite di debito (-30 mld $)"
                                        }
                                    } else {
                                        ""
                                    };
                                    let button = theme::button_enabled(
                                        ui,
                                        "Costruisci",
                                        ButtonVariant::Primary,
                                        ButtonSize::Small,
                                        enabled,
                                    );
                                    let button = if reason.is_empty() {
                                        button.on_hover_text(format!(
                                            "{} · {:.1} GW · costo {} · cantiere {}g\n{}",
                                            option.name,
                                            option.capacity_gw,
                                            format_billions(option.cost_b),
                                            option.build_days,
                                            option.description
                                        ))
                                    } else {
                                        button.on_hover_text(format!(
                                            "Bloccato: {reason}\n{}",
                                            option.description
                                        ))
                                    };
                                    if button.clicked() && enabled {
                                        build_kind = Some(option.kind);
                                    }
                                },
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "+{:.1} GW",
                                    option.capacity_gw
                                ))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::TEXT_OK),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Costo: {}",
                                    format_billions(option.cost_b)
                                ))
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("Cantiere: {}g", option.build_days))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("CO2: {:.2}/GW", option.co2_per_gw))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            if option.needs_fuel {
                                ui.label(
                                    egui::RichText::new("Fossile")
                                        .size(10.5)
                                        .strong()
                                        .color(crate::theme::TEXT_WARN),
                                );
                            }
                        });
                        if option.kind == "nuclear" && nuclear_locked {
                            ui.horizontal(|ui| {
                                crate::icons::icon(
                                    ui,
                                    Icon::AlertTriangle,
                                    11.0,
                                    crate::theme::TEXT_WARN,
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Approva prima il \"Piano Nucleare SMR\" in Parlamento!",
                                    )
                                    .size(11.0)
                                    .color(crate::theme::TEXT_WARN),
                                );
                            });
                        }
                    });
                ui.add_space(4.0);
            }
        });
    if let Some(kind) = build_kind {
        notice.message = run_plant(
            &world.0, &world.2, &world.4, &world.5, clock, economies, kind,
        );
    }
    ui.add_space(6.0);
    let Some(economy) = player_nation(economies) else {
        return;
    };
    let lines = economy.plant_lines();
    let mut decommission_index: Option<usize> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("Impianti Energetici ({})", lines.len()))
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            if lines.is_empty() {
                ui.label(
                    egui::RichText::new("Nessun impianto presente.")
                        .size(11.5)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            for line in &lines {
                let Some(info) = parse_plant_line(line) else {
                    ui.label(line);
                    continue;
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                4.0,
                                plant_kind_color(&info.kind),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&info.label)
                                        .size(12.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                let status = if info.build_days_left.is_some() {
                                    "In costruzione".to_string()
                                } else {
                                    format!("{:.1} GW operativi", info.capacity_gw)
                                };
                                ui.label(
                                    egui::RichText::new(status)
                                        .size(10.5)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button(
                                        ui,
                                        "Dismetti",
                                        ButtonVariant::Danger,
                                        ButtonSize::Small,
                                    )
                                    .on_hover_text(if info.build_days_left.is_some() {
                                        "Annulla il cantiere (recupera il 40% del costo)"
                                    } else {
                                        "Dismetti l’impianto"
                                    })
                                    .clicked()
                                    {
                                        decommission_index = Some(info.index);
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(4.0);
            }
        });
    if let Some(index) = decommission_index {
        notice.message = run_decommission(
            &world.0, &world.2, &world.4, &world.5, clock, economies, index,
        );
    }
}
