use super::*;

pub(crate) fn ticker_severity_dot_color(severity: &str) -> egui::Color32 {
    match severity {
        "warning" => parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
        "critical" => parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
        _ => parse_hex_color("#7d9cb5", crate::theme::ACCENT_STEEL),
    }
}

/// Full-width bottom news ticker strip (web `App.tsx:2084-2110`): LIVE label,
/// up to 5 newest structured items with severity dot, date, truncated title,
/// separators, hover wash and click to the News tab. Clipped horizontally.
pub(crate) fn draw_news_ticker(
    ui: &mut egui::Ui,
    news: &NewsLog,
    focus: &mut NationFocus,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let full_rect = ui.max_rect();
    let painter = ui.painter().clone();
    painter.hline(
        full_rect.x_range(),
        full_rect.top() + 0.5,
        egui::Stroke::new(1.0, crate::theme::TICKER_BORDER),
    );
    let label_galley = painter.layout_no_wrap(
        "LIVE".to_string(),
        crate::theme::font_ui_regular(ui.ctx(), 10.5),
        crate::theme::ACCENT_BRASS,
    );
    let label_w = 13.0 * 2.0 + label_galley.size().x;
    let label_rect =
        egui::Rect::from_min_size(full_rect.min, egui::vec2(label_w, full_rect.height()));
    painter.rect_filled(label_rect, 0.0, crate::theme::TICKER_LABEL_BG);
    painter.vline(
        label_rect.right(),
        full_rect.y_range(),
        egui::Stroke::new(1.0, crate::theme::TICKER_LABEL_BORDER),
    );
    painter.galley(
        egui::pos2(
            label_rect.left() + 13.0,
            label_rect.center().y - label_galley.size().y * 0.5,
        ),
        label_galley,
        crate::theme::ACCENT_BRASS,
    );
    let viewport = egui::Rect::from_min_max(
        egui::pos2(label_rect.right() + 12.0, full_rect.top()),
        egui::pos2(full_rect.right() - 12.0, full_rect.bottom()),
    );
    if viewport.width() <= 4.0 {
        return;
    }
    let clip_painter = painter.with_clip_rect(egui::Rect::from_min_max(
        egui::pos2(label_rect.right(), full_rect.top()),
        full_rect.max,
    ));
    let items = news.latest_items(5);
    if items.is_empty() {
        clip_painter.text(
            egui::pos2(viewport.left(), viewport.center().y),
            egui::Align2::LEFT_CENTER,
            "Nessuna notizia",
            crate::theme::font_ui_regular(ui.ctx(), 11.5),
            crate::theme::TEXT_MUTED,
        );
        return;
    }
    let sep_galley = painter.layout_no_wrap(
        "•".to_string(),
        crate::theme::font_ui_regular(ui.ctx(), 12.0),
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 102),
    );
    let gap = 10.0;
    let fixed: Vec<f32> = items
        .iter()
        .map(|item| {
            let date = format!("[{}]", format_sim_date(item.day));
            let date_galley = painter.layout_no_wrap(
                date,
                crate::theme::font_ui_regular(ui.ctx(), 10.5),
                crate::theme::TEXT_MUTED,
            );
            16.0 + 6.0 + 6.0 + date_galley.size().x + 6.0
        })
        .collect();
    let title_natural: Vec<f32> = items
        .iter()
        .map(|item| {
            let galley = painter.layout_no_wrap(
                item.title.clone(),
                crate::theme::font_ui_regular(ui.ctx(), 11.5),
                crate::theme::TEXT_SECONDARY,
            );
            galley.size().x.min(350.0)
        })
        .collect();
    let count = items.len() as f32;
    let gaps = (items.len() * 2 - 2) as f32 * gap;
    let seps = (items.len() - 1) as f32 * sep_galley.size().x;
    let fixed_total: f32 = fixed.iter().sum();
    let natural_total: f32 = fixed_total + title_natural.iter().sum::<f32>() + gaps + seps;
    let title_cap = if natural_total <= viewport.width() {
        350.0
    } else {
        ((viewport.width() - fixed_total - seps - gaps) / count).clamp(40.0, 350.0)
    };
    let mut x = viewport.left();
    for (index, item) in items.iter().enumerate() {
        let date_text = format!("[{}]", format_sim_date(item.day));
        let date_galley = painter.layout_no_wrap(
            date_text,
            crate::theme::font_ui_regular(ui.ctx(), 10.5),
            crate::theme::TEXT_MUTED,
        );
        let severity_color = match item.severity.as_str() {
            "warning" => parse_hex_color("#fde68a", crate::theme::TEXT_WARNING_SOFT),
            "critical" => parse_hex_color("#fda4af", crate::theme::TEXT_CRITICAL),
            _ => crate::theme::TEXT_SECONDARY,
        };
        let title_galley = truncate_galley(
            ui,
            &item.title,
            if item.severity == "critical" {
                11.8
            } else {
                11.5
            },
            severity_color,
            title_cap,
        );
        let item_w = fixed[index] + title_galley.size().x;
        if x >= viewport.right() - 4.0 {
            break;
        }
        let item_rect = egui::Rect::from_min_size(
            egui::pos2(x, viewport.center().y - 12.0),
            egui::vec2(item_w, 24.0),
        );
        let clipped = item_rect.intersect(viewport);
        let response = ui.interact(
            clipped,
            ui.id()
                .with(("ticker-item", index, item.day, item.title.as_str())),
            egui::Sense::click(),
        );
        let hovered = response.hovered();
        if hovered {
            clip_painter.rect_filled(
                item_rect,
                egui::CornerRadius::same(5),
                crate::theme::TICKER_HOVER_BG,
            );
        }
        let dot_center = egui::pos2(x + 8.0 + 3.0, viewport.center().y);
        clip_painter.circle_filled(dot_center, 3.0, ticker_severity_dot_color(&item.severity));
        clip_painter.galley(
            egui::pos2(
                x + 8.0 + 6.0 + 6.0,
                viewport.center().y - date_galley.size().y * 0.5,
            ),
            date_galley.clone(),
            crate::theme::TEXT_MUTED,
        );
        let title_x = x + 8.0 + 6.0 + 6.0 + date_galley.size().x + 6.0;
        let title_color = if hovered {
            crate::theme::TEXT_PRIMARY
        } else {
            severity_color
        };
        clip_painter.galley(
            egui::pos2(title_x, viewport.center().y - title_galley.size().y * 0.5),
            title_galley,
            title_color,
        );
        let response = response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("{} — {}", item.title, item.body));
        if response.clicked() {
            sfx.play(SfxKind::UiClick);
            focus.selected = Some(player_iso().to_string());
            focus.hovered = None;
            focus.hovered_province = None;
            *tab = UiTab::News;
            overlay.drawer_open = true;
            return;
        }
        x += item_w;
        if index + 1 < items.len() {
            x += gap;
            clip_painter.galley(
                egui::pos2(x, viewport.center().y - sep_galley.size().y * 0.5),
                sep_galley.clone(),
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 102),
            );
            x += sep_galley.size().x + gap;
        }
    }
}
