use super::*;

/// Minimal drawer notice footer: time and save actions live once in the top HUD (#136).
pub(crate) fn draw_drawer_footer(ui: &mut egui::Ui, notice: &SaveNotice) {
    if notice.message.is_empty() {
        return;
    }
    ui.add(
        egui::Label::new(
            egui::RichText::new(&notice.message)
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
        )
        .wrap(),
    );
}
