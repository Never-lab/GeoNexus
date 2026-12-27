use super::*;

/// Treaty Negotiator modal: Treaties / Summits / History tabs for one target.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_treaty_negotiator(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
    world_ui: &mut WorldUiState,
) {
    let Some(target_iso) = overlay.treaty_negotiator_iso.clone() else {
        return;
    };
    let target_name = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == target_iso)
        .map(|(_, economy)| economy.name.clone())
        .unwrap_or_else(|| target_iso.clone());
    let role_government = world.5.player_government;
    let screen = ctx.viewport_rect();
    let width = (screen.width() - 32.0).clamp(320.0, 620.0);
    let backdrop_response = backdrop(ctx, "treaty-negotiator-backdrop", 168);
    if backdrop_response.clicked() {
        sfx.play(SfxKind::UiClick);
        overlay.close_treaty_negotiator();
        world_ui.treaty_revoke_confirm = None;
        return;
    }
    let mut tab = overlay.treaty_negotiator_tab;
    let mut closed = false;
    let mut clicked_propose: Option<TreatyKind> = None;
    let mut clicked_summit: Option<SummitTrack> = None;
    let scroll_height = (screen.height() * 0.80 - 150.0).max(160.0);
    egui::Window::new("Negoziatore Trattati")
        .id(egui::Id::new("treaty-negotiator"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(modal_frame(
            egui::Color32::from_rgba_unmultiplied(20, 25, 31, 250),
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let header = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 14,
                    top: 14,
                    bottom: 12,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            egui::CornerRadius::same(8),
                            theme::BRASS_SOFT,
                            egui::Stroke::new(1.0, theme::BORDER_STRONG),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(19.0, 19.0));
                        crate::icons::paint(
                            ui.painter(),
                            Icon::Scale,
                            glyph_rect,
                            theme::ACCENT_BRASS,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                "NEGOZIATORE TRATTATI",
                                0.0,
                                egui::TextFormat {
                                    font_id: crate::theme::font_ui_regular(ui.ctx(), 10.0),
                                    color: theme::ACCENT_BRASS,
                                    extra_letter_spacing: 0.8,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.label(
                                egui::RichText::new(format!(
                                    "Negoziatore Trattati — {target_name}"
                                ))
                                .size(17.0)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::icon_button(
                                ui,
                                Icon::Close,
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                                Some("Chiudi (Esc)"),
                            )
                            .clicked()
                            {
                                closed = true;
                            }
                        });
                    });
                });
            let header_rect = header.response.rect;
            ui.painter().set(
                bg_idx,
                theme::vertical_gradient_shape(
                    header_rect,
                    egui::CornerRadius {
                        nw: theme::RADIUS_LG,
                        ne: theme::RADIUS_LG,
                        sw: 0,
                        se: 0,
                    },
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28),
                    egui::Color32::from_rgba_unmultiplied(18, 23, 29, 13),
                ),
            );
            ui.painter().hline(
                header_rect.x_range(),
                header_rect.bottom() - 0.5,
                egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
            );
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 12,
                    bottom: 18,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for candidate in TreatyNegotiatorTab::ALL {
                            if theme::segmented_button(
                                ui,
                                candidate.label(),
                                tab == candidate,
                                true,
                            )
                            .clicked()
                            {
                                tab = candidate;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("treaty-negotiator-scroll")
                        .max_height(scroll_height)
                        .show(ui, |ui| match tab {
                            TreatyNegotiatorTab::Treaties => {
                                section_heading(ui, "TRATTATI ATTIVI");
                                ui.add_space(3.0);
                                draw_active_treaties_list(
                                    ui,
                                    &mut *world,
                                    clock,
                                    economies,
                                    notice,
                                    news,
                                    sfx,
                                    world_ui,
                                    &target_iso,
                                    role_government,
                                );
                                ui.add_space(10.0);
                                section_heading(ui, "PROPONI UN NUOVO TRATTATO");
                                ui.add_space(4.0);
                                let nations_snapshot = nation_slice(economies);
                                for kind in TREATY_ORDER {
                                    let meta = treaty_meta(kind);
                                    let evaluation = evaluate_treaty_acceptance(
                                        player_iso(),
                                        &target_iso,
                                        kind,
                                        &nations_snapshot,
                                        &world.3,
                                        &world.2,
                                        &world.4,
                                        role_government,
                                    );
                                    draw_treaty_card(
                                        ui,
                                        meta,
                                        &evaluation,
                                        role_government,
                                        &mut clicked_propose,
                                    );
                                    ui.add_space(6.0);
                                }
                            }
                            TreatyNegotiatorTab::Summits => {
                                let nations_snapshot = nation_slice(economies);
                                let player_econ = nations_snapshot
                                    .iter()
                                    .find(|nation| nation.iso_num == player_iso());
                                let target_econ = nations_snapshot
                                    .iter()
                                    .find(|nation| nation.iso_num == target_iso);
                                for track in SummitTrack::ORDER {
                                    let meta = track.meta();
                                    let cd_left = summit_cooldown_remaining(
                                        &world.4,
                                        &target_iso,
                                        track,
                                        clock.day,
                                    );
                                    let host_present = player_econ
                                        .and_then(|economy| summit_official(economy, track, false))
                                        .is_some();
                                    let guest_present = target_econ
                                        .and_then(|economy| summit_official(economy, track, true))
                                        .is_some();
                                    let availability = summit_availability(
                                        meta,
                                        cd_left,
                                        host_present,
                                        guest_present,
                                        role_government,
                                        player_econ
                                            .map(|economy| economy.political_capital)
                                            .unwrap_or(0.0),
                                        player_econ
                                            .map(|economy| economy.treasury_b)
                                            .unwrap_or(0.0),
                                    );
                                    draw_summit_row(
                                        ui,
                                        meta,
                                        &availability,
                                        host_present,
                                        guest_present,
                                        &mut clicked_summit,
                                    );
                                    ui.add_space(6.0);
                                }
                            }
                            TreatyNegotiatorTab::History => {
                                draw_exchange_history(ui, &world.4, &target_iso, &target_name);
                            }
                        });
                });
        });
    if closed {
        sfx.play(SfxKind::UiClick);
        overlay.close_treaty_negotiator();
        world_ui.treaty_revoke_confirm = None;
        return;
    }
    overlay.treaty_negotiator_tab = tab;
    if let Some(kind) = clicked_propose {
        sfx.play(SfxKind::UiClick);
        let (message, accepted) = perform_propose_treaty(
            world,
            economies,
            clock.day,
            role_government,
            &target_iso,
            kind,
            news,
        );
        notice.message = message;
        if accepted {
            sfx.play(SfxKind::TreatySigned);
        } else {
            sfx.play(SfxKind::Alert);
        }
    }
    if let Some(track) = clicked_summit {
        notice.message = perform_hold_summit(
            &mut world.4,
            &mut world.3,
            &world.2,
            economies,
            clock.day,
            &target_iso,
            track,
            false,
            news,
            sfx,
        );
    }
}
