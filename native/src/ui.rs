use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    audio::{SfxKind, SfxRequests},
    cabinet::{self, CabinetDirectiveId, Ministry, MissionMinistry, ScandalChoice},
    campaign::CampaignState,
    countries::{lat_lon_to_vec3, Nation, NationCentroid},
    diplomacy::DiplomacyState,
    economy::{advance_world, world_isos, ClimateState, GlobalMarket, NationEconomy},
    economy::{player_iso, set_player_iso},
    events::{resolve_choice, EventState},
    game::{
        days_due, ClockSpeed, GameClock, GameSpeed, MapMode, MapView, PlayPhase, FEATURED_NATIONS,
        MAX_FRAME_SECS,
    },
    globe::GLOBE_RADIUS,
    icons::Icon,
    intel::IntelState,
    mandate::{self, MandateState},
    modals::{
        draw_fps_badge, draw_pause_modal, draw_save_load_modal, draw_settings_modal, PauseInfo,
        PauseOutcome, SaveOutcome, TEST_NOTICE_SUCCESS,
    },
    news::NewsLog,
    overlay::{
        next_fullscreen_mode, speed_for_digit, tab_index_for_alt_digit, SettingsTab, UiOverlayState,
    },
    picking::{NationFocus, ShellPointerBlock, UiRect},
    politicians::{ministry_meta, trait_meta},
    save::{
        delete_save_slot, read_save_entry, sanitize_slot, save_dir, save_path_for, write_save_slot,
        NativeSave, SaveNotice,
    },
    settings::{FpsMeter, GameSettings},
    theme::{self, ButtonSize, ButtonSurface, ButtonVariant, CommandButton},
    war::{
        self, ActiveWars, CampaignDirective, ReinforcementPriority, TreatyTerm, WAR_DECLARE_COST,
    },
};

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiTab {
    #[default]
    State,
    Government,
    Economy,
    Energy,
    Politics,
    World,
    War,
    Intelligence,
    News,
}

impl UiTab {
    pub const ALL: [Self; 9] = [
        Self::State,
        Self::Government,
        Self::Economy,
        Self::Energy,
        Self::Politics,
        Self::World,
        Self::War,
        Self::Intelligence,
        Self::News,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::State => "Stato",
            Self::Government => "Governo",
            Self::Economy => "Economia",
            Self::Energy => "Energia",
            Self::Politics => "Politica",
            Self::World => "Mondo",
            Self::War => "Guerra",
            Self::Intelligence => "Intelligence",
            Self::News => "Notizie",
        }
    }

    fn short(self) -> &'static str {
        match self {
            Self::State => "Stato",
            Self::Government => "Gov.",
            Self::Economy => "Econ.",
            Self::Energy => "Energia",
            Self::Politics => "Politica",
            Self::World => "Mondo",
            Self::War => "Guerra",
            Self::Intelligence => "Intel.",
            Self::News => "Notizie",
        }
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Overview,
    Diplomacy,
    Intel,
}

impl InspectorTab {
    pub const ALL: [Self; 3] = [Self::Overview, Self::Diplomacy, Self::Intel];

    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Diplomacy => "Diplomacy",
            Self::Intel => "Intel",
        }
    }
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub enum GovTab {
    #[default]
    Cabinet,
    Directives,
    Archive,
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArchiveFilter {
    #[default]
    All,
    Government,
    Opposition,
    Technocrat,
}

impl ArchiveFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tutti",
            Self::Government => "Governo",
            Self::Opposition => "Opposizione",
            Self::Technocrat => "Tecnici",
        }
    }
}

#[derive(Resource)]
pub struct GovernmentUiState {
    pub tab: GovTab,
    pub recruit_ministry: Option<Ministry>,
    pub dossier: Option<String>,
    pub replace_ministry: Option<Ministry>,
    pub archive_filter: ArchiveFilter,
    pub archive_search: String,
    pub candidate_search: String,
    pub dossier_ministry: Ministry,
    pub reserve_ministry: Ministry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StartMenuView {
    #[default]
    Main,
    NewGame,
}

#[derive(Resource)]
pub struct StartMenuState {
    pub search: String,
    pub role_government: bool,
    pub view: StartMenuView,
}

impl Default for StartMenuState {
    fn default() -> Self {
        Self {
            search: String::new(),
            role_government: true,
            view: StartMenuView::Main,
        }
    }
}

/// StartScreen nation list: empty search returns the 12 featured nations in
/// order; otherwise filters by name/continent/capital, sorts by GDP desc and
/// caps at 18 entries (web StartScreen.tsx:155-169).
fn filter_menu_nations(
    briefs: &[crate::economy::NationBrief],
    search: &str,
) -> Vec<crate::economy::NationBrief> {
    let q = search.trim().to_lowercase();
    if q.is_empty() {
        return FEATURED_NATIONS
            .iter()
            .filter_map(|iso| briefs.iter().find(|b| b.iso_num == *iso).cloned())
            .collect();
    }
    let mut filtered: Vec<crate::economy::NationBrief> = briefs
        .iter()
        .filter(|brief| {
            brief.name.to_lowercase().contains(&q)
                || brief.continent.to_lowercase().contains(&q)
                || brief.capital.to_lowercase().contains(&q)
        })
        .cloned()
        .collect();
    filtered.sort_by(|a, b| b.gdp_b.total_cmp(&a.gdp_b));
    filtered.truncate(18);
    filtered
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum WorldFilter {
    #[default]
    Major,
    Allies,
    Rivals,
    All,
}

impl WorldFilter {
    pub const ALL: [Self; 4] = [Self::Major, Self::Allies, Self::Rivals, Self::All];

    pub fn label(self) -> &'static str {
        match self {
            Self::Major => "Potenze (45+)",
            Self::Allies => "Partner & Alleati",
            Self::Rivals => "Tensioni",
            Self::All => "Tutte (~175)",
        }
    }
}

#[derive(Resource, Default)]
pub struct WorldUiState {
    pub search: String,
    pub filter: WorldFilter,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PoliticsSubTab {
    #[default]
    Situation,
    Laws,
    Groups,
    Elections,
}

impl PoliticsSubTab {
    pub const ALL: [Self; 4] = [Self::Situation, Self::Laws, Self::Groups, Self::Elections];

    pub fn label(self) -> &'static str {
        match self {
            Self::Situation => "Aula",
            Self::Laws => "Leggi",
            Self::Groups => "Società",
            Self::Elections => "Campagna",
        }
    }
}

#[derive(Resource)]
pub struct PoliticsUiState {
    pub tab: PoliticsSubTab,
    pub selected_law: String,
    pub use_concessions: bool,
    pub category: Option<usize>,
    pub last_vote: Option<String>,
}

impl Default for PoliticsUiState {
    fn default() -> Self {
        Self {
            tab: PoliticsSubTab::Situation,
            selected_law: crate::laws::catalog()
                .first()
                .map(|law| law.id.to_string())
                .unwrap_or_default(),
            use_concessions: false,
            category: None,
            last_vote: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum EconomySubTab {
    #[default]
    Taxes,
    Spend,
    Chains,
}

#[derive(Resource, Default)]
pub struct EconomyUiState {
    pub sub_tab: EconomySubTab,
}

impl Default for GovernmentUiState {
    fn default() -> Self {
        Self {
            tab: GovTab::Cabinet,
            recruit_ministry: None,
            dossier: None,
            replace_ministry: None,
            archive_filter: ArchiveFilter::All,
            archive_search: String::new(),
            candidate_search: String::new(),
            dossier_ministry: Ministry::Economy,
            reserve_ministry: Ministry::Economy,
        }
    }
}

enum GovAction {
    Appoint(Ministry, String),
    Dismiss(Ministry),
    Recruit(Option<Ministry>),
    Directive(CabinetDirectiveId),
    Scandal(String, ScandalChoice),
}

pub struct NationUiPlugin;

impl Plugin for NationUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<GameClock>()
            .init_resource::<ClockSpeed>()
            .init_resource::<PlayPhase>()
            .init_resource::<MapView>()
            .init_resource::<MapMode>()
            .init_resource::<UiTab>()
            .init_resource::<InspectorTab>()
            .init_resource::<NewsLog>()
            .init_resource::<GovernmentUiState>()
            .init_resource::<StartMenuState>()
            .init_resource::<WorldUiState>()
            .init_resource::<PoliticsUiState>()
            .init_resource::<EconomyUiState>()
            .init_resource::<UiOverlayState>()
            .add_systems(Startup, refresh_saves_on_startup)
            .add_systems(Update, tick_ui_timers)
            .add_systems(Update, (handle_shortcuts, advance_continuous_time).chain())
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

fn refresh_saves_on_startup(mut overlay: ResMut<UiOverlayState>, mut focus: ResMut<NationFocus>) {
    overlay.refresh_saves();
    // Web StartScreen defaults to Italia (`menuNationIso = '380'`).
    if focus.selected.is_none() {
        focus.selected = Some(player_iso().to_string());
    }
}

fn tick_ui_timers(time: Res<Time>, mut overlay: ResMut<UiOverlayState>) {
    if overlay.settings_test_notice_timer > 0.0 {
        overlay.settings_test_notice_timer -= time.delta_secs();
        if overlay.settings_test_notice_timer <= 0.0 {
            overlay.settings_test_notice_timer = 0.0;
            if overlay.settings_test_notice.as_deref() == Some(TEST_NOTICE_SUCCESS) {
                overlay.settings_test_notice = None;
            }
        }
    }
}

/// Keyboard shortcuts (web `App.tsx:500-593` parity + native tab hotkeys):
/// F11/Alt+Enter, Esc chain, Space pause toggle, 1-4 speed, Alt+1..9 tabs.
#[allow(clippy::too_many_arguments)]
fn handle_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    egui: Res<EguiWantsInput>,
    phase: Res<PlayPhase>,
    mut clock_speed: ResMut<ClockSpeed>,
    mut focus: ResMut<NationFocus>,
    mut overlay: ResMut<UiOverlayState>,
    mut settings: ResMut<GameSettings>,
    events: Res<EventState>,
    mandate: Res<MandateState>,
    mut tab: ResMut<UiTab>,
    mut sfx: ResMut<SfxRequests>,
) {
    // Web input-focus guard: never steal keys from an active TextEdit.
    if egui.wants_any_keyboard_input() {
        return;
    }
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

    // F11 / Alt+Enter works everywhere (menu and modals included), like web.
    if keys.just_pressed(KeyCode::F11)
        || (alt && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter)))
    {
        sfx.play(SfxKind::UiClick);
        settings.graphics.display_mode = next_fullscreen_mode(settings.graphics.display_mode);
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        if overlay.settings_open {
            sfx.play(SfxKind::UiClick);
            overlay.close_settings();
            return;
        }
        if overlay.save_load_open {
            sfx.play(SfxKind::UiClick);
            overlay.close_save_load();
            return;
        }
        if *phase == PlayPhase::Running && overlay.pause_open {
            overlay.close_pause(&mut clock_speed, &mut sfx);
            return;
        }
        if *phase == PlayPhase::Running {
            // Close foreign inspector selection (web selectedForeignIso -> null).
            if let Some(selected) = focus.selected.clone() {
                if selected != player_iso() {
                    sfx.play(SfxKind::UiClick);
                    focus.selected = Some(player_iso().to_string());
                    focus.hovered_province = None;
                    return;
                }
            }
            if overlay.drawer_open {
                sfx.play(SfxKind::UiClick);
                overlay.drawer_open = false;
                return;
            }
            if events.pending.is_none() && mandate.outcome.is_none() {
                overlay.open_pause(&mut clock_speed, &mut focus, &mut sfx);
            }
        }
        return;
    }

    let blocked = *phase != PlayPhase::Running
        || overlay.pause_open
        || overlay.settings_open
        || overlay.save_load_open
        || events.pending.is_some()
        || mandate.outcome.is_some();
    if blocked {
        return;
    }

    if keys.just_pressed(KeyCode::Space) {
        overlay.toggle_pause(&mut clock_speed, &mut sfx);
        return;
    }
    let digit_keys = [
        (1u8, KeyCode::Digit1, KeyCode::Numpad1),
        (2, KeyCode::Digit2, KeyCode::Numpad2),
        (3, KeyCode::Digit3, KeyCode::Numpad3),
        (4, KeyCode::Digit4, KeyCode::Numpad4),
        (5, KeyCode::Digit5, KeyCode::Numpad5),
        (6, KeyCode::Digit6, KeyCode::Numpad6),
        (7, KeyCode::Digit7, KeyCode::Numpad7),
        (8, KeyCode::Digit8, KeyCode::Numpad8),
        (9, KeyCode::Digit9, KeyCode::Numpad9),
    ];
    if alt {
        // Native extension: Alt+1..9 selects a rail tab and opens the drawer.
        for (digit, key, num) in digit_keys {
            if keys.just_pressed(key) || keys.just_pressed(num) {
                if let Some(candidate) =
                    tab_index_for_alt_digit(digit).and_then(|index| UiTab::ALL.get(index).copied())
                {
                    sfx.play(SfxKind::UiClick);
                    *tab = candidate;
                    overlay.drawer_open = true;
                }
                return;
            }
        }
        return;
    }
    if !shift {
        for (digit, key, num) in digit_keys.into_iter().take(4) {
            if keys.just_pressed(key) || keys.just_pressed(num) {
                if let Some(speed) = speed_for_digit(digit) {
                    overlay.select_speed(&mut clock_speed, speed, &mut sfx);
                }
                return;
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShellState<'w> {
    phase: ResMut<'w, PlayPhase>,
    view: ResMut<'w, MapView>,
    focus: ResMut<'w, NationFocus>,
    gov_ui: ResMut<'w, GovernmentUiState>,
    provinces: Option<Res<'w, crate::map::ProvinceLabels>>,
    province_index: Option<Res<'w, crate::map::ProvinceIndex>>,
    start_menu: ResMut<'w, StartMenuState>,
    world_ui: ResMut<'w, WorldUiState>,
    politics_ui: ResMut<'w, PoliticsUiState>,
    economy_ui: ResMut<'w, EconomyUiState>,
    overlay: ResMut<'w, UiOverlayState>,
    settings: ResMut<'w, GameSettings>,
    sfx: ResMut<'w, SfxRequests>,
    fps: Res<'w, FpsMeter>,
}

type WorldResources<'w> = (
    ResMut<'w, GlobalMarket>,
    ResMut<'w, ClimateState>,
    ResMut<'w, ActiveWars>,
    ResMut<'w, IntelState>,
    ResMut<'w, DiplomacyState>,
    ResMut<'w, CampaignState>,
    ResMut<'w, EventState>,
    ResMut<'w, MandateState>,
);

#[allow(clippy::too_many_arguments)]
fn draw_nation_panel(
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
    let focus = &mut shell.focus;
    let overlay: &mut UiOverlayState = &mut shell.overlay;
    let settings: &mut GameSettings = &mut shell.settings;
    let sfx: &mut SfxRequests = &mut shell.sfx;
    let modal_open =
        overlay.any_modal_open() || world.6.pending.is_some() || world.7.outcome.is_some();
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
    let (year, month, day) = clock.date_parts();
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
            &mut shell.world_ui,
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
                hud_chip(ui, "DATA", format!("{year:04}-{month:02}-{day:02}"), None);
                if let Some(economy) = &player {
                    hud_chip(ui, "NAZIONE", economy.name.clone(), None);
                    hud_chip(ui, "PIL", format!("{:.0}", economy.gdp_b), None);
                    // Soglie gia' usate altrove: cassa < 0 = scoperto (mandate.rs/fiscali),
                    // energia < 1.0 carente e < 0.97 critica (events.rs),
                    // spread > 140 warning e >= 165 danger (events.rs).
                    let treasury_color =
                        (economy.treasury_b < 0.0).then_some(crate::theme::ACCENT_CRIMSON);
                    let energy_color = if economy.energy_reserve_ratio < 0.97 {
                        Some(crate::theme::ACCENT_CRIMSON)
                    } else if economy.energy_reserve_ratio < 1.0 {
                        Some(crate::theme::ACCENT_AMBER)
                    } else {
                        None
                    };
                    let spread_color = if economy.spread_bps >= 165.0 {
                        Some(crate::theme::ACCENT_CRIMSON)
                    } else if economy.spread_bps > 140.0 {
                        Some(crate::theme::ACCENT_AMBER)
                    } else {
                        None
                    };
                    hud_chip(
                        ui,
                        "CASSA",
                        format!("{:.1}", economy.treasury_b),
                        treasury_color,
                    );
                    hud_chip(
                        ui,
                        "ENERGIA",
                        format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                        energy_color,
                    );
                    hud_chip(
                        ui,
                        "SPREAD",
                        format!("{:.0}", economy.spread_bps),
                        spread_color,
                    );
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
                    let muted = settings.audio.muted;
                    let (mute_label, mute_icon) = if muted {
                        ("Muto", Icon::Mute)
                    } else {
                        ("Audio", Icon::Volume)
                    };
                    if crate::theme::button_with_icon(
                        ui,
                        mute_label,
                        mute_icon,
                        crate::theme::ButtonVariant::Ghost,
                        crate::theme::ButtonSize::Small,
                    )
                    .on_hover_text(if muted {
                        "Riattiva audio"
                    } else {
                        "Silenzia audio"
                    })
                    .clicked()
                    {
                        settings.audio.muted = !muted;
                        if !settings.audio.muted {
                            sfx.play_delayed(SfxKind::UiClick, 0.02);
                        }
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
                    draw_speed_controls(ui, &mut time_speed, overlay, sfx);
                });
            });
            ui.painter().hline(
                hud_rect.x_range(),
                hud_rect.bottom() - 0.5,
                egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(196, 174, 118, 66),
                ),
            );
        });
    // Dock a 96px (era 72): seconda riga per la legenda del MapMode attivo.
    // I rect di picking si aggiornano da soli via `ui_rect` sotto.
    let dock = egui::Panel::bottom("dock")
        .min_size(96.0)
        .max_size(96.0)
        .show(&mut root, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(**view == MapView::Map, "Mappa")
                        .clicked()
                    {
                        **view = MapView::Map;
                    }
                    if ui
                        .selectable_label(**view == MapView::Globe, "Globo")
                        .clicked()
                    {
                        **view = MapView::Globe;
                    }
                    ui.separator();
                    for candidate in MapMode::ALL {
                        if ui
                            .selectable_label(*map_mode == candidate, candidate.label())
                            .clicked()
                        {
                            *map_mode = candidate;
                        }
                    }
                    if let Some(nation) = hovered {
                        ui.separator();
                        ui.label(&nation.name);
                    }
                });
                ui.label(
                    egui::RichText::new(map_mode.legend()).color(crate::theme::TEXT_SECONDARY),
                );
            });
        });
    let gov_warning = player_nation(&economies).is_some_and(|economy| {
        let mods = cabinet::compute_modifiers(&economy);
        mods.active_scandals > 0 || mods.filled_ministries < mods.total_ministries
    });
    let rail = egui::Panel::left("nav-rail")
        .min_size(72.0)
        .max_size(72.0)
        .show(&mut root, |ui| {
            draw_tab_rail(ui, &mut tab, gov_warning, overlay, sfx);
        });
    let drawer_open = overlay.drawer_open;
    let panel = if drawer_open {
        Some(
            egui::Panel::left("command")
                .min_size(500.0)
                .max_size(500.0)
                .show(&mut root, |ui| {
                    let active = *tab;
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(active.title())
                                .size(16.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::icon_button(
                                ui,
                                Icon::Close,
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                                Some("Nascondi pannello per esplorare la mappa"),
                            )
                            .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.drawer_open = false;
                            }
                        });
                    });
                    ui.separator();
                    // Footer fisso (avanza/salva/notice): lo ScrollArea si tiene il resto.
                    let footer_reserve = 120.0;
                    egui::ScrollArea::vertical()
                        .max_height((ui.available_height() - footer_reserve).max(80.0))
                        .show(ui, |ui| match active {
                            UiTab::State => draw_tab_state(
                                ui,
                                focus,
                                selected,
                                &selected_economy,
                                hovered,
                                &mut world,
                                &mut tab,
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
                                &mut shell.world_ui,
                            ),
                            UiTab::War => draw_tab_war(
                                ui,
                                focus,
                                &clock,
                                &mut world,
                                &mut economies,
                                &mut notice,
                                &mut news,
                            ),
                            UiTab::Intelligence => draw_tab_intelligence(
                                ui,
                                selected,
                                &clock,
                                &mut world,
                                &mut economies,
                                &mut notice,
                            ),
                            UiTab::News => draw_tab_news(ui, &news),
                        });
                    ui.separator();
                    draw_drawer_footer(
                        ui,
                        &mut clock,
                        &mut world,
                        &mut economies,
                        &mut notice,
                        &mut news,
                        overlay,
                        sfx,
                    );
                }),
        )
    } else {
        None
    };
    // Inspector destro (356px, come la web): solo per nazioni estere selezionate.
    let inspector = selected
        .filter(|nation| nation.iso_num != player_iso())
        .map(|nation| {
            egui::Panel::right("inspector")
                .min_size(356.0)
                .max_size(356.0)
                .show(&mut root, |ui| {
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
                    );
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
        || world.6.pending.is_some()
        || world.7.outcome.is_some();
    draw_hover_tooltip(
        ctx,
        hovered,
        hovered_economy.as_ref(),
        hovered_province.as_deref(),
        &world.3,
        &block,
    );
    draw_crisis_modal(ctx, &mut clock, &mut world, &mut economies, &mut news);
    draw_outcome_modal(ctx, &mut world, &mut economies);
    // Ticker in fondo: mostrato per ultimo, in egui resta sopra il dock
    // (il dock a 96px resta agganciato al bordo inferiore).
    // Rect registrato in ShellPointerBlock: i click non passano al globo.
    let ticker = egui::Panel::bottom("news-ticker")
        .min_size(36.0)
        .max_size(36.0)
        .show(&mut root, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("LIVE")
                        .strong()
                        .color(crate::theme::ACCENT_CRIMSON),
                );
                match news.items.last() {
                    Some((day, text)) => {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!("Giorno {day} — {text}"))
                                    .color(crate::theme::TEXT_SECONDARY),
                            )
                            .truncate(),
                        );
                    }
                    None => {
                        ui.label(
                            egui::RichText::new("Nessuna notizia").color(crate::theme::TEXT_MUTED),
                        );
                    }
                }
            });
        });
    block.ticker = Some(ui_rect(ticker.response.rect));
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
    if **view == MapView::Map && **phase == PlayPhase::Running && !modal_open {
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
    // FPS badge drawn before the modals so modal backdrops dim it.
    draw_fps_badge(ctx, settings, &shell.fps, false, foreign_inspector_open);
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
            &mut app_exit,
        );
    }
    Ok(())
}

/// Label mondo sul globo: painter puro (niente Area/widget), proiettate dal
/// centroide di ogni nazione candidata. Candidati: top 40 per PIL + giocatore
/// più selezionata/hoverata, deduplicati per iso. Culling emisfero
/// dot(normalize(punto), normalize(cam_pos)) > 0.12 e margine viewport 40px;
/// scartate anche le label sopra i rect della shell. Coordinate:
/// `Camera::world_to_viewport` (Bevy 0.20, verificato via docs.rs/Context7)
/// usa il rettangolo viewport con origine top-left (docs `Viewport`) e
/// l'esempio ufficiale mappa x->left, y->top degli UI node: stesso sistema
/// top-left/y-giù di egui, quindi conversione diretta a `egui::pos2`.
/// Font scalato allo zoom (globo: in draw_globe_labels; piatta: sotto).
/// Shared label candidates (globe + flat map): same set as before (top 40 by
/// GDP + player + selected/hovered, deduplicated by iso) but returned in
/// declutter priority order: player, selected, hovered first, then the top
/// 40 by gdp_b desc. Greedy declutter walks this order, so priority labels
/// always win their box over higher-GDP ones behind them.
fn label_candidates(
    economies: &Query<(&Nation, &mut NationEconomy)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
    let mut ranked: Vec<(String, f64)> = economies
        .iter()
        .map(|(nation, economy)| (nation.iso_num.clone(), economy.gdp_b))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut wanted: Vec<String> = Vec::new();
    let push = |iso: &str, wanted: &mut Vec<String>| {
        if !wanted.iter().any(|w| w == iso) {
            wanted.push(iso.to_string());
        }
    };
    push(player, &mut wanted);
    if let Some(iso) = selected {
        push(iso, &mut wanted);
    }
    if let Some(iso) = hovered {
        push(iso, &mut wanted);
    }
    for (iso, _) in ranked.iter().take(40) {
        push(iso, &mut wanted);
    }
    wanted
}

type LabelsByIso = std::collections::BTreeMap<String, (String, (f32, f32))>;

fn labels_by_iso(centroids: &Query<(&Nation, &NationCentroid)>) -> LabelsByIso {
    centroids
        .iter()
        .map(|(nation, centroid)| {
            (
                nation.iso_num.clone(),
                (nation.name.clone(), centroid.lat_lon),
            )
        })
        .collect()
}

/// Shared viewport/shell gating: 40px margin inside the viewport rect and
/// not over any shell rect (hud/dock/panel/rail/inspector/ticker).
fn label_pos_visible(rect: &egui::Rect, block: &ShellPointerBlock, pos: egui::Pos2) -> bool {
    if pos.x < rect.min.x + 40.0
        || pos.y < rect.min.y + 40.0
        || pos.x > rect.max.x - 40.0
        || pos.y > rect.max.y - 40.0
    {
        return false;
    }
    let point = Vec2::new(pos.x, pos.y);
    ![
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ]
    .into_iter()
    .flatten()
    .any(|shell_rect| shell_rect.contains(point))
}

/// Estimated label box for decluttering: centred on the projected point,
/// width ~0.62 * font_size * chars (average glyph advance estimate, no text
/// layout pass), height = font_size.
fn label_box(pos: egui::Pos2, name: &str, font_size: f32) -> egui::Rect {
    let width = 0.62 * font_size * name.chars().count() as f32;
    egui::Rect::from_center_size(pos, egui::vec2(width, font_size))
}

/// Greedy declutter: accept the label only if its estimated box, inflated
/// by a 2px padding, intersects none of the already-accepted boxes.
fn label_box_accepted(
    accepted: &mut Vec<egui::Rect>,
    pos: egui::Pos2,
    name: &str,
    font_size: f32,
) -> bool {
    let candidate = label_box(pos, name, font_size).expand(2.0);
    if accepted.iter().any(|b| candidate.intersects(*b)) {
        return false;
    }
    accepted.push(label_box(pos, name, font_size));
    true
}

/// Flat-map font from the ortho height, reusing only the camera/transform
/// already read for projection (no new system parameter): px-per-world-unit
/// is measured as the viewport delta of a 1-unit vertical segment, so
/// ortho_height ~= viewport_rect height / px_per_unit (FixedVertical mode:
/// viewport_height is exactly the world height on screen).
/// size = clamp(2640 / ortho_height, 8, 15): 2640 = 11px at the default
/// MAP_HEIGHT 240 (camera.rs), so the default framing keeps font 11; cap 15
/// is reached below height 176 (regional zoom), floor 8 above 330 (max 340).
/// Any failed/degenerate projection falls back to the old fixed 11.
/// (font_size, ortho_height): ortho_height is the visible world height,
/// used as the zoom gate for regional labels (web HOI4 shows region names
/// only when zoomed in).
fn map_label_metrics(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    rect: &egui::Rect,
) -> (f32, f32) {
    let (Ok(p0), Ok(p1)) = (
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 0.0, 0.01)),
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 1.0, 0.01)),
    ) else {
        return (11.0, f32::MAX);
    };
    let px_per_unit = (p1 - p0).length();
    if px_per_unit <= 0.0 || rect.height() <= 0.0 {
        return (11.0, f32::MAX);
    }
    let ortho_height = rect.height() / px_per_unit;
    ((2640.0 / ortho_height).clamp(8.0, 15.0), ortho_height)
}

/// Shared label paint: 1px shadow offset, then TEXT_PRIMARY, font scaled
/// to the current zoom by the caller (see globe/flat formulas).
fn paint_nation_label(painter: &egui::Painter, name: &str, pos: egui::Pos2, font_size: f32) {
    let font = egui::FontId::proportional(font_size);
    let shadow = egui::Color32::from_black_alpha(140); // ~0.55 alpha
    painter.text(
        pos + egui::vec2(1.0, 1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        shadow,
    );
    painter.text(
        pos,
        egui::Align2::CENTER_CENTER,
        name,
        font,
        crate::theme::TEXT_PRIMARY,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_globe_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
) {
    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let cam_pos = cam_transform.translation();
    if cam_pos.length_squared() == 0.0 {
        return;
    }
    let cam_dir = cam_pos.normalize();
    // Globe font: size = clamp(66 / dist, 8, 15), dist = camera->origin.
    // 66 anchors the old fixed 11px at dist 6.0 (world framing/start in
    // camera.rs); cap 15 from dist <= 4.4 (focus/regional framing ~3.65),
    // floor 8 would need dist > 8.25 (past the 7.0 max, kept as a guard).
    let font_size = (66.0 / cam_pos.length()).clamp(8.0, 15.0);

    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("globe-labels"),
    ));
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in &wanted {
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let world = lat_lon_to_vec3(*lat, *lon, GLOBE_RADIUS + 0.02);
        if world.normalize_or_zero().dot(cam_dir) <= 0.12 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        if !label_pos_visible(&rect, block, pos) {
            continue;
        }
        if !label_box_accepted(&mut accepted, pos, name, font_size) {
            continue;
        }
        paint_nation_label(&painter, name, pos, font_size);
    }
}

