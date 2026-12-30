use super::*;

pub(crate) fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect {
        min: Vec2::new(rect.min.x, rect.min.y),
        max: Vec2::new(rect.max.x, rect.max.y),
    }
}

pub(crate) fn format_sim_date(day: u32) -> String {
    let clock = GameClock { day };
    let (year, month, date) = clock.date_parts();
    format!(
        "{:02} {} {}",
        date,
        crate::economy::MONTHS_IT[(month as usize).saturating_sub(1) % 12],
        year
    )
}

pub(crate) fn truncate_galley(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    color: egui::Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let font = crate::theme::font_ui_regular(ui.ctx(), size);
    let painter = ui.painter();
    let full = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    if full.size().x <= max_width || text.is_empty() {
        return full;
    }
    let chars: Vec<char> = text.chars().collect();
    for keep in (0..chars.len()).rev() {
        let mut candidate: String = chars[..keep].iter().collect();
        candidate.push('…');
        let galley = painter.layout_no_wrap(candidate, font.clone(), color);
        if galley.size().x <= max_width {
            return galley;
        }
    }
    painter.layout_no_wrap("…".to_string(), font, color)
}
