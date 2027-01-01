use super::*;

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ShellState<'w> {
    pub(crate) phase: Res<'w, State<PlayPhase>>,
    pub(crate) next_phase: ResMut<'w, NextState<PlayPhase>>,
    pub(crate) view: Res<'w, State<MapView>>,
    pub(crate) next_view: ResMut<'w, NextState<MapView>>,
    pub(crate) presentation: ResMut<'w, crate::game::GlobePresentation>,
    pub(crate) marker_layer: ResMut<'w, crate::globe::PlantMarkerLayer>,
    pub(crate) hovered_plant: Res<'w, HoveredPlantMarker>,
    pub(crate) focus: ResMut<'w, NationFocus>,
    pub(crate) state_ui: ResMut<'w, StateUiState>,
    pub(crate) gov_ui: ResMut<'w, GovernmentUiState>,
    pub(crate) cities: Option<Res<'w, crate::cities::WorldCities>>,
    pub(crate) land_index: Option<Res<'w, crate::countries::CountryLandIndex>>,
    pub(crate) province_index: Option<Res<'w, crate::map::ProvinceIndex>>,
    pub(crate) province_labels: Option<Res<'w, crate::map::ProvinceLabels>>,
    pub(crate) fronts: Res<'w, crate::world3d::front::WarFronts>,
    pub(crate) player_plants: Res<'w, crate::globe::PlayerPlants>,
    pub(crate) placement: ResMut<'w, PlantPlacementState>,
    pub(crate) start_menu: ResMut<'w, StartMenuState>,
    pub(crate) world_ui: ResMut<'w, WorldUiState>,
    pub(crate) politics_ui: ResMut<'w, PoliticsUiState>,
    pub(crate) economy_ui: ResMut<'w, EconomyUiState>,
    pub(crate) overlay: ResMut<'w, UiOverlayState>,
    pub(crate) settings: ResMut<'w, GameSettings>,
    pub(crate) sfx: ResMut<'w, SfxRequests>,
    pub(crate) fps: Res<'w, FpsMeter>,
    pub(crate) camera_focus: ResMut<'w, CameraFocus>,
    pub(crate) tutorial: ResMut<'w, crate::tutorial::TutorialState>,
}

/// The simulated world as the UI and the daily tick see it.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct WorldResources<'w> {
    pub(crate) player: ResMut<'w, PlayerNation>,
    pub(crate) market: ResMut<'w, GlobalMarket>,
    pub(crate) climate: ResMut<'w, ClimateState>,
    pub(crate) wars: ResMut<'w, ActiveWars>,
    pub(crate) intel: ResMut<'w, IntelState>,
    pub(crate) diplomacy: ResMut<'w, DiplomacyState>,
    pub(crate) campaign: ResMut<'w, CampaignState>,
    pub(crate) events: ResMut<'w, EventState>,
    pub(crate) mandate: ResMut<'w, MandateState>,
    pub(crate) nexus: ResMut<'w, crate::nexus::NexusState>,
    pub(crate) rng: ResMut<'w, crate::rng::SimRng>,
}

// --- Floating shell geometry (web layout.css:548-720, 907-998) -------------

pub(crate) const RAIL_LEFT: f32 = 12.0;
pub(crate) const RAIL_TOP: f32 = 72.0;
pub(crate) const RAIL_WIDTH: f32 = 88.0;
pub(crate) const DRAWER_LEFT: f32 = 108.0;
pub(crate) const DRAWER_TOP: f32 = 72.0;
pub(crate) const DOCK_RIGHT: f32 = 12.0;
pub(crate) const DOCK_BOTTOM: f32 = 48.0;
pub(crate) const INSPECTOR_RIGHT: f32 = 12.0;
pub(crate) const INSPECTOR_TOP: f32 = 72.0;
/// Height of the top bar.
pub(crate) const HUD_HEIGHT: f32 = 60.0;
/// Drawer header with its illustration.
pub(crate) const DRAWER_HEADER_HEIGHT: f32 = 104.0;
/// Horizontal padding of the drawer: every block sits on this one column.
pub(crate) const DRAWER_PAD_X: f32 = 20.0;
pub(crate) const DRAWER_FOOTER_PAD_Y: f32 = 12.0;

/// Expanded command drawer width: `clamp(540px, 40vw, 660px)` so enlarged HD
/// cabinet portraits, larger bold typography, Economy analytics, and Energy
/// regional grids breathe comfortably.
pub(crate) fn drawer_width(viewport_width: f32) -> f32 {
    (viewport_width * 0.40).clamp(540.0, 660.0)
}

/// Web `.command-drawer` height: top HUD+12 to bottom ticker+12.
pub(crate) fn drawer_height(viewport_height: f32) -> f32 {
    (viewport_height - DRAWER_TOP - DOCK_BOTTOM).max(160.0)
}

pub(crate) fn rail_area_offset() -> [f32; 2] {
    [RAIL_LEFT, RAIL_TOP]
}

pub(crate) fn drawer_area_offset() -> [f32; 2] {
    [DRAWER_LEFT, DRAWER_TOP]
}

pub(crate) fn dock_area_offset() -> [f32; 2] {
    [-DOCK_RIGHT, -DOCK_BOTTOM]
}

pub(crate) fn inspector_area_offset() -> [f32; 2] {
    [-INSPECTOR_RIGHT, INSPECTOR_TOP]
}

/// `.nav-rail` max-height leaves the ticker strip (36+12) and a 16px gap.
pub(crate) fn rail_max_height(viewport_height: f32) -> f32 {
    (viewport_height - RAIL_TOP - DOCK_BOTTOM - 16.0).max(120.0)
}

/// `.foreign-inspector` width: 400px, narrowed to 348px under 1000px.
pub(crate) fn inspector_width(viewport_width: f32) -> f32 {
    if viewport_width < 1000.0 {
        348.0
    } else {
        400.0
    }
}

/// `.foreign-inspector` max-height leaves room for legend + dock pills below.
pub(crate) fn inspector_max_height(viewport_height: f32) -> f32 {
    (viewport_height - INSPECTOR_TOP - DOCK_BOTTOM - 100.0).max(160.0)
}

/// Drawer footer height from the wrapped notice height (0 when empty):
/// only renders when there is a notice message (#136).
pub(crate) fn drawer_footer_height(notice_height: f32) -> f32 {
    if notice_height <= 0.0 {
        0.0
    } else {
        1.0 + DRAWER_FOOTER_PAD_Y + notice_height + DRAWER_FOOTER_PAD_Y
    }
}

/// Where the last message for the player goes: never inside the card of another
/// nation, which would seem to be its author (#183).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticePlace {
    Drawer,
    Toast,
}

pub(crate) fn notice_place(drawer_open: bool, drawer_iso: &str, player_iso: &str) -> NoticePlace {
    if drawer_open && drawer_iso == player_iso {
        NoticePlace::Drawer
    } else {
        NoticePlace::Toast
    }
}

const TOAST_SECS: f64 = 8.0;

/// Global toast under the HUD. A message expires `TOAST_SECS` after it was first
/// shown, wherever that was, so that closing the drawer does not bring back old ones.
fn draw_notice_toast(
    ctx: &egui::Context,
    notice: &mut SaveNotice,
    place: NoticePlace,
    modal_open: bool,
) {
    let id = egui::Id::new("player-notice-toast");
    let now = ctx.input(|input| input.time);
    let since = ctx
        .data(|data| data.get_temp::<(String, f64)>(id))
        .filter(|(message, _)| *message == notice.message && !modal_open)
        .map_or(now, |(_, since)| since);
    ctx.data_mut(|data| data.insert_temp(id, (notice.message.clone(), since)));
    if notice.message.is_empty() || modal_open || place == NoticePlace::Drawer {
        return;
    }
    let mut closed = now - since > TOAST_SECS;
    if !closed {
        egui::Area::new(id)
            .order(egui::Order::Middle)
            // Below the invitation shown on the first day.
            .anchor(egui::Align2::CENTER_TOP, [0.0, HUD_HEIGHT + 62.0])
            .show(ctx, |ui| {
                theme::popover_frame().show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.allocate_ui_with_layout(
                            egui::vec2(380.0, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&notice.message)
                                            .size(13.0)
                                            .color(theme::TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                        closed = theme::icon_button(
                            ui,
                            Icon::Close,
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                            Some("Chiudi messaggio"),
                        )
                        .clicked();
                    });
                });
            });
    }
    if closed {
        notice.message.clear();
    }
}

/// Rail/drawer tab icon mapping (web `App.tsx:1845-1864`, `1361-1385`).
pub(crate) fn rail_icon(tab: UiTab) -> Icon {
    match tab {
        UiTab::State => Icon::Activity,
        UiTab::Government => Icon::Landmark,
        UiTab::Economy => Icon::BarChart3,
        UiTab::Energy => Icon::Zap,
        UiTab::Politics => Icon::Scale,
        UiTab::World => Icon::Globe,
        UiTab::War => Icon::Swords,
        UiTab::Intelligence => Icon::Eye,
        UiTab::News => Icon::Newspaper,
    }
}

