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

/// Tooltip cursore sulla nazione hoverata. Niente input: Area su layer
/// Tooltip, non interagibile e senza sense. Le metriche sono le stesse gia'
/// mostrate per le nazioni in HUD/tab Economia/tab Energia/inspector Diplomacy.
pub(crate) fn draw_hover_tooltip(
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    hovered_province: Option<&str>,
    intel: &IntelState,
    block: &ShellPointerBlock,
) {
    let Some(nation) = nation else {
        return;
    };
    // Web clears the tooltip under any modal (pending/outcome included via
    // `ShellPointerBlock::modal_open`).
    if block.modal_open {
        return;
    }
    let Some(pointer) = ctx.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let screen = ctx.viewport_rect();
    if !screen.contains(pointer) {
        return;
    }
    // Stessi rect shell usati da picking (`ShellPointerBlock`, aggiornati
    // sopra in questo stesso frame): niente tooltip sui pannelli.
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
        return;
    }
    let (pos, pivot) = tooltip_anchor(pointer, screen);
    egui::Area::new(egui::Id::new("hover-tooltip"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(pos)
        .pivot(pivot)
        .constrain_to(screen)
        .default_width(240.0)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.label(
                        egui::RichText::new(format!("{} ({})", nation.name, nation.iso_num))
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    if let Some(province) = hovered_province {
                        ui.label(
                            egui::RichText::new(format!("Provincia: {province}"))
                                .size(11.0)
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    }
                    let secondary = crate::theme::TEXT_SECONDARY;
                    match economy {
                        Some(economy) => {
                            ui.label(
                                egui::RichText::new(format!("PIL {:.2} mld $", economy.gdp_b))
                                    .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Energia {:.0}%",
                                    economy.energy_reserve_ratio * 100.0
                                ))
                                .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Debito/PIL {:.2}%",
                                    economy.debt_to_gdp_pct
                                ))
                                .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!("Spread {:.2} pb", economy.spread_bps))
                                    .color(secondary),
                            );
                            if let Some(bloc) = economy.bloc {
                                ui.label(
                                    egui::RichText::new(format!("Blocco {}", bloc.label()))
                                        .color(secondary),
                                );
                            }
                        }
                        None => {
                            ui.label(
                                egui::RichText::new("Economia non ancora portata").color(secondary),
                            );
                        }
                    }
                    if nation.iso_num != player_iso() {
                        ui.label(
                            egui::RichText::new(format!(
                                "Relazioni {:.0}",
                                intel.relation(player_iso(), &nation.iso_num)
                            ))
                            .color(secondary),
                        );
                    }
                });
        });
}
