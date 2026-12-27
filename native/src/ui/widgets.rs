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

pub(crate) fn rich_text_job(parts: &[(&str, f32, egui::Color32, f32)]) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    for (text, size, color, spacing) in parts {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(*size),
                color: *color,
                extra_letter_spacing: *spacing,
                ..Default::default()
            },
        );
    }
    job
}

pub(crate) fn rich_label(
    ui: &mut egui::Ui,
    parts: &[(&str, f32, egui::Color32, f32)],
) -> egui::Response {
    ui.label(rich_text_job(parts))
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

pub(crate) fn section_heading(ui: &mut egui::Ui, text: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: crate::theme::font_ui_regular(ui.ctx(), 11.0),
            color: theme::TEXT_MUTED,
            extra_letter_spacing: 0.77,
            ..Default::default()
        },
    );
    ui.label(job);
}

pub(crate) fn mini_stat(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    value: String,
    color: egui::Color32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 40.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(5),
        egui::Color32::from_rgba_unmultiplied(13, 17, 21, 199),
        egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(155, 166, 178, 31),
        ),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.left() + 7.0, rect.top() + 5.0),
        egui::Align2::LEFT_TOP,
        label,
        crate::theme::font_ui_regular(ui.ctx(), 9.5),
        egui::Color32::from_rgb(124, 134, 145),
    );
    painter.text(
        egui::pos2(rect.left() + 7.0, rect.top() + 21.0),
        egui::Align2::LEFT_TOP,
        value,
        crate::theme::font_ui_regular(ui.ctx(), 11.0),
        color,
    );
}
