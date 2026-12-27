use super::*;

fn legend_color(rgb: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Gradient bar painted by sampling the pure stop interpolation from
/// `game::legend_gradient_color` in thin strips, with a subtle border.
fn paint_legend_gradient(painter: &egui::Painter, rect: egui::Rect, stops: &[MapLegendStop]) {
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

/// `.map-legend`: compact chrome chip with bold mode label + visual legend
/// (discrete swatches for Politica/Blocco, real-stop gradient bar for the
/// thematic views) and the full contextual text in the tooltip. Shared by the
/// contextual view legend and the map-only wrapper for tests.
pub(crate) fn draw_legend_chip(ui: &mut egui::Ui, mode: MapMode, detail: &str) {
    const LABEL_FONT: f32 = 10.5;
    const LEGEND_FONT: f32 = 9.5;
    const GAP: f32 = 6.0;
    const GROUP_GAP: f32 = 7.0;
    const SWATCH: f32 = 10.0;
    const SWATCH_GAP: f32 = 3.0;
    const BAR_HEIGHT: f32 = 7.0;
    const BAR_LABEL_GAP: f32 = 3.0;
    const LABEL_GAP: f32 = 4.0;

    let label = format!("{}:", mode.label());
    let model = mode.legend_model();
    let full = format!("{label} {detail}");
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
    egui::Frame::new()
        .fill(theme::BG_CHROME)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
        .shadow(theme::shadow_light())
        .inner_margin(egui::Margin::symmetric(11, 5))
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
                MapLegendKind::Gradient => {
                    let legend_top = cy - legend_size.y * 0.5;
                    let bar_rect = egui::Rect::from_min_size(
                        egui::pos2(legend_left, legend_top),
                        egui::vec2(legend_size.x, BAR_HEIGHT),
                    );
                    paint_legend_gradient(painter, bar_rect, &model.stops);
                    let labels = label_galleys.iter().flatten();
                    let count = label_galleys.iter().flatten().count();
                    let labels_top = bar_rect.bottom() + BAR_LABEL_GAP;
                    for (slot, galley) in labels.enumerate() {
                        let anchor = if count <= 1 {
                            0.0
                        } else {
                            slot as f32 / (count - 1) as f32
                        };
                        let x = bar_rect.left() + (bar_rect.width() - galley.size().x) * anchor;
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
    ui: &mut egui::Ui,
    view: MapView,
    mode: MapMode,
    hovered_name: Option<&str>,
    markers_visible: bool,
) {
    let detail = view_legend_detail(view, mode, markers_visible, hovered_name);
    draw_legend_chip(ui, mode, &detail);
}

/// Map-mode legend chip kept for the existing shell widget test.
#[cfg(test)]
pub(crate) fn draw_map_legend(ui: &mut egui::Ui, mode: MapMode, hovered_name: Option<&str>) {
    let detail = match hovered_name {
        Some(name) => format!("{} · {}", mode.legend(), name),
        None => mode.legend().to_string(),
    };
    draw_legend_chip(ui, mode, &detail);
}

/// `.map-mode-btn`: segmented Mappa / Globo 3D button with 13px icon.
pub(crate) fn map_view_button(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let font = crate::theme::font_ui_regular(ui.ctx(), 11.5);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_SECONDARY);
    let size = egui::vec2(20.0 + 13.0 + 5.0 + probe.size().x, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || response.has_focus();
        let pressed = response.is_pointer_button_down_on();
        let (fill, stroke, color) = if active {
            (
                theme::SELECTED_BG,
                egui::Stroke::new(1.0, theme::SELECTED_BORDER),
                theme::SELECTED_TEXT,
            )
        } else if pressed {
            (
                theme::BUTTON_BG_PRESSED,
                egui::Stroke::new(1.0, theme::BORDER_MEDIUM),
                theme::TEXT_PRIMARY,
            )
        } else if hovered {
            (
                theme::TICKER_HOVER_BG,
                egui::Stroke::NONE,
                theme::TEXT_PRIMARY,
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                egui::Stroke::NONE,
                theme::TEXT_SECONDARY,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_XS),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let content_w = 13.0 + 5.0 + probe.size().x;
        let start_x = rect.center().x - content_w * 0.5;
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(start_x + 6.5, rect.center().y),
            egui::vec2(13.0, 13.0),
        );
        crate::icons::paint(painter, glyph, icon_rect, color);
        painter.text(
            egui::pos2(start_x + 13.0 + 5.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// `.map-mode-select`: themed `ComboBox` for the 6 `MapMode` entries.
/// Returns true when the selection changed.
pub(crate) fn map_mode_combo(ui: &mut egui::Ui, map_mode: &mut MapMode) -> bool {
    let mut changed = false;
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.weak_bg_fill = theme::BG_INPUT_DARK;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_SUBTLE);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, theme::TEXT_PRIMARY);
        visuals.widgets.hovered.weak_bg_fill = theme::BG_CARD_HOVER;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_MEDIUM);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        visuals.widgets.open.weak_bg_fill = theme::BG_CARD_HOVER;
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_STRONG);
        visuals.widgets.open.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        ui.spacing_mut().button_padding = egui::vec2(8.0, 5.0);
        ui.spacing_mut().icon_width = 10.0;
        let mut picked: Option<MapMode> = None;
        egui::ComboBox::from_id_salt("map_mode_select")
            .selected_text(
                egui::RichText::new(map_mode.label())
                    .size(12.0)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            )
            .width(150.0)
            .show_ui(ui, |ui| {
                for candidate in MapMode::ALL {
                    let selected = *map_mode == candidate;
                    let text =
                        egui::RichText::new(candidate.label())
                            .size(12.0)
                            .color(if selected {
                                theme::SELECTED_TEXT
                            } else {
                                theme::TEXT_PRIMARY
                            });
                    if ui.selectable_label(selected, text).clicked() {
                        picked = Some(candidate);
                    }
                }
            });
        if let Some(next) = picked {
            if next != *map_mode {
                *map_mode = next;
                changed = true;
            }
        }
    });
    changed
}