/// Flat-map labels: same candidates/gating/style as the globe, no hemisphere
/// culling. World point through the Miller projection of map.rs
/// (`flat_project`: x=lon, y=miller(lat)), nations at z=0, borders at
/// z=0.005 (sea -0.02, graticule -0.01), so z=0.01 sits just above the
/// countries. Centroids come from the existing `NationCentroid` components
/// (globe entities carry them; map entities do not, and visibility does not
/// remove components). Same top-left `world_to_viewport` -> egui conversion
/// as globe. When zoomed in (ortho height < 120 world units), admin-1
/// region labels from `ProvinceLabels` are drawn too (web HOI4 parity).
#[allow(clippy::too_many_arguments)]
fn draw_map_labels(
    ctx: &egui::Context,
    centroids: &Query<(&Nation, &NationCentroid)>,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
    block: &ShellPointerBlock,
    provinces: Option<&crate::map::ProvinceLabels>,
) {
    const MAP_LABEL_Z: f32 = 0.01;

    let Some((camera, cam_transform)) = cameras.iter().next() else {
        return;
    };
    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("map-labels"),
    ));
    let (font_size, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in &wanted {
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let projected = crate::map::flat_project(*lon as f64, *lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        if !label_pos_visible(&rect, block, pos) {
            continue;
        }
        if !label_box_accepted(&mut accepted, pos, name, font_size) {
            continue;
        }
        paint_nation_label(&painter, name, pos, font_size);
    }

    // Regional labels (admin-1), gated to regional zoom like the web map.
    if ortho_height < 120.0 {
        let Some(provinces) = provinces else { return };
        let region_font = (font_size * 0.8).max(7.0);
        for (name, lat, lon, _area) in &provinces.anchors {
            let projected = crate::map::flat_project(*lon as f64, *lat as f64);
            let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
            let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
                continue;
            };
            let pos = egui::pos2(viewport.x, viewport.y);
            if !label_pos_visible(&rect, block, pos) {
                continue;
            }
            if !label_box_accepted(&mut accepted, pos, name, region_font) {
                continue;
            }
            paint_nation_label(&painter, name, pos, region_font);
        }
    }
}

/// Admin-1 hover outline on the flat map (web `WorldMapHOI4.tsx:2303-2327`):
/// dark outer stroke + brass stroke at zoom >= 2.2, visibility ramping in
/// from 0.65; concave fill is omitted (egui has no concave polygon fill).
fn draw_province_highlight(
    ctx: &egui::Context,
    camera: &Camera,
    cam_transform: &GlobalTransform,
    hovered_province: Option<&str>,
    index: Option<&crate::map::ProvinceIndex>,
) {
    let (Some(name), Some(index)) = (hovered_province, index) else {
        return;
    };
    let rect = ctx.viewport_rect();
    let (_, ortho_height) = map_label_metrics(camera, cam_transform, &rect);
    if !crate::picking::province_highlight_allowed(ortho_height, true, true, false) {
        return;
    }
    let Some(province) = index
        .provinces
        .iter()
        .find(|province| province.name == name)
    else {
        return;
    };
    let (y_min, y_max) = crate::map::flat_y_range();
    let zoom = (y_max - y_min) / ortho_height.max(1.0);
    let vis = (0.65 + ((zoom - 2.2) / 0.8) * 0.35).clamp(0.25, 1.0);
    let dark = egui::Color32::from_rgba_unmultiplied(20, 24, 30, (216.0 * vis) as u8);
    let gold = egui::Color32::from_rgba_unmultiplied(232, 206, 146, (242.0 * vis) as u8);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("province-highlight"),
    ));
    for ring in &province.rings {
        let mut points = Vec::with_capacity(ring.len());
        for &(lon, lat) in ring {
            let projected = crate::map::flat_project(lon, lat);
            let Ok(viewport) =
                camera.world_to_viewport(cam_transform, Vec3::new(projected.x, projected.y, 0.006))
            else {
                continue;
            };
            points.push(egui::pos2(viewport.x, viewport.y));
        }
        if points.len() >= 3 {
            painter.add(egui::Shape::closed_line(
                points.clone(),
                egui::Stroke::new(2.4, dark),
            ));
            painter.add(egui::Shape::closed_line(
                points,
                egui::Stroke::new(1.35, gold),
            ));
        }
    }
}

/// Tooltip cursore sulla nazione hoverata. Niente input: Area su layer
/// Tooltip, non interagibile e senza sense. Le metriche sono le stesse gia'
/// mostrate per le nazioni in HUD/tab Economia/tab Energia/inspector Diplomacy.
fn draw_hover_tooltip(
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    hovered_province: Option<&str>,
    intel: &IntelState,
    block: &ShellPointerBlock,
) {
    let Some(nation) = nation else {
        return;
    };
    // Web clears the tooltip under any modal (pending/outcome included via
    // `ShellPointerBlock::modal_open`).
    if block.modal_open {
        return;
    }
    let Some(pointer) = ctx.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let screen = ctx.viewport_rect();
    if !screen.contains(pointer) {
        return;
    }
    // Stessi rect shell usati da picking (`ShellPointerBlock`, aggiornati
    // sopra in questo stesso frame): niente tooltip sui pannelli.
    let point = Vec2::new(pointer.x, pointer.y);
    let shell_rects = [
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ];
    if shell_rects
        .into_iter()
        .flatten()
        .any(|rect| rect.contains(point))
    {
        return;
    }
    const W: f32 = 220.0;
    const H: f32 = 180.0;
    const OFFSET: f32 = 14.0;
    let mut x = pointer.x + OFFSET;
    if x + W > screen.max.x {
        x = pointer.x - OFFSET - W;
    }
    let mut y = pointer.y + OFFSET;
    if y + H > screen.max.y {
        y = pointer.y - OFFSET - H;
    }
    let pos = egui::pos2(
        x.clamp(screen.min.x, (screen.max.x - W).max(screen.min.x)),
        y.clamp(screen.min.y, (screen.max.y - H).max(screen.min.y)),
    );
    // Estimated final box (same flip/clamp as the render below; may differ by
    // a few px from the real Area): hide the tooltip if it would cover a shell
    // panel even when the pointer itself is off it.
    let tooltip_box = egui::Rect::from_min_size(pos, egui::vec2(W, H));
    if shell_rects.into_iter().flatten().any(|rect| {
        let shell = egui::Rect::from_min_max(
            egui::pos2(rect.min.x, rect.min.y),
            egui::pos2(rect.max.x, rect.max.y),
        );
        tooltip_box.min.x < shell.max.x
            && tooltip_box.max.x > shell.min.x
            && tooltip_box.min.y < shell.max.y
            && tooltip_box.max.y > shell.min.y
    }) {
        return;
    }
    egui::Area::new(egui::Id::new("hover-tooltip"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(pos)
        .default_width(W)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(200.0);
                    ui.label(
                        egui::RichText::new(format!("{} ({})", nation.name, nation.iso_num))
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    if let Some(province) = hovered_province {
                        ui.label(
                            egui::RichText::new(format!("Provincia: {province}"))
                                .size(11.0)
                                .color(egui::Color32::from_rgb(224, 220, 208)),
                        );
                    }
                    let secondary = crate::theme::TEXT_SECONDARY;
                    match economy {
                        Some(economy) => {
                            ui.label(
                                egui::RichText::new(format!("PIL {:.2} mld $", economy.gdp_b))
                                    .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Energia {:.0}%",
                                    economy.energy_reserve_ratio * 100.0
                                ))
                                .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Debito/PIL {:.2}%",
                                    economy.debt_to_gdp_pct
                                ))
                                .color(secondary),
                            );
                            ui.label(
                                egui::RichText::new(format!("Spread {:.2} pb", economy.spread_bps))
                                    .color(secondary),
                            );
                            if let Some(bloc) = economy.bloc {
                                ui.label(
                                    egui::RichText::new(format!("Blocco {}", bloc.label()))
                                        .color(secondary),
                                );
                            }
                        }
                        None => {
                            ui.label(
                                egui::RichText::new("Economia non ancora portata").color(secondary),
                            );
                        }
                    }
                    if nation.iso_num != player_iso() {
                        ui.label(
                            egui::RichText::new(format!(
                                "Relazioni {:.0}",
                                intel.relation(player_iso(), &nation.iso_num)
                            ))
                            .color(secondary),
                        );
                    }
                });
        });
}

/// Inspector destro per la nazione estera selezionata (356px, come la web).
/// Contenuto spostato, non duplicato, dai tab Stato/Mondo/Intelligence.
#[allow(clippy::too_many_arguments)]
fn draw_inspector(
    ui: &mut egui::Ui,
    nation: &Nation,
    selected_economy: &Option<NationEconomy>,
    tab: &mut InspectorTab,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    ui.label(
        egui::RichText::new(format!("{} ({})", nation.name, nation.iso_num))
            .size(16.0)
            .strong()
            .color(crate::theme::TEXT_PRIMARY),
    );
    ui.horizontal(|ui| {
        for candidate in InspectorTab::ALL {
            // Stesso stile dei bottoni rail (`draw_tab_rail`): fill/bordo/testo
            // da token theme, attivo vs inattivo.
            let active = *tab == candidate;
            let fill = if active {
                crate::theme::SELECTED_BG
            } else {
                crate::theme::BUTTON_BG
            };
            let stroke = egui::Stroke::new(
                1.0,
                if active {
                    crate::theme::BORDER_STRONG
                } else {
                    crate::theme::BORDER_SUBTLE
                },
            );
            let text = egui::RichText::new(candidate.title())
                .size(10.0)
                .color(if active {
                    crate::theme::SELECTED_TEXT
                } else {
                    crate::theme::TEXT_SECONDARY
                });
            if ui
                .add(egui::Button::new(text).fill(fill).stroke(stroke))
                .clicked()
            {
                *tab = candidate;
            }
        }
    });
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| match *tab {
        InspectorTab::Overview => match selected_economy {
            Some(economy) => {
                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
                ui.label(format!(
                    "Energia {:.2}%",
                    economy.energy_reserve_ratio * 100.0
                ));
                ui.label(format!(
                    "Ricerca {:.1} / {:.1} / {:.1}",
                    economy.research[0], economy.research[1], economy.research[2]
                ));
                if world.4.eu_federated && economy.has_alliance("UE") {
                    ui.label(
                        egui::RichText::new("★ FEDERAZIONE EUROPEA")
                            .size(10.5)
                            .strong()
                            .color(crate::theme::ACCENT_BRASS),
                    );
                }
                ui.add_space(6.0);
                draw_services_kpi(ui, economy);
                ui.add_space(6.0);
                draw_butterfly(ui, economy);
                ui.add_space(6.0);
                draw_history_sparklines(ui, economy);
            }
            None => {
                ui.label("Economia non ancora portata");
            }
        },
        InspectorTab::Diplomacy => {
            draw_inspector_diplomacy(
                ui,
                nation,
                selected_economy,
                clock,
                world,
                economies,
                notice,
                news,
            );
        }
        InspectorTab::Intel => {
            draw_inspector_intel(ui, nation, clock, world, economies, notice);
        }
    });
}

#[allow(clippy::too_many_arguments)]
/// Same short sentence in every panel when opposition actions are blocked
/// (issue #17 adapted to native). Government panels show nothing.
const OPPOSITION_NOTICE_TEXT: &str = "Solo il Governo può usare questi comandi.";

fn opposition_notice(ui: &mut egui::Ui, government: bool) {
    if !government {
        ui.label(egui::RichText::new(OPPOSITION_NOTICE_TEXT).color(crate::theme::TEXT_MUTED));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_inspector_diplomacy(
    ui: &mut egui::Ui,
    nation: &Nation,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    let player_econ = player_nation(economies);
    if let Some(economy) = selected_economy {
        if let Some(bloc) = economy.bloc {
            ui.label(format!("Blocco {}", bloc.label()));
        }
    }
    ui.label(format!(
        "Relazioni {:.0}",
        world.3.relation(player_iso(), &nation.iso_num)
    ));
    if let Some(economy) = selected_economy {
        let labels = economy.sanction_labels();
        if !labels.is_empty() {
            ui.label(format!("Sanzionata: {}", labels.join(", ")));
        }
        if let Some(head) = cabinet::head_of_government(&economy.politicians) {
            ui.label(format!("Capo del Governo: {}", head.full_name()));
        }
        let map = cabinet::cabinet_map(&economy.politicians);
        let mut counterparts = Vec::new();
        for (label, ministry) in [
            ("Esteri", Ministry::Foreign),
            ("Economia", Ministry::Economy),
            ("Difesa", Ministry::Defense),
        ] {
            let index = cabinet::MINISTRY_ORDER
                .iter()
                .position(|candidate| *candidate == ministry)
                .unwrap_or(0);
            if let Some(person) = map[index] {
                counterparts.push(format!("{label}: {}", person.full_name()));
            }
        }
        if !counterparts.is_empty() {
            ui.label(
                egui::RichText::new(format!("Controparti: {}", counterparts.join(" · ")))
                    .size(10.5)
                    .color(crate::theme::TEXT_SECONDARY),
            );
        }
    }
    if let Some(player_econ) = player_econ.as_ref() {
        ui.add_space(4.0);
        draw_eu_federation_card(ui, &world.4, player_econ);
    }
    let incoming: Vec<_> = world
        .4
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso() && proposal.from_iso == nation.iso_num)
        .cloned()
        .collect();
    if !incoming.is_empty() {
        ui.separator();
        for proposal in incoming {
            ui.label(&proposal.title);
            ui.horizontal(|ui| {
                if ui
                    .button(format!("Accetta {}", proposal.from_iso))
                    .clicked()
                {
                    answer_proposal(
                        &mut world.4,
                        &mut world.3,
                        &world.2,
                        &world.5,
                        clock,
                        economies,
                        &proposal.id,
                        true,
                        news,
                    );
                }
                if ui
                    .button(format!("Rifiuta {}", proposal.from_iso))
                    .clicked()
                {
                    answer_proposal(
                        &mut world.4,
                        &mut world.3,
                        &world.2,
                        &world.5,
                        clock,
                        economies,
                        &proposal.id,
                        false,
                        news,
                    );
                }
            });
        }
    }
    let government = world.5.player_government;
    let target = nation.iso_num.clone();
    let player_iso = player_iso();
    let player_cp = player_econ
        .as_ref()
        .map(|economy| economy.political_capital)
        .unwrap_or(0.0);
    let at_war = world.2.at_war(player_iso, &target);
    let player_war = world.2.fronts.iter().find(|war| {
        (war.attacker == player_iso && war.defender == target)
            || (war.defender == player_iso && war.attacker == target)
    });
    let war_capitulated = player_war.is_some_and(|war| war.is_capitulated());
    if let Some(war) = player_war {
        let progress = war::player_front_progress(war, player_iso);
        ui.label(format!(
            "Guerra: {} · progresso {:+.0}% · intensità {:.0}%",
            war::front_label(progress),
            progress,
            war.intensity
        ));
    }
    opposition_notice(ui, government);
    if !at_war {
        ui.separator();
        ui.label(
            egui::RichText::new("Missioni Bilaterali tra Ministri")
                .size(10.5)
                .strong()
                .color(crate::theme::ACCENT_BRASS),
        );
        let mut mission_clicked: Option<MissionMinistry> = None;
        egui::Grid::new("ministerial_missions")
            .num_columns(2)
            .spacing([5.0, 4.0])
            .show(ui, |ui| {
                for (index, mission) in MissionMinistry::ALL.into_iter().enumerate() {
                    let (label, tooltip) = match mission {
                        MissionMinistry::Foreign => (
                            "Vertice Esteri",
                            "Invia il tuo Ministro degli Esteri a incontrare il collega",
                        ),
                        MissionMinistry::Economy => (
                            "Vertice Economia",
                            "Invia il Ministro dell'Economia per intese industriali e commerciali",
                        ),
                        MissionMinistry::Energy => (
                            "Vertice Energia",
                            "Invia il Ministro dell'Energia per corridoi gas/elettricità",
                        ),
                        MissionMinistry::Defense => (
                            "Vertice Difesa",
                            "Invia il Ministro della Difesa per cooperazione militare",
                        ),
                    };
                    let response = ui.add_enabled(government, egui::Button::new(label));
                    let response = if government {
                        response.on_hover_text(tooltip)
                    } else {
                        response
                            .on_disabled_hover_text(
                                "Azione riservata al Governo in carica (sei all’Opposizione)",
                            )
                            .on_hover_text(tooltip)
                    };
                    if response.clicked() {
                        mission_clicked = Some(mission);
                    }
                    if index % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        if let Some(mission) = mission_clicked {
            let wars = world.2.clone();
            let campaign = world.5.clone();
            notice.message = run_mission(
                &mut world.3,
                &wars,
                &campaign,
                clock.day,
                economies,
                &target,
                mission,
                news,
            );
        }
    }
    ui.separator();
    // Sanction instruments (web ForeignNationCard:780-798).
    let is_sanctioned = world.3.sanctions_against(player_iso, &target);
    let active_instruments = world.3.instruments_from(player_iso, &target);
    if is_sanctioned {
        let labels = active_instruments
            .iter()
            .map(|instrument| instrument.label())
            .collect::<Vec<_>>()
            .join(", ");
        ui.label(
            egui::RichText::new(format!("Sanzioni attive: {labels}"))
                .size(11.0)
                .color(crate::theme::ACCENT_CRIMSON),
        );
    }
    let open_instruments: Vec<crate::intel::SanctionInstrument> =
        crate::intel::SanctionInstrument::ALL
            .into_iter()
            .filter(|instrument| !active_instruments.contains(instrument))
            .collect();
    ui.horizontal_wrapped(|ui| {
        for instrument in open_instruments {
            let label = format!("Sanz. {}", instrument.label());
            if ui
                .add_enabled(government, egui::Button::new(label))
                .on_hover_text(format!(
                    "Impone sanzioni {} contro {} ({} CP)",
                    instrument.plural_label(),
                    nation.name,
                    if is_sanctioned { 4 } else { 8 }
                ))
                .clicked()
            {
                let selected = [instrument];
                notice.message = run_foreign_action(
                    &mut world.3,
                    &mut world.2,
                    &mut world.4,
                    &world.5,
                    economies,
                    &target,
                    crate::foreign::ForeignAction::Sanction,
                    clock.day,
                    news,
                    Some(&selected),
                );
            }
        }
        if is_sanctioned
            && ui
                .add_enabled(government, egui::Button::new("Revoca Sanzioni"))
                .clicked()
        {
            notice.message = run_foreign_action(
                &mut world.3,
                &mut world.2,
                &mut world.4,
                &world.5,
                economies,
                &target,
                crate::foreign::ForeignAction::LiftSanction,
                clock.day,
                news,
                None,
            );
        }
    });
    let both_eu = player_econ
        .as_ref()
        .is_some_and(|economy| economy.has_alliance("UE"))
        && selected_economy
            .as_ref()
            .is_some_and(|economy| economy.has_alliance("UE"));
    if both_eu && !world.4.eu_federated {
        let response = ui.add_enabled(
            government,
            egui::Button::new("Vertice Federazione Europea")
                .min_size(egui::vec2(ui.available_width(), 24.0)),
        );
        let response = response
            .on_hover_text("Costo 14 CP · relazioni minime +55 · entrambe le nazioni in UE");
        if response.clicked() {
            notice.message = run_foreign_action(
                &mut world.3,
                &mut world.2,
                &mut world.4,
                &world.5,
                economies,
                &target,
                crate::foreign::ForeignAction::PushEuFederation,
                clock.day,
                news,
                None,
            );
        }
    }
    ui.separator();
    for action in crate::foreign::ForeignAction::ALL
        .into_iter()
        .filter(|action| {
            !matches!(
                action,
                crate::foreign::ForeignAction::Sanction
                    | crate::foreign::ForeignAction::LiftSanction
                    | crate::foreign::ForeignAction::PushEuFederation
            )
        })
    {
        let clicked = match action {
            crate::foreign::ForeignAction::DeclareWar if at_war => false,
            crate::foreign::ForeignAction::ProposePeace if !at_war => false,
            crate::foreign::ForeignAction::DeclareWar => {
                let mut label = format!("Dichiara Guerra · {:.0} CP", war::WAR_DECLARE_COST);
                if player_cp < war::WAR_DECLARE_COST {
                    label.push_str(&format!(" (ne hai {:.0})", player_cp));
                }
                let enabled = government && player_cp >= war::WAR_DECLARE_COST;
                ui.add_enabled(enabled, egui::Button::new(label)).clicked()
            }
            crate::foreign::ForeignAction::ProposePeace => {
                let label = if war_capitulated {
                    "Trattato dalla sezione Guerra".to_string()
                } else {
                    format!("Chiedi cessate il fuoco · {:.0} CP", war::PEACE_COST)
                };
                let enabled = government && !war_capitulated;
                ui.add_enabled(enabled, egui::Button::new(label)).clicked()
            }
            other => ui
                .add_enabled(government, egui::Button::new(other.title()))
                .clicked(),
        };
        if clicked {
            notice.message = run_foreign_action(
                &mut world.3,
                &mut world.2,
                &mut world.4,
                &world.5,
                economies,
                &target,
                action,
                clock.day,
                news,
                None,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_inspector_intel(
    ui: &mut egui::Ui,
    nation: &Nation,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    if world.5.player_government {
        let target = nation.iso_num.clone();
        ui.horizontal(|ui| {
            for kind in crate::intel::OpKind::ALL {
                if ui.button(kind.label()).clicked() {
                    notice.message = run_intel_op(
                        &mut world.3,
                        &world.2,
                        &world.5,
                        clock,
                        economies,
                        &target,
                        kind,
                    );
                }
            }
        });
        let ready = world
            .3
            .agency(player_iso())
            .map(|agency| agency.ready_agent_ids())
            .unwrap_or_default();
        ui.horizontal(|ui| {
            for id in ready {
                if ui.button(format!("Assegna {id}")).clicked() {
                    notice.message =
                        run_intel_assign(&mut world.3, &world.5, economies, &target, &id);
                }
            }
            if ui.button("Ripiega rete").clicked() {
                notice.message = run_intel_exfil(&mut world.3, &world.5, economies, &target);
            }
        });
    }
}

fn format_with_dots(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn draw_services_kpi(ui: &mut egui::Ui, economy: &NationEconomy) {
    let metrics = [
        ("Sanità", economy.healthcare_quality),
        ("Istruzione", economy.education_quality),
        ("Infrastr.", economy.infrastructure_quality),
        ("Difesa", economy.military_strength),
    ];
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.columns(4, |columns| {
                for (index, (label, value)) in metrics.iter().enumerate() {
                    let column = &mut columns[index];
                    column.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(*label)
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!("{value:.0}"))
                                .size(15.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        let width = (ui.available_width() - 4.0).max(1.0);
                        let (bar_rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, 4.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            bar_rect,
                            egui::CornerRadius::same(2),
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 46),
                        );
                        let fraction = (value / 100.0).clamp(0.0, 1.0) as f32;
                        let mut fill = bar_rect;
                        fill.set_width(bar_rect.width() * fraction);
                        let color = if *value > 65.0 {
                            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD)
                        } else if *value > 40.0 {
                            parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER)
                        } else {
                            parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON)
                        };
                        ui.painter()
                            .rect_filled(fill, egui::CornerRadius::same(2), color);
                    });
                }
            });
        });
}

fn draw_butterfly(ui: &mut egui::Ui, economy: &NationEconomy) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Effetto Farfalla — Perché sta cambiando?")
                    .size(12.0)
                    .strong()
                    .color(egui::Color32::from_rgb(224, 220, 208)),
            );
            ui.add_space(4.0);
            if economy.causal_log.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Avvia la simulazione per osservare in tempo reale i legami causa-effetto tra energia, industria, fisco e consenso.",
                    )
                    .size(12.0)
                    .color(egui::Color32::from_rgb(112, 123, 135)),
                );
                return;
            }
            for item in &economy.causal_log {
                let (icon_color, border_color) = match item.impact {
                    crate::economy::CausalImpact::Positive => (
                        parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
                        egui::Color32::from_rgba_unmultiplied(110, 168, 125, 87),
                    ),
                    crate::economy::CausalImpact::Negative => (
                        parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
                        egui::Color32::from_rgba_unmultiplied(194, 93, 93, 97),
                    ),
                    crate::economy::CausalImpact::Neutral => (
                        parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 51),
                    ),
                };
                let response = egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 23, 173))
                    .stroke(egui::Stroke::new(1.0, border_color))
                    .corner_radius(egui::CornerRadius::same(5))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui.allocate_exact_size(
                                egui::vec2(13.0, 13.0),
                                egui::Sense::hover(),
                            );
                            let center = icon_rect.center();
                            match item.impact {
                                crate::economy::CausalImpact::Negative => {
                                    ui.painter().add(egui::Shape::convex_polygon(
                                        vec![
                                            egui::pos2(center.x, center.y - 5.5),
                                            egui::pos2(center.x + 5.5, center.y + 5.0),
                                            egui::pos2(center.x - 5.5, center.y + 5.0),
                                        ],
                                        icon_color,
                                        egui::Stroke::NONE,
                                    ));
                                }
                                _ => {
                                    ui.painter().circle_filled(center, 4.0, icon_color);
                                }
                            }
                            ui.label(
                                egui::RichText::new(&item.headline)
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                        ui.label(
                            egui::RichText::new(&item.detail)
                                .size(11.5)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                let rect = response.response.rect;
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(
                        rect.left_top(),
                        egui::pos2(rect.left() + 3.0, rect.bottom()),
                    ),
                    egui::CornerRadius::ZERO,
                    icon_color,
                );
                ui.add_space(4.0);
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_sparkline_card(
    ui: &mut egui::Ui,
    title: &str,
    values: &[f64],
    labels: &[String],
    color: egui::Color32,
    unit: &str,
    is_gdp: bool,
) {
    let safe_values: Vec<f64> = if values.len() >= 2 {
        values.to_vec()
    } else if values.len() == 1 {
        vec![values[0], values[0]]
    } else {
        vec![0.0, 0.0]
    };
    let min = safe_values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = safe_values
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);
    let span = if (max - min).abs() < 1e-12 {
        1.0
    } else {
        max - min
    };
    let w = 260.0f32;
    let h = 84.0f32;
    let pad_x = 6.0f32;
    let pad_y = 10.0f32;
    let latest = *safe_values.last().unwrap();
    let prev = safe_values
        .get(safe_values.len().saturating_sub(2))
        .copied()
        .unwrap_or(latest);
    let delta = latest - prev;
    let fmt = |value: f64| {
        if is_gdp {
            crate::economy::format_billions(value)
        } else {
            format!("{value:.1}{unit}")
        }
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title.to_uppercase())
                        .size(11.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}{delta:.1}{unit}",
                            if delta >= 0.0 { "+" } else { "" }
                        ))
                        .size(11.0)
                        .color(if delta >= 0.0 {
                            parse_hex_color("#10b981", crate::theme::ACCENT_EMERALD)
                        } else {
                            parse_hex_color("#f43f5e", crate::theme::ACCENT_CRIMSON)
                        }),
                    );
                    ui.label(
                        egui::RichText::new(fmt(latest))
                            .size(14.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                });
            });
            let plot_width = ui.available_width().max(60.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(plot_width, h), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let map_point = |index: usize, value: f64| -> egui::Pos2 {
                let x = pad_x
                    + (index as f32 / (safe_values.len().saturating_sub(1).max(1)) as f32)
                        * (w - pad_x * 2.0);
                let y = h - pad_y - (((value - min) / span) as f32) * (h - pad_y * 2.0);
                egui::pos2(
                    rect.left() + x / w * rect.width(),
                    rect.top() + y / h * rect.height(),
                )
            };
            let points: Vec<egui::Pos2> = safe_values
                .iter()
                .enumerate()
                .map(|(index, value)| map_point(index, *value))
                .collect();
            // Dashed center line.
            let center_y = rect.top() + (h / 2.0) / h * rect.height();
            let start_x = rect.left() + pad_x / w * rect.width();
            let end_x = rect.left() + (w - pad_x) / w * rect.width();
            let mut x = start_x;
            while x < end_x {
                let x2 = (x + rect.width() * (3.0 / w)).min(end_x);
                painter.line_segment(
                    [egui::pos2(x, center_y), egui::pos2(x2, center_y)],
                    egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(148, 163, 184, 31),
                    ),
                );
                x += rect.width() * (7.0 / w);
            }
            // Area fill.
            let mut area = points.clone();
            let bottom = rect.top() + (h - 2.0) / h * rect.height();
            area.push(egui::pos2(points.last().unwrap().x, bottom));
            area.push(egui::pos2(points[0].x, bottom));
            painter.add(egui::Shape::convex_polygon(
                area,
                egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 42),
                egui::Stroke::NONE,
            ));
            painter.add(egui::Shape::line(
                points.clone(),
                egui::Stroke::new(2.1, color),
            ));
            if let Some(last) = points.last() {
                painter.circle_filled(*last, 3.4, color);
                painter.circle_stroke(
                    *last,
                    3.4,
                    egui::Stroke::new(1.5, egui::Color32::from_rgb(5, 9, 20)),
                );
            }
            if labels.len() >= 2 {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&labels[0])
                            .size(10.0)
                            .color(crate::theme::TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(&labels[labels.len() - 1])
                                .size(10.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                    let mid = &labels[labels.len() / 2];
                    ui.label(
                        egui::RichText::new(mid)
                            .size(10.0)
                            .color(crate::theme::TEXT_MUTED),
                    );
                });
            }
        });
}

fn draw_history_sparklines(ui: &mut egui::Ui, economy: &NationEconomy) {
    let history = &economy.history;
    let labels: Vec<String> = history.iter().map(|point| point.label.clone()).collect();
    let gdp: Vec<f64> = history.iter().map(|point| point.gdp_b).collect();
    let approval: Vec<f64> = history.iter().map(|point| point.approval_pct).collect();
    let energy: Vec<f64> = history.iter().map(|point| point.energy_ratio_pct).collect();
    let inflation: Vec<f64> = history.iter().map(|point| point.inflation_pct).collect();
    ui.columns(2, |columns| {
        draw_sparkline_card(
            &mut columns[0],
            "PIL ($ Mld)",
            &gdp,
            &labels,
            parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
            "",
            true,
        );
        draw_sparkline_card(
            &mut columns[1],
            "Consenso (%)",
            &approval,
            &labels,
            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            "%",
            false,
        );
    });
    ui.add_space(6.0);
    ui.columns(2, |columns| {
        draw_sparkline_card(
            &mut columns[0],
            "Copertura Energia (%)",
            &energy,
            &labels,
            parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            "%",
            false,
        );
        draw_sparkline_card(
            &mut columns[1],
            "Inflazione (%)",
            &inflation,
            &labels,
            parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
            "%",
            false,
        );
    });
}

