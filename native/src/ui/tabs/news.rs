use super::*;

/// Italian labels for the News tab category filter chips (web NewsPanel).
pub(crate) fn news_category_label(category: &str) -> &'static str {
    match category {
        "war" => "Guerra",
        "energy" => "Energia",
        "economy" => "Economia",
        "politics" => "Politica",
        "diplomacy" => "Diplomazia",
        "intelligence" => "Intel",
        "crisis" => "Crisi",
        _ => "Generale",
    }
}

pub(crate) const NEWS_CATEGORY_ORDER: [&str; 7] = [
    "war",
    "energy",
    "economy",
    "politics",
    "diplomacy",
    "intelligence",
    "general",
];

/// Categories present in the news log, in the web NewsPanel chip order.
pub(crate) fn news_filter_categories(news: &NewsLog) -> Vec<String> {
    let mut present: Vec<&str> = Vec::new();
    for item in news.structured_items() {
        if !present.contains(&item.category.as_str()) {
            present.push(item.category.as_str());
        }
    }
    let mut ordered: Vec<String> = Vec::new();
    for key in NEWS_CATEGORY_ORDER {
        if present.contains(&key) {
            ordered.push(key.to_string());
        }
    }
    for category in present {
        if !NEWS_CATEGORY_ORDER.contains(&category) && !ordered.iter().any(|c| c == category) {
            ordered.push(category.to_string());
        }
    }
    ordered
}

pub(crate) fn news_severity_colors(severity: &str) -> (egui::Color32, egui::Color32) {
    match severity {
        "critical" => (
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122),
            parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER),
        ),
        "warning" => (
            egui::Color32::from_rgba_unmultiplied(201, 157, 80, 107),
            parse_hex_color("#dec084", crate::theme::TEXT_WARN),
        ),
        _ => (
            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 46),
            parse_hex_color("#8baec7", crate::theme::ACCENT_STEEL),
        ),
    }
}

pub(crate) fn draw_news_card(
    ui: &mut egui::Ui,
    item: &NewsItem,
    index: usize,
    clickable: bool,
) -> bool {
    let (border, accent) = news_severity_colors(&item.severity);
    let card = egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin {
            left: 14,
            right: 11,
            top: 9,
            bottom: 9,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(news_category_label(&item.category).to_uppercase())
                        .size(10.0)
                        .strong()
                        .color(accent),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format_sim_date(item.day))
                            .size(10.5)
                            .color(crate::theme::TEXT_MUTED),
                    );
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&item.title)
                        .size(12.5)
                        .strong()
                        .color(parse_hex_color("#ece7da", crate::theme::TEXT_PRIMARY)),
                )
                .wrap(),
            );
            if !item.body.is_empty() {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&item.body)
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            }
        });
    let rect = card.response.rect;
    let painter = ui.painter();
    painter.rect_filled(
        egui::Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + 3.0, rect.bottom()),
        ),
        egui::CornerRadius {
            nw: 10,
            sw: 10,
            ne: 0,
            se: 0,
        },
        accent,
    );
    let response = ui.interact(
        rect,
        ui.id()
            .with(("news-card", index, item.day, item.title.as_str())),
        egui::Sense::click(),
    );
    if clickable {
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.hovered() {
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(10),
                egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                egui::StrokeKind::Inside,
            );
        }
        response.clicked()
    } else {
        false
    }
}

pub(crate) fn draw_tab_news(
    ui: &mut egui::Ui,
    news: &NewsLog,
    world_ui: &mut WorldUiState,
    focus: &mut NationFocus,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let categories = news_filter_categories(news);
    if let Some(selected) = world_ui.news_filter.as_deref() {
        if !categories.iter().any(|category| category == selected) {
            world_ui.news_filter = None;
        }
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        if theme::segmented_button(ui, "Tutte", world_ui.news_filter.is_none(), true).clicked() {
            world_ui.news_filter = None;
        }
        for category in &categories {
            let active = world_ui.news_filter.as_deref() == Some(category.as_str());
            if theme::segmented_button(ui, news_category_label(category), active, true).clicked() {
                world_ui.news_filter = Some(category.clone());
            }
        }
    });
    ui.add_space(6.0);
    let filtered: Vec<&NewsItem> = news
        .structured_items()
        .iter()
        .rev()
        .filter(|item| {
            world_ui
                .news_filter
                .as_deref()
                .is_none_or(|filter| item.category == filter)
        })
        .collect();
    if filtered.is_empty() {
        ui.label(
            egui::RichText::new("Nessuna notizia")
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
        );
        return;
    }
    ui.spacing_mut().item_spacing.y = 7.0;
    for (index, item) in filtered.iter().enumerate() {
        let clickable =
            !item.nation_iso.is_empty() && world_isos().any(|iso| iso == item.nation_iso.as_str());
        if draw_news_card(ui, item, index, clickable) && clickable {
            sfx.play(SfxKind::NationSelect);
            let iso = item.nation_iso.clone();
            focus.selected = Some(iso.clone());
            focus.hovered = None;
            focus.hovered_province = None;
            if iso != player_iso() {
                overlay.drawer_open = false;
            }
        }
    }
}
