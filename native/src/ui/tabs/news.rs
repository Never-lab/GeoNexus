use super::*;

/// Italian labels for the News tab category filter chips.
pub(crate) fn news_category_label(category: &str) -> &'static str {
    match category {
        "war" => "Guerra",
        "ai" => "Intelligenza Artificiale",
        "energy" => "Energia",
        "economy" => "Economia",
        "politics" => "Politica",
        "diplomacy" => "Diplomazia",
        "intelligence" => "Intel",
        "crisis" => "Crisi",
        _ => "Generale",
    }
}

pub(crate) const NEWS_CATEGORY_ORDER: [&str; 8] = [
    "war",
    "ai",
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

pub(crate) fn news_severity_color(severity: &str) -> egui::Color32 {
    match severity {
        "critical" => crate::theme::TEXT_DANGER,
        "warning" => crate::theme::TEXT_WARN,
        _ => crate::theme::TEXT_MUTED,
    }
}

pub(crate) fn draw_news_card(
    ui: &mut egui::Ui,
    item: &NewsItem,
    index: usize,
    clickable: bool,
) -> bool {
    let accent = news_severity_color(&item.severity);
    let wash = ui.painter().add(egui::Shape::Noop);
    let card = crate::theme::row().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 11.0;
            crate::artwork::draw_news_thumbnail(ui, &item.category, 112.0, 66.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().max(120.0));
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(news_category_label(&item.category))
                            .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                            .color(accent),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format_sim_date(item.day))
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                });
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&item.title)
                            .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                if !item.body.is_empty() {
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&item.body)
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                }
            });
        });
    });
    let rect = card.response.rect;
    let response = ui.interact(
        rect,
        ui.id()
            .with(("news-card", index, item.day, item.title.as_str())),
        egui::Sense::click(),
    );
    if clickable {
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.hovered() {
            ui.painter().set(
                wash,
                egui::Shape::rect_filled(
                    rect.expand2(egui::vec2(crate::theme::LEDGER_BLEED, 0.0)),
                    crate::theme::RADIUS_SM,
                    crate::theme::TICKER_HOVER_BG,
                ),
            );
        }
        response.clicked()
    } else {
        false
    }
}

pub(crate) fn draw_tab_news(
    player_iso: &str,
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
    ui.spacing_mut().item_spacing.y = 0.0;
    for (index, item) in filtered.iter().enumerate() {
        let clickable =
            !item.nation_iso.is_empty() && world_isos().any(|iso| iso == item.nation_iso.as_str());
        if draw_news_card(ui, item, index, clickable) && clickable {
            sfx.play(SfxKind::NationSelect);
            let iso = item.nation_iso.clone();
            focus.selected = Some(iso.clone());
            focus.hovered = None;
            focus.hovered_province = None;
            if iso != player_iso {
                overlay.drawer_open = false;
            }
        }
    }
}