/// Illustration of the drawer header. News has none: its rows carry their own.
pub(crate) fn drawer_art(tab: UiTab) -> Option<crate::artwork::ArtKey> {
    use crate::artwork::ArtKey;
    match tab {
        UiTab::State => Some(ArtKey::StartBanner),
        UiTab::Government => Some(ArtKey::GovernmentBanner),
        UiTab::Economy => Some(ArtKey::EconomyBanner),
        UiTab::Energy => Some(ArtKey::EnergyBanner),
        UiTab::Politics => Some(ArtKey::PolBanner),
        UiTab::World => Some(ArtKey::WorldBanner),
        UiTab::War => Some(ArtKey::WarBanner),
        UiTab::Intelligence => Some(ArtKey::IntelBanner),
        UiTab::News => None,
    }
}

/// Per-tab rail alerts derived from real state with counts, reasons, and
/// `Alt+1..9` shortcut hints (#136).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RailAlerts {
    pub(crate) state_count: usize,
    pub(crate) state_reason: Option<String>,
    pub(crate) government_count: usize,
    pub(crate) government_reason: Option<String>,
    pub(crate) economy_count: usize,
    pub(crate) economy_reason: Option<String>,
    pub(crate) energy_count: usize,
    pub(crate) energy_reason: Option<String>,
    pub(crate) politics_count: usize,
    pub(crate) politics_reason: Option<String>,
    pub(crate) world_proposals: usize,
    pub(crate) war_count: usize,
    pub(crate) war_reason: Option<String>,
    pub(crate) intel_count: usize,
    pub(crate) intel_reason: Option<String>,
    pub(crate) news_unread: usize,
}

impl RailAlerts {
    pub(crate) fn count_for(&self, tab: UiTab) -> usize {
        match tab {
            UiTab::State => self.state_count,
            UiTab::Government => self.government_count,
            UiTab::Economy => self.economy_count,
            UiTab::Energy => self.energy_count,
            UiTab::Politics => self.politics_count,
            UiTab::World => self.world_proposals,
            UiTab::War => self.war_count,
            UiTab::Intelligence => self.intel_count,
            UiTab::News => self.news_unread,
        }
    }

    #[cfg(test)]
    pub(crate) fn alert_for(&self, tab: UiTab) -> bool {
        self.count_for(tab) > 0
    }

    pub(crate) fn shortcut_for(tab: UiTab) -> &'static str {
        match tab {
            UiTab::State => "Alt+1",
            UiTab::Government => "Alt+2",
            UiTab::Economy => "Alt+3",
            UiTab::Energy => "Alt+4",
            UiTab::Politics => "Alt+5",
            UiTab::World => "Alt+6",
            UiTab::War => "Alt+7",
            UiTab::Intelligence => "Alt+8",
            UiTab::News => "Alt+9",
        }
    }

    pub(crate) fn tooltip_for(&self, tab: UiTab) -> String {
        let key = Self::shortcut_for(tab);
        let base = match tab {
            UiTab::World => "Mondo, Trattati & Vertici",
            _ => tab.title(),
        };
        let reason: Option<String> = match tab {
            UiTab::State => self.state_reason.clone(),
            UiTab::Government => self.government_reason.clone(),
            UiTab::Economy => self.economy_reason.clone(),
            UiTab::Energy => self.energy_reason.clone(),
            UiTab::Politics => self.politics_reason.clone(),
            UiTab::World if self.world_proposals == 1 => {
                Some("1 proposta diplomatica in arrivo".to_string())
            }
            UiTab::World if self.world_proposals > 1 => Some(format!(
                "{} proposte diplomatiche in arrivo",
                self.world_proposals
            )),
            UiTab::War => self.war_reason.clone(),
            UiTab::Intelligence => self.intel_reason.clone(),
            UiTab::News if self.news_unread == 1 => Some("1 notizia non letta".to_string()),
            UiTab::News if self.news_unread > 1 => {
                Some(format!("{} notizie non lette", self.news_unread))
            }
            _ => None,
        };
        match reason {
            Some(detail) => format!("{base} ({key}) — {detail}"),
            None => format!("{base} ({key})"),
        }
    }
}