fn draw_state_header_kpi(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    diplomacy: &DiplomacyState,
    government: bool,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 82),
        ))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&economy.name)
                                .size(18.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        let (bg, border, text) = if government {
                            (
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 41),
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 102),
                                parse_hex_color("#98c4a3", crate::theme::ACCENT_EMERALD),
                            )
                        } else {
                            (
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 46),
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 115),
                                parse_hex_color("#dec084", crate::theme::ACCENT_AMBER),
                            )
                        };
                        egui::Frame::new()
                            .fill(bg)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(if government {
                                        "Al Governo"
                                    } else {
                                        "All’Opposizione"
                                    })
                                    .size(10.0)
                                    .strong()
                                    .color(text),
                                );
                            });
                    });
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {} · Popolazione: {:.1}M",
                            economy.capital, economy.continent, economy.population_m
                        ))
                        .size(11.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("PIL pro capite")
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        let per_capita =
                            (economy.gdp_b * 1000.0 / economy.population_m.max(0.1)).round() as i64;
                        ui.label(
                            egui::RichText::new(format!("${}", format_with_dots(per_capita)))
                                .size(16.0)
                                .strong()
                                .color(egui::Color32::from_rgb(212, 189, 133)),
                        );
                    });
                });
            });
            if !economy.alliances.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for alliance in &economy.alliances {
                        ui.label(
                            egui::RichText::new(alliance)
                                .size(10.0)
                                .strong()
                                .color(egui::Color32::from_rgb(176, 198, 216)),
                        );
                    }
                    if diplomacy.eu_federated && economy.has_alliance("UE") {
                        ui.label(
                            egui::RichText::new("★ FEDERAZIONE EUROPEA")
                                .size(10.0)
                                .strong()
                                .color(egui::Color32::from_rgb(229, 207, 153)),
                        );
                    }
                });
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_state(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    hovered: Option<&Nation>,
    world: &mut WorldResources,
    tab: &mut UiTab,
) {
    if ui.button("La tua nazione").clicked() {
        focus.selected = Some(player_iso().to_string());
    }
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    match selected {
        Some(nation) if nation.iso_num != player_iso() => {
            ui.label(format!("{} ({})", nation.name, nation.iso_num));
            ui.label("Dettagli nell'inspector a destra.");
        }
        Some(nation) => {
            if let Some(economy) = selected_economy {
                draw_state_header_kpi(ui, economy, &world.4, world.5.player_government);
                ui.add_space(6.0);
            } else {
                ui.label(format!("{} ({})", nation.name, nation.iso_num));
                ui.label("Economia non ancora portata");
            }
        }
        None => {
            ui.label("Nessuna nazione selezionata");
        }
    }
    if let Some(nation) = hovered {
        ui.label(format!("Hover: {}", nation.name));
    }
    // Quick government overview strip for the player nation (web OverviewPanel:504-553).
    if is_player {
        if let Some(economy) = selected_economy {
            let mods = cabinet::compute_modifiers(economy);
            let head = cabinet::head_of_government(&economy.politicians);
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some(person) = head {
                            draw_politician_portrait(ui, person, 38.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&person.role_title)
                                        .size(10.0)
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .size(12.5)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(&person.ideology_label)
                                        .size(10.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                            });
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Apri Governo").clicked() {
                                *tab = UiTab::Government;
                            }
                            let summary = if mods.active_scandals > 0 {
                                format!("{} SCANDALO", mods.active_scandals)
                            } else {
                                format!(
                                    "{}/{} Ministri",
                                    mods.filled_ministries, mods.total_ministries
                                )
                            };
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(summary).size(10.0).color(
                                    if mods.active_scandals > 0 {
                                        crate::theme::ACCENT_CRIMSON
                                    } else {
                                        crate::theme::TEXT_SECONDARY
                                    },
                                ));
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Comp. squadra {}/100",
                                        mods.avg_competence.round() as i32
                                    ))
                                    .size(10.0)
                                    .color(crate::theme::TEXT_MUTED),
                                );
                            });
                        });
                    });
                });
        }
    }
    if !world.7.objectives.is_empty() {
        ui.separator();
        for objective in &world.7.objectives {
            let mark = if objective.done {
                "ok"
            } else if objective.failed {
                "no"
            } else {
                ".."
            };
            ui.label(format!(
                "{mark} {} {:.0}/{:.0} {}%",
                objective.title, objective.current, objective.target, objective.progress
            ));
        }
    }
    if let Some(economy) = selected_economy {
        ui.add_space(6.0);
        draw_services_kpi(ui, economy);
        ui.add_space(6.0);
        draw_butterfly(ui, economy);
        ui.add_space(6.0);
        draw_history_sparklines(ui, economy);
    }
}

fn parse_hex_color(value: &str, fallback: egui::Color32) -> egui::Color32 {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 {
        return fallback;
    }
    let parse =
        |range: std::ops::Range<usize>| -> Option<u8> { u8::from_str_radix(&hex[range], 16).ok() };
    let (Some(r), Some(g), Some(b)) = (parse(0..2), parse(2..4), parse(4..6)) else {
        return fallback;
    };
    egui::Color32::from_rgb(r, g, b)
}

/// Real oil-painted portrait from the 23 embedded assets (web
/// `PoliticianPortrait` resolver): rounded image, optional mirrored UVs,
/// subtle card border. Falls back to the procedural `PortraitSpec` drawing
/// only when no texture can be resolved.
fn draw_politician_portrait(ui: &mut egui::Ui, person: &crate::cabinet::Politician, size: f32) {
    let resolved = crate::portraits::resolve_portrait(person, None);
    if let Some(texture) = crate::portraits::texture_for(ui.ctx(), resolved.key) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let corner = egui::CornerRadius::same((size * 0.10).round().clamp(2.0, 14.0) as u8);
        let uv = if resolved.mirror {
            egui::Rect::from_min_max(egui::pos2(1.0, 0.0), egui::pos2(0.0, 1.0))
        } else {
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
        };
        let image = egui::Image::new((texture.id(), egui::vec2(size, size)))
            .uv(uv)
            .corner_radius(corner)
            .fit_to_exact_size(egui::vec2(size, size));
        let _ = ui.put(rect, image);
        ui.painter().rect_stroke(
            rect,
            corner,
            egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            egui::StrokeKind::Inside,
        );
        return;
    }
    draw_politician_portrait_procedural(ui, person, size);
}

/// Deterministic procedural portrait painted from `PortraitSpec` (web
/// `PoliticianPortrait` colors/glasses/beard/hair style/age lines).
fn draw_politician_portrait_procedural(
    ui: &mut egui::Ui,
    person: &crate::cabinet::Politician,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let w = rect.width();
    let h = rect.height();
    let left = rect.left();
    let top = rect.top();
    let cx = rect.center().x;
    let spec = &person.portrait;
    let bg = parse_hex_color(&spec.bg_tone, egui::Color32::from_rgb(27, 42, 65));
    let skin = parse_hex_color(&spec.skin_tone, egui::Color32::from_rgb(236, 192, 159));
    let hair = parse_hex_color(&spec.hair_color, egui::Color32::from_rgb(42, 31, 27));
    let suit = parse_hex_color(&spec.suit_color, egui::Color32::from_rgb(30, 41, 59));
    let tie = parse_hex_color(&spec.tie_color, egui::Color32::from_rgb(29, 78, 216));
    let corner = egui::CornerRadius::same((w * 0.10).round().clamp(2.0, 14.0) as u8);
    painter.rect_filled(rect, corner, bg);
    // Neck and suit shoulders.
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(cx - w * 0.075, top + h * 0.52),
            egui::pos2(cx + w * 0.075, top + h * 0.70),
        ),
        egui::CornerRadius::same(2),
        skin,
    );
    let shoulder_y = top + h * 0.70;
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left + w * 0.03, top + h),
            egui::pos2(left + w * 0.17, shoulder_y),
            egui::pos2(left + w * 0.36, top + h * 0.62),
            egui::pos2(left + w * 0.64, top + h * 0.62),
            egui::pos2(left + w * 0.83, shoulder_y),
            egui::pos2(left + w * 0.97, top + h),
        ],
        suit,
        egui::Stroke::NONE,
    ));
    // Shirt collar and tie.
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(cx - w * 0.115, top + h * 0.63),
            egui::pos2(cx + w * 0.115, top + h * 0.63),
            egui::pos2(cx + w * 0.04, top + h),
            egui::pos2(cx - w * 0.04, top + h),
        ],
        egui::Color32::from_rgb(236, 231, 218),
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(cx - w * 0.025, top + h * 0.68),
            egui::pos2(cx + w * 0.025, top + h * 0.68),
            egui::pos2(cx + w * 0.045, top + h * 0.95),
            egui::pos2(cx, top + h),
            egui::pos2(cx - w * 0.045, top + h * 0.95),
        ],
        tie,
        egui::Stroke::NONE,
    ));
    // Ears and head.
    painter.circle_filled(egui::pos2(cx - w * 0.235, top + h * 0.43), w * 0.052, skin);
    painter.circle_filled(egui::pos2(cx + w * 0.235, top + h * 0.43), w * 0.052, skin);
    painter.circle_filled(egui::pos2(cx, top + h * 0.42), w * 0.235, skin);
    // Hair variants.
    let ellipse = |center: egui::Pos2, rx: f32, ry: f32, fill: egui::Color32| {
        egui::Shape::ellipse_filled(center, egui::vec2(rx, ry), fill)
    };
    match spec.hair_style {
        crate::politicians::HairStyle::ShortPart => {
            painter.add(ellipse(
                egui::pos2(cx - w * 0.02, top + h * 0.215),
                w * 0.235,
                h * 0.13,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.195, top + h * 0.33),
                w * 0.05,
                h * 0.10,
                hair,
            ));
        }
        crate::politicians::HairStyle::SlickBack => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.195),
                w * 0.245,
                h * 0.15,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.205, top + h * 0.32),
                w * 0.045,
                h * 0.085,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.205, top + h * 0.32),
                w * 0.045,
                h * 0.085,
                hair,
            ));
        }
        crate::politicians::HairStyle::WavyBob => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.22),
                w * 0.25,
                h * 0.14,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.225, top + h * 0.42),
                w * 0.065,
                h * 0.16,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.225, top + h * 0.42),
                w * 0.065,
                h * 0.16,
                hair,
            ));
        }
        crate::politicians::HairStyle::Updo => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.225),
                w * 0.235,
                h * 0.13,
                hair,
            ));
            painter.circle_filled(egui::pos2(cx, top + h * 0.105), w * 0.075, hair);
        }
        crate::politicians::HairStyle::Receding => {
            painter.add(ellipse(
                egui::pos2(cx - w * 0.19, top + h * 0.305),
                w * 0.07,
                h * 0.075,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.19, top + h * 0.305),
                w * 0.07,
                h * 0.075,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.245),
                w * 0.17,
                h * 0.05,
                hair,
            ));
        }
        crate::politicians::HairStyle::Cropped => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.205),
                w * 0.235,
                h * 0.135,
                hair,
            ));
        }
        crate::politicians::HairStyle::SilverClassic => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.215),
                w * 0.24,
                h * 0.14,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.20, top + h * 0.32),
                w * 0.045,
                h * 0.08,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.20, top + h * 0.32),
                w * 0.045,
                h * 0.08,
                hair,
            ));
        }
    }
    // Beard overlays.
    match spec.beard {
        crate::politicians::BeardStyle::Stubble => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.50),
                w * 0.175,
                h * 0.105,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 65),
            ));
        }
        crate::politicians::BeardStyle::Trimmed => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.50),
                w * 0.175,
                h * 0.095,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 165),
            ));
        }
        crate::politicians::BeardStyle::Mustache => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.495),
                w * 0.09,
                h * 0.024,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 190),
            ));
        }
        crate::politicians::BeardStyle::None => {}
    }
    // Eyes, glasses and age lines.
    let eye_color = egui::Color32::from_rgb(42, 31, 27);
    let eye_y = top + h * 0.43;
    painter.circle_filled(egui::pos2(cx - w * 0.083, eye_y), w * 0.017, eye_color);
    painter.circle_filled(egui::pos2(cx + w * 0.083, eye_y), w * 0.017, eye_color);
    if spec.glasses {
        painter.circle_stroke(
            egui::pos2(cx - w * 0.083, eye_y),
            w * 0.052,
            egui::Stroke::new((w * 0.022).max(1.0), eye_color),
        );
        painter.circle_stroke(
            egui::pos2(cx + w * 0.083, eye_y),
            w * 0.052,
            egui::Stroke::new((w * 0.022).max(1.0), eye_color),
        );
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.032, eye_y),
                egui::pos2(cx + w * 0.032, eye_y),
            ],
            egui::Stroke::new((w * 0.02).max(1.0), eye_color),
        );
    }
    if spec.age_lines >= 1 {
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.075, top + h * 0.305),
                egui::pos2(cx + w * 0.075, top + h * 0.305),
            ],
            egui::Stroke::new(1.0, hair.gamma_multiply(0.6)),
        );
    }
    if spec.age_lines >= 2 {
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.06, top + h * 0.333),
                egui::pos2(cx + w * 0.06, top + h * 0.333),
            ],
            egui::Stroke::new(1.0, hair.gamma_multiply(0.5)),
        );
    }
    painter.rect_stroke(
        rect,
        corner,
        egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    if person.portrait_key.is_some() {
        painter.circle_filled(
            egui::pos2(rect.right() - w * 0.12, top + h * 0.12),
            w * 0.036,
            crate::theme::ACCENT_BRASS,
        );
    }
}

fn trait_style(tone: &str) -> (egui::Color32, egui::Color32, egui::Color32, &'static str) {
    match tone {
        "positive" => (
            crate::theme::EMERALD_SOFT,
            egui::Color32::from_rgba_unmultiplied(110, 168, 125, 92),
            crate::theme::ACCENT_EMERALD,
            "Positivo",
        ),
        "negative" => (
            crate::theme::CRIMSON_SOFT,
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 107),
            crate::theme::ACCENT_CRIMSON,
            "Critico",
        ),
        _ => (
            crate::theme::AMBER_SOFT,
            egui::Color32::from_rgba_unmultiplied(201, 157, 80, 97),
            crate::theme::ACCENT_AMBER,
            "Misto",
        ),
    }
}

fn draw_trait_pill(ui: &mut egui::Ui, trait_id: crate::cabinet::TraitId) {
    let meta = trait_meta(trait_id);
    let (bg, border, color, _) = trait_style(meta.tone);
    let response = egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(meta.label).size(10.0).color(color));
        })
        .response;
    response.on_hover_text(format!(
        "{}: {} ({})",
        meta.label, meta.description, meta.effects_summary
    ));
}

fn stat_color(value: f64, neutral: bool) -> egui::Color32 {
    if neutral {
        return crate::theme::ACCENT_STEEL;
    }
    if value >= 75.0 {
        crate::theme::ACCENT_EMERALD
    } else if value >= 52.0 {
        crate::theme::ACCENT_BRASS
    } else if value >= 35.0 {
        crate::theme::ACCENT_AMBER
    } else {
        crate::theme::ACCENT_CRIMSON
    }
}

fn delta_tone(value: f64, invert: bool) -> egui::Color32 {
    if value.abs() < 0.005 {
        return crate::theme::TEXT_SECONDARY;
    }
    let positive_is_good = if invert { value < 0.0 } else { value > 0.0 };
    if positive_is_good {
        crate::theme::ACCENT_EMERALD
    } else {
        egui::Color32::from_rgb(224, 123, 123)
    }
}

fn format_signed(value: f64, decimals: usize, suffix: &str) -> String {
    let factor = 10f64.powi(decimals as i32);
    let rounded = (value * factor).round() / factor;
    let sign = if rounded > 0.0 { "+" } else { "" };
    format!("{sign}{rounded:.decimals$}{suffix}")
}

fn draw_mini_stat_bar(ui: &mut egui::Ui, label: &str, value: f64, neutral: bool) {
    let v = value.clamp(0.0, 100.0);
    let color = stat_color(v, neutral);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{:.0}", v.round()))
                        .size(9.5)
                        .strong()
                        .color(color),
                );
            });
        });
        ui.add(
            egui::ProgressBar::new((v / 100.0) as f32)
                .desired_height(4.0)
                .fill(color),
        );
    });
}

fn draw_dossier_stat_row(ui: &mut egui::Ui, label: &str, value: f64, hint: &str, neutral: bool) {
    let v = value.clamp(0.0, 100.0);
    let color = stat_color(v, neutral);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(hint)
                    .size(10.5)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{:.0}", v.round()))
                        .size(12.0)
                        .strong()
                        .color(color),
                );
            });
        });
        ui.add(
            egui::ProgressBar::new((v / 100.0) as f32)
                .desired_height(5.0)
                .fill(color),
        );
    });
}

fn draw_ministry_icon_glyph(icon_key: &str) -> &'static str {
    match icon_key {
        "crown" => "♛",
        "landmark" => "▦",
        "globe" => "◎",
        "shield" => "⛨",
        "shield-alert" => "⚠",
        "zap" => "⚡",
        "heart-pulse" => "✚",
        "scale" => "⚖",
        "eye" => "◉",
        _ => "•",
    }
}

fn party_badge_text(
    nation: &NationEconomy,
    person: &crate::cabinet::Politician,
) -> (String, egui::Color32) {
    if person.party_id == "independent" {
        return ("Indipendente".into(), crate::theme::ACCENT_STEEL);
    }
    match nation
        .parties
        .iter()
        .find(|party| party.id == person.party_id)
    {
        Some(party) => {
            let color = if party.in_coalition {
                crate::theme::ACCENT_BRASS
            } else {
                crate::theme::ACCENT_STEEL
            };
            (party.short_label().to_string(), color)
        }
        None => ("Indipendente".into(), crate::theme::ACCENT_STEEL),
    }
}

fn draw_party_pill(ui: &mut egui::Ui, nation: &NationEconomy, person: &crate::cabinet::Politician) {
    let (label, color) = party_badge_text(nation, person);
    egui::Frame::new()
        .fill(crate::theme::BG_INPUT)
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.55)))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(10.0).color(color));
        });
}

fn draw_ideology_pill(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(125, 156, 181, 36))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(125, 156, 181, 87),
        ))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .size(10.0)
                    .color(crate::theme::ACCENT_STEEL),
            );
        });
}

fn draw_segment_button(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let fill = if active {
        crate::theme::SELECTED_BG
    } else {
        crate::theme::BUTTON_BG
    };
    let stroke = egui::Stroke::new(
        1.0,
        if active {
            crate::theme::BORDER_STRONG
        } else {
            crate::theme::BORDER_SUBTLE
        },
    );
    let text = egui::RichText::new(label).size(11.0).color(if active {
        crate::theme::SELECTED_TEXT
    } else {
        crate::theme::TEXT_SECONDARY
    });
    ui.add(egui::Button::new(text).fill(fill).stroke(stroke))
        .clicked()
}

