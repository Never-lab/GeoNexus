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

/// Maps a news item to its actionable tab, optional foreign nation ISO, and
/// Italian CTA label (#146).
pub(crate) fn news_action_target(
    item: &NewsItem,
    player_iso: &str,
) -> Option<(UiTab, Option<String>, &'static str)> {
    let valid_iso = (!item.nation_iso.is_empty()
        && world_isos().any(|iso| iso == item.nation_iso.as_str()))
    .then(|| item.nation_iso.clone());
    let foreign_iso = valid_iso.filter(|iso| iso != player_iso);
    match item.category.as_str() {
        "energy" => Some((UiTab::Energy, None, "Apri Energia →")),
        "economy" => Some((UiTab::Economy, None, "Apri Economia →")),
        "politics" => Some((UiTab::Politics, None, "Apri Politica →")),
        "war" => Some((UiTab::War, foreign_iso, "Apri Guerra →")),
        "diplomacy" => Some((UiTab::World, foreign_iso, "Apri Mondo →")),
        "intelligence" => Some((UiTab::Intelligence, foreign_iso, "Apri Intelligence →")),
        "ai" => Some((UiTab::State, None, "Apri Stato →")),
        _ => foreign_iso.map(|iso| (UiTab::World, Some(iso), "Apri Nazione →")),
    }
}

pub(crate) fn draw_news_card(
    ui: &mut egui::Ui,
    item: &NewsItem,
    index: usize,
    highlighted: bool,
    scroll_to: bool,
    action_label: Option<&str>,
) -> bool {
    let accent = news_severity_color(&item.severity);
    let wash = ui.painter().add(egui::Shape::Noop);
    let clickable = action_label.is_some();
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
                if let Some(cta) = action_label {
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new(cta)
                            .size(12.0)
                            .color(crate::theme::ACCENT_BRASS),
                    );
                }
            });
        });
    });
    let rect = card.response.rect;
    if highlighted {
        ui.painter().set(
            wash,
            egui::Shape::rect_filled(
                rect.expand2(egui::vec2(crate::theme::LEDGER_BLEED, 0.0)),
                crate::theme::RADIUS_SM,
                egui::Color32::from_rgba_unmultiplied(197, 163, 90, 32),
            ),
        );
        ui.painter().rect_stroke(
            rect.expand2(egui::vec2(crate::theme::LEDGER_BLEED, 0.0)),
            crate::theme::RADIUS_SM,
            egui::Stroke::new(1.5, crate::theme::ACCENT_BRASS),
            egui::StrokeKind::Inside,
        );
    }
    let response = ui.interact(
        rect,
        ui.id()
            .with(("news-card", index, item.day, item.title.as_str())),
        egui::Sense::click(),
    );
    if scroll_to {
        response.scroll_to_me(Some(egui::Align::Center));
    }
    if clickable {
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.hovered() && !highlighted {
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_news(
    player_iso: &str,
    ui: &mut egui::Ui,
    news: &NewsLog,
    world_ui: &mut WorldUiState,
    focus: &mut NationFocus,
    tab: &mut UiTab,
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
    let should_scroll = world_ui.scroll_to_highlighted_news;
    let mut scrolled = false;
    for (index, item) in filtered.iter().enumerate() {
        let highlighted = world_ui
            .highlighted_news_key
            .as_ref()
            .is_some_and(|(day, title)| *day == item.day && title == &item.title);
        let scroll_to = highlighted && should_scroll && !scrolled;
        if scroll_to {
            scrolled = true;
        }
        let target = news_action_target(item, player_iso);
        let action_label = target.as_ref().map(|(_, _, label)| *label);
        if draw_news_card(ui, item, index, highlighted, scroll_to, action_label) {
            if let Some((dest_tab, foreign_iso, _)) = target {
                sfx.play(SfxKind::UiClick);
                world_ui.highlighted_news_key = Some((item.day, item.title.clone()));
                if let Some(iso) = foreign_iso {
                    focus.selected = Some(iso);
                    focus.hovered = None;
                    focus.hovered_province = None;
                    overlay.drawer_open = dest_tab != UiTab::World;
                } else {
                    focus.selected = Some(player_iso.to_string());
                    overlay.drawer_open = true;
                }
                *tab = dest_tab;
            }
        }
    }
    if scrolled || should_scroll {
        world_ui.scroll_to_highlighted_news = false;
    }
}
