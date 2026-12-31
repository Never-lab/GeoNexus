use super::*;
use crate::skin;

pub(crate) fn rail_button(
    ui: &mut egui::Ui,
    tab: UiTab,
    active: bool,
    alert_count: usize,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(76.0, 52.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || response.has_focus();
        let pressed = response.is_pointer_button_down_on();
        let (plate, color) = if active {
            (Some(skin::HOVER), theme::TEXT_PRIMARY)
        } else if pressed {
            (Some(skin::PRESSED), theme::TEXT_PRIMARY)
        } else if hovered {
            (Some(skin::REST), theme::TEXT_PRIMARY)
        } else {
            (None, theme::TEXT_MUTED)
        };
        let icon_color = if active { theme::ACCENT_BRASS } else { color };
        let painter = ui.painter();
        if let Some(tint) = plate {
            skin::plate(painter, skin::Skin::Button, rect, tint);
        }
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.center().y - 9.0),
            egui::vec2(20.0, 20.0),
        );
        crate::icons::paint(painter, rail_icon(tab), icon_rect, icon_color);
        painter.text(
            egui::pos2(rect.center().x, rect.center().y + 14.0),
            egui::Align2::CENTER_CENTER,
            tab.title(),
            theme::font_ui_regular(ui.ctx(), 12.0),
            color,
        );
        if alert_count > 0 {
            let badge_text = if alert_count > 9 {
                "9+".to_string()
            } else {
                alert_count.to_string()
            };
            let badge_w = if alert_count > 9 { 20.0 } else { 15.0 };
            let badge_rect = egui::Rect::from_center_size(
                egui::pos2(icon_rect.right() + 9.0, icon_rect.top() + 2.0),
                egui::vec2(badge_w, 15.0),
            );
            painter.rect_filled(
                badge_rect,
                egui::CornerRadius::same(8),
                theme::ACCENT_CRIMSON,
            );
            painter.text(
                badge_rect.center(),
                egui::Align2::CENTER_CENTER,
                badge_text,
                theme::font_ui_regular(ui.ctx(), 10.5),
                egui::Color32::WHITE,
            );
        }
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip.to_string())
}

pub(crate) fn draw_tab_rail(
    ui: &mut egui::Ui,
    tab: &mut UiTab,
    alerts: &RailAlerts,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (idx, candidate) in UiTab::ALL.iter().copied().enumerate() {
            // Hairline group dividers separating Internal Command,
            // Economy/Energy, and Foreign/Defense/News pillars.
            if matches!(idx, 2 | 4 | 8) {
                let (sep_rect, _) =
                    ui.allocate_exact_size(egui::vec2(52.0, 9.0), egui::Sense::hover());
                ui.painter().hline(
                    sep_rect.x_range(),
                    sep_rect.center().y,
                    egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
                );
            }
            let active = *tab == candidate && overlay.drawer_open;
            let count = alerts.count_for(candidate);
            let tooltip = alerts.tooltip_for(candidate);
            if rail_button(ui, candidate, active, count, &tooltip).clicked() {
                sfx.play(SfxKind::UiClick);
                if overlay.drawer_open && *tab == candidate {
                    overlay.drawer_open = false;
                } else {
                    *tab = candidate;
                    overlay.drawer_open = true;
                }
            }
        }
    });
}