fn run_directive(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    directive: CabinetDirectiveId,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::execute_cabinet_directive(
                &mut economy,
                directive,
                campaign.player_government,
                day,
            ) {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_recruit(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    preferred: Option<Ministry>,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::recruit_technocrat(
                &mut economy,
                preferred,
                campaign.player_government,
                day,
            ) {
                Ok(outcome) => {
                    news.push_drafts(&outcome.news);
                    outcome.message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_scandal(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    politician_id: &str,
    choice: ScandalChoice,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::resolve_minister_scandal(
                &mut economy,
                politician_id,
                choice,
                campaign.player_government,
                day,
            ) {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

#[allow(clippy::too_many_arguments)]
fn run_mission(
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target_iso: &str,
    mission: MissionMinistry,
    news: &mut NewsLog,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match cabinet::send_ministerial_mission_iso(
        &mut nations,
        intel,
        wars,
        target_iso,
        mission,
        campaign.player_government,
        day,
    ) {
        Ok((message, drafts)) => {
            news.push_drafts(&drafts);
            message
        }
        Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_government(
    ui: &mut egui::Ui,
    _selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    gov_ui: &mut GovernmentUiState,
) {
    let Some(player) = player_nation(economies) else {
        ui.label("Economia del giocatore non ancora pronta");
        return;
    };
    let is_gov = world.5.player_government;
    let day = clock.day;
    let mods = cabinet::compute_modifiers(&player);
    let active_scandals: Vec<crate::cabinet::Politician> = player
        .politicians
        .iter()
        .filter(|person| person.ministry.is_some() && person.in_scandal)
        .cloned()
        .collect();
    let vacant_count = mods.total_ministries.saturating_sub(mods.filled_ministries);
    let cabinet_count = mods.filled_ministries;
    let mut pending: Option<GovAction> = None;

    // Sub-tab navigation: Consiglio / Decreti.
    ui.horizontal(|ui| {
        let mut cabinet_label = format!("Consiglio ({cabinet_count} ministri)");
        if !active_scandals.is_empty() {
            cabinet_label = format!("Consiglio ({}!)", active_scandals.len());
        } else if vacant_count > 0 {
            cabinet_label = format!("Consiglio ({vacant_count} vacanti)");
        }
        if draw_segment_button(ui, &cabinet_label, gov_ui.tab == GovTab::Cabinet) {
            gov_ui.tab = GovTab::Cabinet;
        }
        if draw_segment_button(ui, "Decreti", gov_ui.tab == GovTab::Directives) {
            gov_ui.tab = GovTab::Directives;
        }
        if draw_segment_button(ui, "Archivio Politici", gov_ui.tab == GovTab::Archive) {
            gov_ui.tab = GovTab::Archive;
        }
    });
    if !is_gov {
        egui::Frame::new()
            .fill(crate::theme::AMBER_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_AMBER))
            .corner_radius(egui::CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Ruolo Opposizione: puoi ispezionare la composizione del Governo e i dossier, ma nomine, revoche e decreti spettano all’Esecutivo in carica.",
                    )
                    .size(10.5)
                    .color(crate::theme::ACCENT_AMBER),
                );
            });
    }
    // Government warning / causal insights (App.tsx:1405-1412, simulation.ts:1242-1272).
    if mods.active_scandals > 0 {
        egui::Frame::new()
            .fill(crate::theme::CRIMSON_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
            .corner_radius(egui::CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "Scandalo nel Consiglio dei Ministri ({} caso attivo)",
                        mods.active_scandals
                    ))
                    .size(11.0)
                    .strong()
                    .color(crate::theme::ACCENT_CRIMSON),
                );
                ui.label(
                    egui::RichText::new("Le polemiche su un membro del Governo erodono consenso e stabilità: intervieni dalla scheda Governo per chiudere la crisi.")
                        .size(10.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
    } else if mods.filled_ministries < mods.total_ministries {
        let vac = mods.total_ministries - mods.filled_ministries;
        egui::Frame::new()
            .fill(crate::theme::AMBER_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_AMBER))
            .corner_radius(egui::CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{vac} {} vacante{} nel Governo",
                        if vac == 1 { "ministero" } else { "ministeri" },
                        if vac == 1 { "" } else { "i" }
                    ))
                    .size(11.0)
                    .strong()
                    .color(crate::theme::ACCENT_AMBER),
                );
                ui.label(
                    egui::RichText::new("I dicasteri scoperti riducono l’efficacia amministrativa e rallentano l’azione dell’Esecutivo.")
                        .size(10.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
    } else if mods.avg_competence >= 78.0 {
        egui::Frame::new()
            .fill(crate::theme::EMERALD_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_EMERALD))
            .corner_radius(egui::CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "Esecutivo ad alta competenza ({}/100)",
                        mods.avg_competence.round() as i32
                    ))
                    .size(11.0)
                    .strong()
                    .color(crate::theme::ACCENT_EMERALD),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "La squadra di governo contribuisce con {}{:.2}% crescita PIL e {}{} bps sullo spread.",
                        if mods.gdp_growth_delta >= 0.0 { "+" } else { "" },
                        mods.gdp_growth_delta,
                        if mods.spread_delta_bps <= 0.0 { "" } else { "+" },
                        mods.spread_delta_bps.round() as i32
                    ))
                    .size(10.0)
                    .color(crate::theme::TEXT_SECONDARY),
                );
            });
    }

    match gov_ui.tab {
        GovTab::Cabinet => {
            // Head of Government hero card.
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(7))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    if let Some(pm) = cabinet::head_of_government(&player.politicians) {
                        ui.horizontal(|ui| {
                            draw_politician_portrait(ui, pm, 68.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&player.leader_title)
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(pm.full_name())
                                            .size(16.0)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    if ui.button("Dossier").clicked() {
                                        gov_ui.dossier = Some(pm.id.clone());
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    draw_party_pill(ui, &player, pm);
                                    draw_ideology_pill(ui, &pm.ideology_label);
                                });
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {} · In carica: {}g",
                                        pm.age, pm.birthplace, pm.tenure_days
                                    ))
                                    .size(10.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            });
                        });
                        ui.add_space(4.0);
                        ui.columns(4, |cols| {
                            draw_mini_stat_bar(&mut cols[0], "Comp.", pm.competence, false);
                            draw_mini_stat_bar(&mut cols[1], "Lealtà", pm.loyalty, false);
                            draw_mini_stat_bar(&mut cols[2], "Carisma", pm.charisma, false);
                            draw_mini_stat_bar(&mut cols[3], "Integrità", pm.integrity, false);
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for trait_id in &pm.traits {
                                draw_trait_pill(ui, *trait_id);
                            }
                        });
                    } else {
                        ui.label("In fase di formazione");
                    }
                    ui.separator();
                    // Net executive impact strip.
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("IMPATTO NETTO DELL’ESECUTIVO")
                                .size(9.5)
                                .strong()
                                .color(crate::theme::ACCENT_BRASS),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Dicasteri {}/{} · Comp. {}",
                                    mods.filled_ministries,
                                    mods.total_ministries,
                                    mods.avg_competence.round() as i32
                                ))
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    });
                    let diplomacy_pct = (mods.diplomacy_bonus * 100.0).round() as i32;
                    let law_vote_pct = if mods.law_vote_bonus.abs() <= 1.5 {
                        (mods.law_vote_bonus * 100.0).round() as i32
                    } else {
                        mods.law_vote_bonus.round() as i32
                    };
                    let chips: [(&str, String, egui::Color32); 6] = [
                        (
                            "PIL / anno",
                            format_signed(mods.gdp_growth_delta, 2, "%"),
                            delta_tone(mods.gdp_growth_delta, false),
                        ),
                        (
                            "Spread",
                            format!(
                                "{}{} bps",
                                if mods.spread_delta_bps > 0.0 { "+" } else { "" },
                                mods.spread_delta_bps.round() as i32
                            ),
                            delta_tone(mods.spread_delta_bps, true),
                        ),
                        (
                            "Stabilità",
                            format_signed(mods.stability_delta, 1, ""),
                            delta_tone(mods.stability_delta, false),
                        ),
                        (
                            "CP / mese",
                            format_signed(mods.political_capital_delta, 1, ""),
                            delta_tone(mods.political_capital_delta, false),
                        ),
                        (
                            "Diplomazia",
                            format!(
                                "{}{}%",
                                if diplomacy_pct > 0 { "+" } else { "" },
                                diplomacy_pct
                            ),
                            delta_tone(f64::from(diplomacy_pct), false),
                        ),
                        (
                            "Voti Aula",
                            format!(
                                "{}{}%",
                                if law_vote_pct > 0 { "+" } else { "" },
                                law_vote_pct
                            ),
                            delta_tone(f64::from(law_vote_pct), false),
                        ),
                    ];
                    egui::Grid::new("cabinet_impact_strip")
                        .num_columns(3)
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            for (index, (label, value, color)) in chips.iter().enumerate() {
                                egui::Frame::new()
                                    .fill(crate::theme::BG_INPUT)
                                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                                    .corner_radius(egui::CornerRadius::same(4))
                                    .inner_margin(egui::Margin::symmetric(6, 3))
                                    .show(ui, |ui| {
                                        ui.set_min_width(118.0);
                                        ui.label(
                                            egui::RichText::new(label.to_uppercase())
                                                .size(8.5)
                                                .strong()
                                                .color(crate::theme::TEXT_MUTED),
                                        );
                                        ui.label(
                                            egui::RichText::new(value)
                                                .size(12.0)
                                                .strong()
                                                .color(*color),
                                        );
                                    });
                                if index % 3 == 2 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            ui.add_space(6.0);

            // Active ministerial scandal banners.
            for person in &active_scandals {
                let min_label = person
                    .ministry
                    .map(Ministry::short_label)
                    .unwrap_or("Esecutivo");
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(194, 93, 93, 30))
                    .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::same(9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_politician_portrait(ui, person, 46.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "SCANDALO MINISTERIALE · {min_label}"
                                    ))
                                    .size(9.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(223, 160, 160)),
                                );
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .size(13.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        person.scandal_headline.clone().unwrap_or_else(|| {
                                            "Inchiesta giornalistica e pressioni parlamentari su conflitti di interesse nel dicastero.".into()
                                        }),
                                    )
                                    .size(10.5)
                                    .color(egui::Color32::from_rgb(216, 190, 190)),
                                );
                            });
                        });
                        ui.add_space(4.0);
                        ui.columns(3, |cols| {
                            if cols[0]
                                .add_enabled(is_gov, egui::Button::new("Chiedi Dimissioni"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Dismiss,
                                ));
                            }
                            if cols[1]
                                .add_enabled(is_gov, egui::Button::new("Difendi in TV"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Defend,
                                ));
                            }
                            if cols[2]
                                .add_enabled(is_gov, egui::Button::new("Commissione d’Inchiesta"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Inquiry,
                                ));
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            // 8 Ministry cards.
            ui.label(
                egui::RichText::new(format!(
                    "CONSIGLIO DEI MINISTRI ({} DICASTERI)",
                    crate::cabinet::MINISTRY_ORDER.len() - 1
                ))
                .size(10.0)
                .strong()
                .color(crate::theme::ACCENT_BRASS),
            );
            for ministry in crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1) {
                let meta = ministry_meta(ministry);
                let minister = player
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(ministry));
                let is_scandal = minister.is_some_and(|person| person.in_scandal);
                let border = if is_scandal {
                    crate::theme::ACCENT_CRIMSON
                } else if minister.is_none() {
                    crate::theme::ACCENT_AMBER
                } else {
                    crate::theme::BORDER_SUBTLE
                };
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(draw_ministry_icon_glyph(meta.icon_key))
                                    .size(11.0)
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(meta.label)
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if is_scandal {
                                        ui.label(
                                            egui::RichText::new("Scandalo")
                                                .size(9.5)
                                                .strong()
                                                .color(crate::theme::ACCENT_CRIMSON),
                                        );
                                    }
                                },
                            );
                        });
                        ui.label(
                            egui::RichText::new(meta.primary_impact)
                                .size(10.0)
                                .color(crate::theme::ACCENT_STEEL),
                        );
                        ui.separator();
                        if let Some(person) = minister {
                            ui.horizontal(|ui| {
                                draw_politician_portrait(ui, person, 48.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .size(12.5)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        draw_party_pill(ui, &player, person);
                                        ui.label(
                                            egui::RichText::new(&person.ideology_label)
                                                .size(10.0)
                                                .color(crate::theme::TEXT_MUTED),
                                        );
                                    });
                                });
                            });
                            ui.columns(3, |cols| {
                                draw_mini_stat_bar(&mut cols[0], "Comp.", person.competence, false);
                                draw_mini_stat_bar(&mut cols[1], "Lealtà", person.loyalty, false);
                                draw_mini_stat_bar(&mut cols[2], "Integrità", person.integrity, false);
                            });
                            ui.horizontal_wrapped(|ui| {
                                for trait_id in &person.traits {
                                    draw_trait_pill(ui, *trait_id);
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Dossier").clicked() {
                                    gov_ui.dossier = Some(person.id.clone());
                                }
                                if ui
                                    .add_enabled(is_gov, egui::Button::new("Revoca"))
                                    .on_disabled_hover_text(
                                        "Azione riservata al Governo in carica (sei all’Opposizione)",
                                    )
                                    .clicked()
                                {
                                    pending = Some(GovAction::Dismiss(ministry));
                                }
                                if ui
                                    .add_enabled(is_gov, egui::Button::new("Sostituisci"))
                                    .on_disabled_hover_text(
                                        "Azione riservata al Governo in carica (sei all’Opposizione)",
                                    )
                                    .clicked()
                                {
                                    gov_ui.candidate_search.clear();
                                    gov_ui.replace_ministry = Some(ministry);
                                }
                            });
                        } else {
                            ui.label(
                                egui::RichText::new("VACANTE — Malus operativo")
                                    .size(10.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(223, 160, 160)),
                            );
                            ui.label(
                                egui::RichText::new(meta.description)
                                    .size(10.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            if ui
                                .add_enabled(is_gov, egui::Button::new("Nomina Ministro"))
                                .on_disabled_hover_text(
                                    "Azione riservata al Governo in carica (sei all’Opposizione)",
                                )
                                .clicked()
                            {
                                gov_ui.candidate_search.clear();
                                gov_ui.replace_ministry = Some(ministry);
                            }
                        }
                    });
                ui.add_space(4.0);
            }

            // Reserve roster with appointment actions.
            let reserves: Vec<crate::cabinet::Politician> = player
                .politicians
                .iter()
                .filter(|person| person.ministry.is_none())
                .cloned()
                .collect();
            ui.separator();
            ui.label(
                egui::RichText::new(format!(
                    "RISERVE ({}) — NOMINE DALLA PANCHINA",
                    reserves.len()
                ))
                .size(10.0)
                .strong()
                .color(crate::theme::ACCENT_BRASS),
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Dicastero:")
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                );
                egui::ComboBox::from_id_salt("reserve_ministry")
                    .selected_text(ministry_meta(gov_ui.reserve_ministry).short_label)
                    .show_ui(ui, |ui| {
                        for ministry in crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1) {
                            ui.selectable_value(
                                &mut gov_ui.reserve_ministry,
                                ministry,
                                ministry_meta(ministry).label,
                            );
                        }
                    });
            });
            for person in &reserves {
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(7, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_politician_portrait(ui, person, 38.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .size(12.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(&person.role_title)
                                        .size(9.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    draw_party_pill(ui, &player, person);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Comp {:.0} · Car {:.0} · Int {:.0}",
                                            person.competence, person.charisma, person.integrity
                                        ))
                                        .size(9.5)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                });
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add_enabled(
                                            is_gov,
                                            egui::Button::new(format!(
                                                "Nomina a {}",
                                                ministry_meta(gov_ui.reserve_ministry).short_label
                                            )),
                                        )
                                        .on_disabled_hover_text(
                                            "Azione riservata al Governo in carica (sei all’Opposizione)",
                                        )
                                        .clicked()
                                    {
                                        pending = Some(GovAction::Appoint(
                                            gov_ui.reserve_ministry,
                                            person.id.clone(),
                                        ));
                                    }
                                    if ui.button("Dossier").clicked() {
                                        gov_ui.dossier = Some(person.id.clone());
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(3.0);
            }
        }
        GovTab::Directives => {
            ui.columns(2, |cols| {
                for (index, (label, value, color)) in [
                    (
                        "Capitale Politico",
                        format!("{:.0} / 100 CP", player.political_capital.round()),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "Tesoro di Stato",
                        format!("${:.1}B", player.treasury_b),
                        if player.treasury_b >= 0.0 {
                            crate::theme::TEXT_PRIMARY
                        } else {
                            crate::theme::ACCENT_CRIMSON
                        },
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    egui::Frame::new()
                        .fill(crate::theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(&mut cols[index], |ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .size(9.5)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.label(egui::RichText::new(value).size(15.0).strong().color(color));
                        });
                }
            });
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("DIRETTIVE & DECRETI DELL’ESECUTIVO")
                    .size(10.0)
                    .strong()
                    .color(crate::theme::ACCENT_BRASS),
            );
            for directive_id in CabinetDirectiveId::ALL {
                let meta = directive_id.meta();
                let last_day = player
                    .last_cabinet_action_day
                    .get(directive_id.key())
                    .copied();
                let elapsed = last_day.map(|last| day.saturating_sub(last));
                let cooldown_remaining = match elapsed {
                    Some(elapsed) if elapsed < meta.cooldown_days => meta.cooldown_days - elapsed,
                    _ => 0,
                };
                let on_cooldown = cooldown_remaining > 0;
                let enough_cp = player.political_capital >= meta.political_cost;
                let enough_treasury = meta.treasury_cost_b <= 0.0
                    || player.treasury_b - meta.treasury_cost_b >= -30.0;
                let can_execute = is_gov && !on_cooldown && enough_cp && enough_treasury;
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if on_cooldown {
                            crate::theme::BORDER_SUBTLE
                        } else {
                            crate::theme::BORDER_STRONG
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::same(9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(meta.title)
                                        .size(12.5)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(meta.subtitle)
                                        .size(10.5)
                                        .strong()
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if meta.treasury_cost_b > 0.0 {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "${:.1}B",
                                                meta.treasury_cost_b
                                            ))
                                            .size(10.0)
                                            .strong()
                                            .color(if enough_treasury {
                                                crate::theme::ACCENT_AMBER
                                            } else {
                                                egui::Color32::from_rgb(223, 160, 160)
                                            }),
                                        );
                                    }
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.0} CP",
                                            meta.political_cost
                                        ))
                                        .size(10.0)
                                        .strong()
                                        .color(if enough_cp {
                                            crate::theme::TEXT_PRIMARY
                                        } else {
                                            egui::Color32::from_rgb(223, 160, 160)
                                        }),
                                    );
                                },
                            );
                        });
                        ui.label(
                            egui::RichText::new(meta.description)
                                .size(10.5)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        egui::Frame::new()
                            .fill(crate::theme::EMERALD_SOFT)
                            .stroke(egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 71),
                            ))
                            .corner_radius(egui::CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(6, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(meta.effects_summary)
                                        .size(10.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(166, 207, 176)),
                                );
                            });
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(if on_cooldown {
                                    format!("Ricarica: {cooldown_remaining}g rimanenti")
                                } else {
                                    format!("Intervallo: {} giorni", meta.cooldown_days)
                                })
                                .size(10.0)
                                .color(if on_cooldown {
                                    crate::theme::ACCENT_AMBER
                                } else {
                                    crate::theme::TEXT_MUTED
                                }),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let label = if on_cooldown {
                                        format!("Attendi {cooldown_remaining}g")
                                    } else {
                                        "Emana Decreto".to_string()
                                    };
                                    if ui
                                        .add_enabled(can_execute, egui::Button::new(label))
                                        .on_disabled_hover_text(if !is_gov {
                                            "Azione riservata al Governo in carica (sei all’Opposizione)"
                                        } else if on_cooldown {
                                            "Direttiva in ricarica"
                                        } else if !enough_cp {
                                            "Capitale Politico insufficiente"
                                        } else if !enough_treasury {
                                            "Fondi di Tesoreria insufficienti"
                                        } else {
                                            ""
                                        })
                                        .clicked()
                                    {
                                        pending = Some(GovAction::Directive(meta.id));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(5.0);
            }
            // Recruit independent technocrat card.
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(125, 156, 181, 97),
                ))
                .corner_radius(egui::CornerRadius::same(7))
                .inner_margin(egui::Margin::same(9))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Recluta Tecnico Indipendente")
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Inserisce nell’Archivio Politici un profilo tecnico ad alta competenza (accademia, banche centrali, alta amministrazione) pronto per la nomina ministeriale.",
                                )
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("12 CP")
                                    .size(10.5)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                        });
                    });
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("recruit_ministry")
                            .width(240.0)
                            .selected_text(match gov_ui.recruit_ministry {
                                Some(ministry) => {
                                    format!("Specialista: {}", ministry_meta(ministry).label)
                                }
                                None => "Profilo trasversale (qualsiasi dicastero)".to_string(),
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut gov_ui.recruit_ministry,
                                    None,
                                    "Profilo trasversale (qualsiasi dicastero)",
                                );
                                for ministry in
                                    crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1)
                                {
                                    ui.selectable_value(
                                        &mut gov_ui.recruit_ministry,
                                        Some(ministry),
                                        format!("Specialista: {}", ministry_meta(ministry).label),
                                    );
                                }
                            });
                        let enabled = is_gov && player.political_capital >= 12.0;
                        if ui
                            .add_enabled(enabled, egui::Button::new("Recluta"))
                            .on_disabled_hover_text(if !is_gov {
                                "Azione riservata al Governo in carica (sei all’Opposizione)"
                            } else {
                                "Servono almeno 12 CP per reclutare un tecnico"
                            })
                            .clicked()
                        {
                            pending = Some(GovAction::Recruit(gov_ui.recruit_ministry));
                        }
                    });
                });
        }
        GovTab::Archive => {
            ui.add(
                egui::TextEdit::singleline(&mut gov_ui.archive_search)
                    .hint_text("Cerca per nome, partito, ideologia o città...")
                    .desired_width(f32::INFINITY),
            );
            let mut counts = [0usize; 4];
            for person in &player.politicians {
                let party = player
                    .parties
                    .iter()
                    .find(|party| party.id == person.party_id);
                if person.party_id == "independent" {
                    counts[3] += 1;
                } else if party.is_some_and(|party| party.in_coalition) || person.ministry.is_some()
                {
                    counts[1] += 1;
                } else {
                    counts[2] += 1;
                }
                counts[0] += 1;
            }
            ui.horizontal_wrapped(|ui| {
                for (index, filter) in [
                    ArchiveFilter::All,
                    ArchiveFilter::Government,
                    ArchiveFilter::Opposition,
                    ArchiveFilter::Technocrat,
                ]
                .into_iter()
                .enumerate()
                {
                    let label = format!("{} {}", filter.label(), counts[index]);
                    if draw_segment_button(ui, &label, gov_ui.archive_filter == filter) {
                        gov_ui.archive_filter = filter;
                    }
                }
            });
            let query = gov_ui.archive_search.trim().to_lowercase();
            let mut filtered: Vec<&crate::cabinet::Politician> = player
                .politicians
                .iter()
                .filter(|person| {
                    let party = player
                        .parties
                        .iter()
                        .find(|party| party.id == person.party_id);
                    match gov_ui.archive_filter {
                        ArchiveFilter::Technocrat if person.party_id != "independent" => {
                            return false;
                        }
                        ArchiveFilter::Government
                            if !(person.ministry.is_some()
                                || party.is_some_and(|party| party.in_coalition)) =>
                        {
                            return false;
                        }
                        ArchiveFilter::Opposition
                            if !(person.party_id != "independent"
                                && party.is_some_and(|party| !party.in_coalition)) =>
                        {
                            return false;
                        }
                        _ => {}
                    }
                    if query.is_empty() {
                        return true;
                    }
                    let party_text = party
                        .map(|party| format!("{} {}", party.name, party.short_label()))
                        .unwrap_or_else(|| "tecnico indipendente".into())
                        .to_lowercase();
                    person.full_name().to_lowercase().contains(&query)
                        || person.ideology_label.to_lowercase().contains(&query)
                        || person.role_title.to_lowercase().contains(&query)
                        || person.birthplace.to_lowercase().contains(&query)
                        || party_text.contains(&query)
                })
                .collect();
            filtered.sort_by(|left, right| {
                let rank = |person: &crate::cabinet::Politician| -> u8 {
                    if person.ministry == Some(Ministry::HeadOfGovernment) {
                        0
                    } else if person.ministry.is_some() {
                        1
                    } else {
                        2
                    }
                };
                rank(left).cmp(&rank(right)).then_with(|| {
                    right
                        .competence
                        .partial_cmp(&left.competence)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            });
            if filtered.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nessun profilo politico corrisponde ai filtri selezionati.",
                    )
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            }
            for person in filtered {
                let role_badge = person
                    .ministry
                    .map(|ministry| ministry.short_label().to_string())
                    .unwrap_or_else(|| person.role_title.clone());
                let in_cabinet = person.ministry.is_some();
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if person.in_scandal {
                            crate::theme::ACCENT_CRIMSON
                        } else if in_cabinet {
                            crate::theme::BORDER_STRONG
                        } else {
                            crate::theme::BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(7, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_politician_portrait(ui, person, 46.0);
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .size(12.0)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    draw_party_pill(ui, &player, person);
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(role_badge).size(10.0).strong().color(
                                            if in_cabinet {
                                                crate::theme::ACCENT_BRASS
                                            } else {
                                                crate::theme::TEXT_SECONDARY
                                            },
                                        ),
                                    );
                                    ui.label(
                                        egui::RichText::new("·")
                                            .size(10.0)
                                            .color(crate::theme::TEXT_MUTED),
                                    );
                                    ui.label(
                                        egui::RichText::new(&person.ideology_label)
                                            .size(10.0)
                                            .color(crate::theme::TEXT_MUTED),
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Comp {:.0} · Car {:.0} · Int {:.0} · Lealtà {:.0}",
                                        person.competence,
                                        person.charisma,
                                        person.integrity,
                                        person.loyalty
                                    ))
                                    .size(9.5)
                                    .color(crate::theme::TEXT_MUTED),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Apri Dossier").clicked() {
                                        gov_ui.dossier = Some(person.id.clone());
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(3.0);
            }
        }
    }

    // Replacement / appointment modal with web candidate scoring.
    if let Some(ministry) = gov_ui.replace_ministry {
        let cost = cabinet::appoint_cost(&player.politicians, &player.parties, ministry);
        let incumbent = player
            .politicians
            .iter()
            .find(|person| person.ministry == Some(ministry))
            .cloned();
        let query = gov_ui.candidate_search.trim().to_lowercase();
        let candidates: Vec<crate::cabinet::Politician> =
            cabinet::replacement_candidates(&player.politicians, &player.parties, ministry)
                .into_iter()
                .filter(|person| {
                    if query.is_empty() {
                        return true;
                    }
                    let party_text = player
                        .parties
                        .iter()
                        .find(|party| party.id == person.party_id)
                        .map(|party| format!("{} {}", party.name, party.short_label()))
                        .unwrap_or_else(|| "tecnico indipendente".into())
                        .to_lowercase();
                    person.full_name().to_lowercase().contains(&query)
                        || person.ideology_label.to_lowercase().contains(&query)
                        || party_text.contains(&query)
                })
                .cloned()
                .collect();
        let mut close_modal = false;
        let ctx = ui.ctx().clone();
        egui::Window::new(format!("Nomina Ministeriale · {}", ministry.label()))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(520.0)
            .collapsible(false)
            .resizable(true)
            .show(&ctx, |ui| {
                ui.label(
                    egui::RichText::new(format!("Costo nomina: {:.0} CP", cost))
                        .size(10.5)
                        .strong()
                        .color(crate::theme::ACCENT_BRASS),
                );
                if let Some(incumbent) = &incumbent {
                    ui.horizontal(|ui| {
                        draw_politician_portrait(ui, incumbent, 40.0);
                        ui.vertical(|ui| {
                            ui.label(incumbent.full_name());
                            ui.label(
                                egui::RichText::new(format!(
                                    "Comp {:.0} · Lealtà {:.0}",
                                    incumbent.competence, incumbent.loyalty
                                ))
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                        if ui
                            .add_enabled(
                                is_gov,
                                egui::Button::new(format!(
                                    "Rimuovi Attuale ({:.0} CP)",
                                    if incumbent.in_scandal {
                                        2.0
                                    } else if player
                                        .parties
                                        .iter()
                                        .find(|party| { party.id == incumbent.party_id })
                                        .is_some_and(|party| {
                                            party.in_coalition && incumbent.loyalty >= 65.0
                                        })
                                    {
                                        6.0
                                    } else {
                                        4.0
                                    }
                                )),
                            )
                            .clicked()
                        {
                            pending = Some(GovAction::Dismiss(ministry));
                            close_modal = true;
                        }
                    });
                }
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut gov_ui.candidate_search)
                        .hint_text("Cerca candidato per nome, ideologia o partito...")
                        .desired_width(f32::INFINITY),
                );
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for person in &candidates {
                            let score =
                                cabinet::replacement_candidate_score(person, &player.parties);
                            egui::Frame::new()
                                .fill(crate::theme::BG_INPUT)
                                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                                .corner_radius(egui::CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        draw_politician_portrait(ui, person, 36.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    egui::RichText::new(person.full_name())
                                                        .size(11.5)
                                                        .strong()
                                                        .color(crate::theme::TEXT_PRIMARY),
                                                );
                                                draw_party_pill(ui, &player, person);
                                                if person.in_scandal {
                                                    ui.label(
                                                        egui::RichText::new("Scandalo")
                                                            .size(9.5)
                                                            .color(crate::theme::ACCENT_CRIMSON),
                                                    );
                                                }
                                            });
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} · Comp {:.0} · Score {:.1}",
                                                    person.ideology_label, person.competence, score
                                                ))
                                                .size(9.5)
                                                .color(crate::theme::TEXT_SECONDARY),
                                            );
                                            ui.horizontal_wrapped(|ui| {
                                                for trait_id in &person.traits {
                                                    draw_trait_pill(ui, *trait_id);
                                                }
                                            });
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .add_enabled(
                                                        is_gov,
                                                        egui::Button::new(format!(
                                                            "Nomina ({:.0} CP)",
                                                            cost
                                                        )),
                                                    )
                                                    .clicked()
                                                {
                                                    pending = Some(GovAction::Appoint(
                                                        ministry,
                                                        person.id.clone(),
                                                    ));
                                                    close_modal = true;
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(3.0);
                        }
                    });
                ui.separator();
                if ui.button("Chiudi").clicked() {
                    close_modal = true;
                }
            });
        if close_modal {
            gov_ui.replace_ministry = None;
        }
    }

    // Dossier modal.
    if let Some(person_id) = gov_ui.dossier.clone() {
        if let Some(person) = player
            .politicians
            .iter()
            .find(|person| person.id == person_id)
            .cloned()
        {
            let role_heading = if person.ministry == Some(Ministry::HeadOfGovernment) {
                player.leader_title.clone()
            } else if let Some(ministry) = person.ministry {
                ministry.label().to_string()
            } else {
                person.role_title.clone()
            };
            let party_name = player
                .parties
                .iter()
                .find(|party| party.id == person.party_id)
                .map(|party| party.name.clone())
                .unwrap_or_else(|| "Tecnico Indipendente".into());
            let mut close_dossier = false;
            let mut open_replace = None;
            let ctx = ui.ctx().clone();
            egui::Window::new("Dossier Istituzionale")
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(560.0)
                .collapsible(false)
                .resizable(true)
                .show(&ctx, |ui| {
                    ui.label(
                        egui::RichText::new("DOSSIER ISTITUZIONALE")
                            .size(9.5)
                            .strong()
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.horizontal(|ui| {
                        draw_politician_portrait(ui, &person, 88.0);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(person.full_name())
                                    .size(18.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(role_heading)
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(party_name)
                                        .size(10.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                draw_ideology_pill(ui, &person.ideology_label);
                            });
                            if person.ministry.is_some() || person.tenure_days > 0 {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {} · In carica: {}g",
                                        person.age, person.birthplace, person.tenure_days
                                    ))
                                    .size(10.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {}",
                                        person.age, person.birthplace
                                    ))
                                    .size(10.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            }
                        });
                    });
                    if person.in_scandal {
                        egui::Frame::new()
                            .fill(crate::theme::CRIMSON_SOFT)
                            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::same(7))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("SCANDALO IN CORSO")
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::ACCENT_CRIMSON),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        person.scandal_headline.clone().unwrap_or_else(|| {
                                            "Procedimento pubblico in corso sulla gestione dell’incarico.".into()
                                        }),
                                    )
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(229, 204, 204)),
                                );
                                if is_gov && person.ministry.is_some() {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("Chiedi Dimissioni").clicked() {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Dismiss,
                                            ));
                                        }
                                        if ui.button("Difendi in TV").clicked() {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Defend,
                                            ));
                                        }
                                        if ui.button("Commissione d’Inchiesta").clicked() {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Inquiry,
                                            ));
                                        }
                                    });
                                }
                            });
                    }
                    egui::Frame::new()
                        .fill(crate::theme::BG_INPUT)
                        .corner_radius(egui::CornerRadius::same(5))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(&person.bio)
                                    .size(11.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(&person.background)
                                    .size(10.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    ui.label(
                        egui::RichText::new("VALUTAZIONE PROFILO ISTITUZIONALE")
                            .size(9.5)
                            .strong()
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Competenza",
                        person.competence,
                        "Efficacia tecnica e gestione del dicastero",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Lealtà",
                        person.loyalty,
                        "Coesione con la linea dell’Esecutivo",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Carisma",
                        person.charisma,
                        "Impatto mediatico e consenso pubblico",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Integrità",
                        person.integrity,
                        "Resistenza a scandali e pressioni",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Ambizione",
                        person.ambition,
                        "Spinta personale e peso politico",
                        true,
                    );
                    for trait_id in &person.traits {
                        let meta = trait_meta(*trait_id);
                        let (bg, border, color, tone_label) = trait_style(meta.tone);
                        egui::Frame::new()
                            .fill(crate::theme::BG_INPUT)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(7, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(meta.label)
                                            .size(12.0)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            egui::Frame::new()
                                                .fill(bg)
                                                .corner_radius(egui::CornerRadius::same(3))
                                                .inner_margin(egui::Margin::symmetric(4, 0))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        egui::RichText::new(tone_label)
                                                            .size(8.5)
                                                            .strong()
                                                            .color(color),
                                                    );
                                                });
                                        },
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(meta.description)
                                        .size(10.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                ui.label(
                                    egui::RichText::new(meta.effects_summary)
                                        .size(10.0)
                                        .strong()
                                        .color(color),
                                );
                            });
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        let gov_ministry = if is_gov {
                            person
                                .ministry
                                .filter(|m| *m != Ministry::HeadOfGovernment)
                        } else {
                            None
                        };
                        if let Some(ministry) = gov_ministry {
                            if ui.button("Revoca Incarico").clicked() {
                                pending = Some(GovAction::Dismiss(ministry));
                            }
                            if ui.button("Sostituisci").clicked() {
                                open_replace = person.ministry;
                            }
                        }
                        if is_gov && person.ministry.is_none() {
                            egui::ComboBox::from_id_salt("dossier_quick_ministry")
                                .selected_text(
                                    ministry_meta(gov_ui.dossier_ministry).short_label,
                                )
                                .show_ui(ui, |ui| {
                                    for ministry in
                                        crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1)
                                    {
                                        ui.selectable_value(
                                            &mut gov_ui.dossier_ministry,
                                            ministry,
                                            ministry_meta(ministry).short_label,
                                        );
                                    }
                                });
                            if ui.button("Nomina").clicked() {
                                pending = Some(GovAction::Appoint(
                                    gov_ui.dossier_ministry,
                                    person.id.clone(),
                                ));
                            }
                        }
                        if ui.button("Chiudi Dossier").clicked() {
                            close_dossier = true;
                        }
                    });
                });
            if let Some(ministry) = open_replace {
                gov_ui.candidate_search.clear();
                gov_ui.replace_ministry = Some(ministry);
                close_dossier = true;
            }
            if close_dossier {
                gov_ui.dossier = None;
            }
        }
    }

    if let Some(action) = pending {
        let message = match action {
            GovAction::Appoint(ministry, id) => {
                let message = run_cabinet(&world.5, day, economies, Some(ministry), Some(id), news);
                gov_ui.replace_ministry = None;
                message
            }
            GovAction::Dismiss(ministry) => {
                let message = run_cabinet(&world.5, day, economies, Some(ministry), None, news);
                gov_ui.replace_ministry = None;
                message
            }
            GovAction::Recruit(preferred) => run_recruit(&world.5, day, economies, preferred, news),
            GovAction::Directive(directive) => {
                run_directive(&world.5, day, economies, directive, news)
            }
            GovAction::Scandal(id, choice) => {
                run_scandal(&world.5, day, economies, &id, choice, news)
            }
        };
        notice.message = message;
    }
}

#[allow(clippy::too_many_arguments)]
fn resource_dot(ui: &mut egui::Ui, color: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same(3),
        parse_hex_color(color, crate::theme::TEXT_SECONDARY),
    );
}

