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
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_hover_tooltip(
    player_iso: &str,
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    hovered_province: Option<&str>,
    hovered_plant: Option<&crate::globe::PlantMarkerInfo>,
    intel: &IntelState,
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
                let mut facts: Vec<(&str, String)> = Vec::new();
                if let Some(economy) = economy {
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
                if nation.iso_num != player_iso {
                    let relation = intel.relation(player_iso, &nation.iso_num);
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
