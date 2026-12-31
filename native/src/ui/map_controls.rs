use super::*;

fn legend_color(rgb: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Gradient bar painted by sampling the pure stop interpolation from
/// `game::legend_gradient_color` in thin strips, with a subtle border.
#[cfg(test)]
fn paint_legend_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    stops: &[crate::game::MapLegendStop],
) {
    const STRIPS: usize = 32;
    let strip_w = rect.width() / STRIPS as f32;
    for index in 0..STRIPS {
        let t = (index as f32 + 0.5) / STRIPS as f32;
        let color = legend_color(crate::game::legend_gradient_color(stops, t));
        let x0 = (rect.left() + index as f32 * strip_w - 0.5).max(rect.left());
        let x1 = (rect.left() + (index + 1) as f32 * strip_w + 0.5).min(rect.right());
        let strip =
            egui::Rect::from_min_max(egui::pos2(x0, rect.top()), egui::pos2(x1, rect.bottom()));
        painter.rect_filled(strip, egui::CornerRadius::same(0), color);
    }
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(2),
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
}

/// `.map-legend`: compact chrome chip with view and mode label + visual legend
/// (discrete swatches for Politica/Blocco, real-stop gradient bar for the
/// thematic views) and the full contextual text in the tooltip. Shared by the
/// contextual view legend and the map-only wrapper for tests.
pub(crate) fn draw_legend_chip(
    player_iso: &str,
    ui: &mut egui::Ui,
    view: MapView,
    mode: MapMode,
    detail: &str,
    colorblind: bool,
) {
    const LABEL_FONT: f32 = 12.0;
    const LEGEND_FONT: f32 = 12.0;
    const GAP: f32 = 12.0;
    const GROUP_GAP: f32 = 10.0;
    const SWATCH: f32 = 10.0;
    const SWATCH_GAP: f32 = 6.0;
    #[cfg(test)]
    const BAR_HEIGHT: f32 = 7.0;
    #[cfg(test)]
    const BAR_LABEL_GAP: f32 = 3.0;
    #[cfg(test)]
    const LABEL_GAP: f32 = 8.0;

    // View above mode: one glance tells which view is active, without widening.
    let label = format!("{}\n{}", view.label(), mode.label());
    let model = mode.legend_model_for(player_iso, colorblind);
    let full = format!("{}: {detail}", mode.label());
    let label_galley = ui.painter().layout_no_wrap(
        label.clone(),
        crate::theme::font_ui_regular(ui.ctx(), LABEL_FONT),
        theme::MAP_LEGEND_LABEL,
    );
    let legend_font = crate::theme::font_ui_regular(ui.ctx(), LEGEND_FONT);
    let label_galleys: Vec<Option<std::sync::Arc<egui::Galley>>> = model
        .stops
        .iter()
        .map(|stop| {
            if stop.label.is_empty() {
                None
            } else {
                Some(ui.painter().layout_no_wrap(
                    stop.label.to_string(),
                    legend_font.clone(),
                    theme::TEXT_SECONDARY,
                ))
            }
        })
        .collect();
    let legend_size = match model.kind {
        MapLegendKind::Discrete => {
            let mut width = 0.0;
            for (index, (stop, galley)) in model.stops.iter().zip(&label_galleys).enumerate() {
                if index > 0 {
                    width += GROUP_GAP;
                }
                width += SWATCH;
                if !stop.label.is_empty() {
                    if let Some(galley) = galley {
                        width += SWATCH_GAP + galley.size().x;
                    }
                }
            }
            egui::vec2(width.max(SWATCH), SWATCH)
        }
        #[cfg(test)]
        MapLegendKind::Gradient => {
            let labeled: Vec<&std::sync::Arc<egui::Galley>> =
                label_galleys.iter().flatten().collect();
            let labels_w: f32 = labeled.iter().map(|galley| galley.size().x).sum::<f32>()
                + LABEL_GAP * labeled.len().saturating_sub(1) as f32;
            let labels_h = labeled
                .iter()
                .map(|galley| galley.size().y)
                .fold(0.0_f32, f32::max);
            egui::vec2(labels_w.max(84.0), BAR_HEIGHT + BAR_LABEL_GAP + labels_h)
        }
    };
    let content_size = egui::vec2(
        label_galley.size().x + GAP + legend_size.x,
        label_galley.size().y.max(legend_size.y),
    );
    theme::chrome_frame()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            let (rect, response) = ui.allocate_exact_size(content_size, egui::Sense::hover());
            let painter = ui.painter();
            let cy = rect.center().y;
            painter.galley(
                egui::pos2(rect.left(), cy - label_galley.size().y * 0.5),
                label_galley.clone(),
                theme::MAP_LEGEND_LABEL,
            );
            let legend_left = rect.left() + label_galley.size().x + GAP;
            match model.kind {
                MapLegendKind::Discrete => {
                    let mut x = legend_left;
                    for (index, (stop, galley)) in
                        model.stops.iter().zip(&label_galleys).enumerate()
                    {
                        if index > 0 {
                            x += GROUP_GAP;
                        }
                        let swatch_rect = egui::Rect::from_min_size(
                            egui::pos2(x, cy - SWATCH * 0.5),
                            egui::vec2(SWATCH, SWATCH),
                        );
                        painter.rect_filled(
                            swatch_rect,
                            egui::CornerRadius::same(2),
                            legend_color(stop.color),
                        );
                        painter.rect_stroke(
                            swatch_rect,
                            egui::CornerRadius::same(2),
                            egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
                            egui::StrokeKind::Inside,
                        );
                        x += SWATCH;
                        if let Some(galley) = galley {
                            x += SWATCH_GAP;
                            painter.galley(
                                egui::pos2(x, cy - galley.size().y * 0.5),
                                galley.clone(),
                                theme::TEXT_SECONDARY,
                            );
                            x += galley.size().x;
                        }
                    }
                }
                #[cfg(test)]
                MapLegendKind::Gradient => {
                    let legend_top = cy - legend_size.y * 0.5;
                    let bar_rect = egui::Rect::from_min_size(
                        egui::pos2(legend_left, legend_top),
                        egui::vec2(legend_size.x, BAR_HEIGHT),
                    );
                    paint_legend_gradient(painter, bar_rect, &model.stops);
                    let labels = label_galleys.iter().flatten();
                    let count = label_galleys.iter().flatten().count();
                    let labels_w: f32 = labels.clone().map(|galley| galley.size().x).sum();
                    let gap = (bar_rect.width() - labels_w) / count.saturating_sub(1).max(1) as f32;
                    let labels_top = bar_rect.bottom() + BAR_LABEL_GAP;
                    let mut next_x = bar_rect.left();
                    for galley in labels {
                        // Equal gaps, so labels of different length never touch.
                        let x = next_x;
                        next_x += galley.size().x + gap;
                        painter.galley(
                            egui::pos2(x, labels_top),
                            galley.clone(),
                            theme::TEXT_SECONDARY,
                        );
                    }
                }
            }
            response.on_hover_text(full);
        });
}