#[allow(clippy::too_many_arguments)]
fn economy_slider_row(
    ui: &mut egui::Ui,
    label: &str,
    hint: &str,
    value: f64,
    min: f64,
    max: f64,
    enabled: bool,
    value_text: String,
    value_color: egui::Color32,
) -> Option<f64> {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(&value_text)
                    .size(11.5)
                    .strong()
                    .color(value_color),
            );
        });
    });
    let mut next = value;
    let response = ui.add_enabled(
        enabled,
        egui::Slider::new(&mut next, min..=max)
            .step_by(0.5)
            .show_value(false),
    );
    ui.label(
        egui::RichText::new(hint)
            .size(11.0)
            .color(crate::theme::TEXT_MUTED),
    );
    if enabled && response.drag_stopped() && (next - value).abs() > 1e-9 {
        Some(next)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_economy(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    economy_ui: &mut EconomyUiState,
) {
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    if !is_player {
        match selected_economy {
            Some(economy) => {
                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
                ui.label(format!(
                    "Entrate {:.2} mld $ · Spese {:.2} mld $ · Interessi {:.2} mld $",
                    economy.monthly_revenue_b,
                    economy.monthly_expense_b,
                    economy.monthly_interest_b
                ));
            }
            None => {
                ui.label("Economia non ancora portata");
            }
        }
        opposition_notice(ui, world.5.player_government);
        return;
    }
    let Some(economy) = selected_economy else {
        ui.label("Economia non ancora portata");
        return;
    };
    let read_only = !world.5.player_government;
    if economy_ui.sub_tab != EconomySubTab::Chains {
        // Fiscal summary header (web EconomyPanel:71-114).
        ui.columns(3, |columns| {
            columns[0].label(
                egui::RichText::new("Entrate / mese")
                    .size(10.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            columns[0].label(
                egui::RichText::new(format!(
                    "+{}",
                    crate::economy::format_billions(economy.monthly_revenue_b)
                ))
                .size(15.0)
                .strong()
                .color(crate::theme::ACCENT_EMERALD),
            );
            columns[1].label(
                egui::RichText::new("Spese + Interessi")
                    .size(10.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            columns[1].label(
                egui::RichText::new(format!(
                    "-{}",
                    crate::economy::format_billions(
                        economy.monthly_expense_b + economy.monthly_interest_b
                    )
                ))
                .size(15.0)
                .strong()
                .color(crate::theme::ACCENT_CRIMSON),
            );
            columns[1].label(
                egui::RichText::new(format!(
                    "di cui interessi {}",
                    crate::economy::format_billions(economy.monthly_interest_b)
                ))
                .size(10.5)
                .color(crate::theme::TEXT_MUTED),
            );
            columns[2].label(
                egui::RichText::new("Saldo Mensile")
                    .size(10.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            columns[2].label(
                egui::RichText::new(crate::economy::format_signed_billions(
                    economy.monthly_balance_b,
                ))
                .size(15.0)
                .strong()
                .color(if economy.monthly_balance_b >= 0.0 {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_CRIMSON
                }),
            );
            columns[2].label(
                egui::RichText::new(format!(
                    "Cassa: {}",
                    crate::economy::format_billions(economy.treasury_b)
                ))
                .size(10.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
        });
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        for (tab, label) in [
            (EconomySubTab::Taxes, "Tasse"),
            (EconomySubTab::Spend, "Spesa"),
            (EconomySubTab::Chains, "Filiere"),
        ] {
            if ui
                .selectable_label(economy_ui.sub_tab == tab, label)
                .clicked()
            {
                economy_ui.sub_tab = tab;
            }
        }
    });
    if read_only && economy_ui.sub_tab != EconomySubTab::Chains {
        ui.label(
            egui::RichText::new(
                "Sei all’Opposizione: puoi monitorare i conti pubblici, ma solo il Governo può modificare tasse e spesa.",
            )
            .size(11.5)
            .color(crate::theme::ACCENT_AMBER),
        );
    }
    if economy_ui.sub_tab != EconomySubTab::Chains {
        ui.columns(3, |columns| {
            columns[0].label(
                egui::RichText::new("Debito Pubblico / PIL")
                    .size(11.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            columns[0].label(
                egui::RichText::new(format!("{:.1}%", economy.debt_to_gdp_pct))
                    .size(16.0)
                    .strong()
                    .color(if economy.debt_to_gdp_pct > 130.0 {
                        crate::theme::ACCENT_AMBER
                    } else {
                        crate::theme::TEXT_PRIMARY
                    }),
            );
            columns[1].label(
                egui::RichText::new("Spread Titoli di Stato")
                    .size(11.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            columns[1].label(
                egui::RichText::new(format!("{:.0} bps", economy.spread_bps))
                    .size(16.0)
                    .strong()
                    .color(if economy.spread_bps > 200.0 {
                        crate::theme::ACCENT_CRIMSON
                    } else {
                        egui::Color32::from_rgb(155, 192, 219)
                    }),
            );
            columns[2].label(
                egui::RichText::new("Bilancia Comm./mese")
                    .size(11.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            columns[2].label(
                egui::RichText::new(crate::economy::format_signed_billions(
                    economy.trade_balance_b,
                ))
                .size(15.0)
                .strong()
                .color(if economy.trade_balance_b >= 0.0 {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_CRIMSON
                }),
            );
        });
        ui.add_space(4.0);
    }
    match economy_ui.sub_tab {
        EconomySubTab::Taxes => {
            let rows: [(&str, &str, f64, f64, f64, &str, &str); 6] = [
                (
                    "IRPEF / Redditi",
                    "Colpisce Ceto Medio e Operai; principale fonte di gettito.",
                    economy.income_tax(),
                    10.0,
                    55.0,
                    "income",
                    "",
                ),
                (
                    "Imposte Imprese",
                    "Impatta Imprenditori, investimenti e crescita del PIL.",
                    economy.corporate_tax(),
                    8.0,
                    45.0,
                    "corporate",
                    "",
                ),
                (
                    "IVA / Consumi",
                    "Aumenta subito i prezzi (inflazione) e pesa sulle famiglie.",
                    economy.vat_tax(),
                    5.0,
                    30.0,
                    "vat",
                    "",
                ),
                (
                    "Accise Energia",
                    "Frena CO2 ma rincara bollette, trasporti e agricoltura.",
                    economy.energy_excise(),
                    0.0,
                    45.0,
                    "excise",
                    "",
                ),
                (
                    "Dazi Doganali",
                    "Protegge agricoltori e fabbriche locali ma aumenta inflazione.",
                    economy.tariffs(),
                    0.0,
                    40.0,
                    "tariffs",
                    "",
                ),
                (
                    "Patrimoniale Grandi Capitali",
                    "Gradita a Operai/Giovani, malvista dalla Finanza.",
                    economy.wealth_tax(),
                    0.0,
                    15.0,
                    "wealth",
                    "",
                ),
            ];
            for (label, hint, current, min, max, field, _) in rows {
                if let Some(next) = economy_slider_row(
                    ui,
                    label,
                    hint,
                    current,
                    min,
                    max,
                    !read_only,
                    format!("{current:.1}%"),
                    crate::theme::ACCENT_BRASS,
                ) {
                    notice.message = run_fiscal(
                        &world.0,
                        &world.2,
                        &world.4,
                        &world.5,
                        clock,
                        economies,
                        field,
                        next - current,
                        true,
                    );
                    evaluate_mandate_after_fiscal(world, economies, clock, news);
                }
            }
        }
        EconomySubTab::Spend => {
            let rows: [(&str, &str, f64, f64, f64, &str); 7] = [
                (
                    "Sanità Pubblica",
                    "Qualità ospedali, consenso Pensionati e Famiglie.",
                    economy.budget_healthcare(),
                    2.0,
                    13.0,
                    "healthcare",
                ),
                (
                    "Pensioni & Welfare",
                    "Rete sociale, consenso Pensionati e Operai.",
                    economy.budget_welfare(),
                    3.0,
                    19.0,
                    "welfare",
                ),
                (
                    "Istruzione & Università",
                    "Produttività futura, consenso Giovani.",
                    economy.budget_education(),
                    1.5,
                    9.0,
                    "education",
                ),
                (
                    "Infrastrutture & Trasporti",
                    "Moltiplicatore crescita PIL e logistica.",
                    economy.budget_infrastructure(),
                    1.0,
                    9.0,
                    "infrastructure",
                ),
                (
                    "Difesa & Sicurezza Nazionale",
                    "Forza militare, impegni NATO e industria difesa.",
                    economy.budget_defense(),
                    0.5,
                    10.0,
                    "defense",
                ),
                (
                    "Ricerca, Chip & Transizione Verde",
                    "Spinta Alta Tecnologia, tagli CO2 e Ambientalisti.",
                    economy.budget_research(),
                    0.5,
                    7.0,
                    "research",
                ),
                (
                    "Ordine Pubblico & Giustizia",
                    "Riduce disordini e stabilizza le istituzioni.",
                    economy.budget_security_value(),
                    0.5,
                    5.0,
                    "security",
                ),
            ];
            for (label, hint, current, min, max, field) in rows {
                let monthly_cost = (economy.gdp_b * (current / 100.0)) / 12.0;
                let value_text = format!(
                    "{current:.1}% ({}/m)",
                    crate::economy::format_billions(monthly_cost)
                );
                if let Some(next) = economy_slider_row(
                    ui,
                    label,
                    hint,
                    current,
                    min,
                    max,
                    !read_only,
                    value_text,
                    crate::theme::ACCENT_EMERALD,
                ) {
                    notice.message = run_fiscal(
                        &world.0,
                        &world.2,
                        &world.4,
                        &world.5,
                        clock,
                        economies,
                        field,
                        next - current,
                        false,
                    );
                    evaluate_mandate_after_fiscal(world, economies, clock, news);
                }
            }
        }
        EconomySubTab::Chains => {
            ui.label(
                egui::RichText::new(
                    "Le filiere sono interconnesse: la carenza di Energia o Gas & Petrolio riduce la produzione di Manifattura, Chip e Servizi e fa salire i prezzi.",
                )
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
            let input_names = |res: usize| -> String {
                crate::economy::RESOURCE_META[res]
                    .inputs
                    .iter()
                    .map(|(input, _)| crate::economy::RESOURCE_META[*input].name)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            for res in crate::economy::RESOURCE_ORDER {
                let meta = &crate::economy::RESOURCE_META[res];
                let bal = economy.resource(res);
                let global = world.0.prices[res];
                let ratio = if bal.demand > 0.0 {
                    bal.production / bal.demand
                } else {
                    1.0
                };
                let frame = egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if bal.shortage_pct > 8.0 {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_LG))
                    .inner_margin(egui::Margin::symmetric(10, 8));
                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        resource_dot(ui, meta.color);
                        ui.label(
                            egui::RichText::new(meta.name)
                                .size(12.5)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Prezzo {:.0}",
                                    bal.local_price_idx.round()
                                ))
                                .size(11.0)
                                .color(
                                    if bal.local_price_idx > 115.0 {
                                        crate::theme::ACCENT_CRIMSON
                                    } else {
                                        crate::theme::TEXT_SECONDARY
                                    },
                                ),
                            );
                            if bal.shortage_pct > 5.0 {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "CARENZA -{:.0}%",
                                        bal.shortage_pct
                                    ))
                                    .size(10.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(253, 164, 175)),
                                );
                            } else if bal.net_export > 0.0 {
                                ui.label(
                                    egui::RichText::new(format!("EXPORT +{:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(110, 231, 183)),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!("IMPORT {:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(190, 210, 227)),
                                );
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Prod: {:.0} / Dom: {:.0} {}",
                                bal.production, bal.demand, meta.unit
                            ))
                            .size(11.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("Mercato globale: {:.0}", global))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    });
                    let bar_width = (ui.available_width() - 2.0).max(1.0);
                    let (bar_rect, _) =
                        ui.allocate_exact_size(egui::vec2(bar_width, 5.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        bar_rect,
                        egui::CornerRadius::same(2),
                        egui::Color32::from_rgba_unmultiplied(148, 163, 184, 40),
                    );
                    let fraction = (ratio * 80.0).clamp(4.0, 100.0) / 100.0;
                    let mut fill = bar_rect;
                    fill.set_width(bar_rect.width() * fraction as f32);
                    let fill_color = if bal.shortage_pct > 8.0 {
                        egui::Color32::from_rgb(194, 93, 93)
                    } else {
                        parse_hex_color(meta.color, crate::theme::ACCENT_BRASS)
                    };
                    ui.painter()
                        .rect_filled(fill, egui::CornerRadius::same(2), fill_color);
                    let names = input_names(res);
                    let text = if names.is_empty() {
                        meta.description.to_string()
                    } else {
                        format!("Richiede: {names} · {}", meta.description)
                    };
                    ui.label(
                        egui::RichText::new(text)
                            .size(11.0)
                            .color(crate::theme::TEXT_MUTED),
                    );
                });
                ui.add_space(4.0);
            }
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn draw_tab_energy(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    match selected {
        Some(_) => match selected_economy {
            Some(economy) => {
                ui.label(format!(
                    "Riserva energia {:.2}",
                    economy.energy_reserve_ratio
                ));
                ui.label(format!(
                    "Prezzo elettricità {:.2}",
                    economy.electricity_price_idx
                ));
                if economy.building_plants() > 0 {
                    ui.label(format!("Cantieri {}", economy.building_plants()));
                }
            }
            None => {
                ui.label("Economia non ancora portata");
            }
        },
        None => {
            ui.label("Nessuna nazione selezionata");
        }
    }
    opposition_notice(ui, world.5.player_government);
    if world.5.player_government && selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        ui.horizontal(|ui| {
            for (label, kind) in [
                ("Solare", "solar"),
                ("Eolico", "wind"),
                ("Gas", "gas"),
                ("Idro", "hydro"),
                ("Carbone", "coal"),
                ("Nucleare", "nuclear"),
            ] {
                if ui.button(label).clicked() {
                    notice.message = run_plant(
                        &world.0, &world.2, &world.4, &world.5, clock, economies, kind,
                    );
                }
            }
        });
        if let Some(economy) = player_nation(economies) {
            let lines = economy.plant_lines();
            for (index, line) in lines.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(line);
                    if ui.button(format!("Dismetti {index}")).clicked() {
                        notice.message = run_decommission(
                            &world.0, &world.2, &world.4, &world.5, clock, economies, index,
                        );
                    }
                });
            }
        }
    }
}

fn draw_hemicycle(
    ui: &mut egui::Ui,
    parties: &[crate::cabinet::Party],
    total_seats: u32,
    forecast: Option<&crate::laws::VoteForecast>,
) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if forecast.is_some() {
                        "Proiezione Voto Parlamentare"
                    } else {
                        "Emiciclo Parlamentare"
                    })
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(forecast) = forecast {
                        ui.label(
                            egui::RichText::new(format!("{} Ast.", forecast.abstain_seats))
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} No", forecast.no_seats))
                                .size(11.0)
                                .strong()
                                .color(parse_hex_color("#e69494", crate::theme::ACCENT_CRIMSON)),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} Sì", forecast.yes_seats))
                                .size(11.0)
                                .strong()
                                .color(parse_hex_color("#8fd1a0", crate::theme::ACCENT_EMERALD)),
                        );
                    } else {
                        let coalition: u32 = parties
                            .iter()
                            .filter(|party| party.in_coalition)
                            .map(|party| party.seats)
                            .sum();
                        let threshold = total_seats / 2 + 1;
                        ui.label(
                            egui::RichText::new(format!(
                                "Maggioranza: {coalition} / {total_seats} (soglia {threshold})"
                            ))
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    }
                });
            });
            let stance_for = |party_id: &str| -> Option<crate::laws::VoteStance> {
                forecast.and_then(|forecast| {
                    forecast
                        .party_votes
                        .iter()
                        .find(|vote| vote.party_id == party_id)
                        .map(|vote| vote.stance)
                })
            };
            struct Dot {
                x: f32,
                y: f32,
                color: egui::Color32,
                party_name: String,
                stance: Option<crate::laws::VoteStance>,
            }
            let mut sorted: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted.sort_by(|a, b| {
                let key_a = a.econ_axis * 0.72 + a.social_axis * 0.28;
                let key_b = b.econ_axis * 0.72 + b.social_axis * 0.28;
                key_a.total_cmp(&key_b)
            });
            let visual_total = total_seats.clamp(60, 150);
            let mut seat_assignments: Vec<(
                egui::Color32,
                String,
                Option<crate::laws::VoteStance>,
            )> = Vec::new();
            let mut assigned = 0i64;
            let party_count = sorted.len();
            for (idx, party) in sorted.iter().enumerate() {
                let count = if idx + 1 == party_count {
                    (i64::from(visual_total) - assigned).max(0) as usize
                } else {
                    ((f64::from(party.seats) / f64::from(total_seats.max(1)))
                        * f64::from(visual_total))
                    .round() as usize
                };
                assigned += count as i64;
                let stance = stance_for(&party.id);
                let color = if forecast.is_some() {
                    match stance {
                        Some(crate::laws::VoteStance::Yes) => {
                            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD)
                        }
                        Some(crate::laws::VoteStance::No) => {
                            parse_hex_color("#cf6464", crate::theme::ACCENT_CRIMSON)
                        }
                        _ => parse_hex_color("#7c8896", crate::theme::TEXT_SECONDARY),
                    }
                } else {
                    parse_hex_color(&party.display_color(), crate::theme::ACCENT_BRASS)
                };
                for _ in 0..count {
                    seat_assignments.push((color, party.name.clone(), stance));
                }
            }
            let rows = 6usize;
            let cx = 180.0f32;
            let cy = 160.0f32;
            let r_min = 70.0f32;
            let r_max = 144.0f32;
            let radii: Vec<f32> = (0..rows)
                .map(|i| r_min + (i as f32 / (rows - 1) as f32) * (r_max - r_min))
                .collect();
            let total_radius: f32 = radii.iter().sum();
            let mut row_counts: Vec<i64> = radii
                .iter()
                .map(|r| {
                    (((r / total_radius) * seat_assignments.len() as f32).round() as i64).max(6)
                })
                .collect();
            let diff = seat_assignments.len() as i64 - row_counts.iter().sum::<i64>();
            if let Some(last) = row_counts.last_mut() {
                *last += diff;
            }
            let mut positions: Vec<(f32, f32, f32, f32)> = Vec::new();
            for row in 0..rows {
                let count = row_counts[row].max(1) as usize;
                let radius = radii[row];
                for i in 0..count {
                    let t = if count == 1 {
                        0.5
                    } else {
                        i as f32 / (count - 1) as f32
                    };
                    let angle = std::f32::consts::PI * (1.0 - t);
                    positions.push((
                        angle,
                        radius,
                        cx + radius * angle.cos(),
                        cy - radius * angle.sin(),
                    ));
                }
            }
            positions.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.total_cmp(&b.1)));
            positions.truncate(seat_assignments.len());
            let dots: Vec<Dot> = positions
                .iter()
                .zip(seat_assignments.iter())
                .map(|(pos, assignment)| Dot {
                    x: pos.2,
                    y: pos.3,
                    color: assignment.0,
                    party_name: assignment.1.clone(),
                    stance: assignment.2,
                })
                .collect();
            let width = ui.available_width().max(120.0);
            let logical_h = 174.0f32;
            let scale = (width / 360.0).min(162.0 / logical_h);
            let draw_size = egui::vec2(360.0 * scale, logical_h * scale);
            let (rect, response) = ui.allocate_exact_size(draw_size, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let to_screen =
                |x: f32, y: f32| egui::pos2(rect.left() + x * scale, rect.top() + y * scale);
            // Background dashed semicircle (web: M 30 160 A 150 150 0 0 1 330 160).
            let arc_color = egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36);
            let mut angle = std::f32::consts::PI;
            while angle > 0.0 {
                let end = (angle - 0.035).max(0.0);
                let p1 = to_screen(180.0 + 150.0 * angle.cos(), 160.0 - 150.0 * angle.sin());
                let p2 = to_screen(180.0 + 150.0 * end.cos(), 160.0 - 150.0 * end.sin());
                painter.line_segment([p1, p2], egui::Stroke::new(1.0 * scale, arc_color));
                angle -= 0.085;
            }
            let mut hover_text: Option<String> = None;
            if let Some(pointer) = response.hover_pos() {
                for dot in &dots {
                    let center = to_screen(dot.x, dot.y);
                    if center.distance(pointer) <= 5.0 * scale {
                        hover_text = Some(format!(
                            "{}{}",
                            dot.party_name,
                            dot.stance
                                .map(|stance| format!(" ({})", stance.name_it()))
                                .unwrap_or_default()
                        ));
                        break;
                    }
                }
            }
            for dot in &dots {
                let center = to_screen(dot.x, dot.y);
                let color = egui::Color32::from_rgba_unmultiplied(
                    dot.color.r(),
                    dot.color.g(),
                    dot.color.b(),
                    237,
                );
                painter.circle_filled(center, (3.9 * scale).max(1.4), color);
            }
            let verdict = match forecast {
                Some(forecast) => {
                    if forecast.will_pass {
                        "APPROVATA"
                    } else {
                        "RESPINTA"
                    }
                }
                None => "",
            };
            if forecast.is_some() {
                let color = if forecast.is_some_and(|forecast| forecast.will_pass) {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_CRIMSON
                };
                painter.text(
                    to_screen(180.0, 141.0),
                    egui::Align2::CENTER_CENTER,
                    verdict,
                    egui::FontId::proportional((15.5 * scale).max(7.0)),
                    color,
                );
                painter.text(
                    to_screen(180.0, 157.0),
                    egui::Align2::CENTER_CENTER,
                    "STIMA ESITO AULA",
                    egui::FontId::proportional((9.2 * scale).max(5.0)),
                    color,
                );
            } else {
                painter.text(
                    to_screen(180.0, 141.0),
                    egui::Align2::CENTER_CENTER,
                    total_seats.to_string(),
                    egui::FontId::proportional((20.0 * scale).max(8.0)),
                    crate::theme::TEXT_PRIMARY,
                );
                painter.text(
                    to_screen(180.0, 157.0),
                    egui::Align2::CENTER_CENTER,
                    "SEGGI TOTALI",
                    egui::FontId::proportional((9.2 * scale).max(5.0)),
                    crate::theme::TEXT_MUTED,
                );
            }
            if let Some(text) = hover_text {
                response.on_hover_text(text);
            }
            // Party chips sorted by seats descending.
            let mut sorted_parties: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted_parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
            ui.horizontal_wrapped(|ui| {
                for party in sorted_parties {
                    let party_color =
                        parse_hex_color(&party.display_color(), crate::theme::ACCENT_BRASS);
                    let stance = stance_for(&party.id);
                    let (bg, border) = match stance {
                        Some(crate::laws::VoteStance::Yes) => (
                            egui::Color32::from_rgba_unmultiplied(110, 168, 125, 41),
                            egui::Color32::from_rgba_unmultiplied(110, 168, 125, 122),
                        ),
                        Some(crate::laws::VoteStance::No) => (
                            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 41),
                            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122),
                        ),
                        Some(crate::laws::VoteStance::Abstain) => (
                            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 36),
                            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 87),
                        ),
                        None if party.is_player_party => (
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41),
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128),
                        ),
                        None => (
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 20),
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                        ),
                    };
                    egui::Frame::new()
                        .fill(bg)
                        .stroke(egui::Stroke::new(1.0, border))
                        .corner_radius(egui::CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 8.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter()
                                    .circle_filled(dot_rect.center(), 4.0, party_color);
                                ui.label(
                                    egui::RichText::new(party.short_label())
                                        .size(11.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(party.seats.to_string())
                                        .size(11.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                if let Some(stance) = stance {
                                    let color = match stance {
                                        crate::laws::VoteStance::Yes => "#8fd1a0",
                                        crate::laws::VoteStance::No => "#e69494",
                                        crate::laws::VoteStance::Abstain => "#b4bfcb",
                                    };
                                    ui.label(
                                        egui::RichText::new(stance.label())
                                            .size(9.5)
                                            .strong()
                                            .color(parse_hex_color(
                                                color,
                                                crate::theme::TEXT_SECONDARY,
                                            )),
                                    );
                                } else if party.in_coalition {
                                    ui.label(
                                        egui::RichText::new("GOV")
                                            .size(9.5)
                                            .strong()
                                            .color(egui::Color32::from_rgb(223, 208, 166)),
                                    );
                                }
                            });
                        });
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_politics(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    politics_ui: &mut PoliticsUiState,
) {
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    if !is_player {
        ui.label("Seleziona la tua nazione per aprire la scheda Politica.");
        opposition_notice(ui, world.5.player_government);
        return;
    }
    ui.horizontal(|ui| {
        for tab in PoliticsSubTab::ALL {
            if ui
                .selectable_label(politics_ui.tab == tab, tab.label())
                .clicked()
            {
                politics_ui.tab = tab;
            }
        }
    });
    ui.separator();
    let Some(nation) = player_nation(economies) else {
        ui.label("Nazione non trovata");
        return;
    };
    let government = world.5.player_government;
    let forecast = if politics_ui.tab == PoliticsSubTab::Laws {
        let selected_law = crate::laws::catalog()
            .iter()
            .find(|law| law.id == politics_ui.selected_law)
            .unwrap_or(&crate::laws::catalog()[0]);
        let boost = if politics_ui.use_concessions {
            0.25
        } else {
            0.0
        };
        Some(crate::laws::forecast_votes(&nation, selected_law, boost))
    } else {
        None
    };
    if matches!(
        politics_ui.tab,
        PoliticsSubTab::Situation | PoliticsSubTab::Laws
    ) {
        draw_hemicycle(ui, &nation.parties, nation.total_seats, forecast.as_ref());
        ui.add_space(6.0);
    }
    match politics_ui.tab {
        PoliticsSubTab::Situation => {
            ui.columns(3, |columns| {
                for (index, (label, value, color)) in [
                    (
                        "CAPITALE POLITICO",
                        format!("{:.0}/100", nation.political_capital.round()),
                        parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
                    ),
                    (
                        "CONSENSO",
                        format!("{:.0}%", nation.approval_pct),
                        if nation.approval_pct >= 45.0 {
                            parse_hex_color("#84c294", crate::theme::ACCENT_EMERALD)
                        } else {
                            parse_hex_color("#e07b7b", crate::theme::ACCENT_CRIMSON)
                        },
                    ),
                    (
                        "PROSSIME ELEZIONI",
                        String::new(),
                        crate::theme::TEXT_PRIMARY,
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    egui::Frame::new()
                        .fill(crate::theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(&mut columns[index], |ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .size(10.0)
                                    .strong()
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            if label == "PROSSIME ELEZIONI" {
                                let days = nation.next_election_day.saturating_sub(clock.day);
                                ui.label(
                                    egui::RichText::new(format!("{days}g"))
                                        .size(14.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(format_sim_date(nation.next_election_day))
                                        .size(10.0)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(value).size(18.0).strong().color(color),
                                );
                            }
                        });
                }
            });
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Partiti in Parlamento")
                            .size(12.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    let mut parties: Vec<&crate::cabinet::Party> = nation.parties.iter().collect();
                    parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
                    for party in parties {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 23, 158))
                            .stroke(egui::Stroke::new(
                                1.0,
                                if party.is_player_party {
                                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128)
                                } else {
                                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36)
                                },
                            ))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(9, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(10.0, 10.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        dot_rect.center(),
                                        5.0,
                                        parse_hex_color(
                                            &party.display_color(),
                                            crate::theme::ACCENT_BRASS,
                                        ),
                                    );
                                    ui.vertical(|ui| {
                                        let name = if party.is_player_party {
                                            format!("{} (TU)", party.name)
                                        } else {
                                            party.name.clone()
                                        };
                                        ui.label(
                                            egui::RichText::new(name)
                                                .size(12.5)
                                                .strong()
                                                .color(crate::theme::TEXT_PRIMARY),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} · Sondaggi: {:.1}%",
                                                if party.in_coalition {
                                                    "Coalizione di Governo"
                                                } else {
                                                    "Opposizione"
                                                },
                                                party.support_pct
                                            ))
                                            .size(11.0)
                                            .color(crate::theme::TEXT_SECONDARY),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} seggi",
                                                    party.seats
                                                ))
                                                .size(13.0)
                                                .strong()
                                                .color(crate::theme::TEXT_PRIMARY),
                                            );
                                        },
                                    );
                                });
                            });
                    }
                });
        }
        PoliticsSubTab::Laws => {
            let selected_law = crate::laws::catalog()
                .iter()
                .find(|law| law.id == politics_ui.selected_law)
                .unwrap_or(&crate::laws::catalog()[0]);
            let forecast_ref = forecast.as_ref().expect("forecast computed for laws");
            let active_ids = &nation.law_ids;
            let active = active_ids.iter().any(|id| id == selected_law.id);
            let exclusive_blocked = selected_law
                .exclusive_with()
                .iter()
                .any(|other| active_ids.iter().any(|id| id == other));
            let alliance_blocked = selected_law
                .required_alliance()
                .is_some_and(|alliance| !nation.has_alliance(alliance));
            let cost = selected_law.political_cost()
                + if politics_ui.use_concessions {
                    10.0
                } else {
                    0.0
                };
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(
                    1.0,
                    if forecast_ref.will_pass {
                        egui::Color32::from_rgba_unmultiplied(110, 168, 125, 117)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122)
                    },
                ))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(selected_law.title)
                                    .size(13.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            ui.label(
                                egui::RichText::new(format!("CP: {cost:.0}"))
                                    .size(11.0)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                        });
                    });
                    ui.label(
                        egui::RichText::new(selected_law.description)
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    for effect in selected_law.effects_summary.iter() {
                        ui.label(
                            egui::RichText::new(format!("• {effect}"))
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    }
                    ui.checkbox(
                        &mut politics_ui.use_concessions,
                        "Negozia emendamenti e concessioni in aula (+10 CP, -$3B cassa → spinge i partiti indecisi verso il SÌ)",
                    );
                    if let Some(alliance) = selected_law.required_alliance() {
                        if alliance_blocked {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Richiede l’appartenenza all’alleanza {alliance}."
                                ))
                                .size(11.0)
                                .color(crate::theme::ACCENT_AMBER),
                            );
                        }
                    }
                    if exclusive_blocked {
                        ui.label(
                            egui::RichText::new(
                                "Incompatibile con una legge già in vigore.",
                            )
                            .size(11.0)
                            .color(crate::theme::ACCENT_AMBER),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(if forecast_ref.will_pass {
                                format!(
                                    "Prevista approvazione ({} Sì vs {} No)",
                                    forecast_ref.yes_seats, forecast_ref.no_seats
                                )
                            } else {
                                format!(
                                    "Rischio bocciatura ({} Sì vs {} No)",
                                    forecast_ref.yes_seats, forecast_ref.no_seats
                                )
                            })
                            .size(12.0)
                            .strong()
                            .color(if forecast_ref.will_pass {
                                parse_hex_color("#8fd1a0", crate::theme::ACCENT_EMERALD)
                            } else {
                                parse_hex_color("#e69494", crate::theme::ACCENT_CRIMSON)
                            }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let can_propose = government
                                && !active
                                && !exclusive_blocked
                                && !alliance_blocked
                                && nation.political_capital >= cost;
                            let label = if active {
                                "Già in Vigore"
                            } else {
                                "Porta al Voto"
                            };
                            if ui
                                .add_enabled(can_propose, egui::Button::new(label))
                                .clicked()
                            {
                                let mut nations = player_nations(economies);
                                let result = crate::laws::propose_with_state(
                                    &mut nations,
                                    government,
                                    selected_law.id,
                                    politics_ui.use_concessions,
                                    &mut world.4,
                                    clock.day,
                                );
                                match result {
                                    Ok(outcome) => {
                                        let verdict = if outcome.passed {
                                            "APPROVATA"
                                        } else {
                                            "RESPINTA"
                                        };
                                        let summary = format!(
                                            "{} · {} Sì / {} No / {} Ast.",
                                            verdict,
                                            outcome.forecast.yes_seats,
                                            outcome.forecast.no_seats,
                                            outcome.forecast.abstain_seats
                                        );
                                        politics_ui.last_vote =
                                            Some(format!("{summary} — {}", outcome.message));
                                        notice.message = outcome.message;
                                        news.push_drafts(&outcome.news);
                                        write_back(economies, &nations);
                                        let had_outcome = world.7.outcome.is_some();
                                        if let Some(nation) = player_nation(economies) {
                                            mandate::evaluate(
                                                &mut world.7,
                                                &nation,
                                                &world.5,
                                                clock.day,
                                                clock.is_month_end(),
                                            );
                                        }
                                        push_outcome_if_new(
                                            news,
                                            world,
                                            had_outcome,
                                            clock.day,
                                        );
                                    }
                                    Err(message) => notice.message = message,
                                }
                            }
                        });
                    });
                });
            if let Some(last_vote) = &politics_ui.last_vote {
                ui.label(
                    egui::RichText::new(last_vote)
                        .size(11.5)
                        .strong()
                        .color(crate::theme::ACCENT_BRASS),
                );
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(politics_ui.category.is_none(), "Tutte")
                    .clicked()
                {
                    politics_ui.category = None;
                }
                for (index, category) in crate::laws::Category::ALL.iter().enumerate() {
                    if ui
                        .selectable_label(politics_ui.category == Some(index), category.label())
                        .clicked()
                    {
                        politics_ui.category = Some(index);
                    }
                }
            });
            for law in crate::laws::catalog() {
                if let Some(filter) = politics_ui.category {
                    if law.category() != crate::laws::Category::ALL[filter] {
                        continue;
                    }
                }
                let is_active = active_ids.iter().any(|id| id == law.id);
                let is_selected = law.id == selected_law.id;
                let blocked = law
                    .exclusive_with()
                    .iter()
                    .any(|other| active_ids.iter().any(|id| id == other))
                    || law
                        .required_alliance()
                        .is_some_and(|alliance| !nation.has_alliance(alliance));
                let fill = if is_selected {
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 36)
                } else {
                    egui::Color32::from_rgba_unmultiplied(14, 18, 23, 153)
                };
                let stroke = if is_selected {
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 133)
                } else if is_active {
                    egui::Color32::from_rgba_unmultiplied(110, 168, 125, 97)
                } else {
                    egui::Color32::from_rgba_unmultiplied(148, 163, 184, 36)
                };
                egui::Frame::new()
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0, stroke))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(9, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let text_color = if blocked {
                                crate::theme::TEXT_MUTED
                            } else {
                                crate::theme::TEXT_PRIMARY
                            };
                            if ui
                                .selectable_label(
                                    is_selected,
                                    egui::RichText::new(law.title).size(12.5).color(text_color),
                                )
                                .clicked()
                            {
                                politics_ui.selected_law = law.id.to_string();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if is_active {
                                        ui.label(
                                            egui::RichText::new("ATTIVA")
                                                .size(10.5)
                                                .strong()
                                                .color(crate::theme::ACCENT_EMERALD),
                                        );
                                    } else {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{:.0} CP",
                                                law.political_cost()
                                            ))
                                            .size(11.0)
                                            .color(crate::theme::TEXT_MUTED),
                                        );
                                    }
                                },
                            );
                        });
                    });
            }
        }
        PoliticsSubTab::Groups => {
            let strikes: Vec<(String, u32)> = nation
                .active_strikes()
                .iter()
                .map(|strike| {
                    (
                        crate::economy::strike_sector_for(strike).to_string(),
                        strike.days_left,
                    )
                })
                .collect();
            if !strikes.is_empty() {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(244, 63, 94, 36))
                    .stroke(egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(244, 63, 94, 102),
                    ))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Scioperi Attivi ({})",
                                strikes.len()
                            ))
                            .size(12.0)
                            .strong()
                            .color(parse_hex_color("#fda4af", crate::theme::ACCENT_CRIMSON)),
                        );
                        for (sector, days_left) in strikes {
                            ui.label(
                                egui::RichText::new(format!(
                                    "• Settore {sector} — ancora {days_left} giorni (riduce produzione e gettito)"
                                ))
                                .size(11.5)
                                .color(parse_hex_color("#fecdd3", crate::theme::TEXT_PRIMARY)),
                            );
                        }
                    });
            }
            for group in &nation.social_groups {
                let meta = crate::economy::social_group_meta(group.id);
                let approval_color = if group.approval >= 55.0 {
                    parse_hex_color("#84c294", crate::theme::ACCENT_EMERALD)
                } else if group.approval >= 38.0 {
                    parse_hex_color("#dec084", crate::theme::ACCENT_AMBER)
                } else {
                    parse_hex_color("#e07b7b", crate::theme::ACCENT_CRIMSON)
                };
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(meta.name)
                                    .size(13.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("({}% elettorato)", group.share_pct))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:.0}%", group.approval))
                                            .size(14.0)
                                            .strong()
                                            .color(approval_color),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Rischio sciopero: {:.0}%",
                                            group.strike_risk.round()
                                        ))
                                        .size(11.5)
                                        .color(
                                            if group.strike_risk > 50.0 {
                                                parse_hex_color(
                                                    "#e69494",
                                                    crate::theme::ACCENT_CRIMSON,
                                                )
                                            } else {
                                                crate::theme::TEXT_SECONDARY
                                            },
                                        ),
                                    );
                                },
                            );
                        });
                        let width = (ui.available_width() - 2.0).max(1.0);
                        let (bar_rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, 5.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            bar_rect,
                            egui::CornerRadius::same(2),
                            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 40),
                        );
                        let fraction = group.approval.clamp(2.0, 100.0) / 100.0;
                        let mut fill = bar_rect;
                        fill.set_width(bar_rect.width() * fraction as f32);
                        ui.painter().rect_filled(
                            fill,
                            egui::CornerRadius::same(2),
                            parse_hex_color(meta.color, crate::theme::ACCENT_BRASS),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Priorità: {}", meta.priority_label))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Potere d’acquisto: {:.0}",
                                            group.disposable_income_idx.round()
                                        ))
                                        .size(11.0)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                },
                            );
                        });
                    });
            }
        }
        PoliticsSubTab::Elections => {
            ui.label(format!(
                "Campagna slancio {:.1} fondi {:.1} cred {:.0}",
                world.5.momentum, world.5.funds_m, world.5.credibility
            ));
            for action in crate::campaign::CampaignAction::ALL {
                if ui.button(action.title()).clicked() {
                    notice.message = run_campaign_action(&mut world.5, clock, economies, action);
                }
            }
            if world.5.player_government && ui.button("Elezioni anticipate").clicked() {
                notice.message = run_snap_election(&mut world.5, clock, economies);
            }
            if !world.5.player_government {
                for action in crate::politics::OppositionAction::ALL {
                    if ui.button(action.title()).clicked() {
                        notice.message =
                            run_opposition_action(&mut world.5, clock, economies, news, action);
                    }
                }
            }
        }
    }
    opposition_notice(ui, government);
}

