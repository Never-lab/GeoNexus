use super::*;

pub(crate) const TOOLTIP_OFFSET: f32 = 14.0;

/// Chooses the tooltip anchor + pivot from the available viewport space:
/// place it below/right of the cursor by default and flip to above/left when
/// the pointer sits in the farther half; the Area clamps the final rect into
/// the viewport with its real measured size (no fixed box estimate).
pub(crate) fn tooltip_anchor(
    pointer: egui::Pos2,
    viewport: egui::Rect,
) -> (egui::Pos2, egui::Align2) {
    let right_space = viewport.right() - pointer.x;
    let left_space = pointer.x - viewport.left();
    let below_space = viewport.bottom() - pointer.y;
    let above_space = pointer.y - viewport.top();
    let flip_x = right_space < left_space;
    let flip_y = below_space < above_space;
    let pos = egui::pos2(
        pointer.x
            + if flip_x {
                -TOOLTIP_OFFSET
            } else {
                TOOLTIP_OFFSET
            },
        pointer.y
            + if flip_y {
                -TOOLTIP_OFFSET
            } else {
                TOOLTIP_OFFSET
            },
    );
    let pivot = match (flip_x, flip_y) {
        (false, false) => egui::Align2::LEFT_TOP,
        (true, false) => egui::Align2::RIGHT_TOP,
        (false, true) => egui::Align2::LEFT_BOTTOM,
        (true, true) => egui::Align2::RIGHT_BOTTOM,
    };
    (pos, pivot)
}

/// Pointer anchor and viewport for the hover tooltip; None under modals,
/// outside the viewport or when the pointer is over any shell rect.
fn tooltip_placement(
    ctx: &egui::Context,
    block: &ShellPointerBlock,
) -> Option<(egui::Pos2, egui::Rect)> {
    let pointer = ctx.input(|input| input.pointer.latest_pos())?;
    let screen = ctx.viewport_rect();
    if !screen.contains(pointer) {
        return None;
    }
    let point = Vec2::new(pointer.x, pointer.y);
    let shell_rects = [
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ];
    if shell_rects
        .into_iter()
        .flatten()
        .any(|rect| rect.contains(point))
    {
        return None;
    }
    Some((pointer, screen))
}

/// Cursor over the map or globe: a pointing hand where a click does something,
/// a crosshair while choosing a power-plant site.
pub(crate) fn map_cursor_icon(
    placing_plant: bool,
    over_target: bool,
    modal_open: bool,
) -> Option<egui::CursorIcon> {
    if modal_open || !over_target {
        None
    } else if placing_plant {
        Some(egui::CursorIcon::Crosshair)
    } else {
        Some(egui::CursorIcon::PointingHand)
    }
}