/// Contextual bottom legend: globe vs flat map, active color mode and globe
/// marker layer state.
pub(crate) fn draw_view_legend(
    player_iso: &str,
    ui: &mut egui::Ui,
    view: MapView,
    mode: MapMode,
    hovered_name: Option<&str>,
    markers_visible: bool,
    colorblind: bool,
) {
    let detail = view_legend_detail(view, mode, markers_visible, hovered_name);
    draw_legend_chip(player_iso, ui, view, mode, &detail, colorblind);
}

/// Map-mode legend chip kept for the existing shell widget test.
#[cfg(test)]
pub(crate) fn draw_map_legend(
    player_iso: &str,
    ui: &mut egui::Ui,
    mode: MapMode,
    hovered_name: Option<&str>,
) {
    let detail = match hovered_name {
        Some(name) => format!("{} · {}", mode.legend(), name),
        None => mode.legend().to_string(),
    };
    draw_legend_chip(player_iso, ui, MapView::Map, mode, &detail, false);
}

/// `.map-mode-btn`: segmented Mappa / Globo 3D button with 13px icon.
pub(crate) fn map_view_button(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    theme::segmented_icon_button(ui, label, Some(glyph), active, true)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Upward-opening menu listing all 9 `MapMode` views so nothing clips off
/// the bottom edge of the viewport (#143).
pub(crate) fn map_mode_combo(
    ui: &mut egui::Ui,
    map_mode: &mut ResMut<MapMode>,
    enabled: bool,
) -> bool {
    let popup_id = ui.id().with("map_mode_up_popup");
    let mut open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(popup_id).unwrap_or(false));
    let mut picked = **map_mode;
    let btn = theme::button_enabled(
        ui,
        &format!("{} ▲", map_mode.label()),
        ButtonVariant::Secondary,
        ButtonSize::Small,
        enabled,
    );
    if btn.clicked() && enabled {
        open = !open;
    }
    if open && enabled {
        let anchor = btn.rect;
        egui::Area::new(popup_id)
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(anchor.right(), anchor.top() - 6.0))
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .show(ui.ctx(), |ui| {
                theme::popover_frame().show(ui, |ui| {
                    ui.set_min_width(164.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for candidate in MapMode::ALL {
                        if ui
                            .selectable_label(picked == candidate, candidate.label())
                            .clicked()
                        {
                            picked = candidate;
                            open = false;
                        }
                    }
                });
            });
    } else if !enabled {
        open = false;
    }
    ui.ctx().data_mut(|d| d.insert_temp(popup_id, open));
    map_mode.set_if_neq(picked)
}