fn player_nations(economies: &Query<(&Nation, &mut NationEconomy)>) -> Vec<NationEconomy> {
    economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect()
}
fn draw_eu_federation_card(ui: &mut egui::Ui, diplomacy: &DiplomacyState, player: &NationEconomy) {
    if !player.has_alliance("UE") {
        return;
    }
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(30, 46, 68, 120))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(125, 156, 181, 122),
        ))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if diplomacy.eu_federated {
                        "Federazione Europea Proclamata!"
                    } else {
                        "Progetto Federazione Europea"
                    })
                    .size(12.5)
                    .strong()
                    .color(egui::Color32::from_rgb(212, 226, 238)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{:.0}%",
                            diplomacy.eu_federation_progress.round()
                        ))
                        .size(13.0)
                        .strong()
                        .color(egui::Color32::from_rgb(223, 208, 166)),
                    );
                });
            });
            ui.add(
                egui::ProgressBar::new(
                    (diplomacy.eu_federation_progress / 100.0).clamp(0.0, 1.0) as f32,
                )
                .desired_height(6.0)
                .fill(crate::theme::ACCENT_BRASS),
            );
            ui.label(
                egui::RichText::new(if diplomacy.eu_federated {
                    "Mercato unico integrato, difesa comune e debito federale attivo: spread ridotto e crescita PIL potenziata!"
                } else {
                    "Approva i trattati UE in Parlamento, convoca Vertici Capi di Governo o fai pressione sui partner UE per raggiungere il 100%."
                })
                .size(11.0)
                .color(egui::Color32::from_rgb(196, 205, 214)),
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_world(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    inspector_tab: &mut InspectorTab,
    _selected: Option<&Nation>,
    _selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    world_ui: &mut WorldUiState,
) {
    let player_iso = player_iso();
    let nations = nation_slice(economies);
    let Some(player) = nations
        .iter()
        .find(|nation| nation.iso_num == player_iso)
        .cloned()
    else {
        ui.label("Nazione giocatore assente");
        return;
    };
    let incoming: Vec<_> = world
        .4
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso)
        .cloned()
        .collect();
    if !incoming.is_empty() {
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(201, 157, 80, 36))
            .stroke(egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 115),
            ))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} proposte diplomatiche estere in attesa di risposta",
                        incoming.len()
                    ))
                    .size(11.5)
                    .strong()
                    .color(egui::Color32::from_rgb(239, 224, 184)),
                );
                let mut accepted: Option<(String, bool)> = None;
                for proposal in &incoming {
                    ui.horizontal(|ui| {
                        ui.label(&proposal.title);
                        if ui.button("Accetta").clicked() {
                            accepted = Some((proposal.id.clone(), true));
                        }
                        if ui.button("Rifiuta").clicked() {
                            accepted = Some((proposal.id.clone(), false));
                        }
                    });
                }
                if let Some((id, accept)) = accepted {
                    answer_proposal(
                        &mut world.4,
                        &mut world.3,
                        &world.2,
                        &world.5,
                        clock,
                        economies,
                        &id,
                        accept,
                        news,
                    );
                }
            });
    }
    draw_eu_federation_card(ui, &world.4, &player);
    if !world.2.fronts.is_empty() {
        ui.label(
            egui::RichText::new(format!(
                "Conflitti Attivi nel Mondo ({})",
                world.2.fronts.len()
            ))
            .size(11.5)
            .strong()
            .color(parse_hex_color("#f0b8b8", crate::theme::ACCENT_CRIMSON)),
        );
    }
    // 3 KPI cards (web DiplomacyPanel:745-786).
    ui.columns(3, |columns| {
        for (index, (label, value, color)) in [
            (
                "ACCORDI COMM.",
                player.partner_isos().len().to_string(),
                egui::Color32::from_rgb(125, 156, 181),
            ),
            (
                "PARTNER ENERGIA",
                player.energy_partner_isos().len().to_string(),
                egui::Color32::from_rgb(201, 157, 80),
            ),
            (
                "SANZIONI ATTIVE",
                world.3.sanctions_by(player_iso).len().to_string(),
                crate::theme::ACCENT_CRIMSON,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(&mut columns[index], |ui| {
                    ui.label(
                        egui::RichText::new(label)
                            .size(10.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    ui.label(egui::RichText::new(value).size(16.0).strong().color(color));
                });
        }
    });
    ui.add(
        egui::TextEdit::singleline(&mut world_ui.search)
            .hint_text("Cerca una nazione (es. Germania, USA, Cina, Ucraina)...")
            .desired_width(f32::INFINITY),
    );
    ui.horizontal(|ui| {
        for filter in WorldFilter::ALL {
            if ui
                .selectable_label(world_ui.filter == filter, filter.label())
                .clicked()
            {
                world_ui.filter = filter;
            }
        }
    });
    let q = world_ui.search.trim().to_lowercase();
    let mut rows: Vec<(&NationEconomy, i64, i64, bool, bool, bool, bool)> = nations
        .iter()
        .filter(|nation| nation.iso_num != player_iso)
        .filter_map(|nation| {
            if !q.is_empty()
                && !nation.name.to_lowercase().contains(&q)
                && !nation.continent.to_lowercase().contains(&q)
            {
                return None;
            }
            let rel = world.3.relation(player_iso, &nation.iso_num);
            let at_war = world.2.at_war(player_iso, &nation.iso_num);
            let has_trade = player.trades_with(&nation.iso_num);
            let has_energy = player
                .energy_partner_isos()
                .iter()
                .any(|iso| iso == &nation.iso_num);
            let treaties = world
                .4
                .treaties
                .iter()
                .filter(|treaty| {
                    treaty.active
                        && ((treaty.a == player_iso && treaty.b == nation.iso_num)
                            || (treaty.a == nation.iso_num && treaty.b == player_iso))
                })
                .count();
            let sanctioned = world.3.sanctions_against(player_iso, &nation.iso_num);
            let keep = match world_ui.filter {
                WorldFilter::Major => nation.is_major,
                WorldFilter::Allies => {
                    rel >= 40.0
                        || has_trade
                        || treaties > 0
                        || nation
                            .alliances
                            .iter()
                            .any(|alliance| player.has_alliance(alliance))
                }
                WorldFilter::Rivals => rel < -15.0 || at_war || sanctioned,
                WorldFilter::All => true,
            };
            keep.then_some((
                nation,
                rel.round() as i64,
                treaties as i64,
                at_war,
                has_trade,
                has_energy,
                sanctioned,
            ))
        })
        .collect();
    rows.sort_by(|a, b| b.0.gdp_b.total_cmp(&a.0.gdp_b));
    rows.truncate(60);
    let can_gov_act = world.5.player_government;
    let mut pending_action: Option<(String, crate::foreign::ForeignAction)> = None;
    let mut pending_select: Option<(String, bool)> = None;
    for (nation, rel, treaties, at_war, has_trade, has_energy, sanctioned) in rows {
        let iso = nation.iso_num.clone();
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(22, 28, 35, 235))
            .stroke(egui::Stroke::new(
                1.0,
                if at_war {
                    egui::Color32::from_rgba_unmultiplied(194, 93, 93, 140)
                } else {
                    crate::theme::BORDER_SUBTLE
                },
            ))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let rel_color = if at_war {
                        parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON)
                    } else if rel >= 40 {
                        parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD)
                    } else if rel >= 0 {
                        crate::theme::TEXT_SECONDARY
                    } else {
                        parse_hex_color("#c97272", crate::theme::ACCENT_CRIMSON)
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(&nation.name)
                                    .size(13.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        pending_select = Some((iso.clone(), false));
                    }
                    ui.label(
                        egui::RichText::new(format!(
                            "PIL {} · {}",
                            crate::economy::format_billions(nation.gdp_b),
                            nation
                                .bloc
                                .map(|bloc| bloc.label().to_string())
                                .unwrap_or_else(|| if nation.alliances.is_empty() {
                                    nation.continent.clone()
                                } else {
                                    nation.alliances.join(", ")
                                })
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(if at_war {
                                "IN GUERRA".to_string()
                            } else {
                                format!("{}{rel}", if rel >= 0 { "+" } else { "" })
                            })
                            .size(13.0)
                            .strong()
                            .color(rel_color),
                        );
                    });
                });
                ui.horizontal(|ui| {
                    if treaties > 0 {
                        ui.label(
                            egui::RichText::new(format!("{treaties}T"))
                                .size(9.5)
                                .strong()
                                .color(egui::Color32::from_rgb(223, 208, 166)),
                        );
                    }
                    if has_trade {
                        ui.label(
                            egui::RichText::new("Comm.")
                                .size(10.0)
                                .color(egui::Color32::from_rgb(125, 156, 181)),
                        );
                    }
                    if has_energy {
                        ui.label(
                            egui::RichText::new("Energia")
                                .size(10.0)
                                .color(egui::Color32::from_rgb(201, 157, 80)),
                        );
                    }
                    if sanctioned {
                        ui.label(
                            egui::RichText::new("Sanzionata")
                                .size(10.0)
                                .strong()
                                .color(crate::theme::ACCENT_CRIMSON),
                        );
                    }
                });
                if can_gov_act && !at_war {
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("Dialogo").clicked() {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::Improve));
                        }
                        if !has_trade && ui.small_button("Accordo").clicked() {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::TradeDeal));
                        }
                        if !has_energy && ui.small_button("Energia").clicked() {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::EnergyDeal));
                        }
                        if ui.small_button("Trattati").clicked() {
                            pending_select = Some((iso.clone(), true));
                        }
                        if ui.small_button("Vertice").clicked() {
                            pending_select = Some((iso.clone(), true));
                        }
                    });
                }
            });
    }
    if let Some((iso, open_diplomacy)) = pending_select {
        focus.selected = Some(iso);
        if open_diplomacy {
            *inspector_tab = InspectorTab::Diplomacy;
        }
    }
    if let Some((target, action)) = pending_action {
        let message = run_foreign_action(
            &mut world.3,
            &mut world.2,
            &mut world.4,
            &world.5,
            economies,
            &target,
            action,
            clock.day,
            news,
            None,
        );
        notice.message = message;
    }
}

enum WarUiAction {
    Directive(usize, CampaignDirective),
    Priority(usize, ReinforcementPriority),
    Treaty(usize, TreatyTerm),
}

fn war_choice_button(ui: &mut egui::Ui, label: &str, active: bool, enabled: bool) -> bool {
    let fill = if active {
        crate::theme::BUTTON_PRIMARY_TOP
    } else {
        crate::theme::BUTTON_BG
    };
    let stroke = egui::Stroke::new(
        1.0,
        if active {
            crate::theme::BUTTON_PRIMARY_BORDER
        } else {
            crate::theme::BORDER_SUBTLE
        },
    );
    let text = egui::RichText::new(label).size(11.0).color(if active {
        crate::theme::BUTTON_PRIMARY_TEXT
    } else {
        crate::theme::TEXT_PRIMARY
    });
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
    )
    .clicked()
}

fn war_meter(ui: &mut egui::Ui, label: &str, value: f64) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(10.5)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{value:.0}"))
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
        });
        let fill = if value >= 50.0 {
            crate::theme::ACCENT_EMERALD
        } else {
            crate::theme::ACCENT_CRIMSON
        };
        ui.add(
            egui::ProgressBar::new(((value / 100.0).clamp(0.0, 1.0)).max(0.02) as f32)
                .desired_height(5.0)
                .fill(fill),
        );
    });
}

fn war_stat(ui: &mut egui::Ui, label: &str, value: String) {
    egui::Frame::new()
        .fill(crate::theme::BG_INPUT)
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(label)
                    .size(10.0)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(value)
                    .size(15.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
        });
}

fn war_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_LG))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, add_contents);
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_war(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    let player = player_iso();
    let government = world.5.player_government;
    let mut nations = nation_slice(economies);
    let player_economy = nations
        .iter()
        .find(|economy| economy.iso_num == player)
        .cloned();
    let wars_snapshot = world.2.clone();
    let mut action: Option<WarUiAction> = None;

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new("Comando")
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        if let Some(economy) = &player_economy {
            ui.label(
                egui::RichText::new(format!(
                    "Non muovi le unità una per una. Scegli la direttiva e la priorità: lo stato maggiore schiera terra, aria e mare. Dichiarare guerra costa {:.0} di Capitale Politico. Ora ne hai {:.0}.",
                    WAR_DECLARE_COST, economy.political_capital
                ))
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.columns(3, |columns| {
                war_stat(
                    &mut columns[0],
                    "Terra",
                    format!("{:.0}", economy.forces.land),
                );
                war_stat(
                    &mut columns[1],
                    "Aria",
                    format!("{:.0}", economy.forces.air),
                );
                war_stat(
                    &mut columns[2],
                    "Mare",
                    format!("{:.0}", economy.forces.sea),
                );
            });
            ui.label(
                egui::RichText::new(format!(
                    "Infrastrutture {:.0}: terra al {:.0}%. Energia e petrolio: aria e mare al {:.0}%.",
                    economy.infrastructure_quality,
                    war::land_mobility(economy.infrastructure_quality) * 100.0,
                    war::fuel_readiness(economy) * 100.0
                ))
                .size(11.0)
                .color(crate::theme::TEXT_MUTED),
            );
        }
    });

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new(format!("Conflitti attivi ({})", wars_snapshot.fronts.len()))
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        if wars_snapshot.fronts.is_empty() {
            ui.label(
                egui::RichText::new(
                    "Nessun fronte aperto. Dalla scheda di una nazione puoi dichiarare guerra.",
                )
                .size(11.5)
                .color(crate::theme::TEXT_MUTED),
            );
        }
        for war in &wars_snapshot.fronts {
            let attacker =
                crate::economy::nation_name(&war.attacker).unwrap_or(war.attacker.as_str());
            let defender =
                crate::economy::nation_name(&war.defender).unwrap_or(war.defender.as_str());
            let mine = war.attacker == player || war.defender == player;
            let target_iso = if mine {
                if war.attacker == player {
                    war.defender.clone()
                } else {
                    war.attacker.clone()
                }
            } else {
                war.defender.clone()
            };
            let shown = if mine {
                war::player_front_progress(war, player)
            } else {
                war.attacker_progress
            };
            let row = ui
                .horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} vs {}{}",
                            attacker,
                            defender,
                            if mine { " · tuo" } else { "" }
                        ))
                        .size(11.5)
                        .color(if mine {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::TEXT_SECONDARY
                        }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}{:.0}",
                                if shown > 0.0 { "+" } else { "" },
                                shown
                            ))
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if row.clicked() {
                focus.selected = Some(target_iso);
            }
        }
    });

    for (index, war) in wars_snapshot.fronts.iter().enumerate() {
        if war.attacker != player && war.defender != player {
            continue;
        }
        let enemy_iso = if war.attacker == player {
            war.defender.as_str()
        } else {
            war.attacker.as_str()
        };
        let Some(enemy) = nations.iter().find(|economy| economy.iso_num == enemy_iso) else {
            continue;
        };
        let Some(brief) = war::front_brief(war, &nations, &wars_snapshot, &world.3, player) else {
            continue;
        };
        let progress = war::player_front_progress(war, player);
        let commit = war::commit_of(war, player);
        let directive = war::directive_of(war, player);
        let priority = war::priority_of(war, player);
        let days = (i64::from(clock.day) - i64::from(war.start_day)).max(0);
        let capitulated = war.is_capitulated();
        let player_won = capitulated && war.winner == player;
        let own_exhaustion = player_economy
            .as_ref()
            .map(|economy| economy.war_exhaustion)
            .unwrap_or(0.0);
        egui::Frame::new()
            .fill(crate::theme::CRIMSON_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_XL))
            .inner_margin(egui::Margin::symmetric(11, 10))
            .show(ui, |ui| {
                let enemy_header = ui.add(
                    egui::Button::new(
                        egui::RichText::new(&enemy.name)
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .fill(crate::theme::BUTTON_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
                );
                if enemy_header.clicked() {
                    focus.selected = Some(enemy.iso_num.clone());
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} {}",
                        if war.attacker == player {
                            "Sei l’attaccante"
                        } else {
                            "Sei il difensore"
                        },
                        days,
                        if days == 1 { "giorno" } else { "giorni" }
                    ))
                    .size(10.5)
                    .color(crate::theme::TEXT_SECONDARY),
                );
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if capitulated {
                            "Capitolazione"
                        } else {
                            war::front_label(progress)
                        })
                        .size(11.5)
                        .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}{:.0}",
                                if progress > 0.0 { "+" } else { "" },
                                progress
                            ))
                            .size(11.5)
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                });
                let ratio = (((progress + 100.0) / 2.0).clamp(2.0, 100.0)) / 100.0;
                ui.add(
                    egui::ProgressBar::new(ratio as f32)
                        .desired_height(7.0)
                        .fill(if progress >= 0.0 {
                            crate::theme::ACCENT_EMERALD
                        } else {
                            crate::theme::ACCENT_CRIMSON
                        }),
                );
                let half = ((ui.available_width() - 7.0) / 2.0).max(80.0);
                egui::Grid::new(format!("war-meters-{index}"))
                    .num_columns(2)
                    .spacing([7.0, 7.0])
                    .min_col_width(half)
                    .show(ui, |ui| {
                        war_meter(ui, "Controllo", brief.control);
                        war_meter(ui, "Aria", brief.air);
                        ui.end_row();
                        war_meter(ui, "Mare", brief.sea);
                        war_meter(ui, "Rifornimento", brief.supply);
                        ui.end_row();
                    });
                ui.label(
                    egui::RichText::new(format!(
                        "Potenza {:.2} contro {:.2}. Logoramento tuo {:.0}% · loro {:.0}%.",
                        brief.own_power, brief.enemy_power, own_exhaustion, enemy.war_exhaustion
                    ))
                    .size(10.5)
                    .color(crate::theme::TEXT_MUTED),
                );
                for cause in &brief.causes {
                    ui.label(
                        egui::RichText::new(format!("• {cause}"))
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                }
                if !capitulated {
                    ui.label(
                        egui::RichText::new("Direttiva")
                            .size(11.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for item in CampaignDirective::ALL {
                            if war_choice_button(ui, item.label(), item == directive, government) {
                                action = Some(WarUiAction::Directive(index, item));
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new("Priorità rinforzi")
                            .size(11.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for item in ReinforcementPriority::ALL {
                            if war_choice_button(ui, item.label(), item == priority, government) {
                                action = Some(WarUiAction::Priority(index, item));
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new(format!(
                            "Schierati: terra {:.0}, aria {:.0}, mare {:.0}.",
                            commit.land, commit.air, commit.sea
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                }
                if player_won {
                    ui.horizontal_wrapped(|ui| {
                        for term in TreatyTerm::ALL {
                            if war_choice_button(ui, term.label(), false, government) {
                                action = Some(WarUiAction::Treaty(index, term));
                            }
                        }
                    });
                }
                if capitulated && !player_won {
                    ui.label(
                        egui::RichText::new("Hai capitolato. Il vincitore impone l’occupazione.")
                            .size(11.5)
                            .color(crate::theme::ACCENT_CRIMSON),
                    );
                }
            });
    }

    let held: Vec<(String, String, String)> = nations
        .iter()
        .filter(|economy| economy.iso_num != player && economy.controller_iso == player)
        .map(|economy| {
            (
                economy.iso_num.clone(),
                economy.name.clone(),
                if economy.is_annexed() {
                    "annesso"
                } else {
                    "occupato"
                }
                .to_string(),
            )
        })
        .collect();
    if !held.is_empty() {
        war_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Territori")
                    .size(12.5)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            for (iso_num, name, status) in &held {
                let territory = ui.add(
                    egui::Button::new(
                        egui::RichText::new(format!("{name} · {status}"))
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .fill(crate::theme::BUTTON_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
                );
                if territory.clicked() {
                    focus.selected = Some(iso_num.clone());
                }
            }
        });
    }

    if let Some(pending) = action {
        let message = match pending {
            WarUiAction::Directive(index, directive) => {
                war::set_directive(&mut world.2, player, government, index, directive)
            }
            WarUiAction::Priority(index, priority) => {
                war::set_priority(&mut world.2, player, government, index, priority)
            }
            WarUiAction::Treaty(index, term) => match war::settle_war_treaty(
                &mut world.2,
                &mut nations,
                &mut world.3,
                player,
                government,
                index,
                term,
                clock.day,
            ) {
                Ok(item) => {
                    news.push(item.day, item.text());
                    Ok(item.body)
                }
                Err(message) => Err(message),
            },
        };
        notice.message = match message {
            Ok(message) | Err(message) => message,
        };
        write_back(economies, &nations);
    }
    if !notice.message.is_empty() {
        ui.label(
            egui::RichText::new(&notice.message)
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    // Operazioni intel sulla selezione estera: sub-tab Intel dell'inspector.
    opposition_notice(ui, world.5.player_government);
    if world.5.player_government && selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        ui.separator();
        if let Some(agency) = world.3.agency(player_iso()) {
            ui.separator();
            ui.label(format!(
                "Intelligence {:.0} IP  agenti {}  {}  {}",
                agency.intel_points(),
                agency.agent_count(),
                agency.budget_level.label(),
                agency.posture.label()
            ));
            ui.horizontal(|ui| {
                for level in crate::intel::BudgetLevel::ALL {
                    if ui.button(level.label()).clicked() {
                        notice.message = run_intel_budget(&mut world.3, &world.5, economies, level);
                    }
                }
            });
            ui.horizontal(|ui| {
                for posture in crate::intel::Posture::ALL {
                    if ui.button(posture.label()).clicked() {
                        notice.message =
                            run_intel_posture(&mut world.3, &world.5, economies, posture);
                    }
                }
                if ui.button("Rastrella").clicked() {
                    notice.message = run_intel_sweep(&mut world.3, &world.5, clock, economies);
                }
                if ui.button("Recluta").clicked() {
                    notice.message = run_intel_recruit(&mut world.3, &world.5, clock, economies);
                }
            });
        }
    }
}

fn draw_tab_news(ui: &mut egui::Ui, news: &NewsLog) {
    if news.items.is_empty() {
        ui.label(egui::RichText::new("Nessuna notizia registrata").color(crate::theme::TEXT_MUTED));
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (day, text) in news.items.iter().rev() {
            ui.label(format!("Giorno {day} — {text}"));
        }
    });
}

fn crisis_choice_button(
    ui: &mut egui::Ui,
    choice: &crate::events::PendingChoice,
    accent: egui::Color32,
) -> bool {
    let width = ui.available_width().max(220.0);
    let wrap = (width - 28.0).max(80.0);
    let painter = ui.painter();
    let label_galley = painter.layout(
        choice.label.clone(),
        egui::FontId::proportional(13.5),
        egui::Color32::from_rgb(243, 238, 226),
        wrap,
    );
    let desc_galley = painter.layout(
        choice.description.clone(),
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgb(158, 168, 179),
        wrap,
    );
    let preview_galley = if choice.preview.is_empty() {
        None
    } else {
        Some(painter.layout(
            choice.preview.clone(),
            egui::FontId::proportional(11.0),
            accent,
            wrap,
        ))
    };
    let label_h = label_galley.size().y;
    let desc_h = desc_galley.size().y;
    let preview_h = preview_galley.as_ref().map_or(0.0, |g| 6.0 + g.size().y);
    let height = 12.0 + label_h + 3.0 + desc_h + preview_h + 12.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if hovered {
        egui::Color32::from_rgba_unmultiplied(36, 44, 54, 250)
    } else {
        egui::Color32::from_rgba_unmultiplied(27, 33, 41, 230)
    };
    let border = if hovered {
        crate::theme::ACCENT_BRASS
    } else {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 71)
    };
    let shift = if hovered { 2.0 } else { 0.0 };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_MD),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let x = rect.left() + 14.0 + shift;
    let mut y = rect.top() + 12.0;
    painter.galley(egui::pos2(x, y), label_galley, egui::Color32::PLACEHOLDER);
    y += label_h + 3.0;
    painter.galley(egui::pos2(x, y), desc_galley, egui::Color32::PLACEHOLDER);
    y += desc_h;
    if let Some(galley) = preview_galley {
        y += 6.0;
        painter.galley(egui::pos2(x, y), galley, egui::Color32::PLACEHOLDER);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// Modale crisi in stile `.modal-dialog` / `.crisis-choice-btn`: header con
/// icona e titolo, descrizione, scelte cliccabili con preview effetti brass.
/// Niente `.open(..)`: finche' `pending` esiste la modale resta.
#[allow(clippy::too_many_arguments)]
fn draw_crisis_modal(
    ctx: &egui::Context,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
) {
    let Some(pending) = world.6.pending.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "crisis-backdrop", 199);
    let accent = if pending.opposition {
        crate::theme::ACCENT_BRASS
    } else {
        crate::theme::ACCENT_AMBER
    };
    let border = if pending.opposition {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 140)
    } else {
        egui::Color32::from_rgba_unmultiplied(201, 157, 80, 148)
    };
    let width = 600.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
    let mut chosen: Option<String> = None;
    egui::Window::new("Crisi")
        .id(egui::Id::new("crisis-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(23, 28, 34, 250),
            border,
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(22, 20))
                .show(ui, |ui| {
                    ui.set_width(width - 44.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 11.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            egui::CornerRadius::same(8),
                            if pending.opposition {
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41)
                            } else {
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 46)
                            },
                            egui::Stroke::new(1.0, border),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(20.0, 20.0));
                        crate::icons::paint(
                            ui.painter(),
                            if pending.opposition {
                                Icon::Shield
                            } else {
                                Icon::AlertTriangle
                            },
                            glyph_rect,
                            accent,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let kicker = if pending.opposition {
                                "DILEMMA DI OPPOSIZIONE"
                            } else {
                                "CRISI & DECISIONE STRATEGICA"
                            };
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                kicker,
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(10.0),
                                    color: accent,
                                    extra_letter_spacing: 0.8,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&pending.title)
                                        .size(17.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                        });
                    });
                    ui.add_space(12.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&pending.description)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(196, 205, 214)),
                        )
                        .wrap(),
                    );
                    ui.add_space(16.0);
                    ui.spacing_mut().item_spacing.y = 9.0;
                    for choice in &pending.choices {
                        if crisis_choice_button(ui, choice, accent) {
                            chosen = Some(choice.id.clone());
                        }
                    }
                });
        });
    if let Some(choice_id) = chosen {
        run_pending_choice(world, clock, economies, &choice_id, news);
    }
}

