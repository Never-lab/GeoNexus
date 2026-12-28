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
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label.to_uppercase())
                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(value)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 17.0))
                    .color(color),
            );
        });
}

#[derive(Clone, Debug)]
struct RegionEnergySlot {
    name: String,
    #[allow(dead_code)]
    lat: f32,
    #[allow(dead_code)]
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
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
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
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::EnergyBanner,
        112.0,
        "BILANCIO ENERGETICO",
        "Centrali, rete elettrica e mix di fonti",
        crate::theme::ACCENT_EMERALD,
    );
    ui.add_space(6.0);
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
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.2, crate::theme::BORDER_STRONG))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("REGIONE DI COSTRUZIONE & SLOT ENERGETICI")
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                        .color(crate::theme::ACCENT_BRASS),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let full = active_region.used_slots >= active_region.max_slots as usize;
                    ui.label(
                        egui::RichText::new(format!(
                            "{} / {} slot (max {})",
                            active_region.used_slots,
                            active_region.max_slots,
                            crate::economy::MAX_REGION_SLOTS
                        ))
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                        .color(if full {
                            crate::theme::TEXT_DANGER
                        } else {
                            crate::theme::TEXT_OK
                        }),
                    );
                });
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("energy_region_picker")
                    .selected_text(format!(
                        "{} ({}/{})",
                        active_region.name, active_region.used_slots, active_region.max_slots
                    ))
                    .width(235.0)
                    .show_ui(ui, |ui| {
                        for reg in &regions {
                            let label = format!(
                                "{} — {}/{} slot",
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
                        "Max 10 Slot".to_string()
                    } else {
                        format!(
                            "+1 Slot (${:.1}B · {:.0} CP)",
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
                ui.allocate_exact_size(egui::vec2(bar_w, 12.0), egui::Sense::hover());
            let gap = 4.0;
            let total_slots = usize::from(crate::economy::MAX_REGION_SLOTS);
            let pip_w = ((bar_w - gap * (total_slots - 1) as f32) / total_slots as f32).max(8.0);
            for slot_i in 0..total_slots {
                let x = pips_rect.left() + slot_i as f32 * (pip_w + gap);
                let pip = egui::Rect::from_min_size(
                    egui::pos2(x, pips_rect.top()),
                    egui::vec2(pip_w, pips_rect.height()),
                );
                let (fill, stroke) = if slot_i < active_region.used_slots {
                    (crate::theme::ACCENT_BRASS, crate::theme::SELECTED_TEXT)
                } else if slot_i < active_region.max_slots as usize {
                    (
                        egui::Color32::from_rgba_unmultiplied(92, 134, 174, 85),
                        crate::theme::ACCENT_STEEL,
                    )
                } else {
                    (
                        egui::Color32::from_rgba_unmultiplied(30, 38, 48, 120),
                        crate::theme::BORDER_SUBTLE,
                    )
                };
                ui.painter().rect(
                    pip,
                    egui::CornerRadius::same(3),
                    fill,
                    egui::Stroke::new(1.0, stroke),
                    egui::StrokeKind::Inside,
                );
            }
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(
                    "Ogni regione ha da 1 a 10 slot centrali (potenziabili con '+1 Slot'). Quando clicchi \"Costruisci\" su un impianto qui sotto, la mappa mostra gli slot (es. 0/6) di tutte le tue regioni così puoi cliccare ogni volta dove costruire!",
                )
                .size(12.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
        });
    if let Some((reg_name, base_s)) = expand_request {
        sfx.play(SfxKind::UiClick);
        notice.message = run_expand_region_slot(&world.5, economies, &reg_name, base_s);
    }
    ui.add_space(6.0);

    let mut start_placement: Option<&'static str> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("COSTRUISCI NUOVA CENTRALE (SCEGLI REGIONE SULLA MAPPA)")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(5.0);
            for option in &PLANT_BUILD_OPTIONS {
                let locked = option.kind == "nuclear" && nuclear_locked;
                let treasury_blocked = player.treasury_b <= -30.0;
                let enabled_map = !locked && !treasury_blocked;
                let is_placing = placement.pending_kind == Some(option.kind);
                let border = if is_placing {
                    crate::theme::ACCENT_BRASS
                } else if option.kind == "nuclear" && nuclear_locked {
                    crate::theme::OPPOSITION_BORDER
                } else {
                    crate::theme::ROW_DARK_BORDER
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) = ui.allocate_exact_size(
                                egui::vec2(10.0, 10.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                5.0,
                                parse_hex_color(option.color, crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(option.name)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let build_btn = theme::button_enabled(
                                        ui,
                                        "Costruisci",
                                        ButtonVariant::Primary,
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
                            ui.label(
                                egui::RichText::new(format!("+{:.1} GW", option.capacity_gw))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                    .color(crate::theme::TEXT_OK),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Costo: {}",
                                    format_billions(option.cost_b)
                                ))
                                .size(12.5)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("Cantiere: {}g", option.build_days))
                                    .size(12.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("CO2: {:.2}/GW", option.co2_per_gw))
                                    .size(12.0)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            if option.needs_fuel {
                                ui.label(
                                    egui::RichText::new("Fossile")
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 11.5))
                                        .color(crate::theme::TEXT_WARN),
                                );
                            }
                        });
                        if option.kind == "nuclear" && nuclear_locked {
                            ui.horizontal(|ui| {
                                crate::icons::icon(
                                    ui,
                                    Icon::AlertTriangle,
                                    13.0,
                                    crate::theme::TEXT_WARN,
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Approva prima il \"Piano Nucleare SMR\" in Parlamento!",
                                    )
                                    .size(12.5)
                                    .color(crate::theme::TEXT_WARN),
                                );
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
        notice.message =
            "Scegli una regione sulla mappa (slot mostrati su ogni regione) e clicca per costruire!"
                .into();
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
                                let title_line = match economy.plant_region(info.index) {
                                    Some(reg) => format!("{} · {}", info.label, reg),
                                    None => info.label.clone(),
                                };
                                ui.label(
                                    egui::RichText::new(title_line)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                let status = if info.build_days_left.is_some() {
                                    "In costruzione".to_string()
                                } else {
                                    format!("{:.1} GW operativi", info.capacity_gw)
                                };
                                ui.label(
                                    egui::RichText::new(status)
                                        .size(12.0)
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

    // GeoNexus Pillar: Sovereign AI Super-Data Centers (Energia <-> AI <-> Economia)
    ui.add_space(7.0);
    if let Some(economy) = player_nation(economies) {
        let ai_cost = crate::nexus::ai_datacenter_cost_b(&world.8);
        let ai_gw = world.8.active_ai_power_gw();
        let ai_idx = world.8.ai_compute_index;
        let regions = player_energy_regions(&economy, province_index);
        let target_region = placement
            .selected_region
            .as_deref()
            .and_then(|name| regions.iter().find(|r| r.name == name))
            .or_else(|| regions.first());
        let mut build_ai_clicked = false;
        let mut toggle_dc_idx: Option<usize> = None;

        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(22, 18, 34, 238))
            .stroke(egui::Stroke::new(1.2, crate::theme::ACCENT_VIOLET))
            .corner_radius(egui::CornerRadius::same(11))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("SUPER-DATA CENTER AI SOVRANI")
                            .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                            .color(crate::theme::ACCENT_VIOLET),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("Indice AI: {ai_idx:.0}/100"))
                                .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Ogni Data Center AI assorbe {:.1} GW reali dalla rete elettrica ({:.1} GW usati ora), ma spinge PIL, ricerca, cyber-intelligence e droni militari. Attenzione al sovraccarico della rete!",
                            crate::nexus::AI_DATACENTER_POWER_GW,
                            ai_gw
                        ))
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                let reg_label = target_region
                    .map(|r| r.name.as_str())
                    .unwrap_or("Territorio Nazionale");
                let can_build_ai = government && economy.treasury_b >= ai_cost;
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Sede: {reg_label}"))
                            .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::button_enabled(
                            ui,
                            &format!("Costruisci Data Center AI (-${ai_cost:.1}B · 1.4 GW)"),
                            ButtonVariant::Primary,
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
                if !world.8.ai_datacenters.is_empty() {
                    ui.add_space(6.0);
                    for (idx, dc) in world.8.ai_datacenters.iter().enumerate() {
                        egui::Frame::new()
                            .fill(crate::theme::ROW_DARK_BG)
                            .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 6))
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
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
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
                resolve_free_region_site(&economy, player_iso(), base_lat, base_lon, land_index)
                    .unwrap_or((base_lat, base_lon));
            for (nation, mut econ) in economies.iter_mut() {
                if nation.iso_num == player_iso() {
                    match crate::nexus::build_ai_datacenter(
                        &mut world.8,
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
            notice.message = match crate::nexus::toggle_ai_datacenter(&mut world.8, idx) {
                Ok(msg) | Err(msg) => msg,
            };
        }
    }
}
