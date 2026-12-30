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
    let player_iso = world.player.iso();
    let Some(target_iso) = overlay.treaty_negotiator_iso.clone() else {
        return;
    };
    let target_name = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == target_iso)
        .map(|(_, economy)| economy.name.clone())
        .unwrap_or_else(|| target_iso.clone());
    let role_government = world.campaign.player_government;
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                if crate::modals::modal_header(
                    ui,
                    width,
                    &target_name,
                    "Trattati e vertici",
                    Some("Chiudi (Esc)"),
                ) {
                    closed = true;
                }
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 20,
                        right: 20,
                        top: 12,
                        bottom: 18,
                    })
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0);
                        let labels = TreatyNegotiatorTab::ALL.map(|candidate| candidate.label());
                        let active = TreatyNegotiatorTab::ALL
                            .iter()
                            .position(|candidate| *candidate == tab)
                            .unwrap_or(0);
                        if let Some(index) = theme::tab_bar(ui, &labels, active) {
                            tab = TreatyNegotiatorTab::ALL[index];
                        }
                        ui.add_space(8.0);
                        ui.add_space(12.0);
                        egui::ScrollArea::vertical()
                            .id_salt("treaty-negotiator-scroll")
                            .max_height(scroll_height)
                            .show(ui, |ui| match tab {
                                TreatyNegotiatorTab::Treaties => {
                                    theme::section_title(ui, "Trattati attivi");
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
                                    theme::section_title(ui, "Proponi un trattato");
                                    ui.add_space(4.0);
                                    let nations_snapshot = nation_slice(economies);
                                    let trust = world.nexus.memory_for(&target_iso).trust;
                                    for kind in TREATY_ORDER {
                                        let meta = treaty_meta(kind);
                                        let evaluation = evaluate_treaty_acceptance(
                                            player_iso,
                                            &target_iso,
                                            kind,
                                            &nations_snapshot,
                                            &world.intel,
                                            &world.wars,
                                            &world.diplomacy,
                                            role_government,
                                            trust,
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
                                        .find(|nation| nation.iso_num == player_iso);
                                    let target_econ = nations_snapshot
                                        .iter()
                                        .find(|nation| nation.iso_num == target_iso);
                                    for track in SummitTrack::ORDER {
                                        let meta = track.meta();
                                        let cd_left = summit_cooldown_remaining(
                                            &world.diplomacy,
                                            &target_iso,
                                            track,
                                            clock.day,
                                        );
                                        let host_present = player_econ
                                            .and_then(|economy| {
                                                summit_official(economy, track, false)
                                            })
                                            .is_some();
                                        let guest_present = target_econ
                                            .and_then(|economy| {
                                                summit_official(economy, track, true)
                                            })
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
                                            world.nexus.memory_for(&target_iso).trust,
                                        );
                                        ui.add_space(6.0);
                                    }
                                }
                                TreatyNegotiatorTab::History => {
                                    draw_exchange_history(
                                        ui,
                                        &world.diplomacy,
                                        &target_iso,
                                        &target_name,
                                    );
                                }
                            });
                    });
            }),
        );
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
            player_iso,
            &mut world.diplomacy,
            &mut world.intel,
            &world.wars,
            economies,
            clock.day,
            &target_iso,
            track,
            false,
            world.nexus.memory_for(&target_iso).trust,
            news,
            sfx,
        );
    }
}
