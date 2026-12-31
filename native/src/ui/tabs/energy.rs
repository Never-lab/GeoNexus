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
        color: "#8fb4c9",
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
        color: "#d9b95f",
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
        color: "#6ea87d",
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
        color: "#5c86ad",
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
        color: "#b87a52",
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
        color: "#737e8a",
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
    let normalized = match kind {
        "solare" => "solar",
        "eolico" => "wind",
        "idro" => "hydro",
        "carbone" => "coal",
        "nucleare" => "nuclear",
        other => other,
    };
    let hex = PLANT_BUILD_OPTIONS
        .iter()
        .find(|option| option.kind == normalized)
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
    pub(crate) own_gw: f64,
    pub(crate) import_gw: f64,
    /// Doctrines, contracts and decrees; negative when a crisis takes reserve away.
    pub(crate) bonus_gw: f64,
    /// Sum of the three parts above.
    pub(crate) available_gw: f64,
    pub(crate) demand_gw: f64,
    pub(crate) margin_gw: f64,
    pub(crate) price_idx: f64,
}

pub(crate) fn energy_stats(economy: &NationEconomy) -> EnergyStats {
    let import_gw = economy.energy_import_gw();
    let available_gw = economy.energy_available_gw();
    let demand_gw = economy.energy_demand_gw();
    EnergyStats {
        coverage_pct: (economy.energy_reserve_ratio * 100.0).round() as i32,
        own_gw: economy.energy_supply_gw() - import_gw,
        import_gw,
        bonus_gw: economy.energy_bonus_gw(),
        available_gw,
        demand_gw,
        margin_gw: available_gw - demand_gw,
        price_idx: economy.electricity_price_idx,
    }
}

/// The simulation slows growth down only below full coverage: so does the text (#222).
pub(crate) fn energy_verdict(economy: &NationEconomy) -> (String, egui::Color32) {
    let margin = energy_stats(economy).margin_gw;
    if economy.energy_reserve_ratio < 1.0 {
        (
            format!(
                "Deficit di {:.2} GW: le industrie stanno rallentando",
                margin.abs()
            ),
            crate::theme::TEXT_WARN,
        )
    } else if economy.energy_reserve_ratio > 1.0 {
        (
            format!("Margine di riserva +{margin:.2} GW"),
            crate::theme::TEXT_SECONDARY,
        )
    } else {
        (
            "Rete in equilibrio: la disponibilità copre appena la domanda".into(),
            crate::theme::TEXT_SECONDARY,
        )
    }
}

/// A decommission asked by the player and not yet confirmed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PendingDecommission {
    pub(crate) index: usize,
    /// The preview depends on the season and on the grid: it is redone every day.
    pub(crate) day: u32,
    pub(crate) preview: crate::economy::DecommissionPreview,
}

impl PendingDecommission {
    /// Another game loaded meanwhile may have a different plant in the same place.
    fn is_for(&self, info: &PlantLineInfo) -> bool {
        self.index == info.index
            && self.preview.building == info.build_days_left.is_some()
            && (self.preview.capacity_gw - info.capacity_gw).abs() < 0.051
    }