/// Modale esito mandato in stile `.modal-dialog` con header, body e footer.
/// Come sopra, niente `.open(..)` => niente pulsante di chiusura.
fn draw_outcome_modal(
    ctx: &egui::Context,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    let Some(outcome) = world.7.outcome.clone() else {
        return;
    };
    let _ = crate::modals::backdrop(ctx, "outcome-backdrop", 199);
    let width = 520.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
    let mut continue_clicked = false;
    egui::Window::new("Esito mandato")
        .id(egui::Id::new("outcome-modal"))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame(
            egui::Color32::from_rgba_unmultiplied(22, 27, 33, 250),
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 148),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header (.modal-header band with a subtle brass tint)
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let header = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 16,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            egui::CornerRadius::same(9),
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41),
                            egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 148),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(24.0, 24.0));
                        crate::icons::paint(
                            ui.painter(),
                            Icon::Award,
                            glyph_rect,
                            crate::theme::ACCENT_BRASS,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                "ESITO DEL MANDATO",
                                0.0,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(10.5),
                                    color: crate::theme::ACCENT_BRASS,
                                    extra_letter_spacing: 0.84,
                                    ..Default::default()
                                },
                            );
                            ui.label(job);
                            ui.label(
                                egui::RichText::new("Esito mandato")
                                    .size(19.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                    });
                });
            let header_rect = header.response.rect;
            ui.painter().set(
                bg_idx,
                crate::theme::vertical_gradient_shape(
                    header_rect,
                    egui::CornerRadius {
                        nw: 8,
                        ne: 8,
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
                egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            );
            // Body (.modal-body)
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&outcome)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(203, 213, 225)),
                        )
                        .wrap(),
                    );
                });
            // Footer (.modal-footer)
            let footer_idx = ui.painter().add(egui::Shape::Noop);
            let footer = egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 12))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::theme::button_sized_surface(
                            ui,
                            "Continua",
                            crate::theme::ButtonVariant::Primary,
                            crate::theme::ButtonSize::Medium,
                            egui::vec2(140.0, 34.0),
                            crate::theme::ButtonSurface::Standard,
                            true,
                        )
                        .clicked()
                        {
                            continue_clicked = true;
                        }
                    });
                });
            let footer_rect = footer.response.rect;
            ui.painter().set(
                footer_idx,
                egui::Shape::rect_filled(
                    footer_rect,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 8,
                        se: 8,
                    },
                    egui::Color32::from_rgba_unmultiplied(7, 12, 24, 217),
                ),
            );
            ui.painter().hline(
                footer_rect.x_range(),
                footer_rect.top() + 0.5,
                egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            );
        });
    if continue_clicked {
        acknowledge_player(&mut world.7, economies);
    }
}

/// Push dell'esito solo sulla transizione None -> Some catturata dal
/// chiamante prima di `mandate::evaluate`: un push per percorso.
fn push_outcome_if_new(news: &mut NewsLog, world: &WorldResources, had_outcome: bool, day: u32) {
    if had_outcome {
        return;
    }
    if let Some(outcome) = &world.7.outcome {
        let outcome = outcome.clone();
        news.push(day, outcome);
    }
}

/// Handler scelta evento, estratto verbatim dal blocco inline del tab Politica.
#[allow(clippy::too_many_arguments)]
fn run_pending_choice(
    world: &mut WorldResources,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    choice_id: &str,
    news: &mut NewsLog,
) {
    // Titolo/label clonati prima della risoluzione, che svuota `pending`.
    let pending_title = world.6.pending.as_ref().map(|p| p.title.clone());
    let choice_label = world.6.pending.as_ref().and_then(|pending| {
        pending
            .choices
            .iter()
            .find(|choice| choice.id == choice_id)
            .map(|choice| choice.label.clone())
    });
    let had_outcome = world.7.outcome.is_some();
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    resolve_choice(
        &mut world.6,
        &mut nations,
        &mut world.5,
        &mut world.3,
        &world.0,
        &world.2,
        &world.4,
        clock.day,
        choice_id,
    );
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    if let (Some(title), Some(label)) = (pending_title, choice_label) {
        news.push(clock.day, format!("{title} — scelta: {label}"));
    }
    if let Some(nation) = player_nation(economies) {
        mandate::evaluate(
            &mut world.7,
            &nation,
            &world.5,
            clock.day,
            clock.is_month_end(),
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

#[allow(clippy::too_many_arguments)]
fn draw_drawer_footer(
    ui: &mut egui::Ui,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    ui.horizontal(|ui| {
        let blocked = time_blocked(world) || overlay.any_modal_open();
        if ui.button("Avanza giorno").clicked() && !blocked {
            advance_one_day(clock, world, economies, news);
        }
        if ui.button("Avanza mese").clicked() && !blocked {
            loop {
                advance_one_day(clock, world, economies, news);
                if clock.is_month_end() || time_blocked(world) || overlay.any_modal_open() {
                    break;
                }
            }
        }
    });
    ui.horizontal(|ui| {
        // Multi-slot save/load modal replaces the legacy fixed slot.json IO.
        if ui.button("Salva").clicked() {
            sfx.play(SfxKind::UiClick);
            overlay.open_save_load();
        }
        if ui.button("Carica").clicked() {
            sfx.play(SfxKind::UiClick);
            overlay.open_save_load();
        }
    });
    if !notice.message.is_empty() {
        ui.label(&notice.message);
    }
}

fn rail_button(ui: &mut egui::Ui, label: &str, active: bool, warning: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(56.0, 46.0), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if active {
        crate::theme::SELECTED_BG
    } else if hovered {
        egui::Color32::from_rgba_unmultiplied(42, 50, 61, 199)
    } else {
        egui::Color32::TRANSPARENT
    };
    let border = if warning {
        crate::theme::ACCENT_CRIMSON
    } else if active {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128)
    } else {
        egui::Color32::TRANSPARENT
    };
    let color = if warning {
        egui::Color32::from_rgb(240, 184, 184)
    } else if active {
        crate::theme::SELECTED_TEXT
    } else if hovered {
        crate::theme::TEXT_PRIMARY
    } else {
        crate::theme::TEXT_SECONDARY
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(9.5),
        color,
    );
    if warning {
        painter.circle_filled(
            egui::pos2(rect.right() - 8.0, rect.top() + 8.0),
            3.5,
            crate::theme::ACCENT_CRIMSON,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}

fn draw_tab_rail(
    ui: &mut egui::Ui,
    tab: &mut UiTab,
    gov_warning: bool,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for candidate in UiTab::ALL {
            let active = *tab == candidate && overlay.drawer_open;
            let warning = gov_warning && candidate == UiTab::Government;
            if rail_button(ui, candidate.short(), active, warning).clicked() {
                sfx.play(SfxKind::UiClick);
                if overlay.drawer_open && *tab == candidate {
                    overlay.drawer_open = false;
                } else {
                    *tab = candidate;
                    overlay.drawer_open = true;
                }
            }
        }
    });
}

/// Chip HUD non interattiva: etichetta piccola sopra il valore, token `theme`.
/// `accent = Some(..)` tinta valore e bordo sottile (warning/danger), else neutro.
fn hud_chip(ui: &mut egui::Ui, label: &str, value: String, accent: Option<egui::Color32>) {
    let stroke = accent.unwrap_or(crate::theme::BORDER_SUBTLE);
    let value_color = accent.unwrap_or(crate::theme::TEXT_PRIMARY);
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_PILL))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .size(9.0)
                        .color(crate::theme::TEXT_MUTED),
                );
                ui.label(
                    egui::RichText::new(value)
                        .size(14.0)
                        .strong()
                        .color(value_color),
                );
            });
        });
}

/// Bottoni velocita' HUD (Pausa/1x/2x/4x/8x), stesso stile chip/rail:
/// token theme, attivo = `SELECTED_BG` + bordo forte, come i tab della rail.
fn speed_button(
    ui: &mut egui::Ui,
    label: Option<&str>,
    glyph: Option<Icon>,
    paused_state: bool,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
    let hovered = response.hovered();
    let (fill, content_color) = if paused_state {
        (
            egui::Color32::from_rgb(168, 130, 64),
            egui::Color32::from_rgb(23, 18, 8),
        )
    } else if active {
        (
            egui::Color32::from_rgb(91, 114, 86),
            crate::theme::BUTTON_PRIMARY_TEXT,
        )
    } else if hovered {
        (
            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
            crate::theme::TEXT_PRIMARY,
        )
    } else {
        (egui::Color32::TRANSPARENT, crate::theme::TEXT_SECONDARY)
    };
    let painter = ui.painter();
    if fill != egui::Color32::TRANSPARENT {
        painter.rect_filled(rect, egui::CornerRadius::same(4), fill);
    }
    if let Some(glyph) = glyph {
        let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0));
        crate::icons::paint(painter, glyph, icon_rect, content_color);
    }
    if let Some(text) = label {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(11.0),
            content_color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Web `.speed-controls` / `.speed-btn` HUD cluster: pause/play icon button,
/// 1x/2x/4x/8x labels, green active speed and amber paused state.
fn draw_speed_controls(
    ui: &mut egui::Ui,
    time_speed: &mut ClockSpeed,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    egui::Frame::new()
        .fill(crate::theme::BG_GLASS_SUBTLE)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);
                let paused = time_speed.speed == GameSpeed::Paused;
                let pause_clicked = speed_button(
                    ui,
                    None,
                    Some(if paused { Icon::Play } else { Icon::Pause }),
                    paused,
                    false,
                    "Pausa / Riprendi (Spazio)",
                )
                .clicked();
                if pause_clicked {
                    overlay.toggle_pause(time_speed, sfx);
                }
                for candidate in GameSpeed::ALL
                    .into_iter()
                    .filter(|candidate| *candidate != GameSpeed::Paused)
                {
                    let active = !paused && time_speed.speed == candidate;
                    let tooltip = match candidate {
                        GameSpeed::X1 => "Velocità 1x (1)",
                        GameSpeed::X2 => "Velocità 2x (2)",
                        GameSpeed::X4 => "Velocità 4x (3)",
                        _ => "Velocità 8x (4)",
                    };
                    if speed_button(ui, Some(candidate.label()), None, false, active, tooltip)
                        .clicked()
                    {
                        overlay.select_speed(time_speed, candidate, sfx);
                    }
                }
            });
        });
}

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect {
        min: Vec2::new(rect.min.x, rect.min.y),
        max: Vec2::new(rect.max.x, rect.max.y),
    }
}

fn format_sim_date(day: u32) -> String {
    let clock = GameClock { day };
    let (year, month, date) = clock.date_parts();
    format!(
        "{:02} {} {}",
        date,
        crate::economy::MONTHS_IT[(month as usize).saturating_sub(1) % 12],
        year
    )
}

#[allow(clippy::too_many_arguments)]
const START_MUTED: egui::Color32 = egui::Color32::from_rgb(154, 164, 174);
const START_HINT: egui::Color32 = egui::Color32::from_rgb(158, 168, 179);
const START_SECTION: egui::Color32 = egui::Color32::from_rgb(148, 163, 184);
const START_BRASS_LIGHT: egui::Color32 = egui::Color32::from_rgb(223, 208, 166);
const START_FOOTER_TEXT: egui::Color32 = egui::Color32::from_rgb(112, 123, 135);

fn rich_text_job(parts: &[(&str, f32, egui::Color32, f32)]) -> egui::text::LayoutJob {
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

fn rich_label(ui: &mut egui::Ui, parts: &[(&str, f32, egui::Color32, f32)]) -> egui::Response {
    ui.label(rich_text_job(parts))
}

fn truncate_galley(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    color: egui::Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let font = egui::FontId::proportional(size);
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

fn section_heading(ui: &mut egui::Ui, text: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(11.0),
            color: START_SECTION,
            extra_letter_spacing: 0.77,
            ..Default::default()
        },
    );
    ui.label(job);
}

fn mini_stat(ui: &mut egui::Ui, width: f32, label: &str, value: String, color: egui::Color32) {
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
        egui::FontId::proportional(9.5),
        egui::Color32::from_rgb(124, 134, 145),
    );
    painter.text(
        egui::pos2(rect.left() + 7.0, rect.top() + 21.0),
        egui::Align2::LEFT_TOP,
        value,
        egui::FontId::proportional(11.0),
        color,
    );
}

fn nation_pick_card(
    ui: &mut egui::Ui,
    brief: &crate::economy::NationBrief,
    active: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 46.0), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_SM);
    if active {
        painter.add(
            egui::Shadow {
                offset: [0, 0],
                blur: 14,
                spread: 0,
                color: egui::Color32::from_rgba_unmultiplied(200, 174, 116, 56),
            }
            .as_shape(rect, radius),
        );
    }
    let fill = if active {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41)
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        egui::Color32::from_rgba_unmultiplied(24, 30, 38, 230)
    };
    let border = if active {
        theme::ACCENT_BRASS
    } else if hovered {
        theme::BORDER_MEDIUM
    } else {
        theme::BORDER_SUBTLE
    };
    painter.rect(
        rect,
        radius,
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let max_text_w = (width - 20.0).max(30.0);
    let name_galley = truncate_galley(ui, &brief.name, 12.5, theme::TEXT_PRIMARY, max_text_w);
    let meta = crate::economy::format_billions(brief.gdp_b);
    let meta_galley = ui.painter().layout_no_wrap(
        meta,
        egui::FontId::proportional(10.5),
        theme::TEXT_SECONDARY,
    );
    painter.galley(
        egui::pos2(rect.left() + 10.0, rect.top() + 8.0),
        name_galley,
        theme::TEXT_PRIMARY,
    );
    painter.galley(
        egui::pos2(rect.left() + 10.0, rect.top() + 25.0),
        meta_galley,
        theme::TEXT_SECONDARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn role_card(
    ui: &mut egui::Ui,
    width: f32,
    active: bool,
    glyph: Icon,
    title: &str,
    desc: &str,
) -> egui::Response {
    let text_x_offset = 13.0 + 14.0 + 6.0;
    let wrap_title = (width - text_x_offset - 13.0).max(40.0);
    let wrap_desc = (width - 26.0).max(40.0);
    let title_galley = {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            title,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(13.0),
                color: theme::TEXT_PRIMARY,
                ..Default::default()
            },
        );
        job.wrap.max_width = wrap_title;
        ui.painter().layout_job(job)
    };
    let desc_galley = ui.painter().layout(
        desc.to_string(),
        egui::FontId::proportional(11.5),
        theme::TEXT_SECONDARY,
        wrap_desc,
    );
    let height = 11.0 + title_galley.size().y.max(14.0) + 4.0 + desc_galley.size().y + 11.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter().clone();
    let radius = egui::CornerRadius::same(theme::RADIUS_MD);
    if active {
        painter.rect_stroke(
            rect.expand(1.0),
            egui::CornerRadius::same(theme::RADIUS_MD + 1),
            egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 89),
            ),
            egui::StrokeKind::Outside,
        );
    }
    let fill = if active {
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 36)
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        egui::Color32::from_rgba_unmultiplied(24, 30, 38, 235)
    };
    let border = if active {
        theme::ACCENT_BRASS
    } else if hovered {
        theme::BORDER_MEDIUM
    } else {
        theme::BORDER_SUBTLE
    };
    painter.rect(
        rect,
        radius,
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 13.0, rect.top() + 11.0),
        egui::vec2(14.0, 14.0),
    );
    crate::icons::paint(&painter, glyph, icon_rect, theme::ACCENT_BRASS);
    let title_height = title_galley.size().y.max(14.0);
    painter.galley(
        egui::pos2(rect.left() + text_x_offset, rect.top() + 11.0),
        title_galley,
        theme::TEXT_PRIMARY,
    );
    let desc_y = rect.top() + 11.0 + title_height + 4.0;
    painter.galley(
        egui::pos2(rect.left() + 13.0, desc_y),
        desc_galley,
        theme::TEXT_SECONDARY,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn start_load_button(ui: &mut egui::Ui, saves_count: usize, latest_hint: &str) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click());
    let hovered = response.hovered();
    let palette = theme::button_palette(ButtonVariant::Secondary, ButtonSurface::MainMenu, hovered);
    let radius = egui::CornerRadius::same(theme::RADIUS_SM);
    let painter = ui.painter().clone();
    if hovered {
        painter.add(
            egui::Shadow {
                offset: [0, 3],
                blur: 12,
                spread: 0,
                color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 89),
            }
            .as_shape(rect, radius),
        );
    }
    painter.rect(
        rect,
        radius,
        palette.fill,
        egui::Stroke::new(1.0, palette.border),
        egui::StrokeKind::Inside,
    );
    let pad_x = 15.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + pad_x, rect.center().y - 8.0),
        egui::vec2(16.0, 16.0),
    );
    crate::icons::paint(&painter, Icon::FolderOpen, icon_rect, theme::ACCENT_BRASS);
    let count_text = saves_count.to_string();
    let count_color = if saves_count > 0 {
        START_BRASS_LIGHT
    } else {
        theme::TEXT_SECONDARY
    };
    let count_galley =
        painter.layout_no_wrap(count_text, egui::FontId::proportional(11.0), count_color);
    let pill = egui::vec2((count_galley.size().x + 16.0).max(22.0), 20.0);
    let pill_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - pad_x - pill.x * 0.5, rect.center().y),
        pill,
    );
    painter.rect(
        pill_rect,
        egui::CornerRadius::same(theme::RADIUS_PILL),
        if saves_count > 0 {
            theme::BRASS_SOFT
        } else {
            egui::Color32::from_rgba_unmultiplied(30, 41, 59, 179)
        },
        egui::Stroke::new(
            1.0,
            if saves_count > 0 {
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 107)
            } else {
                theme::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        pill_rect.center() - count_galley.size() * 0.5,
        count_galley,
        count_color,
    );
    let text_x = rect.left() + pad_x + 16.0 + 10.0;
    let max_text_w = (pill_rect.left() - 10.0 - text_x).max(60.0);
    let title = truncate_galley(
        ui,
        "Continua / Carica Partita",
        13.5,
        theme::TEXT_PRIMARY,
        max_text_w,
    );
    let subtitle = truncate_galley(ui, latest_hint, 10.5, START_MUTED, max_text_w);
    let title_h = title.size().y;
    let total_h = title_h + 2.0 + subtitle.size().y;
    let y0 = rect.center().y - total_h * 0.5;
    painter.galley(egui::pos2(text_x, y0), title, theme::TEXT_PRIMARY);
    painter.galley(
        egui::pos2(text_x, y0 + title_h + 2.0),
        subtitle,
        START_MUTED,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn latest_save_hint(overlay: &UiOverlayState) -> String {
    match overlay.save_slots.first() {
        Some(latest) => {
            let nation = if latest.meta.nation_name.is_empty() {
                latest.slot.as_str()
            } else {
                latest.meta.nation_name.as_str()
            };
            let date = if latest.meta.date_str.is_empty() {
                String::new()
            } else {
                format!(" · {}", latest.meta.date_str)
            };
            format!("Ultima: {nation}{date}")
        }
        None => "Nessun salvataggio locale presente".into(),
    }
}

fn quit_confirm_box(
    ui: &mut egui::Ui,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(194, 93, 93, 36))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 128),
        ))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                crate::icons::paint(
                    ui.painter(),
                    Icon::AlertTriangle,
                    icon_rect,
                    theme::ACCENT_CRIMSON,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("Chiudere GeoNexus 2026?")
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let total = ui.available_width();
                let cancel_w = theme::button_auto_size(ui, "Annulla", None, ButtonSize::Medium).x;
                let confirm_w = (total - cancel_w - 8.0).max(90.0);
                if theme::button_sized_surface(
                    ui,
                    "Conferma Uscita",
                    ButtonVariant::Danger,
                    ButtonSize::Medium,
                    egui::vec2(confirm_w, 30.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    app_exit.write(AppExit::Success);
                }
                if theme::button_sized_surface(
                    ui,
                    "Annulla",
                    ButtonVariant::Ghost,
                    ButtonSize::Medium,
                    egui::vec2(cancel_w, 30.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    overlay.menu_confirm_quit = false;
                }
            });
        });
}

fn draw_start_dossier(ui: &mut egui::Ui, economy: &crate::economy::NationEconomy) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(22, 27, 34, 240))
        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        egui::RichText::new(&economy.name)
                            .size(18.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(format!("{} · {}", economy.capital, economy.continent))
                            .size(11.5)
                            .color(START_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            egui::RichText::new("PIL 2026")
                                .size(10.0)
                                .color(START_MUTED),
                        );
                        ui.label(
                            egui::RichText::new(crate::economy::format_billions(economy.gdp_b))
                                .size(16.0)
                                .strong()
                                .color(egui::Color32::from_rgb(212, 189, 133)),
                        );
                    });
                });
            });
            ui.add_space(10.0);
            let box_w = ((ui.available_width() - 12.0) / 3.0).max(50.0);
            let debt_color = if economy.debt_to_gdp_pct > 120.0 {
                egui::Color32::from_rgb(201, 163, 89)
            } else {
                egui::Color32::from_rgb(221, 225, 230)
            };
            let energy_color = if economy.energy_reserve_ratio < 0.96 {
                egui::Color32::from_rgb(199, 104, 104)
            } else {
                egui::Color32::from_rgb(116, 168, 130)
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                mini_stat(
                    ui,
                    box_w,
                    "Debito/PIL",
                    format!("{:.0}%", economy.debt_to_gdp_pct),
                    debt_color,
                );
                mini_stat(
                    ui,
                    box_w,
                    "Energia",
                    format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                    energy_color,
                );
                mini_stat(
                    ui,
                    box_w,
                    "Spread",
                    format!("{:.0}", economy.spread_bps),
                    egui::Color32::from_rgb(154, 180, 200),
                );
            });
            if let Some(head) = cabinet::head_of_government(&economy.politicians) {
                ui.add_space(8.0);
                let (line_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(
                    line_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(155, 166, 178, 36),
                );
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    draw_politician_portrait(ui, head, 46.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let mut role_job = egui::text::LayoutJob::default();
                        role_job.append(
                            &head.role_title.to_uppercase(),
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(9.5),
                                color: theme::ACCENT_BRASS,
                                extra_letter_spacing: 0.57,
                                ..Default::default()
                            },
                        );
                        role_job.wrap.max_width = (ui.available_width() - 4.0).max(60.0);
                        ui.label(role_job);
                        rich_label(
                            ui,
                            &[
                                (
                                    &format!("{} ", head.full_name()),
                                    13.5,
                                    theme::TEXT_PRIMARY,
                                    0.0,
                                ),
                                (&format!("({} anni)", head.age), 11.0, START_MUTED, 0.0),
                            ],
                        );
                        let wrap = (ui.available_width() - 4.0).max(60.0);
                        let ideology =
                            truncate_galley(ui, &head.ideology_label, 10.5, START_MUTED, wrap);
                        ui.painter()
                            .galley(ui.cursor().min, ideology.clone(), START_MUTED);
                        ui.allocate_exact_size(ideology.size(), egui::Sense::hover());
                    });
                });
            }
        });
}

