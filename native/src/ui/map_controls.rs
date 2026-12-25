use super::*;

/// `.map-legend`: chrome chip with bold mode label + active legend, truncated
/// to ~360px with the full text in a tooltip. Shared by the contextual view
/// legend and the map-only wrapper (legacy test entry point).
pub(crate) fn draw_legend_chip(ui: &mut egui::Ui, mode: MapMode, detail: &str) {
    let label = format!("{}:", mode.label());
    let label_galley = ui.painter().layout_no_wrap(
        label.clone(),
        egui::FontId::proportional(10.5),
        theme::MAP_LEGEND_LABEL,
    );
    let gap = 4.0;
    let max_detail_w = (360.0 - 22.0 - label_galley.size().x - gap).max(40.0);
    let detail_galley = truncate_galley(ui, detail, 10.5, theme::TEXT_SECONDARY, max_detail_w);
    let content_size = egui::vec2(
        label_galley.size().x + gap + detail_galley.size().x,
        label_galley.size().y.max(detail_galley.size().y),
    );
    let full = format!("{label} {detail}");
    egui::Frame::new()
        .fill(theme::BG_CHROME)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
        .shadow(theme::shadow_light())
        .inner_margin(egui::Margin::symmetric(11, 5))
        .show(ui, |ui| {
            let (rect, response) = ui.allocate_exact_size(content_size, egui::Sense::hover());
            let painter = ui.painter();
            let y = rect.center().y;
            painter.galley(
                egui::pos2(rect.left(), y - label_galley.size().y * 0.5),
                label_galley.clone(),
                theme::MAP_LEGEND_LABEL,
            );
            painter.galley(
                egui::pos2(
                    rect.left() + label_galley.size().x + gap,
                    y - detail_galley.size().y * 0.5,
                ),
                detail_galley.clone(),
                theme::TEXT_SECONDARY,
            );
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
    let font = egui::FontId::proportional(11.5);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_SECONDARY);
    let size = egui::vec2(20.0 + 13.0 + 5.0 + probe.size().x, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let (fill, stroke, color) = if active {
            (
                theme::SELECTED_BG,
                egui::Stroke::new(1.0, theme::SELECTED_BORDER),
                theme::SELECTED_TEXT,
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