    pub(crate) fn text(&self) -> String {
        let preview = &self.preview;
        if preview.building {
            format!(
                "Annullare il cantiere da {:.1} GW? Recuperi {} dei fondi spesi.",
                preview.capacity_gw,
                crate::economy::format_billions(preview.refund_b)
            )
        } else {
            format!(
                "Dismettere l’impianto? Perdi {:.1} GW e la copertura passa da {:.0}% a {:.0}%. Non si recupera nulla.",
                preview.capacity_gw,
                preview.coverage_before * 100.0,
                preview.coverage_after * 100.0
            )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PlantListAction {
    /// First click: only asks for confirmation.
    Ask(usize),
    Confirm(usize),
    Cancel,
}

#[derive(Clone, Debug)]
struct RegionEnergySlot {
    name: String,
    lat: f32,
    lon: f32,
    base_slots: u8,
    max_slots: u8,
    used_slots: usize,
}

fn player_energy_regions(
    economy: &NationEconomy,
    province_index: Option<&crate::map::ProvinceIndex>,
) -> Vec<RegionEnergySlot> {
    let mut regions = Vec::new();
    if let (Some(idx), Some(iso2)) = (
        province_index,
        crate::cities::iso_num_to_iso2(&economy.iso_num),
    ) {
        let mut seen = std::collections::HashSet::new();
        for p in &idx.provinces {
            if !p.iso2.eq_ignore_ascii_case(iso2) {
                continue;
            }
            let trimmed = p.name.trim();
            if trimmed.is_empty() || !seen.insert(trimmed.to_lowercase()) {
                continue;
            }
            let (_, lat, lon, area) = crate::map::province_anchor(p);
            let base = crate::economy::base_region_slots(trimmed, area);
            let max_slots = economy.region_max_slots(trimmed, base);
            let used_slots = economy.region_used_slots(trimmed);
            regions.push(RegionEnergySlot {
                name: trimmed.to_string(),
                lat,
                lon,
                base_slots: base,
                max_slots,
                used_slots,
            });
        }
    }
    regions.sort_by(|a, b| {
        b.max_slots
            .cmp(&a.max_slots)
            .then_with(|| a.name.cmp(&b.name))
    });
    regions.truncate(24);
    if regions.is_empty() {
        let fallback_name = if economy.capital.is_empty() {
            "Distretto Centrale".to_string()
        } else {
            format!("Regione {}", economy.capital)
        };
        let base = 5;
        regions.push(RegionEnergySlot {
            max_slots: economy.region_max_slots(&fallback_name, base),
            used_slots: economy.region_used_slots(&fallback_name),
            name: fallback_name,
            lat: economy.lat as f32,
            lon: economy.lon as f32,
            base_slots: base,
        });
    }
    regions
}

/// List of the player's plants. It only reports the click: nothing changes here.
pub(crate) fn draw_plant_list(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    pending: Option<&PendingDecommission>,
) -> Option<PlantListAction> {
    let lines = economy.plant_lines();
    let mut action = None;
    crate::theme::section().show(ui, |ui| {
        crate::theme::section_title(ui, format!("Impianti ({})", lines.len()));
        ui.add_space(4.0);
        if lines.is_empty() {
            ui.label(
                egui::RichText::new("Nessun impianto presente.")
                    .size(12.0)
                    .color(crate::theme::TEXT_MUTED),
            );
        }
        for line in &lines {
            let Some(info) = parse_plant_line(line) else {
                ui.label(line);
                continue;
            };
            crate::theme::row().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(
                        dot_rect.center(),
                        4.0,
                        plant_kind_color(&info.kind),
                    );
                    ui.vertical(|ui| {
                        let title_line = match economy.plant_region(info.index) {
                            Some(reg) => format!("{} · {}", info.label, reg),
                            None => info.label.clone(),
                        };
                        ui.label(
                            egui::RichText::new(title_line)
                                .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        if info.build_days_left.is_some() {
                            ui.label(
                                egui::RichText::new("In costruzione")
                                    .size(12.0)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::button(ui, "Dismetti", ButtonVariant::Ghost, ButtonSize::Small)
                            .on_hover_text(if info.build_days_left.is_some() {
                                "Annulla il cantiere: prima vedi quanto recuperi"
                            } else {
                                "Dismetti l’impianto: prima vedi che cosa perdi"
                            })
                            .clicked()
                        {
                            action = Some(PlantListAction::Ask(info.index));
                        }
                    });
                });
            });
            if let Some(pending) = pending.filter(|pending| pending.is_for(&info)) {
                crate::theme::notice(crate::theme::ACCENT_CRIMSON).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(pending.text())
                            .size(13.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if theme::button(ui, "Conferma", ButtonVariant::Danger, ButtonSize::Small)
                            .clicked()
                        {
                            action = Some(PlantListAction::Confirm(info.index));
                        }
                        if theme::button(
                            ui,
                            "Mantieni",
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            action = Some(PlantListAction::Cancel);
                        }
                    });
                });
            }
            ui.add_space(4.0);
        }
    });
    action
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
    news: &mut NewsLog,
    placement: &mut PlantPlacementState,
    land_index: Option<&crate::countries::CountryLandIndex>,
    province_index: Option<&crate::map::ProvinceIndex>,
    tab: &mut UiTab,
    politics_ui: &mut PoliticsUiState,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let player_iso = world.player.iso();
    let government = world.campaign.player_government;
    let Some(economy) = selected_economy else {
        ui.label("Dati energetici non disponibili.");
        opposition_notice(ui, government);
        return;
    };
    let is_foreign = economy.iso_num != player_iso;
    let stats = energy_stats(economy);
    let coverage_color = hud_value_color(energy_chip_state(economy.energy_reserve_ratio));
    crate::theme::section()
        .show(ui, |ui| {
            if is_foreign {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    crate::flags::draw_flag(ui, &economy.iso_num, 16.0);
                    crate::theme::section_title(
                        ui,
                        format!("Rete elettrica · {} (estera)", economy.name),
                    );
                });
            } else {
                crate::theme::section_title(ui, "Rete elettrica nazionale");
            }
            let (verdict, verdict_color) = energy_verdict(economy);
            ui.label(egui::RichText::new(verdict).size(13.0).color(verdict_color));
            ui.add_space(6.0);
            ui.columns(4, |columns| {
                let figures = [
                    ("Copertura", format!("{}%", stats.coverage_pct), coverage_color),
                    (
                        "Disponibile",
                        format!("{:.1} GW", stats.available_gw),
                        crate::theme::TEXT_PRIMARY,
                    ),
                    (
                        "Domanda",
                        format!("{:.1} GW", stats.demand_gw),
                        crate::theme::TEXT_PRIMARY,
                    ),
                    (
                        "Indice prezzo",
                        format!("{:.0}", stats.price_idx),
                        crate::theme::TEXT_PRIMARY,
                    ),
                ];
                for (column, (label, value, color)) in columns.iter_mut().zip(figures) {
                    crate::theme::stat(column, label, &value, color, None);
                }
            });
            ui.label(
                egui::RichText::new(format!(
                    "Produzione propria {:.2} · importazioni {:+.2} · bonus di dottrine, contratti e decreti {:+.2} = {:.2} GW",
                    stats.own_gw, stats.import_gw, stats.bonus_gw, stats.available_gw
                ))
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
            );
            ui.add_space(6.0);
            let buildings = economy.building_plants();
            if buildings > 0 {
                ui.label(
                    egui::RichText::new(format!("Cantieri energetici attivi: {buildings}"))
                        .size(12.0)
                        .color(crate::theme::TEXT_WARN),
                );
            }
            for power in &economy.emergency_power {
                ui.label(
                    egui::RichText::new(format!(
                        "Fornitura temporanea: +{:.2} GW ancora per {} giorni ({})",
                        power.gw, power.days_left, power.source
                    ))
                    .size(12.0)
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
                        egui::RichText::new("Mix energetico")
                            .size(12.0)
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
                                    .size(12.0)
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
                            "Carico base {baseload_pct}% · Fonti intermittenti {intermittent_pct}%"
                        ))
                        .size(12.0)
                        .color(crate::theme::TEXT_MUTED),
                    );
                    if derate < 0.999 {
                        let loss_pct = ((1.0 - derate) * 100.0).round() as i32;
                        ui.label(
                            egui::RichText::new(format!(
                                "Intermittenza della rete: resa -{loss_pct}%, prezzo +{surcharge:.0} pt. Aggiungi nucleare o idroelettrico, oppure approva la transizione verde."
                            ))
                            .size(12.0)
                            .color(crate::theme::ACCENT_AMBER),
                        );
                    }
                    // Only clone actual energy partner nations (3-8) instead of all 173 every frame.
                    let partner_isos = economy.energy_partner_isos();
                    let partner_nations: Vec<NationEconomy> = economies
                        .iter()
                        .filter(|(n, _)| partner_isos.iter().any(|p| p == &n.iso_num))
                        .map(|(_, e)| e.clone())
                        .collect();
                    let (partner_rel, distressed) =
                        crate::economy::compute_partner_energy_reliability(
                            economy,
                            &partner_nations,
                            &world.wars,
                        );
                    let rel_pct = (partner_rel * 100.0).round() as i32;
                    let rel_color = if partner_rel >= 0.90 {
                        crate::theme::TEXT_MUTED
                    } else if partner_rel >= 0.72 {
                        crate::theme::ACCENT_AMBER
                    } else {
                        crate::theme::ACCENT_CRIMSON
                    };
                    let partner_count = economy.energy_partner_isos().len();
                    ui.label(
                        egui::RichText::new(if distressed > 0 {
                            format!(
                                "Fornitori energetici ({partner_count}): affidabilità {rel_pct}% · {distressed} in crisi"
                            )
                        } else if partner_count == 0 {
                            format!(
                                "Nessun fornitore energetico dedicato (affidabilità mercato spot {rel_pct}%)."
                            )
                        } else {
                            format!(
                                "Fornitori energetici ({partner_count}): affidabilità {rel_pct}%"
                            )
                        })
                        .size(12.0)
                        .color(rel_color),
                    );
                }
            }
        });
    ui.add_space(6.0);
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso);
    opposition_notice(ui, government);
    if !(government && is_player) {
        return;
    }
    let Some(player) = player_nation(player_iso, economies) else {
        return;
    };
    let nuclear_locked = player_iso == "380" && !player.has_law("nuclear_revival");
    let regions = player_energy_regions(&player, province_index);
    let selected_region_name = placement
        .selected_region
        .clone()
        .filter(|r| regions.iter().any(|reg| reg.name == *r))
        .unwrap_or_else(|| regions[0].name.clone());
    placement.selected_region = Some(selected_region_name.clone());
    let active_region = regions
        .iter()
        .find(|r| r.name == selected_region_name)
        .cloned()
        .unwrap_or_else(|| regions[0].clone());

    let mut expand_request: Option<(String, u8)> = None;
    // Regional building slots panel (1..=10 slots per region + grid expansion).
    crate::theme::section()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::theme::section_title(ui, "Regione di costruzione");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let full = active_region.used_slots >= active_region.max_slots as usize;
                    ui.label(
                        egui::RichText::new(format!(
                            "{} di {} slot occupati (massimo {})",
                            active_region.used_slots,
                            active_region.max_slots,
                            crate::economy::MAX_REGION_SLOTS
                        ))
                        .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
                        .color(if full {
                            crate::theme::TEXT_WARN
                        } else {
                            crate::theme::TEXT_MUTED
                        }),
                    );
                });
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                theme::combo(ui, "energy_region_picker", &format!("{} ({}/{})", active_region.name, active_region.used_slots, active_region.max_slots), 235.0, |ui| {
                        for reg in &regions {
                            let label = format!(
                                "{} · {}/{} slot",
                                reg.name, reg.used_slots, reg.max_slots
                            );
                            if ui
                                .selectable_label(reg.name == active_region.name, label)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                placement.selected_region = Some(reg.name.clone());
                            }
                        }
                    });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can_expand = active_region.max_slots < crate::economy::MAX_REGION_SLOTS
                        && player.political_capital >= crate::economy::REGION_EXPAND_COST_CP
                        && player.treasury_b > -30.0;
                    let expand_label = if active_region.max_slots >= crate::economy::MAX_REGION_SLOTS
                    {
                        "Slot al massimo".to_string()
                    } else {
                        format!(
                            "Aggiungi slot (${:.1}B · {:.0} CP)",
                            crate::economy::REGION_EXPAND_COST_B,
                            crate::economy::REGION_EXPAND_COST_CP
                        )
                    };
                    if theme::button_enabled(
                        ui,
                        &expand_label,
                        ButtonVariant::Secondary,
                        ButtonSize::Small,
                        can_expand,
                    )
                    .on_hover_text(format!(
                        "Potenzia sottostazioni ed elettrodotti in {} per sbloccare un nuovo slot centrale (fino a {} slot)",
                        active_region.name,
                        crate::economy::MAX_REGION_SLOTS
                    ))
                    .clicked()
                        && can_expand
                    {
                        expand_request = Some((active_region.name.clone(), active_region.base_slots));
                    }
                });
            });
            ui.add_space(6.0);
            // Visual 10-slot regional capacity bar (used = amber/emerald, free = steel, locked = dim).
            let bar_w = ui.available_width().max(120.0);
            let (pips_rect, _) =
                ui.allocate_exact_size(egui::vec2(bar_w, 6.0), egui::Sense::hover());
            let gap = 4.0;
            let total_slots = usize::from(crate::economy::MAX_REGION_SLOTS);
            let pip_w = ((bar_w - gap * (total_slots - 1) as f32) / total_slots as f32).max(8.0);
            for slot_i in 0..total_slots {
                let x = pips_rect.left() + slot_i as f32 * (pip_w + gap);
                let pip = egui::Rect::from_min_size(
                    egui::pos2(x, pips_rect.top()),
                    egui::vec2(pip_w, pips_rect.height()),
                );
                let fill = if slot_i < active_region.used_slots {
                    crate::theme::ACCENT_BRASS
                } else if slot_i < active_region.max_slots as usize {
                    crate::theme::METER_NEUTRAL
                } else {
                    crate::theme::BORDER_SUBTLE
                };
                ui.painter()
                    .rect_filled(pip, egui::CornerRadius::same(2), fill);
            }
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "Scegli un impianto qui sotto: la mappa mostra gli slot liberi di ogni regione e costruisci con un clic.",
                )
                .size(13.0)
                .color(crate::theme::TEXT_SECONDARY),
            );
        });
    if let Some((reg_name, base_s)) = expand_request {
        sfx.play(SfxKind::UiClick);
        notice.message =
            run_expand_region_slot(player_iso, &world.campaign, economies, &reg_name, base_s);
    }
    ui.add_space(6.0);

    let mut start_placement: Option<&'static str> = None;
    crate::theme::section()
        .show(ui, |ui| {
            crate::theme::section_title(ui, "Nuova centrale");
            ui.add_space(5.0);
            for option in &PLANT_BUILD_OPTIONS {
                let locked = option.kind == "nuclear" && nuclear_locked;
                let treasury_blocked = player.treasury_b <= -30.0;
                let enabled_map = !locked && !treasury_blocked;
                let is_placing = placement.pending_kind == Some(option.kind);
                crate::theme::row()
                    .selected(is_placing)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) = ui.allocate_exact_size(
                                egui::vec2(8.0, 8.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                4.0,
                                plant_kind_color(option.kind),
                            );
                            ui.label(
                                egui::RichText::new(option.name)
                                    .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let build_btn = theme::button_enabled(
                                        ui,
                                        "Costruisci",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        enabled_map,
                                    )
                                    .on_hover_text(format!(
                                        "Apre la mappa con gli slot (es. 0/6) di tutte le tue regioni per scegliere dove costruire {}\n+{:.1} GW · {} · cantiere {}g\n{}",
                                        option.name,
                                        option.capacity_gw,
                                        format_billions(option.cost_b),
                                        option.build_days,
                                        option.description
                                    ));
                                    if build_btn.clicked() && enabled_map {
                                        start_placement = Some(option.kind);
                                    }
                                },
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            // Text column of the title, past the dot.
                            ui.add_space(15.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:.1} GW · {} · cantiere {}g · CO2 {:.2}/GW{}",
                                    option.capacity_gw,
                                    format_billions(option.cost_b),
                                    option.build_days,
                                    option.co2_per_gw,
                                    if option.needs_fuel { " · fossile" } else { "" }
                                ))
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                        if option.kind == "nuclear" && nuclear_locked {
                            ui.horizontal_wrapped(|ui| {
                                crate::icons::icon(
                                    ui,
                                    Icon::AlertTriangle,
                                    13.0,
                                    crate::theme::TEXT_WARN,
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Serve prima il piano nucleare SMR in Parlamento",
                                    )
                                    .size(13.0)
                                    .color(crate::theme::TEXT_WARN),
                                );
                                if theme::button(
                                    ui,
                                    "Apri legge →",
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                )
                                .on_hover_text(
                                    "Apre Politica → Leggi sul Piano Nucleare di Nuova Generazione (SMR)",
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    politics_ui.tab = PoliticsSubTab::Laws;
                                    politics_ui.selected_law = "nuclear_revival".to_string();
                                    *tab = UiTab::Politics;
                                }
                            });
                        }
                    });
                ui.add_space(4.0);
            }
        });
    if let Some(kind) = start_placement {
        sfx.play(SfxKind::UiClick);
        placement.pending_kind = Some(kind);
        overlay.drawer_open = false;
        notice.message = "Scegli sulla mappa la regione dove costruire.".into();
    }
    ui.add_space(6.0);
    let Some(economy) = player_nation(player_iso, economies) else {
        return;
    };
    let preview = |index: usize, economies: &Query<(&Nation, &mut NationEconomy)>| {
        crate::economy::preview_decommission(
            player_iso,
            &nation_slice(economies),
            &world.market,
            &world.wars,
            &world.diplomacy,
            clock.day,
            index,
            government,
        )
        .map(|preview| PendingDecommission {
            index,
            day: clock.day,
            preview,
        })
    };
    if let Some(stale) = placement
        .pending_decommission
        .take_if(|pending| pending.day != clock.day)
    {
        placement.pending_decommission = preview(stale.index, economies).ok().filter(|fresh| {
            fresh.preview.capacity_gw == stale.preview.capacity_gw
                && fresh.preview.building == stale.preview.building
        });
    }
    match draw_plant_list(ui, &economy, placement.pending_decommission.as_ref()) {
        Some(PlantListAction::Ask(index)) => match preview(index, economies) {
            Ok(pending) => placement.pending_decommission = Some(pending),
            Err(message) => notice.message = message,
        },
        Some(PlantListAction::Confirm(index)) => {
            placement.pending_decommission = None;
            notice.message = run_decommission(
                player_iso,
                &world.market,
                &world.wars,
                &world.diplomacy,
                &world.campaign,
                clock,
                economies,
                index,
            );
        }
        Some(PlantListAction::Cancel) => placement.pending_decommission = None,
        None => {}
    }

    // GeoNexus Pillar: Sovereign AI Super-Data Centers (Energia <-> AI <-> Economia)
    ui.add_space(7.0);
    if let Some(economy) = player_nation(player_iso, economies) {
        let ai_cost = crate::nexus::ai_datacenter_cost_b(&world.nexus, economy.gdp_b);
        let ai_gw = world.nexus.active_ai_power_gw();
        let ai_idx = world.nexus.ai_compute_index;
        let regions = player_energy_regions(&economy, province_index);
        let target_region = placement
            .selected_region
            .as_deref()
            .and_then(|name| regions.iter().find(|r| r.name == name))
            .or_else(|| regions.first());
        let mut build_ai_clicked = false;
        let mut toggle_dc_idx: Option<usize> = None;

        crate::theme::section()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    crate::theme::section_title(ui, "Data center AI");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("Indice AI: {ai_idx:.0}/100"))
                                .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Ogni data center assorbe {:.1} GW dalla rete ({:.1} GW in uso) e sostiene PIL, ricerca, intelligence e droni.",
                            crate::nexus::AI_DATACENTER_POWER_GW,
                            ai_gw.abs()
                        ))
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                let reg_label = target_region
                    .map(|r| r.name.as_str())
                    .unwrap_or("territorio nazionale");
                let can_build_ai = government && economy.treasury_b >= ai_cost;
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Sede: {reg_label}"))
                            .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::button_enabled(
                            ui,
                            &format!("Costruisci (${ai_cost:.1}B · 1.4 GW)"),
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                            can_build_ai,
                        )
                        .clicked()
                            && can_build_ai
                        {
                            build_ai_clicked = true;
                        }
                    });
                });
                if !world.nexus.ai_datacenters.is_empty() {
                    ui.add_space(6.0);
                    for (idx, dc) in world.nexus.ai_datacenters.iter().enumerate() {
                        crate::theme::row()
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let status = if dc.build_days_left > 0 {
                                        format!("In costruzione ({}g)", dc.build_days_left)
                                    } else if dc.active {
                                        format!("Operativo · -{:.1} GW", dc.power_gw)
                                    } else {
                                        "Standby (0 GW)".into()
                                    };
                                    ui.label(
                                        egui::RichText::new(format!("AI · {} — {status}", dc.region))
                                            .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
                                            .color(if dc.active {
                                                crate::theme::TEXT_PRIMARY
                                            } else {
                                                crate::theme::TEXT_MUTED
                                            }),
                                    );
                                    if dc.build_days_left == 0 {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let btn_txt = if dc.active {
                                                    "Standby"
                                                } else {
                                                    "Riattiva"
                                                };
                                                if theme::button(
                                                    ui,
                                                    btn_txt,
                                                    ButtonVariant::Secondary,
                                                    ButtonSize::Small,
                                                )
                                                .clicked()
                                                {
                                                    toggle_dc_idx = Some(idx);
                                                }
                                            },
                                        );
                                    }
                                });
                            });
                        ui.add_space(3.0);
                    }
                }
            });

        if build_ai_clicked {
            let (rname, base_lat, base_lon) = target_region
                .map(|r| (r.name.clone(), r.lat, r.lon))
                .unwrap_or_else(|| (economy.name.clone(), economy.lat as f32, economy.lon as f32));
            let (site_lat, site_lon) =
                resolve_free_region_site(&economy, player_iso, base_lat, base_lon, land_index)
                    .unwrap_or((base_lat, base_lon));
            for (nation, mut econ) in economies.iter_mut() {
                if nation.iso_num == player_iso {
                    match crate::nexus::build_ai_datacenter(
                        &mut world.nexus,
                        &mut econ,
                        government,
                        clock.day,
                        rname,
                        site_lat,
                        site_lon,
                        land_index,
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
        } else if let Some(idx) = toggle_dc_idx {
            sfx.play(SfxKind::UiClick);
            notice.message =
                match crate::nexus::toggle_ai_datacenter(&mut world.nexus, government, idx) {
                    Ok(msg) | Err(msg) => msg,
                };
        }
    }
}
