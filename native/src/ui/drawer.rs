use super::*;

/// Footer drawer buttons are disabled while the phase is not Running, an
/// overlay modal is open or a pending event/outcome blocks the clock.
pub(crate) fn drawer_footer_blocked(
    phase: PlayPhase,
    overlay: &UiOverlayState,
    pending_event: bool,
    outcome: bool,
) -> bool {
    phase != PlayPhase::Running
        || overlay.pause_open
        || overlay.settings_open
        || overlay.save_load_open
        || overlay.treaty_negotiator_iso.is_some()
        || pending_event
        || outcome
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_drawer_footer(
    ui: &mut egui::Ui,
    phase: PlayPhase,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    show_quarterly_briefing: bool,
) {
    let blocked = drawer_footer_blocked(
        phase,
        overlay,
        world.6.pending.is_some(),
        world.7.outcome.is_some() || world.7.pending_quarterly_report.is_some(),
    );
    let blocked_hint = if phase != PlayPhase::Running {
        "Simulazione non avviata"
    } else if overlay.any_modal_open() {
        "Chiudi il modale aperto"
    } else {
        "Completa l'evento o l'esito in corso"
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        let day_size = crate::theme::button_auto_size(
            ui,
            "Avanza giorno",
            Some(Icon::Play),
            crate::theme::ButtonSize::Small,
        );
        let day_response = crate::theme::button_with_icon_sized(
            ui,
            "Avanza giorno",
            Icon::Play,
            crate::theme::ButtonVariant::Primary,
            crate::theme::ButtonSize::Small,
            egui::vec2(day_size.x, 30.0),
            crate::theme::ButtonSurface::Standard,
            !blocked,
        );
        let day_response = if blocked {
            day_response.on_hover_text(blocked_hint)
        } else {
            day_response.on_hover_text("Avanza di un giorno")
        };
        if day_response.clicked() && !blocked {
            advance_one_day(clock, world, economies, news, show_quarterly_briefing);
        }
        let month_size = crate::theme::button_auto_size(
            ui,
            "Avanza mese",
            Some(Icon::ArrowRight),
            crate::theme::ButtonSize::Small,
        );
        let month_response = crate::theme::button_with_icon_sized(
            ui,
            "Avanza mese",
            Icon::ArrowRight,
            crate::theme::ButtonVariant::Secondary,
            crate::theme::ButtonSize::Small,
            egui::vec2(month_size.x, 30.0),
            crate::theme::ButtonSurface::Standard,
            !blocked,
        );
        let month_response = if blocked {
            month_response.on_hover_text(blocked_hint)
        } else {
            month_response.on_hover_text("Avanza fino a fine mese")
        };
        if month_response.clicked() && !blocked {
            loop {
                advance_one_day(clock, world, economies, news, show_quarterly_briefing);
                if clock.is_month_end()
                    || time_blocked(world)
                    || overlay.any_modal_open()
                    || phase != PlayPhase::Running
                {
                    break;
                }
            }
        }
        let save_size = crate::theme::button_auto_size(
            ui,
            "Salva / Carica",
            Some(Icon::Save),
            crate::theme::ButtonSize::Small,
        );
        let save_response = crate::theme::button_with_icon_sized(
            ui,
            "Salva / Carica",
            Icon::Save,
            crate::theme::ButtonVariant::Ghost,
            crate::theme::ButtonSize::Small,
            egui::vec2(save_size.x, 30.0),
            crate::theme::ButtonSurface::Standard,
            !blocked,
        );
        let save_hint = format!("Salva / Carica Partita · {} slot", overlay.save_slots.len());
        let save_response = if blocked {
            save_response.on_hover_text(blocked_hint)
        } else {
            save_response.on_hover_text(save_hint)
        };
        if save_response.clicked() && !blocked {
            sfx.play(SfxKind::UiClick);
            overlay.open_save_load();
        }
    });
    if !notice.message.is_empty() {
        ui.add(
            egui::Label::new(
                egui::RichText::new(&notice.message)
                    .size(11.5)
                    .color(crate::theme::TEXT_SECONDARY),
            )
            .wrap(),
        );
    }
}