/// Effective nation ISO shown by drawer tabs: falls back to the player's own
/// nation whenever map selection is absent (`None`) so government panels never
/// render blank (#132).
pub(crate) fn effective_drawer_iso<'a>(selected: Option<&'a str>, player: &'a str) -> &'a str {
    selected.unwrap_or(player)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_nation_panel(
    mut contexts: EguiContexts,
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
    mut world: WorldResources,
    nations: Query<(Entity, &Nation)>,
    centroids: Query<(&Nation, &NationCentroid)>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut notice: ResMut<SaveNotice>,
    mut shell: ShellState,
    mut map_mode: ResMut<MapMode>,
    mut block: ResMut<ShellPointerBlock>,
    mut tab: ResMut<UiTab>,
    mut inspector_tab: ResMut<InspectorTab>,
    mut news: ResMut<NewsLog>,
    mut app_exit: MessageWriter<AppExit>,
) -> Result {
    let player_iso = world.player.iso();
    // Apply the single source of truth for the war-room egui style and user UI scale (#149).
    let ctx = contexts.ctx_mut()?;
    crate::theme::apply_theme(ctx);
    let desired_zoom = shell
        .settings
        .graphics
        .ui_scale
        .clamp(crate::settings::MIN_UI_SCALE, crate::settings::MAX_UI_SCALE);
    if (ctx.zoom_factor() - desired_zoom).abs() > 0.005 {
        ctx.set_zoom_factor(desired_zoom);
    }
    // ensure z-order: hud 20, drawer 25 (set via block rects below)
    let phase = **shell.phase;
    let next_phase = &mut shell.next_phase;
    let view = **shell.view;
    let next_view = &mut shell.next_view;
    let presentation = &mut shell.presentation;
    let marker_layer = &mut shell.marker_layer;
    let hovered_plant = &shell.hovered_plant;
    let focus = &mut shell.focus;
    let overlay: &mut UiOverlayState = &mut shell.overlay;
    let settings: &mut GameSettings = &mut shell.settings;
    let sfx: &mut SfxRequests = &mut shell.sfx;
    let world_ui: &mut WorldUiState = &mut shell.world_ui;
    let camera_focus: &mut CameraFocus = &mut shell.camera_focus;
    let modal_open = game_blocked_by_window(
        overlay,
        &shell.gov_ui,
        &world.events,
        &world.mandate,
        &world.nexus,
        &world.wars,
    );
    block.modal_open = modal_open;
    let drawer_iso = effective_drawer_iso(focus.selected.as_deref(), player_iso).to_string();
    let drawer_selected = nations
        .iter()
        .find(|(_, nation)| nation.iso_num == drawer_iso.as_str())
        .map(|(_, nation)| nation);
    let drawer_economy = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == drawer_iso.as_str())
        .map(|(_, economy)| economy.clone());
    let selected = focus.selected.as_deref().and_then(|iso| {
        nations
            .iter()
            .find(|(_, nation)| nation.iso_num == iso)
            .map(|(_, nation)| nation)
    });
    let selected_economy = focus.selected.as_deref().and_then(|iso| {
        economies
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| economy.clone())
    });
    let hovered = focus.hovered.as_deref().and_then(|iso| {
        nations
            .iter()
            .find(|(_, nation)| nation.iso_num == iso)
            .map(|(_, nation)| nation)
    });
    let hovered_economy = focus.hovered.as_deref().and_then(|iso| {
        economies
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| economy.clone())
    });
    // Clone for the globe labels drawn after the panels (focus is lent to tabs).
    let selected_iso = focus.selected.clone();
    let hovered_iso = focus.hovered.clone();
    let hovered_province = focus.hovered_province.clone();
    let hovered_province_index = focus.hovered_province_index;
    if phase == PlayPhase::Running && world.mandate.objectives.is_empty() {
        if let Some(nation) = player_nation(player_iso, &economies) {
            let had_outcome = world.mandate.outcome.is_some();
            mandate::evaluate(
                &mut world.mandate,
                &nation,
                &world.campaign,
                &crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy),
                clock.day,
                // Month-end defeat checks belong to the daily tick: repeating them
                // here would count the same month twice in the crisis streak.
                false,
            );
            push_outcome_if_new(&mut news, &world, had_outcome, clock.day);
        }
    }

    let ctx = contexts.ctx_mut()?;
    if phase == PlayPhase::Menu {
        shell.placement.pending_kind = None;
        shell.placement.pending_decommission = None;
        let menu_rect = draw_menu(
            ctx,
            focus,
            camera_focus,
            next_phase,
            next_view,
            &mut clock,
            &mut time_speed,
            &mut world,
            &mut economies,
            &mut notice,
            &mut news,
            &mut shell.start_menu,
            &mut shell.politics_ui,
            &mut shell.economy_ui,
            world_ui,
            &mut tab,
            &mut inspector_tab,
            overlay,
            settings,
            sfx,
            &mut app_exit,
        );
        *block = ShellPointerBlock {
            panel: Some(ui_rect(menu_rect)),
            modal_open,
            ..ShellPointerBlock::default()
        };
        if !modal_open {
            draw_globe_labels(
                ctx,
                &centroids,
                &economies,
                &cameras,
                player_iso,
                selected_iso.as_deref(),
                hovered_iso.as_deref(),
                &block,
                shell.cities.as_deref(),
            );
        }
        draw_fps_badge(ctx, settings, &shell.fps, true, false);
        // Settings & Save/Load modals also stack over the main menu.
        if overlay.settings_open && draw_settings_modal(ctx, overlay, settings, sfx) {
            overlay.close_settings();
        }
        if overlay.save_load_open {
            let saves_dir_label = save_dir().display().to_string();
            let outcome = draw_save_load_modal(ctx, overlay, false, &saves_dir_label);
            process_save_outcome(
                outcome,
                overlay,
                &mut clock,
                &mut time_speed,
                &mut world,
                &mut economies,
                &mut news,
                focus,
                next_phase,
                &mut tab,
                &mut inspector_tab,
                &mut notice,
                &mut shell.start_menu,
                &mut shell.economy_ui,
                &mut app_exit,
            );
        }
        return Ok(());
    }

    let player = player_nation(player_iso, &economies);
    let mut root = egui::Ui::new(
        ctx.clone(),
        "shell".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    let hud = egui::Panel::top("hud")
        .min_size(HUD_HEIGHT)
        .max_size(HUD_HEIGHT)
        .frame(
            egui::Frame::new()
                .fill(theme::BG_CHROME)
                .inner_margin(egui::Margin::symmetric(20, 8)),
        )
        .show_separator_line(false)
        .show(&mut root, |ui| {
            let hud_rect = ui.max_rect();
            let bar = hud_rect.expand2(egui::vec2(20.0, 8.0));
            ui.painter().add(crate::skin::panel_shape(
                ui.ctx(),
                bar,
                0,
                egui::Color32::WHITE,
            ));
            let mut left_end_x = hud_rect.left() + 210.0;
            let mut right_start_x = hud_rect.right() - 440.0;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some(economy) = &player {
                    let nation_resp = draw_hud_nation_chip(ui, economy, &world.campaign);
                    if nation_resp.clicked() {
                        sfx.play(SfxKind::UiClick);
                        focus.selected = Some(player_iso.to_string());
                        focus.hovered = None;
                        focus.hovered_province = None;
                        focus.hovered_province_index = None;
                        let (lat, lon, dist) = crate::camera::nation_focus_target(
                            &economy.iso_num,
                            economy.lat as f32,
                            economy.lon as f32,
                        );
                        let next_nonce = camera_focus.nonce.wrapping_add(1).max(1);
                        camera_focus.lat = lat;
                        camera_focus.lon = lon;
                        camera_focus.distance = dist;
                        camera_focus.nonce = next_nonce;
                    }
                    // Goal chip always one click away from any tab (#221).
                    let goal_pct = if !world.mandate.objectives.is_empty() {
                        let sum: u32 = world.mandate.objectives.iter().map(|o| o.progress).sum();
                        (sum / world.mandate.objectives.len() as u32).min(100)
                    } else if !world.mandate.promises.is_empty() {
                        let sum: u32 = world.mandate.promises.iter().map(|p| p.progress).sum();
                        (sum / world.mandate.promises.len() as u32).min(100)
                    } else {
                        let progress = crate::nexus::evaluate_scenario_progress(
                            &world.nexus,
                            &world.mandate.council,
                            economy,
                            clock.day,
                        );
                        (progress.progress_pct * 100.0).round().clamp(0.0, 100.0) as u32
                    };
                    let goal_resp = crate::theme::button(
                        ui,
                        &format!("Obiettivo {goal_pct}%"),
                        crate::theme::ButtonVariant::Ghost,
                        crate::theme::ButtonSize::Small,
                    )
                    .on_hover_text(format!(
                        "Scenario: {} — clic per aprire obiettivo, promesse e avanzamento",
                        world.nexus.scenario.title()
                    ));
                    left_end_x = goal_resp.rect.right() + 20.0;
                    if goal_resp.clicked() {
                        sfx.play(SfxKind::UiClick);
                        focus.selected = Some(player_iso.to_string());
                        *tab = UiTab::State;
                        shell.state_ui.tab = StateSubTab::Overview;
                        overlay.drawer_open = true;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if crate::theme::button_with_icon(
                        ui,
                        "Menu",
                        Icon::Menu,
                        crate::theme::ButtonVariant::Secondary,
                        crate::theme::ButtonSize::Small,
                    )
                    .on_hover_text("Menu di pausa, impostazioni e comandi (Esc)")
                    .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        overlay.open_pause(&mut time_speed, focus, sfx);
                    }
                    if crate::theme::button_with_icon(
                        ui,
                        "Salva",
                        Icon::Save,
                        crate::theme::ButtonVariant::Ghost,
                        crate::theme::ButtonSize::Small,
                    )
                    .on_hover_text("Salva o carica la partita")
                    .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        overlay.open_save_load_in_game(
                            crate::economy::nation_name(player_iso).unwrap_or(player_iso),
                            clock.day,
                        );
                    }
                    let muted = settings.audio.muted;
                    let mute_icon = if muted { Icon::Mute } else { Icon::Volume };
                    if crate::theme::icon_button(
                        ui,
                        mute_icon,
                        crate::theme::ButtonVariant::Ghost,
                        crate::theme::ButtonSize::Small,
                        Some(if muted {
                            "Riattiva audio"
                        } else {
                            "Silenzia audio"
                        }),
                    )
                    .clicked()
                    {
                        settings.audio.muted = !muted;
                        if !settings.audio.muted {
                            sfx.play_delayed(SfxKind::UiClick, 0.02);
                        }
                    }
                    ui.add_space(8.0);
                    draw_speed_controls(
                        ui,
                        &mut time_speed,
                        phase,
                        &mut clock,
                        &mut world,
                        &mut economies,
                        &mut news,
                        overlay,
                        sfx,
                        settings.show_quarterly_briefing,
                    );
                    ui.add_space(8.0);
                    let date_resp =
                        draw_hud_date_box(ui, clock.day, time_speed.hour, time_speed.speed);
                    right_start_x = date_resp.rect.left() - 24.0;
                });
            });

            // KPI figures on the same line, right after the nation.
            if let Some(economy) = &player {
                let avail_w = (right_start_x - left_end_x).max(260.0);
                let kpi_rect = egui::Rect::from_min_size(
                    egui::pos2(left_end_x, hud_rect.top()),
                    egui::vec2(avail_w, hud_rect.height()),
                );
                let mut hovered_chip: Option<HudKpi> = None;
                let mut hovered_anchor: Option<egui::Rect> = None;
                let mut clicked_chip: Option<HudKpi> = None;
                let mut toggled_guide: Option<(HudKpi, egui::Rect)> = None;
                let mut clicked_deadline: Option<HudDeadline> = None;
                let deadline = next_hud_deadline(
                    clock.day,
                    economy,
                    &world.events,
                    &world.mandate,
                    &world.wars,
                    world.campaign.player_government,
                );
                let treaty = treaty_hud_deadline(
                    clock.day,
                    player_iso,
                    &world.wars,
                    world.campaign.player_government,
                );

                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(kpi_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::TOP)),
                    |ui| {
                        // The treaty comes first and stays when something nearer expires.
                        let deadlines: Vec<&HudDeadline> = treaty.iter().chain(&deadline).collect();
                        let fit = hud_fit(ui, economy, world.campaign.credibility, &deadlines);
                        ui.spacing_mut().item_spacing.x = fit.gap;
                        for kpi in HudKpi::ALL {
                            let inspected = world_ui.hovered_hud_kpi == Some(kpi);
                            let guide_open = world_ui.hud_guide_kpi == Some(kpi);
                            let (response, help_clicked) = draw_hud_kpi_chip(
                                ui,
                                kpi,
                                economy,
                                world.campaign.credibility,
                                inspected,
                                guide_open,
                                fit.shows_extra(kpi),
                            );
                            if help_clicked {
                                toggled_guide = Some((kpi, response.rect));
                            } else {
                                if response.hovered() || response.has_focus() {
                                    hovered_chip = Some(kpi);
                                    hovered_anchor = Some(response.rect);
                                }
                                if response.clicked() {
                                    clicked_chip = Some(kpi);
                                }
                            }
                        }
                        clicked_deadline = draw_hud_deadlines(ui, &deadlines, fit);
                    },
                );

                let pointer = ui.ctx().input(|input| input.pointer.hover_pos());
                let over_popover = world_ui
                    .hud_popover_rect
                    .is_some_and(|rect| pointer.is_some_and(|point| rect.contains(point)));
                if let Some((kpi, rect)) = toggled_guide {
                    sfx.play(SfxKind::UiClick);
                    if world_ui.hud_guide_kpi == Some(kpi) {
                        world_ui.hud_guide_kpi = None;
                        world_ui.hud_guide_anchor = None;
                    } else {
                        world_ui.hud_guide_kpi = Some(kpi);
                        world_ui.hud_guide_anchor = Some(rect);
                    }
                    world_ui.hovered_hud_kpi = None;
                    world_ui.hud_popover_rect = None;
                } else if let Some(dl) = clicked_deadline {
                    sfx.play(SfxKind::UiClick);
                    focus.selected = Some(player_iso.to_string());
                    focus.hovered = None;
                    focus.hovered_province = None;
                    *tab = dl.tab;
                    if let Some(sub) = dl.politics_sub_tab {
                        shell.politics_ui.tab = sub;
                    }
                    overlay.drawer_open = true;
                    world_ui.hovered_hud_kpi = None;
                    world_ui.hud_popover_rect = None;
                    world_ui.hud_chip_anchor = None;
                    world_ui.hud_guide_kpi = None;
                } else if let Some(kpi) = clicked_chip {
                    sfx.play(SfxKind::UiClick);
                    focus.selected = Some(player_iso.to_string());
                    focus.hovered = None;
                    focus.hovered_province = None;
                    *tab = kpi.tab();
                    overlay.drawer_open = true;
                    world_ui.hovered_hud_kpi = None;
                    world_ui.hud_popover_rect = None;
                    world_ui.hud_chip_anchor = None;
                    world_ui.hud_guide_kpi = None;
                } else if let Some(kpi) = hovered_chip {
                    if world_ui.hovered_hud_kpi != Some(kpi) {
                        world_ui.hud_popover_rect = None;
                    }
                    world_ui.hovered_hud_kpi = Some(kpi);
                    world_ui.hud_chip_anchor = hovered_anchor;
                } else if !over_popover {
                    world_ui.hovered_hud_kpi = None;
                    world_ui.hud_popover_rect = None;
                    world_ui.hud_chip_anchor = None;
                }
            } else {
                world_ui.hovered_hud_kpi = None;
                world_ui.hud_popover_rect = None;
                world_ui.hud_chip_anchor = None;
                world_ui.hud_guide_kpi = None;
            }
            ui.painter().hline(
                ui.ctx().viewport_rect().x_range(),
                HUD_HEIGHT - 0.5,
                egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
            );
        });
    // Interactive `?` beginner guide popup (takes priority over hover popover).
    let modal_blocks_hud = game_blocked_by_window(
        overlay,
        &shell.gov_ui,
        &world.events,
        &world.mandate,
        &world.nexus,
        &world.wars,
    );
    if let (Some(guide_kpi), Some(anchor)) = (world_ui.hud_guide_kpi, world_ui.hud_guide_anchor) {
        if modal_blocks_hud {
            world_ui.hud_guide_kpi = None;
            world_ui.hud_guide_anchor = None;
        } else {
            let (_rect, closed) =
                draw_hud_kpi_guide_card(ctx, guide_kpi, anchor, ctx.viewport_rect());
            if closed {
                sfx.play(SfxKind::UiClick);
                world_ui.hud_guide_kpi = None;
                world_ui.hud_guide_anchor = None;
            }
        }
    }
    // Hover/focus KPI breakdown popover (hidden while beginner guide is open).
    if world_ui.hud_guide_kpi.is_none() {
        if let (Some(kpi), Some(anchor), Some(economy)) =
            (world_ui.hovered_hud_kpi, world_ui.hud_chip_anchor, &player)
        {
            if !modal_blocks_hud {
                // Cache KPI breakdowns per (day, player_iso, gdp_bits, balance_bits)
                // so hovering a HUD chip does NOT deep-clone all 173 nations every frame.
                let cache_id = egui::Id::new("geonexus_hud_breakdown_cache");
                let sig = (
                    clock.day,
                    economy.iso_num.clone(),
                    economy.gdp_b.to_bits(),
                    economy.monthly_balance_b.to_bits(),
                    economy.energy_reserve_ratio.to_bits(),
                    economy.approval_pct.to_bits(),
                    world.campaign.credibility.to_bits(),
                );
                let breakdowns = if let Some((prev_sig, cached)) = ctx.data(|d| {
                    d.get_temp::<(
                        (u32, String, u64, u64, u64, u64, u64),
                        crate::economy::NationKpiBreakdowns,
                    )>(cache_id)
                }) {
                    if prev_sig == sig {
                        cached
                    } else {
                        let nations = nation_slice(&economies);
                        let computed = crate::economy::compute_nation_breakdowns(
                            economy,
                            &nations,
                            &world.wars,
                            &world.diplomacy,
                            clock.day,
                        );
                        ctx.data_mut(|d| d.insert_temp(cache_id, (sig, computed.clone())));
                        computed
                    }
                } else {
                    let nations = nation_slice(&economies);
                    let computed = crate::economy::compute_nation_breakdowns(
                        economy,
                        &nations,
                        &world.wars,
                        &world.diplomacy,
                        clock.day,
                    );
                    ctx.data_mut(|d| d.insert_temp(cache_id, (sig, computed.clone())));
                    computed
                };
                let breakdown = kpi.breakdown(&breakdowns, world.campaign.credibility);
                let rect = draw_hud_kpi_popover(ctx, anchor, &breakdown, ctx.viewport_rect());
                world_ui.hud_popover_rect = Some(rect);
            } else {
                world_ui.hud_popover_rect = None;
                world_ui.hovered_hud_kpi = None;
            }
        } else {
            world_ui.hud_popover_rect = None;
        }
    } else {
        world_ui.hud_popover_rect = None;
    }
    // Full-width bottom ticker: created before rail/drawer/inspector/dock so
    // it owns the bottom edge and the dock sits above it.
    let ticker = egui::Panel::bottom("news-ticker")
        .min_size(36.0)
        .max_size(36.0)
        .frame(egui::Frame::new().fill(crate::theme::BG_CHROME))
        .show_separator_line(false)
        .show(&mut root, |ui| {
            ui.painter().add(crate::skin::panel_shape(
                ui.ctx(),
                ui.max_rect(),
                0,
                egui::Color32::WHITE,
            ));
            draw_news_ticker(
                player_iso, ui, &news, world_ui, focus, &mut tab, overlay, sfx,
            );
        });
    block.ticker = Some(ui_rect(ticker.response.rect));
    let viewport = ctx.viewport_rect();
    // Initial paused start invite pill (#136): clears itself once time runs.
    if phase == PlayPhase::Running
        && clock.day == 0
        && time_speed.speed == GameSpeed::Paused
        && !overlay.any_modal_open()
        && !decision_pending(&world.events, &world.mandate, &world.nexus, &world.wars)
    {
        egui::Area::new(egui::Id::new("start-paused-invite"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, [0.0, HUD_HEIGHT + 10.0])
            .show(ctx, |ui| {
                theme::popover_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        ui.label(
                            egui::RichText::new(
                                "Simulazione in pausa · esamina la situazione e scegli quando iniziare",
                            )
                            .size(13.0)
                            .color(theme::TEXT_PRIMARY),
                        );
                        if theme::button_with_icon(
                            ui,
                            "Avvia (Spazio)",
                            Icon::Play,
                            ButtonVariant::Primary,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            overlay.select_speed(&mut time_speed, GameSpeed::X1, sfx);
                        }
                    });
                });
            });
    }
    // Track real tutorial completion from player actions and render compact guide (#91, #221).
    if phase == PlayPhase::Running {
        shell.tutorial.sync_for_run(
            clock.day,
            world.rng.state(),
            settings.show_tutorial_on_new_game,
        );
        if let Some(ref p) = player {
            if !shell.tutorial.budget_done && notice.message.to_lowercase().contains("manovra") {
                shell.tutorial.mark_budget_done();
            }
            if !shell.tutorial.energy_done
                && shell
                    .player_plants
                    .shown
                    .iter()
                    .any(|s| s.plant.build_days_left > 0)
            {
                shell.tutorial.mark_energy_done();
            }
            if !shell.tutorial.parliament_done && p.active_bill.is_some() {
                shell.tutorial.mark_parliament_done();
            }
        }
        if shell.tutorial.is_active()
            && !overlay.any_modal_open()
            && !decision_pending(&world.events, &world.mandate, &world.nexus, &world.wars)
        {
            let step = shell.tutorial.current_step();
            let lang = settings.language;
            egui::Area::new(egui::Id::new("tutorial-guide-card"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -52.0])
                .show(ctx, |ui| {
                    theme::popover_frame().show(ui, |ui| {
                        ui.set_max_width(480.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(crate::i18n::tr(
                                    lang,
                                    crate::i18n::TextKey::TutorialTitle,
                                ))
                                .size(12.0)
                                .color(theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(format!("· {}", step.title()))
                                    .size(12.0)
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                        if step == crate::tutorial::TutorialStep::Overview {
                            let goal = world.nexus.scenario.summary();
                            let election_date = player
                                .as_ref()
                                .map(|econ| format_sim_date(econ.next_election_day))
                                .unwrap_or_else(|| "n/d".into());
                            let promises_n = world.mandate.promises.len();
                            for line in [
                                format!("Obiettivo ({}) — {goal}", world.nexus.scenario.title()),
                                format!(
                                    "Promesse attive: {promises_n} · Prossime elezioni: {election_date}"
                                ),
                                "Come puoi perdere: 1) Default sovrano (3 default o crollo fiducia) · 2) Caduta del governo (sfiducia o coesione) · 3) Sconfitta alle urne.".into(),
                            ] {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(line)
                                            .size(12.0)
                                            .color(theme::TEXT_SECONDARY),
                                    )
                                    .wrap(),
                                );
                            }
                        } else {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(step.instruction())
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (cta_label, target_tab) = match step {
                                crate::tutorial::TutorialStep::Overview => {
                                    ("Inizia il mandato", UiTab::State)
                                }
                                crate::tutorial::TutorialStep::Budget => {
                                    ("Apri Economia", UiTab::Economy)
                                }
                                crate::tutorial::TutorialStep::Energy => {
                                    ("Apri Energia", UiTab::Energy)
                                }
                                crate::tutorial::TutorialStep::Parliament => {
                                    ("Apri Politica", UiTab::Politics)
                                }
                                crate::tutorial::TutorialStep::MonthlyRead => {
                                    ("Apri Perché è cambiato", UiTab::State)
                                }
                                crate::tutorial::TutorialStep::Complete => {
                                    ("Apri Stato", UiTab::State)
                                }
                            };
                            if theme::button(
                                ui,
                                cta_label,
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                match step {
                                    crate::tutorial::TutorialStep::Overview => {
                                        shell.tutorial.mark_overview_done();
                                    }
                                    crate::tutorial::TutorialStep::MonthlyRead => {
                                        shell.tutorial.mark_monthly_read_done();
                                        *tab = UiTab::State;
                                        shell.state_ui.tab = StateSubTab::Changes;
                                        overlay.drawer_open = true;
                                    }
                                    _ => {
                                        *tab = target_tab;
                                        overlay.drawer_open = true;
                                    }
                                }
                            }
                            if step == crate::tutorial::TutorialStep::MonthlyRead
                                && theme::button(
                                    ui,
                                    "Ho capito",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Small,
                                )
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                shell.tutorial.mark_monthly_read_done();
                            }
                            if theme::button(
                                ui,
                                crate::i18n::tr(lang, crate::i18n::TextKey::TutorialSkip),
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                shell.tutorial.skip();
                            }
                            ui.checkbox(
                                &mut settings.show_tutorial_on_new_game,
                                "Ripeti su nuove partite",
                            );
                        });
                    });
                });
        } else if shell.tutorial.skipped
            && shell.tutorial.current_step() != crate::tutorial::TutorialStep::Complete
            && overlay.drawer_open
            && *tab == UiTab::State
            && !overlay.any_modal_open()
        {
            let lang = settings.language;
            egui::Area::new(egui::Id::new("tutorial-resume-pill"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -52.0])
                .show(ctx, |ui| {
                    if theme::button(
                        ui,
                        crate::i18n::tr(lang, crate::i18n::TextKey::TutorialResume),
                        ButtonVariant::Secondary,
                        ButtonSize::Small,
                    )
                    .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        shell.tutorial.resume();
                    }
                });
        }
    }
    // Keep seen news synced when the player views the News tab (#136).
    let total_news = news.structured_items().len();
    if overlay.drawer_open && *tab == UiTab::News {
        world_ui.seen_news_count = total_news;
    }
    let unread_news = total_news.saturating_sub(world_ui.seen_news_count);
    let mut state_reasons: Vec<&str> = Vec::new();
    let mut state_count = 0usize;
    if !world.events.alerts.is_empty() {
        state_count += world.events.alerts.len();
        state_reasons.push("allerta crisi");
    }
    if world.mandate.council.open {
        state_count += 1;
        state_reasons.push("consiglio mensile");
    }
    if crate::initiative::open_ultimatum(&world.wars, player_iso).is_some() {
        state_count += 1;
        state_reasons.push("ultimatum aperto");
    }
    let (gov_count, gov_reason) = player
        .as_ref()
        .map(|economy| {
            let mods = cabinet::compute_modifiers(economy);
            let vacant = mods.total_ministries.saturating_sub(mods.filled_ministries);
            let count = (mods.active_scandals + vacant) as usize;
            let reason = if mods.active_scandals > 0 && vacant > 0 {
                Some(format!(
                    "{} scandali, {} dicasteri vacanti",
                    mods.active_scandals, vacant
                ))
            } else if mods.active_scandals > 0 {
                Some(format!("{} scandalo/i in corso", mods.active_scandals))
            } else if vacant > 0 {
                Some(format!("{vacant} dicastero/i vacanti"))
            } else {
                None
            };
            (count, reason)
        })
        .unwrap_or((0, None));
    let (econ_count, econ_reason) = player
        .as_ref()
        .map(|economy| {
            let mut count = 0usize;
            let mut parts: Vec<&str> = Vec::new();
            if economy.monthly_balance_b < -2.0 {
                count += 1;
                parts.push("saldo mensile negativo");
            }
            if economy.spread_bps > 220.0 {
                count += 1;
                parts.push("spread elevato");
            }
            if economy.treasury_b < 0.0 {
                count += 1;
                parts.push("cassa in rosso");
            }
            let reason = (!parts.is_empty()).then(|| parts.join(" · "));
            (count, reason)
        })
        .unwrap_or((0, None));
    let (energy_count, energy_reason) = player
        .as_ref()
        .map(|economy| {
            if economy.energy_reserve_ratio < 0.96 {
                (
                    1,
                    Some(format!(
                        "copertura rete {:.0}%",
                        economy.energy_reserve_ratio * 100.0
                    )),
                )
            } else {
                (0, None)
            }
        })
        .unwrap_or((0, None));
    let (pol_count, pol_reason) = player
        .as_ref()
        .map(|economy| {
            let mut count = 0usize;
            let mut parts: Vec<&str> = Vec::new();
            let strikes = economy.active_strikes().len();
            if strikes > 0 {
                count += strikes;
                parts.push("scioperi attivi");
            }
            if economy.unrest_pct > 50.0 {
                count += 1;
                parts.push("tensioni sociali");
            }
            if economy.next_election_day.saturating_sub(clock.day) <= 180 {
                count += 1;
                parts.push("elezioni vicine");
            }
            let reason = (!parts.is_empty()).then(|| parts.join(" · "));
            (count, reason)
        })
        .unwrap_or((0, None));
    let war_count = world
        .wars
        .fronts
        .iter()
        .filter(|front| front.attacker == player_iso || front.defender == player_iso)
        .count();
    let intel_count = world
        .intel
        .agency(player_iso)
        .map(|agency| agency.operations.len())
        .unwrap_or(0);
    let alerts = RailAlerts {
        state_count,
        state_reason: (!state_reasons.is_empty()).then(|| state_reasons.join(" · ")),
        government_count: gov_count,
        government_reason: gov_reason,
        economy_count: econ_count,
        economy_reason: econ_reason,
        energy_count,
        energy_reason,
        politics_count: pol_count,
        politics_reason: pol_reason,
        world_proposals: world
            .diplomacy
            .proposals
            .iter()
            .filter(|proposal| proposal.to_iso == player_iso && proposal.expires_day > clock.day)
            .count(),
        war_count,
        war_reason: (war_count > 0).then(|| format!("{war_count} fronte/i attivo/i")),
        intel_count,
        intel_reason: (intel_count > 0).then(|| format!("{intel_count} operazione/i in corso")),
        news_unread: unread_news,
    };
    // Nav rail: floating card LEFT_TOP (12, 70), 72px wide, scrollable.
    let rail = egui::Area::new(egui::Id::new("nav-rail"))
        .order(egui::Order::Middle)
        // First sizing pass must know the full available height, otherwise the
        // ScrollArea inside adopts egui's default 400px area height and clips
        // the last tabs forever (the area never grows past its own content).
        .default_size(egui::vec2(
            RAIL_WIDTH,
            rail_max_height(viewport.height()) + 16.0,
        ))
        .anchor(egui::Align2::LEFT_TOP, rail_area_offset())
        .constrain_to(viewport)
        .show(ctx, |ui| {
            theme::chrome_frame()
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    let inner_w = RAIL_WIDTH - 12.0;
                    ui.set_width(inner_w);
                    egui::ScrollArea::vertical()
                        .max_height(rail_max_height(viewport.height()))
                        .show(ui, |ui| {
                            ui.set_width(inner_w);
                            draw_tab_rail(ui, &mut tab, &alerts, overlay, sfx);
                        });
                });
        });
    // Map dock: floating pill stack RIGHT_BOTTOM above the ticker.
    let dock = egui::Area::new(egui::Id::new("map-dock"))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::RIGHT_BOTTOM, dock_area_offset())
        .constrain_to(viewport)
        .show(ctx, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.spacing_mut().item_spacing.y = 7.0;
                let satellite_active = **presentation == crate::game::GlobePresentation::Geographic;
                if !satellite_active {
                    draw_view_legend(
                        player_iso,
                        ui,
                        view,
                        *map_mode,
                        hovered.map(|nation| {
                            crate::economy::nation_name(&nation.iso_num)
                                .unwrap_or(nation.name.as_str())
                        }),
                        marker_layer.visible,
                        settings.graphics.colorblind_mode,
                    );
                }
                // Stable single-row dock separating Vista, Sfondo, Livelli, and Colori (#143).
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::chrome_frame()
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_height(28.0);
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    if map_view_button(
                                        ui,
                                        "Mappa",
                                        Icon::Map,
                                        view == MapView::Map,
                                        "Vista: Mappa tattica 2.5D con confini, fronti e province",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        switch_map_view(next_view, MapView::Map, focus);
                                    }
                                    if map_view_button(
                                        ui,
                                        "Globo 3D",
                                        Icon::Globe,
                                        view == MapView::Globe,
                                        "Vista: Globo 3D cartografico",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        switch_map_view(next_view, MapView::Globe, focus);
                                    }
                                    ui.separator();
                                    if map_view_button(
                                        ui,
                                        "Satellite",
                                        Icon::Eye,
                                        satellite_active,
                                        "Sfondo: immagini satellitari NASA Blue Marble",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        **presentation = match **presentation {
                                            crate::game::GlobePresentation::Political => {
                                                crate::game::GlobePresentation::Geographic
                                            }
                                            crate::game::GlobePresentation::Geographic => {
                                                crate::game::GlobePresentation::Political
                                            }
                                        };
                                    }
                                    ui.separator();
                                    if map_view_button(
                                        ui,
                                        "Centrali",
                                        Icon::Zap,
                                        marker_layer.visible,
                                        "Livello: mostra/nascondi icone delle centrali",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        marker_layer.visible = !marker_layer.visible;
                                    }
                                },
                            );
                        });
                    theme::chrome_frame()
                        .inner_margin(egui::Margin {
                            left: 10,
                            right: 8,
                            top: 4,
                            bottom: 4,
                        })
                        .show(ui, |ui| {
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_height(28.0);
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(egui::RichText::new("Colori").size(12.0).color(
                                        if satellite_active {
                                            theme::TEXT_MUTED
                                        } else {
                                            theme::TEXT_SECONDARY
                                        },
                                    ));
                                    if map_mode_combo(ui, &mut map_mode, !satellite_active) {
                                        sfx.play(SfxKind::UiClick);
                                    }
                                },
                            );
                        });
                });
            });
        });
    // Command drawer: floating card LEFT_TOP (94, 70), clamp(460, 34vw, 540).
    let drawer_open = overlay.drawer_open;
    let panel = if drawer_open {
        let width = drawer_width(viewport.width());
        let height = drawer_height(viewport.height());
        let active = *tab;
        Some(
            egui::Area::new(egui::Id::new("command-drawer"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::LEFT_TOP, drawer_area_offset())
                .constrain_to(viewport)
                .show(ctx, |ui| {
                    theme::chrome_frame().show(ui, |ui| {
                        let (card_rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                        let art = drawer_art(active);
                        let header_rect = egui::Rect::from_min_size(
                            card_rect.min,
                            egui::vec2(
                                width,
                                if art.is_some() {
                                    DRAWER_HEADER_HEIGHT
                                } else {
                                    56.0
                                },
                            ),
                        );
                        if crate::artwork::panel_header(
                            ui,
                            header_rect,
                            art,
                            active.title(),
                            "Nascondi pannello per esplorare la mappa",
                        ) {
                            sfx.play(SfxKind::UiClick);
                            overlay.drawer_open = false;
                        }
                        // Footer pinned to the card bottom; measured notice reserves height.
                        let notice_here =
                            notice_place(true, &drawer_iso, player_iso) == NoticePlace::Drawer;
                        let notice_height = if notice.message.is_empty() || !notice_here {
                            0.0
                        } else {
                            ui.painter()
                                .layout(
                                    notice.message.clone(),
                                    crate::theme::font_ui_regular(ui.ctx(), 11.5),
                                    theme::TEXT_SECONDARY,
                                    (width - 2.0 * DRAWER_PAD_X).max(60.0),
                                )
                                .size()
                                .y
                        };
                        let footer_height = drawer_footer_height(notice_height);
                        let footer_rect = egui::Rect::from_min_size(
                            egui::pos2(card_rect.left(), card_rect.bottom() - footer_height),
                            egui::vec2(width, footer_height),
                        );
                        if footer_height > 0.0 {
                            ui.painter()
                                .add(egui::Shape::Rect(egui::epaint::RectShape::new(
                                    footer_rect,
                                    egui::CornerRadius {
                                        nw: 0,
                                        ne: 0,
                                        sw: theme::RADIUS_LG,
                                        se: theme::RADIUS_LG,
                                    },
                                    theme::DRAWER_FOOTER_BG,
                                    egui::Stroke::NONE,
                                    egui::StrokeKind::Inside,
                                )));
                            ui.painter().hline(
                                footer_rect.x_range(),
                                footer_rect.top() + 0.5,
                                egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
                            );
                            let footer_inner = egui::Rect::from_min_max(
                                egui::pos2(
                                    footer_rect.left() + DRAWER_PAD_X,
                                    footer_rect.top() + 1.0 + DRAWER_FOOTER_PAD_Y,
                                ),
                                egui::pos2(
                                    footer_rect.right() - DRAWER_PAD_X,
                                    footer_rect.bottom() - DRAWER_FOOTER_PAD_Y,
                                ),
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(footer_inner)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                                |ui| {
                                    ui.set_width((width - 2.0 * DRAWER_PAD_X).max(60.0));
                                    draw_drawer_footer(ui, &notice);
                                },
                            );
                        }
                        // Pinned Economy maneuver dock right above the footer so
                        // staged changes + confirm stay visible while scrolling (#133).
                        let show_maneuver_dock = active == UiTab::Economy
                            && drawer_iso == player_iso
                            && !shell.economy_ui.draft.is_empty()
                            && drawer_economy.as_ref().is_some_and(|econ| {
                                !shell.economy_ui.draft.changes(econ).is_empty()
                            });
                        let maneuver_dock_height = if show_maneuver_dock { 136.0 } else { 0.0 };
                        let body_bottom = (footer_rect.top() - maneuver_dock_height)
                            .max(header_rect.bottom() + 40.0);
                        if show_maneuver_dock {
                            if let Some(ref econ) = drawer_economy {
                                let dock_rect = egui::Rect::from_min_max(
                                    egui::pos2(card_rect.left(), body_bottom),
                                    egui::pos2(card_rect.right(), footer_rect.top()),
                                );
                                ui.painter().rect_filled(
                                    dock_rect,
                                    egui::CornerRadius::ZERO,
                                    theme::BG_PANEL_SOLID,
                                );
                                ui.painter().hline(
                                    dock_rect.x_range(),
                                    dock_rect.top() + 0.5,
                                    egui::Stroke::new(1.0, theme::ACCENT_BRASS),
                                );
                                let dock_inner = egui::Rect::from_min_max(
                                    egui::pos2(
                                        dock_rect.left() + DRAWER_PAD_X,
                                        dock_rect.top() + 8.0,
                                    ),
                                    egui::pos2(
                                        dock_rect.right() - DRAWER_PAD_X,
                                        dock_rect.bottom() - 6.0,
                                    ),
                                );
                                ui.scope_builder(
                                    egui::UiBuilder::new()
                                        .max_rect(dock_inner)
                                        .layout(egui::Layout::top_down(egui::Align::Min)),
                                    |ui| {
                                        ui.set_width((width - 2.0 * DRAWER_PAD_X).max(60.0));
                                        draw_economy_maneuver_dock(
                                            ui,
                                            econ,
                                            &clock,
                                            &mut world,
                                            &mut economies,
                                            &mut notice,
                                            &mut news,
                                            &mut shell.economy_ui,
                                        );
                                    },
                                );
                            }
                        }
                        // Scrollable body between header and maneuver dock/footer.
                        let body_rect = egui::Rect::from_min_max(
                            egui::pos2(card_rect.left(), header_rect.bottom()),
                            egui::pos2(card_rect.right(), body_bottom),
                        );
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(body_rect)
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                            |ui| {
                                tab_body_scroll(active)
                                    .max_height(body_rect.height().max(40.0))
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        let content_width = (width - 2.0 * DRAWER_PAD_X).max(60.0);
                                        egui::Frame::new()
                                            .inner_margin(egui::Margin {
                                                left: DRAWER_PAD_X as i8,
                                                right: (DRAWER_PAD_X - theme::SCROLL_GUTTER) as i8,
                                                top: 4,
                                                bottom: 4,
                                            })
                                            .show(ui, |ui| {
                                                ui.set_width(content_width);
                                                match active {
                                                    UiTab::State => draw_tab_state(
                                                        ui,
                                                        focus,
                                                        drawer_selected,
                                                        &drawer_economy,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        &mut shell.state_ui,
                                                        &mut tab,
                                                        overlay,
                                                        sfx,
                                                        settings.show_quarterly_briefing,
                                                    ),
                                                    UiTab::Government => draw_tab_government(
                                                        ui,
                                                        drawer_selected,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        &mut shell.gov_ui,
                                                        sfx,
                                                        settings.show_quarterly_briefing,
                                                    ),
                                                    UiTab::Economy => draw_tab_economy(
                                                        ui,
                                                        drawer_selected,
                                                        &drawer_economy,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        &mut shell.economy_ui,
                                                        &mut shell.placement,
                                                        overlay,
                                                        sfx,
                                                    ),
                                                    UiTab::Energy => draw_tab_energy(
                                                        ui,
                                                        drawer_selected,
                                                        &drawer_economy,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        &mut shell.placement,
                                                        shell.land_index.as_deref(),
                                                        shell.province_index.as_deref(),
                                                        &mut tab,
                                                        &mut shell.politics_ui,
                                                        overlay,
                                                        sfx,
                                                    ),
                                                    UiTab::Politics => draw_tab_politics(
                                                        ui,
                                                        drawer_selected,
                                                        &mut clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        &mut shell.politics_ui,
                                                        sfx,
                                                    ),
                                                    UiTab::World => draw_tab_world(
                                                        ui,
                                                        focus,
                                                        &mut inspector_tab,
                                                        selected,
                                                        &selected_economy,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        world_ui,
                                                        sfx,
                                                    ),
                                                    UiTab::War => draw_tab_war(
                                                        ui,
                                                        focus,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                        &mut news,
                                                        world_ui,
                                                        sfx,
                                                    ),
                                                    UiTab::Intelligence => draw_tab_intelligence(
                                                        ui,
                                                        selected,
                                                        &clock,
                                                        &mut world,
                                                        &mut economies,
                                                        &mut notice,
                                                    ),
                                                    UiTab::News => draw_tab_news(
                                                        player_iso, ui, &news, world_ui, focus,
                                                        &mut tab, overlay, sfx,
                                                    ),
                                                }
                                            });
                                    });
                            },
                        );
                    });
                }),
        )
    } else {
        None
    };
    // Foreign nation inspector: floating card RIGHT_TOP (-14, 70), 356/324px.
    let mut close_inspector = false;
    let inspector = selected
        .filter(|nation| {
            nation.iso_num != player_iso && !selected_economy.as_ref().is_some_and(|e| e.annexed)
        })
        .map(|nation| {
            let width = inspector_width(viewport.width());
            let max_height = inspector_max_height(viewport.height());
            let at_war = world.wars.at_war(player_iso, &nation.iso_num);
            let border = if at_war {
                egui::Stroke::new(1.0, theme::INSPECTOR_AT_WAR_BORDER)
            } else {
                egui::Stroke::NONE
            };
            egui::Area::new(egui::Id::new("inspector"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::RIGHT_TOP, inspector_area_offset())
                .constrain_to(viewport)
                .show(ctx, |ui| {
                    theme::chrome_frame().stroke(border).show(ui, |ui| {
                        let inner_w = width;
                        let inner_h = max_height.max(160.0);
                        let origin = ui.cursor().min;
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(egui::Rect::from_min_size(
                                    origin,
                                    egui::vec2(inner_w, inner_h),
                                ))
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                            |ui| {
                                ui.set_width(inner_w);
                                if draw_inspector(
                                    ui,
                                    nation,
                                    &selected_economy,
                                    &mut inspector_tab,
                                    &clock,
                                    &mut world,
                                    &mut economies,
                                    &mut notice,
                                    &mut news,
                                    &mut shell.world_ui,
                                    overlay,
                                    sfx,
                                ) {
                                    close_inspector = true;
                                }
                            },
                        );
                    });
                })
        });
    if close_inspector {
        focus.selected = Some(player_iso.to_string());
        focus.hovered_province = None;
        focus.hovered_province_index = None;
        shell.world_ui.war_declare_confirm = None;
    }
    if inspector.is_none() {
        shell.world_ui.war_declare_confirm = None;
    }
    let foreign_inspector_open = inspector.is_some();
    block.inspector = inspector.as_ref().map(|resp| ui_rect(resp.response.rect));
    block.hud = Some(ui_rect(hud.response.rect));
    block.dock = Some(ui_rect(dock.response.rect));
    block.panel = panel.as_ref().map(|resp| ui_rect(resp.response.rect));
    block.rail = Some(ui_rect(rail.response.rect));
    // A click in this same egui pass may have just opened a modal.
    block.modal_open = block.modal_open
        || game_blocked_by_window(
            overlay,
            &shell.gov_ui,
            &world.events,
            &world.mandate,
            &world.nexus,
            &world.wars,
        );
    // Entering the floating shell clears map hover (web onPointerEnter={clearHover}).
    if let Some(pointer) = ctx.input(|input| input.pointer.hover_pos()) {
        let point = Vec2::new(pointer.x, pointer.y);
        let over_shell = [
            block.rail,
            block.panel,
            block.dock,
            block.inspector,
            block.ticker,
        ]
        .into_iter()
        .flatten()
        .any(|rect| rect.contains(point));
        if over_shell {
            crate::picking::clear_map_hover(focus);
        }
    }
    // 2D power plant vector badges & interactive 3D hitboxes on Map and Globe (#69).
    let (hovered_badge_plant, clicked_plant_region) =
        if phase == PlayPhase::Running && !block.modal_open {
            draw_plant_badges_overlay(
                player_iso,
                ctx,
                view,
                marker_layer.visible,
                &cameras,
                &economies,
                selected_iso.as_deref(),
                &shell.player_plants,
                &block,
            )
        } else {
            (None, None)
        };
    if let Some(region_opt) = clicked_plant_region {
        sfx.play(SfxKind::UiClick);
        *tab = UiTab::Energy;
        if let Some(r) = region_opt {
            shell.placement.selected_region = Some(r);
        }
        overlay.drawer_open = true;
    }
    // GeoNexus Living Map overlays: Power Grids, Provincial War Frontlines,
    // Sanction Rings, Global Chokepoints, AI Data Centers & Regional Protests.
    if phase == PlayPhase::Running && !block.modal_open && shell.placement.pending_kind.is_none() {
        if let Some(clicked_living) = draw_nexus_map_overlay(
            player_iso,
            ctx,
            view,
            *map_mode,
            &cameras,
            &world.nexus,
            &world.wars,
            &world.intel,
            &economies,
            player.as_ref(),
            shell.cities.as_deref(),
            shell.land_index.as_deref(),
            shell.province_index.as_deref(),
            &shell.fronts,
            &shell.player_plants,
            &block,
        ) {
            sfx.play(SfxKind::UiClick);
            match clicked_living {
                LivingMapClick::Chokepoint => {
                    *tab = UiTab::State;
                    shell.state_ui.tab = StateSubTab::Chokepoints;
                }
                LivingMapClick::AiDataCenter => {
                    *tab = UiTab::Energy;
                }
                LivingMapClick::WarFront => {
                    *tab = UiTab::War;
                }
            }
            overlay.drawer_open = true;
        }
    }
    let effective_hovered_plant = hovered_badge_plant.as_ref().or(hovered_plant.info.as_ref());
    if let Some(icon) = map_cursor_icon(
        shell.placement.pending_kind.is_some(),
        hovered_iso.is_some() || effective_hovered_plant.is_some(),
        block.modal_open,
    ) {
        ctx.set_cursor_icon(icon);
    }
    if shell.placement.pending_kind.is_none() {
        // Who holds the ground under the pointer, in a country that is losing some.
        let control = hovered.and_then(|nation| {
            let pointer = ctx.input(|input| input.pointer.latest_pos())?;
            let (camera, transform) = cameras.iter().next()?;
            let at = pointer_to_lat_lon(view, camera, transform, pointer)?;
            shell.fronts.controller(&nation.iso_num, at)
        });
        draw_hover_tooltip(
            player_iso,
            ctx,
            hovered,
            hovered_economy.as_ref(),
            hovered_province.as_deref(),
            control,
            effective_hovered_plant,
            &world.intel,
            &world.wars,
            *map_mode,
            &block,
        );
    }
    draw_plant_placement_overlay(
        ctx,
        view,
        &cameras,
        shell.land_index.as_deref(),
        shell.province_index.as_deref(),
        &mut shell.placement,
        &clock,
        &mut world,
        &mut economies,
        &mut notice,
        overlay,
        sfx,
        &block,
    );
    draw_fps_badge(ctx, settings, &shell.fps, false, foreign_inspector_open);
    draw_notice_toast(
        ctx,
        &mut notice,
        notice_place(overlay.drawer_open, &drawer_iso, player_iso),
        block.modal_open,
    );
    // One decision at a time, the most serious first; a dialog the player had opened
    // comes back after them (#192).
    let window = next_decision(&world.events, &world.mandate, &world.nexus);
    if window != Some(DecisionWindow::QuarterlyReport) {
        overlay.quarterly_opened = false;
    }
    match window {
        // A finished war speaks before a dialog the player had opened.
        None if world.wars.awaits_player() => draw_war_windows(
            ctx,
            &clock,
            &mut world,
            &mut economies,
            &mut notice,
            &mut news,
            &mut shell.world_ui,
            sfx,
        ),
        None => draw_treaty_negotiator(
            ctx,
            overlay,
            &clock,
            &mut world,
            &mut economies,
            &mut notice,
            &mut news,
            sfx,
            &mut shell.world_ui,
        ),
        Some(DecisionWindow::Outcome) => {
            if draw_outcome_modal(ctx, &clock, &mut world, &mut economies, &mut news, &mut tab) {
                return_to_main_menu(
                    overlay,
                    &mut clock,
                    &mut time_speed,
                    &mut world,
                    &mut economies,
                    &mut news,
                    focus,
                    next_phase,
                    &mut tab,
                    &mut inspector_tab,
                    &mut shell.start_menu,
                    &mut shell.economy_ui,
                );
            }
        }
        Some(DecisionWindow::Crisis) => {
            draw_crisis_modal(ctx, &mut clock, &mut world, &mut economies, &mut news);
        }
        Some(DecisionWindow::RedPhone) => draw_red_phone_modal(
            ctx,
            &clock,
            &mut world,
            &mut economies,
            &mut notice,
            &mut news,
            sfx,
        ),
        Some(DecisionWindow::QuarterlyReport) => {
            draw_quarterly_report_modal(ctx, &mut world, overlay, sfx);
        }
        Some(DecisionWindow::Finale) => draw_finale_modal(ctx, &mut world),
        Some(DecisionWindow::BreakingNews) => {
            if !settings.show_breaking_news {
                world.events.breaking.dismiss_front();
            } else if let Some(item) = world.events.breaking.front().cloned() {
                let sound_id = egui::Id::new("breaking-news-sfx-key");
                let last_key = ctx.data(|d| d.get_temp::<String>(sound_id));
                if last_key.as_deref() != Some(item.key.as_str()) {
                    sfx.play(SfxKind::BreakingNews);
                    ctx.data_mut(|d| d.insert_temp(sound_id, item.key.clone()));
                }
                let esc_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
                let mut action: Option<Option<UiTab>> = None;
                let pulse = (ctx.input(|i| i.time) * 3.0).sin().abs() as f32;
                ctx.request_repaint();
                egui::Area::new(egui::Id::new("breaking-news-modal"))
                    .order(egui::Order::Foreground)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        theme::popover_frame()
                            .stroke(egui::Stroke::new(2.0, theme::ACCENT_CRIMSON))
                            .show(ui, |ui| {
                                ui.set_width(540.0);
                                let bar_h = 6.0;
                                let (bar_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), bar_h),
                                    egui::Sense::hover(),
                                );
                                let bar_color = egui::Color32::from_rgba_unmultiplied(
                                    210,
                                    48,
                                    52,
                                    (160.0 + 95.0 * pulse) as u8,
                                );
                                ui.painter().rect_filled(bar_rect, 2.0, bar_color);
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("EDIZIONE STRAORDINARIA")
                                            .size(13.0)
                                            .strong()
                                            .color(theme::ACCENT_CRIMSON),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "· {} · {}",
                                            item.category.label(),
                                            format_sim_date(item.day)
                                        ))
                                        .size(12.0)
                                        .color(theme::TEXT_MUTED),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&item.title)
                                            .size(20.0)
                                            .color(theme::TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(6.0);
                                for line in [&item.context_line_1, &item.context_line_2] {
                                    if !line.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(line)
                                                    .size(13.5)
                                                    .color(theme::TEXT_SECONDARY),
                                            )
                                            .wrap(),
                                        );
                                    }
                                }
                                ui.add_space(8.0);
                                theme::notice(theme::ACCENT_BRASS).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&item.player_effect)
                                                .size(12.5)
                                                .color(theme::TEXT_PRIMARY),
                                        )
                                        .wrap(),
                                    );
                                });
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    let target_tab = match item.target_tab.as_str() {
                                        "war" => UiTab::War,
                                        "politics" => UiTab::Politics,
                                        "economy" => UiTab::Economy,
                                        _ => UiTab::News,
                                    };
                                    if theme::button(
                                        ui,
                                        "Vai alla scheda",
                                        ButtonVariant::Primary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        action = Some(Some(target_tab));
                                    }
                                    if theme::button(
                                        ui,
                                        "Continua (Esc)",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                        || esc_pressed
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        action = Some(None);
                                    }
                                });
                            });
                    });
                if let Some(target_opt) = action {
                    world.events.breaking.dismiss_front();
                    if let Some(target) = target_opt {
                        *tab = target;
                        overlay.drawer_open = true;
                    }
                }
            }
        }
        Some(DecisionWindow::Council) => {
            draw_council_modal(ctx, &clock, &mut world, &mut economies, &mut notice, sfx);
        }
    }
    // Nation labels and major cities (<= 5 per nation): never over modals.
    if phase == PlayPhase::Running && !modal_open && !block.modal_open {
        match view {
            MapView::Globe => draw_globe_labels(
                ctx,
                &centroids,
                &economies,
                &cameras,
                player_iso,
                selected_iso.as_deref(),
                hovered_iso.as_deref(),
                &block,
                shell.cities.as_deref(),
            ),
            MapView::Map => draw_map_labels(
                ctx,
                &centroids,
                &economies,
                &cameras,
                player_iso,
                selected_iso.as_deref(),
                hovered_iso.as_deref(),
                &block,
                shell.cities.as_deref(),
                shell.province_labels.as_deref(),
            ),
        }
    }
    // Admin-1 hover outline (edge-by-edge safe drawing, no hairpin miter spikes).
    if view == MapView::Map
        && phase == PlayPhase::Running
        && !block.modal_open
        && shell.placement.pending_kind.is_none()
    {
        if let Some((camera, cam_transform)) = cameras.iter().next() {
            draw_province_highlight(
                ctx,
                camera,
                cam_transform,
                hovered_province_index,
                hovered_province.as_deref(),
                shell.province_index.as_deref(),
            );
        }
    }
    // Modals stack in web z-order: Pause (76) < Settings (92) < Save/Load.
    if overlay.pause_open {
        let role_government = world.campaign.player_government;
        let nation_name = player
            .as_ref()
            .map(|economy| economy.name.clone())
            .unwrap_or_else(|| {
                crate::economy::nation_name(player_iso)
                    .unwrap_or("Italia")
                    .to_string()
            });
        let info = PauseInfo {
            nation_name,
            date_str: format_sim_date(clock.day),
            role_government,
            saves_count: overlay.save_slots.len(),
        };
        let outcome = draw_pause_modal(ctx, overlay, &info, sfx);
        match outcome {
            PauseOutcome::None => {}
            PauseOutcome::Resume => overlay.close_pause(&mut time_speed, sfx),
            PauseOutcome::OpenSaveLoad => overlay.open_save_load_in_game(
                crate::economy::nation_name(player_iso).unwrap_or(player_iso),
                clock.day,
            ),
            PauseOutcome::OpenSettings => overlay.open_settings(SettingsTab::Audio),
            PauseOutcome::OpenControls => overlay.open_settings(SettingsTab::Controls),
            PauseOutcome::ReturnToMenu => return_to_main_menu(
                overlay,
                &mut clock,
                &mut time_speed,
                &mut world,
                &mut economies,
                &mut news,
                focus,
                next_phase,
                &mut tab,
                &mut inspector_tab,
                &mut shell.start_menu,
                &mut shell.economy_ui,
            ),
            PauseOutcome::Quit => {
                app_exit.write(AppExit::Success);
            }
        }
    }
    if overlay.settings_open && draw_settings_modal(ctx, overlay, settings, sfx) {
        overlay.close_settings();
    }
    if overlay.save_load_open {
        let saves_dir_label = save_dir().display().to_string();
        let outcome = draw_save_load_modal(ctx, overlay, true, &saves_dir_label);
        process_save_outcome(
            outcome,
            overlay,
            &mut clock,
            &mut time_speed,
            &mut world,
            &mut economies,
            &mut news,
            focus,
            next_phase,
            &mut tab,
            &mut inspector_tab,
            &mut notice,
            &mut shell.start_menu,
            &mut shell.economy_ui,
            &mut app_exit,
        );
    }
    Ok(())
}

/// Scroll area of a drawer tab: each tab keeps its own position (#208).
pub(crate) fn tab_body_scroll(tab: UiTab) -> egui::ScrollArea {
    egui::ScrollArea::vertical().id_salt(("drawer-body", tab as u8))
}
