use super::*;

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ShellState<'w> {
    pub(crate) phase: ResMut<'w, PlayPhase>,
    pub(crate) view: ResMut<'w, MapView>,
    pub(crate) marker_layer: ResMut<'w, crate::globe::PlantMarkerLayer>,
    pub(crate) hovered_plant: Res<'w, HoveredPlantMarker>,
    pub(crate) focus: ResMut<'w, NationFocus>,
    pub(crate) gov_ui: ResMut<'w, GovernmentUiState>,
    pub(crate) provinces: Option<Res<'w, crate::map::ProvinceLabels>>,
    pub(crate) province_index: Option<Res<'w, crate::map::ProvinceIndex>>,
    pub(crate) start_menu: ResMut<'w, StartMenuState>,
    pub(crate) world_ui: ResMut<'w, WorldUiState>,
    pub(crate) politics_ui: ResMut<'w, PoliticsUiState>,
    pub(crate) economy_ui: ResMut<'w, EconomyUiState>,
    pub(crate) overlay: ResMut<'w, UiOverlayState>,
    pub(crate) settings: ResMut<'w, GameSettings>,
    pub(crate) sfx: ResMut<'w, SfxRequests>,
    pub(crate) fps: Res<'w, FpsMeter>,
    pub(crate) camera_focus: ResMut<'w, CameraFocus>,
}

pub(crate) type WorldResources<'w> = (
    ResMut<'w, GlobalMarket>,
    ResMut<'w, ClimateState>,
    ResMut<'w, ActiveWars>,
    ResMut<'w, IntelState>,
    ResMut<'w, DiplomacyState>,
    ResMut<'w, CampaignState>,
    ResMut<'w, EventState>,
    ResMut<'w, MandateState>,
);

// --- Floating shell geometry (web layout.css:548-720, 907-998) -------------

pub(crate) const RAIL_LEFT: f32 = 12.0;
pub(crate) const RAIL_TOP: f32 = 70.0;
pub(crate) const RAIL_WIDTH: f32 = 72.0;
pub(crate) const DRAWER_LEFT: f32 = 94.0;
pub(crate) const DRAWER_TOP: f32 = 70.0;
pub(crate) const DOCK_RIGHT: f32 = 14.0;
pub(crate) const DOCK_BOTTOM: f32 = 48.0;
pub(crate) const INSPECTOR_RIGHT: f32 = 14.0;
pub(crate) const INSPECTOR_TOP: f32 = 70.0;
pub(crate) const DRAWER_HEADER_HEIGHT: f32 = 52.0;
pub(crate) const DRAWER_FOOTER_ROW_HEIGHT: f32 = 30.0;
pub(crate) const DRAWER_FOOTER_PAD_Y: f32 = 10.0;