/// Tooltip cursore sulla nazione hoverata o sul marker di centrale. Niente
/// input: Area su layer Tooltip, non interagibile e senza sense. Le metriche
/// sono le stesse gia' mostrate per le nazioni in HUD/tab Economia/tab
/// Energia/inspector Diplomacy.
/// Contextual headline metric shown at the top of the hover tooltip for the
/// active `MapMode`, including a text band so data reads without colour (#143).
pub(crate) fn tooltip_mode_highlight(
    mode: MapMode,
    economy: &NationEconomy,
    relation: f64,
    in_war: bool,
    is_player: bool,
) -> Option<(&'static str, String)> {
    match mode {
        MapMode::Politica => None,
        MapMode::PilProCapite => {
            let k = if economy.population_m > 0.0 {
                economy.gdp_b / economy.population_m
            } else {
                0.0
            };
            let band = if k < 10.0 {
                "Basso"
            } else if k < 30.0 {
                "Medio"
            } else {
                "Alto"
            };
            Some(("PIL pro capite", format!("${k:.1}k ({band})")))
        }
        MapMode::Energia => {
            let pct = economy.energy_reserve_ratio * 100.0;
            let band = if pct < 97.0 {
                "Deficit"
            } else if pct < 100.0 {
                "Al limite"
            } else {
                "Surplus"
            };
            Some(("Energia", format!("{pct:.0}% ({band})")))
        }
        MapMode::Debito => {
            let d = economy.debt_to_gdp_pct;
            let band = if d < 60.0 {
                "Basso"
            } else if d <= 100.0 {
                "Medio"
            } else {
                "Alto"
            };
            Some(("Debito/PIL", format!("{d:.0}% ({band})")))
        }
        MapMode::Clima => {
            let s = economy.drought();
            let band = if s < 0.2 {
                "Normale"
            } else if s <= 0.5 {
                "Secco"
            } else {
                "Critico"
            };
            Some(("Siccità", format!("{s:.2} ({band})")))
        }
        MapMode::Blocco => {
            let b = economy.bloc.map_or("Non assegnato", |b| b.label());
            Some(("Blocco", b.to_string()))
        }
        MapMode::Relazioni => {
            if is_player {
                Some(("Relazioni", "Tua nazione".to_string()))
            } else {
                let band = if relation < -20.0 {
                    "Ostili"
                } else if relation <= 20.0 {
                    "Neutrali"
                } else {
                    "Amichevoli"
                };
                Some(("Relazioni", format!("{relation:+.0} ({band})")))
            }
        }
        MapMode::Stabilita => {
            let s = economy.stability_pct;
            let band = if s < 45.0 {
                "Instabile"
            } else if s <= 70.0 {
                "Fragile"
            } else {
                "Stabile"
            };
            Some(("Stabilità", format!("{s:.0}% ({band})")))
        }
        MapMode::Guerra => Some((
            "Stato bellico",
            if in_war { "In conflitto" } else { "In pace" }.to_string(),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_hover_tooltip(
    player_iso: &str,
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    hovered_province: Option<&str>,
    control: Option<&str>,
    hovered_plant: Option<&crate::globe::PlantMarkerInfo>,
    intel: &IntelState,
    wars: &ActiveWars,
    map_mode: MapMode,
    block: &ShellPointerBlock,
) {
    // Web clears the tooltip under any modal (pending/outcome included via
    // `ShellPointerBlock::modal_open`).
    if block.modal_open {
        return;
    }
    let Some((pointer, screen)) = tooltip_placement(ctx, block) else {
        return;
    };
    let (pos, pivot) = tooltip_anchor(pointer, screen);
    if let Some(plant) = hovered_plant {
        let c = plant.kind.marker_color().to_srgba();
        let swatch = egui::Color32::from_rgb(
            (c.red * 255.0).round().clamp(0.0, 255.0) as u8,
            (c.green * 255.0).round().clamp(0.0, 255.0) as u8,
            (c.blue * 255.0).round().clamp(0.0, 255.0) as u8,
        );
        egui::Area::new(egui::Id::new("hover-tooltip"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .sense(egui::Sense::empty())
            .fixed_pos(pos)
            .pivot(pivot)
            .constrain_to(screen)
            .default_width(240.0)
            .show(ctx, |ui| {
                crate::theme::popover_frame().show(ui, |ui| {
                    ui.set_width(208.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, swatch);
                        ui.label(
                            egui::RichText::new(plant_marker_tooltip(plant))
                                .size(13.0)
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                    ui.label(
                        egui::RichText::new(&plant.nation_name)
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    if plant.build_days_left > 0 {
                        ui.label(
                            egui::RichText::new("In costruzione")
                                .size(12.0)
                                .color(crate::theme::TEXT_WARN),
                        );
                    }
                });
            });
        return;
    }
    let Some(nation) = nation else {
        return;
    };
    egui::Area::new(egui::Id::new("hover-tooltip"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(pos)
        .pivot(pivot)
        .constrain_to(screen)
        .default_width(240.0)
        .show(ctx, |ui| {
            crate::theme::popover_frame().show(ui, |ui| {
                ui.set_width(208.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    crate::flags::draw_flag(ui, &nation.iso_num, 14.0);
                    ui.label(
                        egui::RichText::new(
                            economy.map_or(nation.name.as_str(), |e| e.name.as_str()),
                        )
                        .size(13.0)
                        .color(crate::theme::TEXT_PRIMARY),
                    );
                });
                if let Some(province) = hovered_province {
                    ui.label(
                        egui::RichText::new(province)
                            .size(12.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                }
                if let Some(holder) = control {
                    let name = crate::economy::nation_name(holder).unwrap_or(holder);
                    let color = if holder == nation.iso_num {
                        crate::theme::TEXT_SECONDARY
                    } else {
                        crate::theme::TEXT_WARN
                    };
                    ui.label(
                        egui::RichText::new(format!("Controllo: {name}"))
                            .size(12.0)
                            .color(color),
                    );
                }
                let mut facts: Vec<(&str, String)> = Vec::new();
                let is_player = nation.iso_num == player_iso;
                let relation = if is_player {
                    100.0
                } else {
                    intel.relation(player_iso, &nation.iso_num)
                };
                let in_war = wars
                    .fronts
                    .iter()
                    .any(|f| f.attacker == nation.iso_num || f.defender == nation.iso_num);
                if let Some(economy) = economy {
                    if let Some((label, value)) =
                        tooltip_mode_highlight(map_mode, economy, relation, in_war, is_player)
                    {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .size(12.0)
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(value)
                                            .size(13.0)
                                            .color(crate::theme::ACCENT_BRASS),
                                    );
                                },
                            );
                        });
                        ui.separator();
                    }
                    facts.push(("PIL", format_billions(economy.gdp_b)));
                    facts.push(("Popolazione", format!("{:.1}M", economy.population_m)));
                    facts.push((
                        "Energia",
                        format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                    ));
                    facts.push(("Debito/PIL", format!("{:.0}%", economy.debt_to_gdp_pct)));
                    facts.push(("Spread", format!("{:.0} pb", economy.spread_bps)));
                    if let Some(bloc) = economy.bloc {
                        facts.push(("Blocco", bloc.label().to_string()));
                    }
                }
                if !is_player {
                    facts.push(("Relazioni", format!("{relation:+.0}")));
                }
                ui.spacing_mut().item_spacing.y = 2.0;
                for (label, value) in facts {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(label)
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(value)
                                    .size(13.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                    });
                }
            });
        });
}