fn draw_start_main_panel(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    menu: &mut StartMenuState,
    app_exit: &mut MessageWriter<AppExit>,
) {
    let viewport = ctx.viewport_rect();
    egui::Area::new(egui::Id::new("start-main-scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(viewport.min)
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(viewport.size(), egui::Sense::hover());
            crate::theme::paint_horizontal_stops(
                ui.painter(),
                rect,
                egui::CornerRadius::ZERO,
                &[
                    (0.0, egui::Color32::from_rgba_unmultiplied(11, 15, 20, 230)),
                    (0.36, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 168)),
                    (0.68, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 0)),
                    (1.0, egui::Color32::from_rgba_unmultiplied(14, 19, 25, 0)),
                ],
            );
        });
    let pad_x = (viewport.width() * 0.045).clamp(20.0, 56.0);
    let panel_w = (viewport.width() - 32.0).clamp(280.0, 436.0);
    let latest_hint = latest_save_hint(overlay);
    let saves_count = overlay.save_slots.len();
    egui::Area::new(egui::Id::new("start-main-panel"))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::LEFT_CENTER, [pad_x, 0.0])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::BG_PANEL)
                .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_XL))
                .inner_margin(egui::Margin::same(0))
                .shadow(egui::Shadow {
                    offset: [0, 24],
                    blur: 64,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 184),
                })
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    // Crown accent strip
                    let (strip_rect, _) =
                        ui.allocate_exact_size(egui::vec2(panel_w, 3.0), egui::Sense::hover());
                    crate::theme::paint_horizontal_stops(
                        ui.painter(),
                        strip_rect,
                        egui::CornerRadius {
                            nw: 10,
                            ne: 10,
                            sw: 0,
                            se: 0,
                        },
                        &[
                            (
                                0.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 64),
                            ),
                            (0.5, theme::ACCENT_BRASS),
                            (
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 64),
                            ),
                        ],
                    );
                    // Header
                    let header_bg = ui.painter().add(egui::Shape::Noop);
                    let header = egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 22,
                            bottom: 18,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let _ = crate::icons::icon(
                                    ui,
                                    Icon::Compass,
                                    13.0,
                                    theme::ACCENT_BRASS,
                                );
                                let mut job = egui::text::LayoutJob::default();
                                job.append(
                                    "COMANDO STRATEGICO · 1 GENNAIO 2026",
                                    0.0,
                                    egui::TextFormat {
                                        font_id: egui::FontId::proportional(10.5),
                                        color: theme::ACCENT_BRASS,
                                        extra_letter_spacing: 1.58,
                                        ..Default::default()
                                    },
                                );
                                ui.label(job);
                            });
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                let (crest, _) = ui.allocate_exact_size(
                                    egui::vec2(52.0, 52.0),
                                    egui::Sense::hover(),
                                );
                                crate::icons::paint_war_room_crest(
                                    ui.painter(),
                                    crest,
                                    theme::ACCENT_BRASS,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    rich_label(
                                        ui,
                                        &[
                                            ("GeoNexus ", 31.0, theme::TEXT_PRIMARY, 0.6),
                                            ("2026", 31.0, theme::ACCENT_BRASS, 0.6),
                                        ],
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Simulatore Geopolitico, Economico e Parlamentare",
                                        )
                                        .size(12.5)
                                        .color(START_HINT),
                                    );
                                });
                            });
                            ui.add_space(14.0);
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(13, 17, 22, 199))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                                ))
                                .corner_radius(egui::CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let (globe, _) = ui.allocate_exact_size(
                                            egui::vec2(13.0, 13.0),
                                            egui::Sense::hover(),
                                        );
                                        crate::icons::paint(
                                            ui.painter(),
                                            Icon::Globe,
                                            globe,
                                            theme::ACCENT_BRASS,
                                        );
                                        let nations = crate::economy::world_briefs().len();
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{nations} Nazioni Sovrane"
                                            ))
                                            .size(11.0)
                                            .color(START_HINT),
                                        );
                                        ui.label(
                                            egui::RichText::new("·")
                                                .size(11.0)
                                                .color(START_HINT)
                                                .weak(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Mappa Tattica 2D & Globo 3D")
                                                .size(11.0)
                                                .color(START_HINT),
                                        );
                                    });
                                });
                        });
                    let header_rect = header.response.rect;
                    ui.painter().set(
                        header_bg,
                        theme::vertical_gradient_shape(
                            header_rect,
                            egui::CornerRadius {
                                nw: 10,
                                ne: 10,
                                sw: 0,
                                se: 0,
                            },
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 23),
                            egui::Color32::from_rgba_unmultiplied(18, 23, 29, 0),
                        ),
                    );
                    ui.painter().hline(
                        header_rect.x_range(),
                        header_rect.bottom() - 0.5,
                        egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 51),
                        ),
                    );
                    // Primary command buttons
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 24,
                            right: 24,
                            top: 18,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.set_width(panel_w - 48.0);
                            ui.spacing_mut().item_spacing.y = 9.0;
                            if CommandButton::new("Nuova Partita", ButtonVariant::Primary)
                                .large()
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Play)
                                .hint("Scegli Nazione")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                menu.view = StartMenuView::NewGame;
                            }
                            if start_load_button(ui, saves_count, &latest_hint).clicked() {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_save_load();
                            }
                            if CommandButton::new("Impostazioni", ButtonVariant::Secondary)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Sliders)
                                .hint("Audio & Grafica")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Audio);
                            }
                            if CommandButton::new("Comandi", ButtonVariant::Secondary)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Keyboard)
                                .hint("Tasti & Mappa")
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = false;
                                overlay.open_settings(SettingsTab::Controls);
                            }
                            ui.add_space(4.0);
                            let (divider_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(divider_rect, 0.0, theme::BORDER_SUBTLE);
                            ui.add_space(4.0);
                            if overlay.menu_confirm_quit {
                                quit_confirm_box(ui, overlay, sfx, app_exit);
                            } else if CommandButton::new("Esci dal Gioco", ButtonVariant::Danger)
                                .surface(ButtonSurface::MainMenu)
                                .icon(Icon::Power)
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = true;
                            }
                        });
                    // Footer
                    let footer_bg = ui.painter().add(egui::Shape::Noop);
                    let footer = egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(20, 10))
                        .show(ui, |ui| {
                            ui.set_width(panel_w - 40.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Edizione Desktop v1.1.0 · Offline")
                                        .size(11.0)
                                        .color(START_FOOTER_TEXT),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let muted = settings.audio.muted;
                                        let (label, glyph) = if muted {
                                            ("Muto", Icon::Mute)
                                        } else {
                                            ("Audio", Icon::Volume)
                                        };
                                        if theme::button_with_icon(
                                            ui,
                                            label,
                                            glyph,
                                            ButtonVariant::Ghost,
                                            ButtonSize::Small,
                                        )
                                        .on_hover_text(if muted {
                                            "Riattiva audio"
                                        } else {
                                            "Silenzia audio"
                                        })
                                        .clicked()
                                        {
                                            settings.audio.muted = !muted;
                                            if !settings.audio.muted {
                                                sfx.play_delayed(SfxKind::UiClick, 0.02);
                                            }
                                        }
                                    },
                                );
                            });
                        });
                    let footer_rect = footer.response.rect;
                    ui.painter().set(
                        footer_bg,
                        egui::Shape::rect_filled(
                            footer_rect,
                            egui::CornerRadius {
                                nw: 0,
                                ne: 0,
                                sw: 10,
                                se: 10,
                            },
                            egui::Color32::from_rgba_unmultiplied(13, 17, 22, 184),
                        ),
                    );
                    ui.painter().hline(
                        footer_rect.x_range(),
                        footer_rect.top() + 0.5,
                        egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                        ),
                    );
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_start_new_game(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    menu: &mut StartMenuState,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) {
    let viewport = ctx.viewport_rect();
    let panel_w = viewport.width().clamp(300.0, 476.0);
    egui::Area::new(egui::Id::new("start-newgame-panel"))
        .order(egui::Order::Middle)
        .fixed_pos(viewport.min)
        .show(ctx, |ui| {
            ui.set_width(panel_w);
            // The panel scrolls: give the auto-sized Area the full viewport
            // height so the inner ScrollArea does not lock to a tiny initial
            // available height from the Area sizing pass.
            ui.set_max_height(viewport.height());
            let bg_rect =
                egui::Rect::from_min_size(viewport.min, egui::vec2(panel_w, viewport.height()));
            crate::theme::paint_horizontal_stops(
                ui.painter(),
                bg_rect,
                egui::CornerRadius::ZERO,
                &[
                    (0.0, egui::Color32::from_rgba_unmultiplied(14, 18, 22, 247)),
                    (0.88, egui::Color32::from_rgba_unmultiplied(18, 22, 27, 237)),
                    (1.0, egui::Color32::from_rgba_unmultiplied(18, 22, 27, 0)),
                ],
            );
            egui::ScrollArea::vertical()
                .id_salt("start-newgame-scroll")
                .max_height(viewport.height())
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 22,
                            right: 26,
                            top: 16,
                            bottom: 18,
                        })
                        .show(ui, |ui| {
                            let content_w = ui.available_width().max(220.0);
                            ui.set_width(content_w);
                            ui.spacing_mut().item_spacing.y = 10.0;
                            // Back bar + date
                            ui.horizontal(|ui| {
                                if theme::button_with_icon_colored(
                                    ui,
                                    "Menu Principale",
                                    Icon::ArrowLeft,
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                    ButtonSurface::Standard,
                                    START_BRASS_LIGHT,
                                    START_BRASS_LIGHT,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.view = StartMenuView::Main;
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let (globe, _) = ui.allocate_exact_size(
                                            egui::vec2(13.0, 13.0),
                                            egui::Sense::hover(),
                                        );
                                        crate::icons::paint(
                                            ui.painter(),
                                            Icon::Globe,
                                            globe,
                                            theme::ACCENT_BRASS,
                                        );
                                        let mut job = egui::text::LayoutJob::default();
                                        job.append(
                                            "1 GENNAIO 2026",
                                            0.0,
                                            egui::TextFormat {
                                                font_id: egui::FontId::proportional(10.5),
                                                color: theme::ACCENT_BRASS,
                                                extra_letter_spacing: 1.26,
                                                ..Default::default()
                                            },
                                        );
                                        ui.label(job);
                                    },
                                );
                            });
                            // Title
                            rich_label(
                                ui,
                                &[
                                    ("Nuova Partita · ", 25.0, theme::TEXT_PRIMARY, 0.5),
                                    ("GeoNexus 2026", 25.0, theme::ACCENT_BRASS, 0.5),
                                ],
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "Seleziona una nazione dalla lista o cliccandola direttamente sulla mappa, poi scegli il ruolo.",
                                    )
                                    .size(12.0)
                                    .color(START_MUTED),
                                )
                                .wrap(),
                            );
                            // 1. Nation picker
                            section_heading(ui, "1. NAZIONE");
                            theme::text_input(
                                ui,
                                "menu-search",
                                &mut menu.search,
                                "Cerca nazione, capitale o continente...",
                                0.0,
                                34.0,
                                Some(Icon::Search),
                            );
                            let briefs = crate::economy::world_briefs();
                            let displayed = filter_menu_nations(&briefs, &menu.search);
                            let mut chosen_nation: Option<String> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("menu_nations")
                                .max_height(205.0)
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    let grid_w = ui.available_width();
                                    let col_w = ((grid_w - 6.0) * 0.5).max(90.0);
                                    for row in displayed.chunks(2) {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            for brief in row {
                                                let active = focus.selected.as_deref()
                                                    == Some(brief.iso_num.as_str());
                                                if nation_pick_card(ui, brief, active, col_w)
                                                    .clicked()
                                                {
                                                    chosen_nation = Some(brief.iso_num.clone());
                                                }
                                            }
                                        });
                                    }
                                });
                            if let Some(iso) = chosen_nation {
                                sfx.play(SfxKind::NationSelect);
                                focus.selected = Some(iso);
                            }
                            let picked = focus.selected.clone();
                            match picked.as_deref() {
                                Some(iso) => {
                                    let economy = economies
                                        .iter()
                                        .find(|(nation, _)| nation.iso_num == iso)
                                        .map(|(_, economy)| economy.clone())
                                        .or_else(|| {
                                            crate::economy::opening_nation_for(player_iso(), iso)
                                        });
                                    if let Some(economy) = economy {
                                        draw_start_dossier(ui, &economy);
                                    }
                                }
                                None => {
                                    egui::Frame::new()
                                        .fill(egui::Color32::from_rgba_unmultiplied(22, 27, 34, 240))
                                        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                                        .corner_radius(egui::CornerRadius::same(8))
                                        .inner_margin(egui::Margin::symmetric(14, 12))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new("Nessuna nazione selezionata")
                                                    .size(12.5)
                                                    .color(START_MUTED),
                                            );
                                        });
                                }
                            }
                            // 2. Role
                            section_heading(ui, "2. COME VUOI INIZIARE?");
                            let role_w = ((content_w - 8.0) * 0.5).max(120.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if role_card(
                                    ui,
                                    role_w,
                                    menu.role_government,
                                    Icon::Shield,
                                    "Governo Subito",
                                    "Comandi subito l’esecutivo: bilancio, tasse, energia, leggi e guerra.",
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.role_government = true;
                                }
                                if role_card(
                                    ui,
                                    role_w,
                                    !menu.role_government,
                                    Icon::Award,
                                    "All’Opposizione · Carriera da Politico",
                                    "Parti all’Opposizione: costruisci consenso, gestisci la campagna e vinci le elezioni!",
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    menu.role_government = false;
                                }
                            });
                            ui.add_space(4.0);
                            // Primary start + load actions
                            let saves_count = overlay.save_slots.len();
                            let load_label = format!("Continua / Carica Partita ({saves_count})");
                            let load_size = theme::button_auto_size(
                                ui,
                                &load_label,
                                Some(Icon::FolderOpen),
                                ButtonSize::Medium,
                            );
                            let total_w = ui.available_width();
                            let start_w = (total_w - load_size.x - 8.0).max(150.0);
                            let mut start_clicked = false;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let can_start = picked.is_some();
                                if theme::button_with_icon_sized(
                                    ui,
                                    "Inizia Simulazione 2026",
                                    Icon::Play,
                                    ButtonVariant::Primary,
                                    ButtonSize::Medium,
                                    egui::vec2(start_w, 40.0),
                                    ButtonSurface::Standard,
                                    can_start,
                                )
                                .clicked()
                                    && can_start
                                {
                                    start_clicked = true;
                                }
                                if theme::button_with_icon_sized(
                                    ui,
                                    &load_label,
                                    Icon::FolderOpen,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                    egui::vec2(load_size.x, 40.0),
                                    ButtonSurface::Standard,
                                    true,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    overlay.open_save_load();
                                }
                            });
                            if start_clicked {
                                if let Some(iso) = picked.as_deref() {
                                    sfx.play(SfxKind::UiClick);
                                    begin_run(
                                        iso,
                                        menu.role_government,
                                        focus,
                                        phase,
                                        view,
                                        world,
                                        economies,
                                        news,
                                        politics_ui,
                                        economy_ui,
                                        world_ui,
                                        tab,
                                        inspector_tab,
                                        clock,
                                        time_speed,
                                    );
                                    // Web handleStartGame: fresh world running at 1x,
                                    // overlays closed, drawer open on initial tab.
                                    overlay.close_all_overlays();
                                    overlay.drawer_open = true;
                                    overlay.pause_last_running_speed = GameSpeed::X1;
                                    overlay.refresh_saves();
                                    focus.hovered = None;
                                    focus.hovered_province = None;
                                    time_speed.set_speed(GameSpeed::X1);
                                    menu.view = StartMenuView::Main;
                                    menu.search.clear();
                                }
                                return;
                            }
                            // Secondary tools: settings / controls / mute
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                let imp_size = theme::button_auto_size(
                                    ui,
                                    "Impostazioni",
                                    Some(Icon::Sliders),
                                    ButtonSize::Medium,
                                );
                                let ctrl_size = theme::button_auto_size(
                                    ui,
                                    "Comandi",
                                    Some(Icon::Keyboard),
                                    ButtonSize::Medium,
                                );
                                let muted = settings.audio.muted;
                                let (mute_label, mute_icon) = if muted {
                                    ("Muto", Icon::Mute)
                                } else {
                                    ("Audio", Icon::Volume)
                                };
                                let mute_size = theme::button_auto_size(
                                    ui,
                                    mute_label,
                                    Some(mute_icon),
                                    ButtonSize::Medium,
                                );
                                if theme::button_with_icon_sized(
                                    ui,
                                    "Impostazioni",
                                    Icon::Sliders,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                    egui::vec2(imp_size.x, 34.0),
                                    ButtonSurface::Standard,
                                    true,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    overlay.open_settings(SettingsTab::Audio);
                                }
                                if theme::button_with_icon_sized(
                                    ui,
                                    "Comandi",
                                    Icon::Keyboard,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                    egui::vec2(ctrl_size.x, 34.0),
                                    ButtonSurface::Standard,
                                    true,
                                )
                                .clicked()
                                {
                                    sfx.play(SfxKind::UiClick);
                                    overlay.open_settings(SettingsTab::Controls);
                                }
                                if theme::button_with_icon_sized(
                                    ui,
                                    mute_label,
                                    mute_icon,
                                    ButtonVariant::Ghost,
                                    ButtonSize::Medium,
                                    egui::vec2(mute_size.x, 34.0),
                                    ButtonSurface::Standard,
                                    true,
                                )
                                .clicked()
                                {
                                    settings.audio.muted = !muted;
                                    if !settings.audio.muted {
                                        sfx.play_delayed(SfxKind::UiClick, 0.02);
                                    }
                                }
                            });
                            ui.label(
                                egui::RichText::new(latest_save_hint(overlay))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                            if overlay.menu_confirm_quit {
                                quit_confirm_box(ui, overlay, sfx, app_exit);
                            } else if CommandButton::new("Esci dal Gioco", ButtonVariant::Danger)
                                .surface(ButtonSurface::Standard)
                                .icon(Icon::Power)
                                .show(ui)
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                overlay.menu_confirm_quit = true;
                            }
                            if !notice.message.is_empty() {
                                ui.label(
                                    egui::RichText::new(&notice.message)
                                        .size(11.5)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            }
                        });
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    menu: &mut StartMenuState,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    app_exit: &mut MessageWriter<AppExit>,
) {
    match menu.view {
        StartMenuView::Main => {
            draw_start_main_panel(ctx, overlay, settings, sfx, menu, app_exit);
        }
        StartMenuView::NewGame => {
            draw_start_new_game(
                ctx,
                focus,
                phase,
                view,
                clock,
                time_speed,
                world,
                economies,
                notice,
                news,
                menu,
                politics_ui,
                economy_ui,
                world_ui,
                tab,
                inspector_tab,
                overlay,
                settings,
                sfx,
                app_exit,
            );
        }
    }
}

/// Reset the live world resources + economy entities to the opening 2026
/// state via the pure `save::reset_opening_world` helper.
fn reset_live_world(
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    player_iso: &str,
    role_government: bool,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    crate::save::reset_opening_world_as(
        player_iso,
        role_government,
        clock,
        time_speed,
        &mut world.0,
        &mut world.1,
        &mut world.2,
        &mut world.3,
        &mut world.4,
        &mut world.5,
        &mut world.6,
        &mut world.7,
        news,
        &mut nations,
    );
    write_back(economies, &nations);
}

/// Back to the initial menu (web `handleReturnToMainMenu`): closes overlays,
/// clears hover/selection, pauses the clock and switches phase. The live world
/// is reset to the fresh opening 2026 state so the menu shows day-0 values and
/// the next "Inizia Simulazione 2026" never inherits the previous game.
#[allow(clippy::too_many_arguments)]
fn return_to_main_menu(
    overlay: &mut UiOverlayState,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    menu: &mut StartMenuState,
) {
    reset_live_world(clock, time_speed, world, economies, news, "380", true);
    overlay.reset_for_main_menu();
    focus.hovered = None;
    focus.hovered_province = None;
    focus.selected = Some(player_iso().to_string());
    *phase = PlayPhase::Menu;
    *tab = UiTab::State;
    *inspector_tab = InspectorTab::Overview;
    menu.role_government = world.5.player_government;
    menu.view = StartMenuView::Main;
    menu.search.clear();
    overlay.refresh_saves();
}

/// Apply a Save/Load modal outcome: capture+write, read+apply, delete or
/// back to the main menu. Errors stay in the modal notice (and footer).
#[allow(clippy::too_many_arguments)]
fn process_save_outcome(
    outcome: SaveOutcome,
    overlay: &mut UiOverlayState,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    notice: &mut SaveNotice,
    menu: &mut StartMenuState,
    app_exit: &mut MessageWriter<AppExit>,
) {
    match outcome {
        SaveOutcome::None => {}
        SaveOutcome::Close => overlay.close_save_load(),
        SaveOutcome::Save(raw_slot) => {
            let snapshot = NativeSave::capture(
                clock, &world.0, &world.1, &world.2, &world.3, &world.4, &world.5, &world.6,
                &world.7, news, economies,
            );
            match write_save_slot(&save_dir(), &raw_slot, &snapshot) {
                Ok(meta) => {
                    let message = format!("Partita salvata nello slot \"{}\".", meta.slot);
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    notice.message = message;
                }
                Err(err) => {
                    let message = format!("Errore salvataggio: {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                }
            }
            overlay.refresh_saves();
        }
        SaveOutcome::Load(raw_slot) => {
            let path = save_path_for(&save_dir(), &sanitize_slot(&raw_slot));
            match read_save_entry(&path) {
                Ok((meta, save)) => match save.apply(
                    clock,
                    &mut world.0,
                    &mut world.1,
                    &mut world.2,
                    &mut world.3,
                    &mut world.4,
                    &mut world.5,
                    &mut world.6,
                    &mut world.7,
                    news,
                    economies,
                ) {
                    Ok(()) => {
                        time_speed.set_speed(GameSpeed::Paused);
                        *phase = PlayPhase::Running;
                        focus.hovered = None;
                        focus.hovered_province = None;
                        focus.selected = Some(player_iso().to_string());
                        overlay.close_all_overlays();
                        overlay.drawer_open = false;
                        overlay.pause_last_running_speed = GameSpeed::X1;
                        *inspector_tab = InspectorTab::Overview;
                        menu.role_government = world.5.player_government;
                        menu.view = StartMenuView::Main;
                        menu.search.clear();
                        let message = format!("Partita \"{}\" caricata (in pausa).", meta.slot);
                        overlay.save_notice = message.clone();
                        overlay.save_notice_is_error = false;
                        notice.message = message;
                        overlay.refresh_saves();
                    }
                    Err(err) => {
                        let message = format!("Impossibile caricare \"{raw_slot}\": {err}");
                        overlay.save_notice = message.clone();
                        overlay.save_notice_is_error = true;
                        notice.message = message;
                    }
                },
                Err(err) => {
                    let message = format!("Impossibile caricare \"{raw_slot}\": {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                }
            }
        }
        SaveOutcome::Delete(slot) => {
            match delete_save_slot(&save_dir(), &slot) {
                Ok(()) => {
                    let message = format!("Salvataggio \"{slot}\" eliminato.");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    notice.message = message;
                }
                Err(err) => {
                    let message = format!("Impossibile eliminare \"{slot}\": {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                }
            }
            overlay.refresh_saves();
        }
        SaveOutcome::ReturnToMenu => {
            return_to_main_menu(
                overlay,
                clock,
                time_speed,
                world,
                economies,
                news,
                focus,
                phase,
                tab,
                inspector_tab,
                menu,
            );
        }
    }
    let _ = app_exit;
}

#[allow(clippy::too_many_arguments)]
fn begin_run(
    iso: &str,
    role_government: bool,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
) {
    // Web handleStartGame always creates `createInitialWorldState(iso, role)`:
    // reset the live world first so a new game never inherits the previous one,
    // even if this is reached without the menu-return reset.
    if !world_isos().any(|known| known == iso) {
        return;
    }
    reset_live_world(
        clock,
        time_speed,
        world,
        economies,
        news,
        iso,
        role_government,
    );
    if !set_player_iso(iso) {
        return;
    }
    for (_, mut economy) in economies.iter_mut() {
        crate::economy::reseat_player_party_for_role(&mut economy, iso, role_government);
    }
    let mut nations: Vec<NationEconomy> = if economies.iter().next().is_some() {
        economies
            .iter()
            .map(|(_, economy)| economy.clone())
            .collect()
    } else {
        crate::economy::opening_snapshot(iso, role_government).nations
    };
    if let Some(player_nation) = nations.iter_mut().find(|nation| nation.iso_num == iso) {
        world
            .5
            .initialize_role(player_nation, role_government, clock.day);
        for (_, mut economy) in economies.iter_mut() {
            if economy.iso_num == iso {
                *economy = player_nation.clone();
            }
        }
    }
    crate::diplomacy::reseat_opening(&mut world.4, &world.3, &world.2, &nations);
    crate::war::allocate_player_fronts(&mut world.2, iso);
    // Fresh world opening: seed EU state (22%, not federated) on a new game.
    world.4.eu_federation_progress = crate::diplomacy::opening_eu_progress();
    world.4.eu_federated = false;
    focus.selected = Some(iso.to_string());
    politics_ui.tab = if role_government {
        PoliticsSubTab::Situation
    } else {
        PoliticsSubTab::Elections
    };
    politics_ui.use_concessions = false;
    politics_ui.category = None;
    politics_ui.last_vote = None;
    economy_ui.sub_tab = EconomySubTab::Taxes;
    world_ui.search.clear();
    world_ui.filter = WorldFilter::Major;
    *tab = if role_government {
        UiTab::State
    } else {
        UiTab::Politics
    };
    *inspector_tab = InspectorTab::Overview;
    *phase = PlayPhase::Running;
    // Wave 2: start on globe with ships visible (per spec visualization)
    *view = MapView::Globe;
    let nation_name = crate::economy::nation_name(iso).unwrap_or(iso).to_string();
    if role_government {
        news.push(
            clock.day,
            format!("[sim · info] Simulazione avviata: {nation_name} (Governo)"),
        );
    } else {
        let party = nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .and_then(|nation| nation.parties.iter().find(|party| party.is_player_party))
            .map(|party| party.name.clone())
            .unwrap_or_else(|| "il tuo partito".into());
        news.push_draft(&crate::news::NewsDraft {
            day: clock.day,
            category: "politics",
            severity: "info",
            title: format!(
                "Nuova sfida politica in {nation_name}: Nuovo Leader scende in campo!"
            ),
            body: format!(
                "Aperta la corsa alle elezioni tra 180 giorni: {party} presenta il programma elettorale per conquistare la guida del Paese."
            ),
            nation_iso: iso.to_string(),
        });
    }
}

fn player_nation(economies: &Query<(&Nation, &mut NationEconomy)>) -> Option<NationEconomy> {
    economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso())
        .map(|(_, economy)| economy.clone())
}

#[allow(clippy::too_many_arguments)]
fn answer_proposal(
    diplomacy: &mut crate::diplomacy::DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    proposal_id: &str,
    accept: bool,
    news: &mut NewsLog,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    if let Ok(drafts) = crate::diplomacy::respond_with_news(
        diplomacy,
        intel,
        wars,
        &mut nations,
        clock.day,
        campaign.player_government,
        proposal_id,
        accept,
    ) {
        news.push_drafts(&drafts);
    }
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

fn nation_slice(economies: &Query<(&Nation, &mut NationEconomy)>) -> Vec<NationEconomy> {
    economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect()
}

fn run_intel_budget(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    level: crate::intel::BudgetLevel,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_budget_level(intel, &nations, campaign.player_government, level) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_posture(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    posture: crate::intel::Posture,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_posture(intel, &nations, campaign.player_government, posture) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_sweep(
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::player_sweep(
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn run_intel_recruit(
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::recruit_agent(
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn run_intel_assign(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    agent_id: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::assign_agent(
        intel,
        &nations,
        campaign.player_government,
        target,
        agent_id,
    ) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_exfil(
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::exfiltrate_network(intel, &nations, campaign.player_government, target) {
        Ok(message) | Err(message) => message,
    }
}

fn run_intel_op(
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    kind: crate::intel::OpKind,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::launch_player_op(
        intel,
        &mut nations,
        wars,
        clock.day,
        campaign.player_government,
        target,
        kind,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

#[allow(clippy::too_many_arguments)]
fn run_foreign_action(
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    action: crate::foreign::ForeignAction,
    day: u32,
    news: &mut NewsLog,
    instruments: Option<&[crate::intel::SanctionInstrument]>,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let result = crate::foreign::act_detailed(
        action,
        intel,
        wars,
        diplomacy,
        &mut nations,
        target,
        campaign.player_government,
        day,
        instruments,
    );
    let message = match result {
        Ok(outcome) => {
            news.push_drafts(&outcome.news);
            let extra = match action {
                crate::foreign::ForeignAction::DeclareWar => {
                    Some(crate::foreign::declare_war_news(day, player_iso(), target))
                }
                crate::foreign::ForeignAction::ProposePeace => {
                    Some(crate::foreign::peace_news(day, player_iso(), target))
                }
                _ => None,
            };
            if let Some(item) = extra {
                news.push_draft(&item);
            }
            outcome.message
        }
        Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

fn evaluate_mandate_after_fiscal(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    clock: &GameClock,
    news: &mut NewsLog,
) {
    let had_outcome = world.7.outcome.is_some();
    if let Some(nation) = player_nation(economies) {
        mandate::evaluate(
            &mut world.7,
            &nation,
            &world.5,
            clock.day,
            clock.is_month_end(),
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

#[allow(clippy::too_many_arguments)]
fn run_fiscal(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    field: &str,
    delta: f64,
    tax: bool,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let result = if tax {
        crate::economy::nudge_player_tax(
            &mut nations,
            market,
            wars,
            diplomacy,
            clock.day,
            field,
            delta,
            campaign.player_government,
        )
    } else {
        crate::economy::nudge_player_budget(
            &mut nations,
            market,
            wars,
            diplomacy,
            clock.day,
            field,
            delta,
            campaign.player_government,
        )
    };
    write_back(economies, &nations);
    match result {
        Ok(()) => "Bilancio aggiornato".into(),
        Err(message) => message,
    }
}

fn run_plant(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: &str,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::build_player_plant(
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        kind,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

fn write_back(economies: &mut Query<(&Nation, &mut NationEconomy)>, nations: &[NationEconomy]) {
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

fn run_campaign_action(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    action: crate::campaign::CampaignAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::campaign::execute(campaign, &mut economy, clock.day, action) {
                Ok(message) | Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_cabinet(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    ministry: Option<crate::cabinet::Ministry>,
    politician_id: Option<String>,
    news: &mut NewsLog,
) -> String {
    let Some(ministry) = ministry else {
        return "Dicastero assente".into();
    };
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            let result = if let Some(id) = politician_id {
                crate::cabinet::appoint(
                    &mut economy,
                    ministry,
                    &id,
                    campaign.player_government,
                    day,
                )
            } else {
                crate::cabinet::dismiss(&mut economy, ministry, campaign.player_government, day)
            };
            return match result {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_decommission(
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    index: usize,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::decommission_player_plant(
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        index,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

fn run_opposition_action(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    action: crate::politics::OppositionAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::politics::perform_opposition_detailed(
                &mut economy,
                campaign,
                clock.day,
                action,
            ) {
                Ok(outcome) => {
                    news.push_drafts(&outcome.news);
                    outcome.message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn run_snap_election(
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::campaign::call_snap_election(campaign, &mut economy, clock.day) {
                Ok(()) => "Elezioni anticipate convocate".into(),
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

fn acknowledge_player(
    mandate: &mut MandateState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            mandate::acknowledge(mandate, &mut economy);
            break;
        }
    }
}

fn live_roll() -> f64 {
    // shortcut: the live roll is not saved, so a load starts a new sequence
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0xA5A5_1F3C_9E37_79B9);
    let mut state = STATE.load(Ordering::Relaxed);
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    STATE.store(state, Ordering::Relaxed);
    (state >> 11) as f64 / ((1u64 << 53) as f64)
}

/// Gate del tempo, unico per i bottoni manuali e per il continuo:
/// evento in attesa di scelta o outcome da confermare fermano il mondo.
fn time_blocked(world: &WorldResources) -> bool {
    world.6.pending.is_some() || world.7.outcome.is_some()
}

/// Un giorno di mondo + valutazione mandato: lo stesso step usato dai
/// bottoni "Avanza giorno/mese" e dal system continuo (nessuna doppia logica).
fn advance_one_day(
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
) {
    advance_live(
        clock,
        &mut world.0,
        &mut world.1,
        &mut world.2,
        &mut world.3,
        &mut world.4,
        &mut world.5,
        &mut world.6,
        economies,
        news,
    );
    let had_outcome = world.7.outcome.is_some();
    if let Some(nation) = player_nation(economies) {
        mandate::evaluate(
            &mut world.7,
            &nation,
            &world.5,
            clock.day,
            clock.is_month_end(),
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

/// Tempo continuo: solo in `Running`, solo se velocita' != pausa e nessun
/// gate attivo. Il residuo resta in `ClockSpeed`; se un gate scatta a meta'
/// batch i giorni dovuti restanti si perdono (niente raffica alla ripresa).
#[allow(clippy::too_many_arguments)]
fn advance_continuous_time(
    time: Res<Time>,
    phase: Res<PlayPhase>,
    overlay: Res<UiOverlayState>,
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
    mut world: WorldResources,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut news: ResMut<NewsLog>,
) {
    // Web heartbeat pauses while Pause/Settings/SaveLoad are open (and
    // Pause has already forced GameSpeed::Paused, keeping Settings/SaveLoad
    // from overwriting the chosen speed underneath).
    if *phase != PlayPhase::Running || time_blocked(&world) || overlay.any_modal_open() {
        return;
    }
    let delta = time.delta_secs().min(MAX_FRAME_SECS);
    let (days, carry) = days_due(delta, time_speed.speed, time_speed.carry_secs);
    time_speed.carry_secs = carry;
    for _ in 0..days {
        advance_one_day(&mut clock, &mut world, &mut economies, &mut news);
        if time_blocked(&world) || overlay.any_modal_open() {
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn advance_live(
    clock: &mut GameClock,
    market: &mut GlobalMarket,
    climate: &mut ClimateState,
    wars: &mut ActiveWars,
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    campaign: &mut CampaignState,
    events: &mut EventState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    let war_news = advance_world(
        clock,
        market,
        climate,
        wars,
        &mut nations,
        intel,
        diplomacy,
        campaign,
        events,
        &mut live_roll,
    );
    for item in war_news {
        news.push_draft(&item);
    }
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_menu_defaults_to_main_view_and_government_role() {
        let menu = StartMenuState::default();
        assert_eq!(menu.view, StartMenuView::Main);
        assert!(menu.role_government);
        assert!(menu.search.is_empty());
        assert_eq!(StartMenuView::default(), StartMenuView::Main);
    }

    #[test]
    fn start_menu_nation_filter_matches_web_contract() {
        let briefs = crate::economy::world_briefs();
        let featured = filter_menu_nations(&briefs, "");
        assert_eq!(featured.len(), FEATURED_NATIONS.len());
        for (index, iso) in FEATURED_NATIONS.iter().enumerate() {
            assert_eq!(featured[index].iso_num, *iso);
        }
        let italy = filter_menu_nations(&briefs, "italia");
        assert_eq!(italy.first().map(|b| b.iso_num.as_str()), Some("380"));
        assert!(!filter_menu_nations(&briefs, "europa").is_empty());
        let all = filter_menu_nations(&briefs, "a");
        assert!(all.len() <= 18);
        assert!(all.windows(2).all(|pair| pair[0].gdp_b >= pair[1].gdp_b));
    }
}