/// Web `.command-drawer` width: `clamp(460px, 34vw, 540px)`.
pub(crate) fn drawer_width(viewport_width: f32) -> f32 {
    (viewport_width * 0.34).clamp(460.0, 540.0)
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

/// `.foreign-inspector` width: 356px, narrowed to 324px under 1000px.
pub(crate) fn inspector_width(viewport_width: f32) -> f32 {
    if viewport_width < 1000.0 {
        324.0
    } else {
        356.0
    }
}

/// `.foreign-inspector` max-height leaves room for legend + dock pills below.
pub(crate) fn inspector_max_height(viewport_height: f32) -> f32 {
    (viewport_height - INSPECTOR_TOP - DOCK_BOTTOM - 100.0).max(160.0)
}

/// Drawer footer height from the wrapped notice height (0 when empty):
/// top 1px divider + 10px padding + 30px buttons + notice gap/text + 10px.
pub(crate) fn drawer_footer_height(notice_height: f32) -> f32 {
    let notice = if notice_height > 0.0 {
        6.0 + notice_height
    } else {
        0.0
    };
    1.0 + DRAWER_FOOTER_PAD_Y + DRAWER_FOOTER_ROW_HEIGHT + notice + DRAWER_FOOTER_PAD_Y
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

/// Drawer header icon (web `App.tsx:1361-1385`); the rail uses `Landmark`
/// for Government, the drawer keeps the web `Briefcase`.
pub(crate) fn drawer_icon(tab: UiTab) -> Icon {
    match tab {
        UiTab::Government => Icon::Briefcase,
        other => rail_icon(other),
    }
}

/// Per-tab rail alerts derived from real state (web `App.tsx:1391-1426`).
/// Overview/intelligence warnings need engine helpers not ported yet and stay
/// off rather than inventing thresholds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RailAlerts {
    pub(crate) government: bool,
    pub(crate) energy: bool,
    pub(crate) politics: bool,
    pub(crate) world_proposals: usize,
    pub(crate) war: bool,
}

impl RailAlerts {
    pub(crate) fn alert_for(self, tab: UiTab) -> bool {
        match tab {
            UiTab::Government => self.government,
            UiTab::Energy => self.energy,
            UiTab::Politics => self.politics,
            UiTab::World => self.world_proposals > 0,
            UiTab::War => self.war,
            UiTab::State | UiTab::Economy | UiTab::Intelligence | UiTab::News => false,
        }
    }

    pub(crate) fn tooltip_for(self, tab: UiTab) -> String {
        match tab {
            UiTab::World if self.world_proposals == 1 => {
                "Mondo — 1 proposta diplomatica in arrivo".to_string()
            }
            UiTab::World if self.world_proposals > 1 => format!(
                "Mondo — {} proposte diplomatiche in arrivo",
                self.world_proposals
            ),
            UiTab::World => "Mondo, Trattati & Vertici".to_string(),
            _ => tab.title().to_string(),
        }
    }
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
    // Apply the single source of truth for the war-room egui style each frame.
    let ctx = contexts.ctx_mut()?;
    crate::theme::apply_theme(ctx);
    // ensure z-order: hud 20, drawer 25 (set via block rects below)
    let phase = &mut shell.phase;
    let view = &mut shell.view;
    let marker_layer = &mut shell.marker_layer;
    let hovered_plant = &shell.hovered_plant;
    let focus = &mut shell.focus;
    let overlay: &mut UiOverlayState = &mut shell.overlay;
    let settings: &mut GameSettings = &mut shell.settings;
    let sfx: &mut SfxRequests = &mut shell.sfx;
    let world_ui: &mut WorldUiState = &mut shell.world_ui;
    let camera_focus: &mut CameraFocus = &mut shell.camera_focus;
    let modal_open = overlay.any_modal_open()
        || government_modal_open(&shell.gov_ui)
        || world.6.pending.is_some()
        || world.7.outcome.is_some();
    block.modal_open = modal_open;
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
    if **phase == PlayPhase::Running && world.7.objectives.is_empty() {
        if let Some(nation) = player_nation(&economies) {
            let had_outcome = world.7.outcome.is_some();
            mandate::evaluate(
                &mut world.7,
                &nation,
                &world.5,
                clock.day,
                clock.is_month_end(),
            );
            push_outcome_if_new(&mut news, &world, had_outcome, clock.day);
        }
    }

    let ctx = contexts.ctx_mut()?;
    if **phase == PlayPhase::Menu {
        *block = ShellPointerBlock {
            modal_open,
            ..ShellPointerBlock::default()
        };
        draw_menu(
            ctx,
            focus,
            phase,
            view,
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
                phase,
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

    let player = player_nation(&economies);
    let mut root = egui::Ui::new(
        ctx.clone(),
        "shell".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    let hud = egui::Panel::top("hud")
        .min_size(58.0)
        .max_size(58.0)
        .show(&mut root, |ui| {
            let hud_rect = ui.max_rect();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                if let Some(economy) = &player {
                    if draw_hud_nation_chip(ui, economy, &world.5).clicked() {
                        sfx.play(SfxKind::UiClick);
                        focus.selected = Some(player_iso().to_string());
                        focus.hovered = None;
                        focus.hovered_province = None;
                        let next_nonce = camera_focus.nonce.wrapping_add(1).max(1);
                        camera_focus.lat = economy.lat as f32;
                        camera_focus.lon = economy.lon as f32;
                        camera_focus.distance = 0.0;
                        camera_focus.nonce = next_nonce;
                    }
                    let mut hovered_chip: Option<HudKpi> = None;
                    let mut hovered_anchor: Option<egui::Rect> = None;
                    let mut clicked_chip: Option<HudKpi> = None;
                    for kpi in HudKpi::ALL {
                        let inspected = world_ui.hovered_hud_kpi == Some(kpi);
                        let response = draw_hud_kpi_chip(ui, kpi, economy, inspected);
                        if response.hovered() || response.has_focus() {
                            hovered_chip = Some(kpi);
                            hovered_anchor = Some(response.rect);
                        }
                        if response.clicked() {
                            clicked_chip = Some(kpi);
                        }
                    }
                    let pointer = ui.ctx().input(|input| input.pointer.hover_pos());
                    let over_popover = world_ui
                        .hud_popover_rect
                        .is_some_and(|rect| pointer.is_some_and(|point| rect.contains(point)));
                    if let Some(kpi) = clicked_chip {
                        sfx.play(SfxKind::UiClick);
                        focus.selected = Some(player_iso().to_string());
                        focus.hovered = None;
                        focus.hovered_province = None;
                        *tab = kpi.tab();
                        overlay.drawer_open = true;
                        world_ui.hovered_hud_kpi = None;
                        world_ui.hud_popover_rect = None;
                        world_ui.hud_chip_anchor = None;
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
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if crate::theme::button_with_icon(
                        ui,
                        "Menu",
                        Icon::Menu,
                        crate::theme::ButtonVariant::Secondary,
                        crate::theme::ButtonSize::Small,
                    )
                    .on_hover_text("Menu di Pausa, Impostazioni & Comandi (Esc)")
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
                    .on_hover_text("Salva / Carica Partita")
                    .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        overlay.open_save_load();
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
                    draw_speed_controls(ui, &mut time_speed, overlay, sfx);
                    draw_hud_date_box(ui, clock.day, time_speed.hour, time_speed.speed);
                });
            });
            ui.painter().hline(
                hud_rect.x_range(),
                hud_rect.bottom() - 0.5,
                egui::Stroke::new(1.0, theme::HUD_BORDER),
            );
        });
    // Hover/focus KPI breakdown popover (web `activeHudBreakdown`, lazy).
    if let (Some(kpi), Some(anchor), Some(economy)) =
        (world_ui.hovered_hud_kpi, world_ui.hud_chip_anchor, &player)
    {
        let can_show = !overlay.any_modal_open()
            && !government_modal_open(&shell.gov_ui)
            && world.6.pending.is_none()
            && world.7.outcome.is_none();
        if can_show {
            let nations = nation_slice(&economies);
            let breakdowns = crate::economy::compute_nation_breakdowns(
                economy, &nations, &world.2, &world.4, clock.day,
            );
            let breakdown = kpi.breakdown(&breakdowns);
            let rect = draw_hud_kpi_popover(ctx, anchor, breakdown, ctx.viewport_rect());
            world_ui.hud_popover_rect = Some(rect);
        } else {
            world_ui.hud_popover_rect = None;
            world_ui.hovered_hud_kpi = None;
        }
    } else {
        world_ui.hud_popover_rect = None;
    }
    // Full-width bottom ticker: created before rail/drawer/inspector/dock so
    // it owns the bottom edge and the dock sits above it.
    let ticker = egui::Panel::bottom("news-ticker")
        .min_size(36.0)
        .max_size(36.0)
        .frame(
            egui::Frame::new()
                .fill(crate::theme::BG_CHROME)
                .inner_margin(egui::Margin::same(0)),
        )
        .show_separator_line(false)
        .show(&mut root, |ui| {
            draw_news_ticker(ui, &news, focus, &mut tab, overlay, sfx);
        });
    block.ticker = Some(ui_rect(ticker.response.rect));
    let viewport = ctx.viewport_rect();
    // Shell cards float in `Order::Middle`: above the background map UI and
    // below `Order::Foreground` (modals, KPI popover, map labels) and
    // `Order::Tooltip` (hover tooltip, widget tooltips).
    let gov_warning = player.as_ref().is_some_and(|economy| {
        let mods = cabinet::compute_modifiers(economy);
        mods.active_scandals > 0 || mods.filled_ministries < mods.total_ministries
    });
    let player_code = player_iso();
    let alerts = RailAlerts {
        government: gov_warning,
        energy: player
            .as_ref()
            .is_some_and(|economy| economy.energy_reserve_ratio < 0.96),
        politics: player.as_ref().is_some_and(|economy| {
            !economy.active_strikes().is_empty()
                || economy.unrest_pct > 50.0
                || economy.next_election_day.saturating_sub(clock.day) <= 180
        }),
        world_proposals: world
            .4
            .proposals
            .iter()
            .filter(|proposal| proposal.to_iso == player_code && proposal.expires_day > clock.day)
            .count(),
        war: world
            .2
            .fronts
            .iter()
            .any(|front| front.attacker == player_code || front.defender == player_code),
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
            egui::Frame::new()
                .fill(theme::BG_CHROME)
                .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_LG))
                .shadow(theme::shadow_glass())
                .inner_margin(egui::Margin::symmetric(6, 8))
                .show(ui, |ui| {
                    let inner_w = RAIL_WIDTH - 12.0;
                    ui.set_width(inner_w);
                    egui::ScrollArea::vertical()
                        .max_height(rail_max_height(viewport.height()))
                        .show(ui, |ui| {
                            ui.set_width(inner_w);
                            draw_tab_rail(ui, &mut tab, alerts, overlay, sfx);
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
                draw_view_legend(
                    ui,
                    **view,
                    *map_mode,
                    hovered.map(|nation| nation.name.as_str()),
                    marker_layer.visible,
                );
                // Explicit LTR: the parent right-aligned top_down layout makes
                // nested horizontal rows lay out right-to-left otherwise.
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    egui::Frame::new()
                        .fill(theme::BG_CHROME)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_GLASS))
                        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                        .shadow(theme::shadow_glass())
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    if map_view_button(
                                        ui,
                                        "Mappa",
                                        Icon::Map,
                                        **view == MapView::Map,
                                        "Mappa tattica piana stile Hearts of Iron IV",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        switch_map_view(view, MapView::Map, focus);
                                    }
                                    if map_view_button(
                                        ui,
                                        "Globo 3D",
                                        Icon::Globe,
                                        **view == MapView::Globe,
                                        "Globo 3D cartografico",
                                    )
                                    .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        switch_map_view(view, MapView::Globe, focus);
                                    }
                                    if **view == MapView::Globe
                                        && map_view_button(
                                            ui,
                                            "Centrali",
                                            Icon::Zap,
                                            marker_layer.visible,
                                            "Marker centrali di giocatore/selezione: tipo e GW al passaggio",
                                        )
                                        .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        marker_layer.visible = !marker_layer.visible;
                                    }
                                },
                            );
                        });
                    egui::Frame::new()
                        .fill(theme::BG_CHROME)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_GLASS))
                        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                        .shadow(theme::shadow_glass())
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
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    ui.label(
                                        egui::RichText::new("COLORI")
                                            .size(11.0)
                                            .strong()
                                            .color(theme::TEXT_MUTED),
                                    );
                                    if map_mode_combo(ui, &mut map_mode) {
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
                    egui::Frame::new()
                        .fill(theme::BG_CHROME)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_GLASS))
                        .corner_radius(egui::CornerRadius::same(theme::RADIUS_LG))
                        .shadow(theme::shadow_glass())
                        .inner_margin(egui::Margin::same(0))
                        .show(ui, |ui| {
                            let (card_rect, _) = ui.allocate_exact_size(
                                egui::vec2(width, height),
                                egui::Sense::hover(),
                            );
                            let header_rect = egui::Rect::from_min_size(
                                card_rect.min,
                                egui::vec2(width, DRAWER_HEADER_HEIGHT),
                            );
                            ui.painter().rect_filled(
                                header_rect,
                                egui::CornerRadius {
                                    nw: theme::RADIUS_LG,
                                    ne: theme::RADIUS_LG,
                                    sw: 0,
                                    se: 0,
                                },
                                theme::DRAWER_HEADER_BG,
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(header_rect)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                                |ui| {
                                    egui::Frame::new()
                                        .inner_margin(egui::Margin::symmetric(16, 13))
                                        .show(ui, |ui| {
                                            ui.set_width((width - 32.0).max(60.0));
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 9.0;
                                                crate::icons::icon(
                                                    ui,
                                                    drawer_icon(active),
                                                    16.0,
                                                    theme::ACCENT_BRASS,
                                                );
                                                ui.label(
                                                    egui::RichText::new(active.title())
                                                        .size(15.0)
                                                        .strong()
                                                        .color(theme::TEXT_PRIMARY),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        if theme::icon_button(
                                                            ui,
                                                            Icon::Close,
                                                            ButtonVariant::Ghost,
                                                            ButtonSize::Small,
                                                            Some(
                                                                "Nascondi pannello per esplorare la mappa",
                                                            ),
                                                        )
                                                        .clicked()
                                                        {
                                                            sfx.play(SfxKind::UiClick);
                                                            overlay.drawer_open = false;
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                },
                            );
                            ui.painter().hline(
                                header_rect.x_range(),
                                header_rect.bottom() - 0.5,
                                egui::Stroke::new(1.0, theme::DRAWER_HEADER_BORDER),
                            );
                            // Footer pinned to the card bottom; measured notice reserves height.
                            let notice_height = if notice.message.is_empty() {
                                0.0
                            } else {
                                ui.painter()
                                    .layout(
                                        notice.message.clone(),
                                        egui::FontId::proportional(11.5),
                                        theme::TEXT_SECONDARY,
                                        (width - 32.0).max(60.0),
                                    )
                                    .size()
                                    .y
                            };
                            let footer_height = drawer_footer_height(notice_height);
                            let footer_rect = egui::Rect::from_min_size(
                                egui::pos2(card_rect.left(), card_rect.bottom() - footer_height),
                                egui::vec2(width, footer_height),
                            );
                            ui.painter().add(egui::Shape::Rect(egui::epaint::RectShape::new(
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
                                egui::pos2(footer_rect.left() + 16.0, footer_rect.top() + 11.0),
                                egui::pos2(footer_rect.right() - 16.0, footer_rect.bottom() - 10.0),
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(footer_inner)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                                |ui| {
                                    ui.set_width((width - 32.0).max(60.0));
                                    draw_drawer_footer(
                                        ui,
                                        **phase,
                                        &mut clock,
                                        &mut world,
                                        &mut economies,
                                        &mut notice,
                                        &mut news,
                                        overlay,
                                        sfx,
                                        settings.show_quarterly_briefing,
                                    );
                                },
                            );
                            // Scrollable body between header and footer.
                            let body_rect = egui::Rect::from_min_max(
                                egui::pos2(card_rect.left(), header_rect.bottom()),
                                egui::pos2(card_rect.right(), footer_rect.top()),
                            );
                            let body_content = egui::Rect::from_min_max(
                                egui::pos2(body_rect.left() + 16.0, body_rect.top() + 14.0),
                                egui::pos2(
                                    body_rect.right() - 16.0,
                                    (body_rect.bottom() - 18.0).max(body_rect.top() + 34.0),
                                ),
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(body_content)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                                |ui| {
                                    ui.set_width((width - 32.0).max(60.0));
                                    egui::ScrollArea::vertical()
                                        .max_height(body_content.height().max(40.0))
                                        .show(ui, |ui| match active {
                                            UiTab::State => draw_tab_state(
                                                ui,
                                                focus,
                                                selected,
                                                &selected_economy,
                                                &mut world,
                                                &mut tab,
                                                overlay,
                                                sfx,
                                            ),
                                            UiTab::Government => draw_tab_government(
                                                ui,
                                                selected,
                                                &clock,
                                                &mut world,
                                                &mut economies,
                                                &mut notice,
                                                &mut news,
                                                &mut shell.gov_ui,
                                                sfx,
                                            ),
                                            UiTab::Economy => draw_tab_economy(
                                                ui,
                                                selected,
                                                &selected_economy,
                                                &clock,
                                                &mut world,
                                                &mut economies,
                                                &mut notice,
                                                &mut news,
                                                &mut shell.economy_ui,
                                            ),
                                            UiTab::Energy => draw_tab_energy(
                                                ui,
                                                selected,
                                                &selected_economy,
                                                &clock,
                                                &mut world,
                                                &mut economies,
                                                &mut notice,
                                            ),
                                            UiTab::Politics => draw_tab_politics(
                                                ui,
                                                selected,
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
                                            ),
                                            UiTab::War => draw_tab_war(
                                                ui,
                                                focus,
                                                &clock,
                                                &mut world,
                                                &mut economies,
                                                &mut notice,
                                                &mut news,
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
                                            UiTab::News => {
                                                draw_tab_news(ui, &news, world_ui, focus, overlay, sfx)
                                            }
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
    let inspector = selected
        .filter(|nation| nation.iso_num != player_iso())
        .map(|nation| {
            let width = inspector_width(viewport.width());
            let max_height = inspector_max_height(viewport.height());
            let at_war = world.2.at_war(player_iso(), &nation.iso_num);
            let border = if at_war {
                theme::INSPECTOR_AT_WAR_BORDER
            } else {
                theme::BORDER_STRONG
            };
            egui::Area::new(egui::Id::new("inspector"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::RIGHT_TOP, inspector_area_offset())
                .constrain_to(viewport)
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(theme::BG_INSPECTOR)
                        .stroke(egui::Stroke::new(1.0, border))
                        .corner_radius(egui::CornerRadius::same(theme::RADIUS_LG))
                        .shadow(theme::shadow_glass())
                        .inner_margin(egui::Margin::symmetric(12, 12))
                        .show(ui, |ui| {
                            let inner_w = (width - 24.0).max(80.0);
                            let inner_h = (max_height - 24.0).max(80.0);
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
                                    draw_inspector(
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
                                    );
                                },
                            );
                        });
                })
        });
    let foreign_inspector_open = inspector.is_some();
    block.inspector = inspector.as_ref().map(|resp| ui_rect(resp.response.rect));
    block.hud = Some(ui_rect(hud.response.rect));
    block.dock = Some(ui_rect(dock.response.rect));
    block.panel = panel.as_ref().map(|resp| ui_rect(resp.response.rect));
    block.rail = Some(ui_rect(rail.response.rect));
    // A click in this same egui pass may have just opened a modal.
    block.modal_open = block.modal_open
        || overlay.any_modal_open()
        || government_modal_open(&shell.gov_ui)
        || world.6.pending.is_some()
        || world.7.outcome.is_some()
        || world.7.pending_quarterly_report.is_some();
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
    draw_hover_tooltip(
        ctx,
        hovered,
        hovered_economy.as_ref(),
        hovered_province.as_deref(),
        hovered_plant.info.as_ref(),
        &world.3,
        &block,
    );
    draw_fps_badge(ctx, settings, &shell.fps, false, foreign_inspector_open);
    draw_treaty_negotiator(
        ctx,
        overlay,
        &clock,
        &mut world,
        &mut economies,
        &mut notice,
        &mut news,
        sfx,
        &mut shell.world_ui,
    );
    draw_crisis_modal(ctx, &mut clock, &mut world, &mut economies, &mut news);
    draw_outcome_modal(ctx, &clock, &mut world, &mut economies, &mut news, &mut tab);
    draw_quarterly_report_modal(ctx, &mut world);
    // Nation labels: only in-game (never menu) and never over modals/backdrops
    // (labels live in the Foreground layer above the modal backdrop).
    if **phase == PlayPhase::Running && !modal_open && !block.modal_open {
        match **view {
            MapView::Globe => draw_globe_labels(
                ctx,
                &centroids,
                &economies,
                &cameras,
                player_iso(),
                selected_iso.as_deref(),
                hovered_iso.as_deref(),
                &block,
            ),
            MapView::Map => draw_map_labels(
                ctx,
                &centroids,
                &economies,
                &cameras,
                player_iso(),
                selected_iso.as_deref(),
                hovered_iso.as_deref(),
                &block,
                shell.provinces.as_deref(),
            ),
        }
    }
    // Admin-1 hover outline (web zoom >= 2.2 highlight, stroke only).
    if **view == MapView::Map && **phase == PlayPhase::Running && !block.modal_open {
        if let Some((camera, cam_transform)) = cameras.iter().next() {
            draw_province_highlight(
                ctx,
                camera,
                cam_transform,
                hovered_province.as_deref(),
                shell.province_index.as_deref(),
            );
        }
    }
    // Modals stack in web z-order: Pause (76) < Settings (92) < Save/Load.
    if overlay.pause_open {
        let role_government = world.5.player_government;
        let nation_name = player
            .as_ref()
            .map(|economy| economy.name.clone())
            .unwrap_or_else(|| {
                crate::economy::nation_name(player_iso())
                    .unwrap_or("Italia")
                    .to_string()
            });
        let info = PauseInfo {
            nation_name,
            nation_iso: player_iso().to_string(),
            date_str: format_sim_date(clock.day),
            role_government,
            saves_count: overlay.save_slots.len(),
        };
        let outcome = draw_pause_modal(ctx, overlay, &info, sfx);
        match outcome {
            PauseOutcome::None => {}
            PauseOutcome::Resume => overlay.close_pause(&mut time_speed, sfx),
            PauseOutcome::OpenSaveLoad => overlay.open_save_load(),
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
                phase,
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
            phase,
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
