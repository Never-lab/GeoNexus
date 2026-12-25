use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    audio::{SfxKind, SfxRequests},
    cabinet::{self, CabinetDirectiveId, Ministry, MissionMinistry, ScandalChoice},
    camera::CameraFocus,
    campaign::CampaignState,
    countries::{lat_lon_to_vec3, Nation, NationCentroid},
    diplomacy::{
        evaluate_treaty_acceptance, format_italian_date, hold_summit, propose_detailed_treaty,
        renew_treaty, revoke_treaty, summit_cooldown_remaining, summit_official, treaty_kind_label,
        treaty_meta, DiplomacyState, ExchangeRecord, SummitTrack, Treaty, TreatyEvaluation,
        TreatyKind, TREATY_ORDER,
    },
    economy::{
        advance_world, confirm_tax_maneuver, estimated_tax_revenue_b, format_billions,
        format_signed_billions, laffer_rate, maneuver_cp_cost, preview_tax_change, world_isos,
        ClimateState, GlobalMarket, KpiBreakdown, KpiTone, NationEconomy, NationKpiBreakdowns,
        TaxManeuverDraft, LAFFER_PEAKS,
    },
    economy::{player_iso, set_player_iso},
    events::{resolve_choice, EventState},
    game::{
        days_due, view_legend_detail, ClockSpeed, GameClock, GameSpeed, MapLegendKind,
        MapLegendStop, MapMode, MapView, PlayPhase, FEATURED_NATIONS, MAX_FRAME_SECS,
    },
    globe::{plant_marker_tooltip, GLOBE_RADIUS},
    icons::Icon,
    intel::IntelState,
    mandate::{self, MandateState},
    modals::{
        backdrop, draw_fps_badge, draw_pause_modal, draw_save_load_modal, draw_settings_modal,
        modal_frame, PauseInfo, PauseOutcome, SaveOutcome, TEST_NOTICE_SUCCESS,
    },
    news::{NewsItem, NewsLog},
    overlay::{
        next_fullscreen_mode, speed_for_digit, tab_index_for_alt_digit, SettingsTab,
        TreatyNegotiatorTab, UiOverlayState,
    },
    picking::{HoveredPlantMarker, NationFocus, ShellPointerBlock, UiRect},
    politicians::{ministry_meta, trait_meta},
    save::{
        delete_save_slot, read_save_entry, sanitize_slot, save_dir, save_path_for, write_save_slot,
        NativeSave, SaveNotice,
    },
    settings::{FpsMeter, GameSettings},
    theme::{self, ButtonSize, ButtonSurface, ButtonVariant, CommandButton},
    war::{
        self, ActiveWars, AidKind, CampaignDirective, DefensePosture, DefensePriority,
        ReinforcementPriority, TreatyTerm, WAR_DECLARE_COST,
    },
};

#[derive(Debug, Resource, Clone, Copy, PartialEq, Eq, Default)]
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
    /// Last active scandal ids seen by the Government panel (drives the
    /// one-shot Scandal stinger when a new scandal breaks).
    pub last_scandal_ids: Vec<String>,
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

/// HUD KPI chip ids in display order (web `App.tsx:1663-1769`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudKpi {
    Gdp,
    Treasury,
    DebtSpread,
    Energy,
    Approval,
}

impl HudKpi {
    pub const ALL: [Self; 5] = [
        Self::Gdp,
        Self::Treasury,
        Self::DebtSpread,
        Self::Energy,
        Self::Approval,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gdp => "PIL",
            Self::Treasury => "CASSA",
            Self::DebtSpread => "DEBITO / SPREAD",
            Self::Energy => "ENERGIA",
            Self::Approval => "CONSENSO",
        }
    }

    pub fn tab(self) -> UiTab {
        match self {
            Self::Gdp | Self::Treasury | Self::DebtSpread => UiTab::Economy,
            Self::Energy => UiTab::Energy,
            Self::Approval => UiTab::Politics,
        }
    }

    pub fn breakdown(self, breakdowns: &NationKpiBreakdowns) -> &KpiBreakdown {
        match self {
            Self::Gdp => &breakdowns.gdp,
            Self::Treasury => &breakdowns.treasury,
            Self::DebtSpread => &breakdowns.debt_spread,
            Self::Energy => &breakdowns.energy,
            Self::Approval => &breakdowns.approval,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudChipState {
    Neutral,
    Ok,
    Warn,
    Danger,
}

/// HUD chip state thresholds (web `.hud-kpi-chip.state-*` classes).
pub fn hud_chip_state(kpi: HudKpi, economy: &NationEconomy) -> HudChipState {
    match kpi {
        HudKpi::Gdp => HudChipState::Neutral,
        HudKpi::Treasury => {
            if economy.monthly_balance_b < -4.0 {
                HudChipState::Warn
            } else {
                HudChipState::Neutral
            }
        }
        HudKpi::DebtSpread => {
            if economy.spread_bps > 220.0 {
                HudChipState::Danger
            } else {
                HudChipState::Neutral
            }
        }
        HudKpi::Energy => {
            if economy.energy_reserve_ratio < 0.96 {
                HudChipState::Danger
            } else {
                HudChipState::Ok
            }
        }
        HudKpi::Approval => {
            if economy.approval_pct < 38.0 {
                HudChipState::Danger
            } else if economy.approval_pct < 48.0 {
                HudChipState::Warn
            } else {
                HudChipState::Ok
            }
        }
    }
}

/// Initial page size of the World nation list (web loads 60 at a time).
pub const WORLD_PAGE: usize = 60;

#[derive(Resource)]
pub struct WorldUiState {
    pub search: String,
    pub filter: WorldFilter,
    /// HUD KPI chip currently hovered/inspected (drives the breakdown popover).
    pub hovered_hud_kpi: Option<HudKpi>,
    /// Last popover rect so the popover stays open while the pointer is on it.
    pub hud_popover_rect: Option<egui::Rect>,
    /// Screen rect of the hovered HUD chip (popover anchor).
    pub hud_chip_anchor: Option<egui::Rect>,
    /// News tab category filter (`None` = Tutte).
    pub news_filter: Option<String>,
    /// Visible rows cap in the World list (`Mostra altre` adds `WORLD_PAGE`).
    pub world_limit: usize,
    /// Treaty armed for two-step revoke confirmation (shared inspector/negotiator).
    pub treaty_revoke_confirm: Option<String>,
}

impl Default for WorldUiState {
    fn default() -> Self {
        Self {
            search: String::new(),
            filter: WorldFilter::default(),
            hovered_hud_kpi: None,
            hud_popover_rect: None,
            hud_chip_anchor: None,
            news_filter: None,
            world_limit: WORLD_PAGE,
            treaty_revoke_confirm: None,
        }
    }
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
    /// Party inspected in the hemicycle breakdown (web `inspectedPartyId`).
    pub inspected_party: Option<String>,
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
            inspected_party: None,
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
    pub draft: TaxManeuverDraft,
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
            last_scandal_ids: Vec::new(),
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

/// Government tab modals (appointment / dossier) are open.
pub fn government_modal_open(gov_ui: &GovernmentUiState) -> bool {
    gov_ui.dossier.is_some() || gov_ui.replace_ministry.is_some()
}

/// Modal closed first by Esc (before the regular drawer/pause chain).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EscModalTarget {
    Negotiator,
    Appoint,
    Dossier,
    None,
}

fn esc_modal_target(overlay: &UiOverlayState, gov_ui: &GovernmentUiState) -> EscModalTarget {
    if overlay.treaty_negotiator_iso.is_some() {
        EscModalTarget::Negotiator
    } else if gov_ui.replace_ministry.is_some() {
        EscModalTarget::Appoint
    } else if gov_ui.dossier.is_some() {
        EscModalTarget::Dossier
    } else {
        EscModalTarget::None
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
    mut gov_ui: ResMut<GovernmentUiState>,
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
        match esc_modal_target(&overlay, &gov_ui) {
            EscModalTarget::Negotiator => {
                sfx.play(SfxKind::UiClick);
                overlay.close_treaty_negotiator();
                return;
            }
            EscModalTarget::Appoint => {
                sfx.play(SfxKind::UiClick);
                gov_ui.replace_ministry = None;
                return;
            }
            EscModalTarget::Dossier => {
                sfx.play(SfxKind::UiClick);
                gov_ui.dossier = None;
                return;
            }
            EscModalTarget::None => {}
        }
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
        || overlay.any_modal_open()
        || government_modal_open(&gov_ui)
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
    marker_layer: ResMut<'w, crate::globe::PlantMarkerLayer>,
    hovered_plant: Res<'w, HoveredPlantMarker>,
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
    camera_focus: ResMut<'w, CameraFocus>,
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

// --- Floating shell geometry (web layout.css:548-720, 907-998) -------------

const RAIL_LEFT: f32 = 12.0;
const RAIL_TOP: f32 = 70.0;
const RAIL_WIDTH: f32 = 72.0;
const DRAWER_LEFT: f32 = 94.0;
const DRAWER_TOP: f32 = 70.0;
const DOCK_RIGHT: f32 = 14.0;
const DOCK_BOTTOM: f32 = 48.0;
const INSPECTOR_RIGHT: f32 = 14.0;
const INSPECTOR_TOP: f32 = 70.0;
const DRAWER_HEADER_HEIGHT: f32 = 52.0;
const DRAWER_FOOTER_ROW_HEIGHT: f32 = 30.0;
const DRAWER_FOOTER_PAD_Y: f32 = 10.0;

/// Web `.command-drawer` width: `clamp(460px, 34vw, 540px)`.
fn drawer_width(viewport_width: f32) -> f32 {
    (viewport_width * 0.34).clamp(460.0, 540.0)
}

/// Web `.command-drawer` height: top HUD+12 to bottom ticker+12.
fn drawer_height(viewport_height: f32) -> f32 {
    (viewport_height - DRAWER_TOP - DOCK_BOTTOM).max(160.0)
}

fn rail_area_offset() -> [f32; 2] {
    [RAIL_LEFT, RAIL_TOP]
}

fn drawer_area_offset() -> [f32; 2] {
    [DRAWER_LEFT, DRAWER_TOP]
}

fn dock_area_offset() -> [f32; 2] {
    [-DOCK_RIGHT, -DOCK_BOTTOM]
}

fn inspector_area_offset() -> [f32; 2] {
    [-INSPECTOR_RIGHT, INSPECTOR_TOP]
}

/// `.nav-rail` max-height leaves the ticker strip (36+12) and a 16px gap.
fn rail_max_height(viewport_height: f32) -> f32 {
    (viewport_height - RAIL_TOP - DOCK_BOTTOM - 16.0).max(120.0)
}

/// `.foreign-inspector` width: 356px, narrowed to 324px under 1000px.
fn inspector_width(viewport_width: f32) -> f32 {
    if viewport_width < 1000.0 {
        324.0
    } else {
        356.0
    }
}

/// `.foreign-inspector` max-height leaves room for legend + dock pills below.
fn inspector_max_height(viewport_height: f32) -> f32 {
    (viewport_height - INSPECTOR_TOP - DOCK_BOTTOM - 100.0).max(160.0)
}

/// Drawer footer height from the wrapped notice height (0 when empty):
/// top 1px divider + 10px padding + 30px buttons + notice gap/text + 10px.
fn drawer_footer_height(notice_height: f32) -> f32 {
    let notice = if notice_height > 0.0 {
        6.0 + notice_height
    } else {
        0.0
    };
    1.0 + DRAWER_FOOTER_PAD_Y + DRAWER_FOOTER_ROW_HEIGHT + notice + DRAWER_FOOTER_PAD_Y
}

/// Rail/drawer tab icon mapping (web `App.tsx:1845-1864`, `1361-1385`).
fn rail_icon(tab: UiTab) -> Icon {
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
fn drawer_icon(tab: UiTab) -> Icon {
    match tab {
        UiTab::Government => Icon::Briefcase,
        other => rail_icon(other),
    }
}

/// Per-tab rail alerts derived from real state (web `App.tsx:1391-1426`).
/// Overview/intelligence warnings need engine helpers not ported yet and stay
/// off rather than inventing thresholds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RailAlerts {
    government: bool,
    energy: bool,
    politics: bool,
    world_proposals: usize,
    war: bool,
}

impl RailAlerts {
    fn alert_for(self, tab: UiTab) -> bool {
        match tab {
            UiTab::Government => self.government,
            UiTab::Energy => self.energy,
            UiTab::Politics => self.politics,
            UiTab::World => self.world_proposals > 0,
            UiTab::War => self.war,
            UiTab::State | UiTab::Economy | UiTab::Intelligence | UiTab::News => false,
        }
    }

    fn tooltip_for(self, tab: UiTab) -> String {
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
                    draw_hud_date_box(ui, clock.day, time_speed.speed);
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
        || world.7.outcome.is_some();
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
    draw_outcome_modal(ctx, &mut world, &mut economies);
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
    let ranked: Vec<(String, f64)> = economies
        .iter()
        .map(|(nation, economy)| (nation.iso_num.clone(), economy.gdp_b))
        .collect();
    label_candidate_order(ranked, player, selected, hovered)
}

/// Pure ordering behind `label_candidates`: player, selected and hovered
/// first (priority labels), then the top 40 by GDP descending, deduplicated.
fn label_candidate_order(
    mut ranked: Vec<(String, f64)>,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<String> {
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

/// True for labels that must stay readable at any zoom (player, selected,
/// hovered), exempt from the close-zoom fade.
fn is_priority_label(
    iso: &str,
    player: &str,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> bool {
    iso == player || selected == Some(iso) || hovered == Some(iso)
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

/// Maximum number of accepted labels on the globe: tighter when zoomed out
/// (whole world visible) and looser when zoomed into a continent.
fn globe_label_budget(camera_distance: f32) -> usize {
    if camera_distance >= 5.5 {
        18
    } else if camera_distance >= 4.0 {
        24
    } else {
        32
    }
}

/// Shared viewport/shell gating: 40px margin inside the viewport rect and the
/// full estimated label box must stay on screen and clear of every shell rect
/// (not just its centre), so long names never sit under HUD/panels/dock.
fn label_box_visible(
    rect: &egui::Rect,
    block: &ShellPointerBlock,
    label_rect: &egui::Rect,
) -> bool {
    let inner = rect.shrink(40.0);
    if !inner.contains(label_rect.center()) || !rect.contains_rect(*label_rect) {
        return false;
    }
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
    .any(|shell_rect| {
        let expanded = egui::Rect::from_min_max(
            egui::pos2(shell_rect.min.x - 4.0, shell_rect.min.y - 4.0),
            egui::pos2(shell_rect.max.x + 4.0, shell_rect.max.y + 4.0),
        );
        expanded.intersects(*label_rect)
    })
}

/// Anti-collision padding for nation labels vs the wider province padding
/// that enforces the visual hierarchy between the two label levels.
const NATION_LABEL_PADDING: f32 = 2.0;
const PROVINCE_LABEL_PADDING: f32 = 6.0;
/// Flat-map ortho height below which admin-1 province labels are shown.
const PROVINCE_ZOOM_GATE: f32 = 120.0;
/// Close-zoom fade of non-priority nation labels: full opacity at the
/// regional gate, fading linearly down to `NATION_LABEL_MIN_FADE` at max
/// zoom (height 40) so dense areas like Switzerland/Balkans do not become a
/// wall of text. Priority labels (player/selected/hovered) stay opaque.
const NATION_LABEL_FADE_START: f32 = 120.0;
const NATION_LABEL_FADE_END: f32 = 40.0;
const NATION_LABEL_MIN_FADE: f32 = 0.30;

fn province_labels_allowed(ortho_height: f32) -> bool {
    ortho_height < PROVINCE_ZOOM_GATE
}

fn province_label_font(nation_font_size: f32) -> f32 {
    (nation_font_size * 0.8).max(7.0)
}

fn nation_label_fade(ortho_height: f32, priority: bool) -> f32 {
    if priority || !ortho_height.is_finite() || ortho_height >= NATION_LABEL_FADE_START {
        return 1.0;
    }
    if ortho_height <= NATION_LABEL_FADE_END {
        return NATION_LABEL_MIN_FADE;
    }
    let t = (NATION_LABEL_FADE_START - ortho_height)
        / (NATION_LABEL_FADE_START - NATION_LABEL_FADE_END);
    (1.0 + (NATION_LABEL_MIN_FADE - 1.0) * t).clamp(NATION_LABEL_MIN_FADE, 1.0)
}

/// Estimated label box for decluttering: centred on the projected point,
/// width ~0.62 * font_size * chars (average glyph advance estimate, no text
/// layout pass), height = font_size.
fn label_box(pos: egui::Pos2, name: &str, font_size: f32) -> egui::Rect {
    let width = 0.62 * font_size * name.chars().count() as f32;
    egui::Rect::from_center_size(pos, egui::vec2(width, font_size))
}

/// Greedy declutter: accept the label only if its estimated box, inflated
/// by `padding`, intersects none of the already-accepted boxes. Provinces
/// pass a larger padding than nations.
fn label_box_accepted(
    accepted: &mut Vec<egui::Rect>,
    label_rect: egui::Rect,
    padding: f32,
) -> bool {
    let candidate = label_rect.expand(padding);
    if accepted.iter().any(|b| candidate.intersects(*b)) {
        return false;
    }
    accepted.push(label_rect);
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

/// Shared nation label paint: dark halo + 1px shadow, then TEXT_PRIMARY,
/// font scaled to the current zoom by the caller. `alpha` fades decluttered
/// non-priority labels at close zoom; 1.0 is full opacity.
fn paint_nation_label(
    painter: &egui::Painter,
    name: &str,
    pos: egui::Pos2,
    font_size: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    let font = egui::FontId::proportional(font_size);
    let shadow = egui::Color32::from_black_alpha((155.0 * alpha).round() as u8);
    painter.text(
        pos + egui::vec2(1.0, 1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        shadow,
    );
    painter.text(
        pos + egui::vec2(-1.0, -1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha((90.0 * alpha).round() as u8),
    );
    let [r, g, b, _] = crate::theme::TEXT_PRIMARY.to_array();
    let color = egui::Color32::from_rgba_unmultiplied(r, g, b, (255.0 * alpha).round() as u8);
    painter.text(pos, egui::Align2::CENTER_CENTER, name, font, color);
}

/// Province labels: smaller font, attenuated colour and softer shadow so the
/// nation labels stay the visual hierarchy level above them.
fn paint_province_label(painter: &egui::Painter, name: &str, pos: egui::Pos2, font_size: f32) {
    let font = egui::FontId::proportional(font_size);
    painter.text(
        pos + egui::vec2(1.0, 1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha(84),
    );
    painter.text(
        pos + egui::vec2(-1.0, -1.0),
        egui::Align2::CENTER_CENTER,
        name,
        font.clone(),
        egui::Color32::from_black_alpha(90),
    );
    painter.text(
        pos,
        egui::Align2::CENTER_CENTER,
        name,
        font,
        crate::theme::MAP_LABEL_PROVINCE,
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
    let camera_distance = cam_pos.length();
    let font_size = (66.0 / camera_distance).clamp(8.0, 15.0);
    let budget = globe_label_budget(camera_distance);

    let wanted = label_candidates(economies, player, selected, hovered);
    let by_iso = labels_by_iso(centroids);
    let rect = ctx.viewport_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("globe-labels"),
    ));
    let mut accepted: Vec<egui::Rect> = Vec::new();
    let mut drawn = 0usize;
    for iso in &wanted {
        if drawn >= budget {
            break;
        }
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let world = lat_lon_to_vec3(*lat, *lon, GLOBE_RADIUS + 0.02);
        if world.normalize_or_zero().dot(cam_dir) <= 0.16 {
            continue;
        }
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let label_rect = label_box(pos, name, font_size);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        paint_nation_label(&painter, name, pos, font_size, 1.0);
        drawn += 1;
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
        let label_rect = label_box(pos, name, font_size);
        if !label_box_visible(&rect, block, &label_rect) {
            continue;
        }
        if !label_box_accepted(&mut accepted, label_rect, NATION_LABEL_PADDING) {
            continue;
        }
        let fade = nation_label_fade(
            ortho_height,
            is_priority_label(iso, player, selected, hovered),
        );
        paint_nation_label(&painter, name, pos, font_size, fade);
    }

    // Regional labels (admin-1), gated to regional zoom like the web map:
    // smaller font, attenuated colour and wider anti-collision padding;
    // never over accepted nation boxes nor outside viewport/shell.
    if !province_labels_allowed(ortho_height) {
        return;
    }
    let Some(provinces) = provinces else {
        return;
    };
    let region_font = province_label_font(font_size);
    for (name, lat, lon, _area) in &provinces.anchors {
        let projected = crate::map::flat_project(*lon as f64, *lat as f64);
        let world = Vec3::new(projected.x, projected.y, MAP_LABEL_Z);
        let Ok(viewport) = camera.world_to_viewport(cam_transform, world) else {
            continue;
        };
        let pos = egui::pos2(viewport.x, viewport.y);
        let raw = label_box(pos, name, region_font);
        let padded = raw.expand(PROVINCE_LABEL_PADDING);
        if !label_box_visible(&rect, block, &padded) {
            continue;
        }
        if !label_box_accepted(&mut accepted, raw, PROVINCE_LABEL_PADDING) {
            continue;
        }
        paint_province_label(&painter, name, pos, region_font);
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

const TOOLTIP_OFFSET: f32 = 14.0;

/// Chooses the tooltip anchor + pivot from the available viewport space:
/// place it below/right of the cursor by default and flip to above/left when
/// the pointer sits in the farther half; the Area clamps the final rect into
/// the viewport with its real measured size (no fixed box estimate).
fn tooltip_anchor(pointer: egui::Pos2, viewport: egui::Rect) -> (egui::Pos2, egui::Align2) {
    let right_space = viewport.right() - pointer.x;
    let left_space = pointer.x - viewport.left();
    let below_space = viewport.bottom() - pointer.y;
    let above_space = pointer.y - viewport.top();
    let flip_x = right_space < left_space;
    let flip_y = below_space < above_space;
    let pos = egui::pos2(
        pointer.x
            + if flip_x {
                -TOOLTIP_OFFSET
            } else {
                TOOLTIP_OFFSET
            },
        pointer.y
            + if flip_y {
                -TOOLTIP_OFFSET
            } else {
                TOOLTIP_OFFSET
            },
    );
    let pivot = match (flip_x, flip_y) {
        (false, false) => egui::Align2::LEFT_TOP,
        (true, false) => egui::Align2::RIGHT_TOP,
        (false, true) => egui::Align2::LEFT_BOTTOM,
        (true, true) => egui::Align2::RIGHT_BOTTOM,
    };
    (pos, pivot)
}

/// Pointer anchor and viewport for the hover tooltip; None under modals,
/// outside the viewport or when the pointer is over any shell rect.
fn tooltip_placement(
    ctx: &egui::Context,
    block: &ShellPointerBlock,
) -> Option<(egui::Pos2, egui::Rect)> {
    let pointer = ctx.input(|input| input.pointer.latest_pos())?;
    let screen = ctx.viewport_rect();
    if !screen.contains(pointer) {
        return None;
    }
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
        return None;
    }
    Some((pointer, screen))
}

/// Tooltip cursore sulla nazione hoverata o sul marker di centrale. Niente
/// input: Area su layer Tooltip, non interagibile e senza sense. Le metriche
/// sono le stesse gia' mostrate per le nazioni in HUD/tab Economia/tab
/// Energia/inspector Diplomacy.
#[allow(clippy::too_many_arguments)]
fn draw_hover_tooltip(
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    hovered_province: Option<&str>,
    hovered_plant: Option<&crate::globe::PlantMarkerInfo>,
    intel: &IntelState,
    block: &ShellPointerBlock,
) {
    // Web clears the tooltip under any modal (pending/outcome included via
    // `ShellPointerBlock::modal_open`).
    if block.modal_open {
        return;
    }
    let Some((pointer, screen)) = tooltip_placement(ctx, block) else {
        return;
    };
    let (pos, pivot) = tooltip_anchor(pointer, screen);
    if let Some(plant) = hovered_plant {
        let c = plant.kind.marker_color().to_srgba();
        let swatch = egui::Color32::from_rgb(
            (c.red * 255.0).round().clamp(0.0, 255.0) as u8,
            (c.green * 255.0).round().clamp(0.0, 255.0) as u8,
            (c.blue * 255.0).round().clamp(0.0, 255.0) as u8,
        );
        egui::Area::new(egui::Id::new("hover-tooltip"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .sense(egui::Sense::empty())
            .fixed_pos(pos)
            .pivot(pivot)
            .constrain_to(screen)
            .default_width(240.0)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(220.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.0, swatch);
                            ui.label(
                                egui::RichText::new(plant_marker_tooltip(plant))
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                        ui.label(
                            egui::RichText::new(format!(
                                "{} ({})",
                                plant.nation_name, plant.iso_num
                            ))
                            .size(10.5)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                        if plant.build_days_left > 0 {
                            ui.label(
                                egui::RichText::new("In costruzione")
                                    .size(10.0)
                                    .color(crate::theme::TEXT_WARN),
                            );
                        }
                    });
            });
        return;
    }
    let Some(nation) = nation else {
        return;
    };
    egui::Area::new(egui::Id::new("hover-tooltip"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(pos)
        .pivot(pivot)
        .constrain_to(screen)
        .default_width(240.0)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(220.0);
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
                                .color(crate::theme::TEXT_PRIMARY),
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

/// Small uppercase section heading with a vector icon (inspector sections).
fn inspector_section_heading(ui: &mut egui::Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        crate::icons::icon(ui, icon, 12.0, theme::TEXT_MUTED);
        section_heading(ui, text);
    });
}

/// Compact rounded pill used for badges (ISO, role, level, probability, outcome).
fn inspector_pill(
    ui: &mut egui::Ui,
    text: &str,
    fg: egui::Color32,
    bg: egui::Color32,
    border: egui::Color32,
) {
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_XS))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(9.5).strong().color(fg));
        });
}

/// Tooltip helper: enabled widgets use hover text, disabled ones the disabled hint.
fn themed_tooltip(response: egui::Response, enabled: bool, text: &str) -> egui::Response {
    if enabled {
        response.on_hover_text(text)
    } else {
        response.on_disabled_hover_text(text)
    }
}

/// Overview stat tile (Frame BG_CARD, subtle border, 9.5 label, 12.5 bold value).
fn inspector_stat_tile(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    value: &str,
    value_color: egui::Color32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 46.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(theme::RADIUS_MD),
        theme::BG_CARD,
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &label.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(9.5),
            color: theme::TEXT_MUTED,
            extra_letter_spacing: 0.5,
            ..Default::default()
        },
    );
    let label_galley = painter.layout_job(job);
    painter.galley(
        egui::pos2(rect.left() + 9.0, rect.top() + 7.0),
        label_galley,
        theme::TEXT_MUTED,
    );
    painter.text(
        egui::pos2(rect.left() + 9.0, rect.top() + 23.0),
        egui::Align2::LEFT_TOP,
        value,
        egui::FontId::proportional(12.5),
        value_color,
    );
}

/// Summit button availability gates shared by inspector grid and negotiator modal.
#[derive(Clone, Debug, PartialEq)]
struct SummitAvailability {
    enabled: bool,
    cd_left: u32,
    host_missing: bool,
    guest_missing: bool,
    cost_label: String,
}

#[allow(clippy::too_many_arguments)]
fn summit_availability(
    meta: crate::diplomacy::SummitTrackMeta,
    cd_left: u32,
    host_present: bool,
    guest_present: bool,
    role_government: bool,
    political_capital: f64,
    treasury_b: f64,
) -> SummitAvailability {
    let host_missing = !host_present;
    let guest_missing = !guest_present;
    let enabled = role_government
        && cd_left == 0
        && host_present
        && guest_present
        && political_capital >= meta.political_cost
        && (meta.treasury_cost_b == 0.0 || treasury_b - meta.treasury_cost_b >= -30.0);
    let cost_label = if cd_left > 0 {
        format!("{cd_left}g")
    } else {
        format!("{:.0}CP", meta.political_cost)
    };
    SummitAvailability {
        enabled,
        cd_left,
        host_missing,
        guest_missing,
        cost_label,
    }
}

fn summit_tooltip(
    meta: crate::diplomacy::SummitTrackMeta,
    host_present: bool,
    guest_present: bool,
) -> String {
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    let mut tooltip = format!(
        "{} ({:.0} CP{treasury}) — {}",
        meta.label, meta.political_cost, meta.effects_preview
    );
    if !host_present {
        tooltip.push_str(" [Dicastero vacante]");
    }
    if !guest_present {
        tooltip.push_str(" [Controparte assente]");
    }
    tooltip
}

fn map_summit_error(err: &str) -> String {
    match err {
        "vertice in ricarica" => "Vertice in ricarica".to_string(),
        "capitale insufficiente" => "Capitale Politico insufficiente".to_string(),
        "cassa insufficiente" => "Fondi in cassa insufficienti".to_string(),
        "dicastero vacante" => "Dicastero vacante: nomina un ministro".to_string(),
        "guerra" => "Impossibile tenere vertici durante una guerra".to_string(),
        other => other.to_string(),
    }
}

/// Compact 2-column summit track button: short label left, cost/cooldown right.
fn summit_track_button(
    ui: &mut egui::Ui,
    label: &str,
    cost_text: &str,
    width: f32,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), sense);
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let fill = if !enabled {
            theme::BG_INPUT
        } else if hovered {
            theme::BUTTON_BG_HOVER
        } else {
            theme::BUTTON_BG
        };
        let border = if hovered {
            theme::BORDER_MEDIUM
        } else {
            theme::BORDER_SUBTLE
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_SM),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        let alpha = if enabled { 1.0 } else { 0.45 };
        let label_color = theme::with_opacity(theme::TEXT_PRIMARY, alpha);
        let label_galley = painter.layout_no_wrap(
            label.to_string(),
            egui::FontId::proportional(10.5),
            label_color,
        );
        painter.galley(
            egui::pos2(
                rect.left() + 8.0,
                rect.center().y - label_galley.size().y * 0.5,
            ),
            label_galley,
            label_color,
        );
        let cost_color = if cost_text.ends_with('g') {
            theme::TEXT_WARN
        } else {
            theme::ACCENT_BRASS
        };
        let cost_galley = painter.layout_no_wrap(
            cost_text.to_string(),
            egui::FontId::proportional(9.5),
            theme::with_opacity(cost_color, alpha),
        );
        painter.galley(
            egui::pos2(
                rect.right() - 8.0 - cost_galley.size().x,
                rect.center().y - cost_galley.size().y * 0.5,
            ),
            cost_galley,
            theme::with_opacity(cost_color, alpha),
        );
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Active treaties between `a` and `b` with their indices in `diplomacy.treaties`.
fn active_pair_treaties(diplomacy: &DiplomacyState, a: &str, b: &str) -> Vec<(usize, Treaty)> {
    diplomacy
        .treaties
        .iter()
        .enumerate()
        .filter(|(_, treaty)| {
            treaty.active && ((treaty.a == a && treaty.b == b) || (treaty.a == b && treaty.b == a))
        })
        .map(|(index, treaty)| (index, treaty.clone()))
        .collect()
}

fn treaty_revoke_key(treaty: &Treaty) -> String {
    format!("{:?}|{}|{}", treaty.kind, treaty.a, treaty.b)
}

enum TreatyRowAction {
    AskRevoke(String),
    CancelRevoke,
    Renew(usize),
    ConfirmRevoke(usize),
}

#[allow(clippy::too_many_arguments)]
fn perform_treaty_renew(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    index: usize,
    news: &mut NewsLog,
) -> String {
    let mut nations = nation_slice(economies);
    let result = renew_treaty(
        &mut world.4,
        &mut world.3,
        &mut nations,
        &world.2,
        day,
        role_government,
        index,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    result.message
}

#[allow(clippy::too_many_arguments)]
fn perform_treaty_revoke(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    index: usize,
    news: &mut NewsLog,
) -> String {
    let mut nations = nation_slice(economies);
    let result = revoke_treaty(
        &mut world.4,
        &mut world.3,
        &mut nations,
        day,
        role_government,
        index,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    result.message
}

#[allow(clippy::too_many_arguments)]
fn perform_propose_treaty(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    target_iso: &str,
    kind: TreatyKind,
    news: &mut NewsLog,
) -> (String, bool) {
    let mut nations = nation_slice(economies);
    let result = propose_detailed_treaty(
        &mut world.4,
        &mut world.3,
        &mut nations,
        &world.2,
        day,
        role_government,
        target_iso,
        kind,
        None,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    (result.message, result.ok && result.accepted)
}

/// Active treaties list with inline two-step revoke confirmation and renew.
#[allow(clippy::too_many_arguments)]
fn draw_active_treaties_list(
    ui: &mut egui::Ui,
    world: &mut WorldResources,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
    world_ui: &mut WorldUiState,
    target_iso: &str,
    role_government: bool,
) {
    let player = player_iso();
    let treaties = active_pair_treaties(&world.4, player, target_iso);
    if treaties.is_empty() {
        ui.label(
            egui::RichText::new("Nessun trattato bilaterale attivo.")
                .size(10.5)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    let mut action: Option<TreatyRowAction> = None;
    for (index, treaty) in &treaties {
        let key = treaty_revoke_key(treaty);
        let confirming = world_ui.treaty_revoke_confirm.as_deref() == Some(key.as_str());
        egui::Frame::new()
            .fill(theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(treaty_kind_label(treaty.kind))
                            .size(11.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    inspector_pill(
                        ui,
                        &format!("Liv. {}", treaty.level),
                        theme::SELECTED_TEXT,
                        theme::SELECTED_BG,
                        theme::BORDER_STRONG,
                    );
                });
                ui.label(
                    egui::RichText::new(format!(
                        "Scadenza {}",
                        format_italian_date(treaty.expires_day)
                    ))
                    .size(9.5)
                    .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    let renew = themed_tooltip(
                        theme::button_enabled(
                            ui,
                            "Rinnova",
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                            role_government,
                        ),
                        role_government,
                        "Rinnova o potenzia il trattato (costo ridotto)",
                    );
                    if renew.clicked() && role_government {
                        action = Some(TreatyRowAction::Renew(*index));
                    }
                    if confirming {
                        let confirm = themed_tooltip(
                            theme::button_enabled(
                                ui,
                                "Conferma Revoca",
                                ButtonVariant::Danger,
                                ButtonSize::Small,
                                role_government,
                            ),
                            role_government,
                            "Conferma la revoca unilaterale del trattato",
                        );
                        if confirm.clicked() && role_government {
                            action = Some(TreatyRowAction::ConfirmRevoke(*index));
                        }
                        if theme::button(ui, "Annulla", ButtonVariant::Ghost, ButtonSize::Small)
                            .clicked()
                        {
                            action = Some(TreatyRowAction::CancelRevoke);
                        }
                    } else {
                        let revoke = themed_tooltip(
                            theme::button_enabled(
                                ui,
                                "Revoca",
                                ButtonVariant::Danger,
                                ButtonSize::Small,
                                role_government,
                            ),
                            role_government,
                            "Revoca il trattato (richiede conferma)",
                        );
                        if revoke.clicked() && role_government {
                            action = Some(TreatyRowAction::AskRevoke(key.clone()));
                        }
                    }
                });
            });
        ui.add_space(3.0);
    }
    if let Some(action) = action {
        match action {
            TreatyRowAction::AskRevoke(key) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = Some(key);
            }
            TreatyRowAction::CancelRevoke => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
            }
            TreatyRowAction::Renew(index) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
                notice.message =
                    perform_treaty_renew(world, economies, clock.day, role_government, index, news);
            }
            TreatyRowAction::ConfirmRevoke(index) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
                notice.message = perform_treaty_revoke(
                    world,
                    economies,
                    clock.day,
                    role_government,
                    index,
                    news,
                );
            }
        }
    }
}

/// Probability badge/meter tone: green >= 70, amber >= 40, crimson below.
fn treaty_probability_colors(pct: u32) -> (egui::Color32, egui::Color32, egui::Color32) {
    if pct >= 70 {
        (theme::TEXT_OK, theme::EMERALD_SOFT, theme::ACCENT_EMERALD)
    } else if pct >= 40 {
        (theme::TEXT_WARN, theme::AMBER_SOFT, theme::ACCENT_AMBER)
    } else {
        (
            theme::TEXT_DANGER,
            theme::CRIMSON_SOFT,
            theme::ACCENT_CRIMSON,
        )
    }
}

fn draw_treaty_card(
    ui: &mut egui::Ui,
    meta: crate::diplomacy::TreatyMeta,
    evaluation: &TreatyEvaluation,
    role_government: bool,
    clicked: &mut Option<TreatyKind>,
) {
    let (prob_fg, prob_bg, prob_border) = treaty_probability_colors(evaluation.probability_pct);
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    let min_rel = if meta.min_relation >= 0.0 {
        format!("+{:.0}", meta.min_relation)
    } else {
        format!("{:.0}", meta.min_relation)
    };
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(meta.label)
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    inspector_pill(
                        ui,
                        &format!("{}%", evaluation.probability_pct),
                        prob_fg,
                        prob_bg,
                        prob_border,
                    );
                });
            });
            ui.add_space(2.0);
            theme::meter(
                ui,
                evaluation.probability_pct as f32 / 100.0,
                prob_fg,
                0.0,
                4.0,
            );
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.description)
                        .size(10.5)
                        .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(format!(
                    "{:.0} CP{treasury} · {} gg · Rel. min {min_rel}",
                    meta.political_cost, meta.duration_days
                ))
                .size(9.5)
                .color(theme::TEXT_MUTED),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.monthly_bonus_summary)
                        .size(10.0)
                        .color(theme::TEXT_SOFT_BRASS),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.requirements_summary)
                        .size(9.5)
                        .color(theme::TEXT_MUTED),
                )
                .wrap(),
            );
            if let Some(blocker) = &evaluation.blocker {
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(blocker)
                            .size(10.0)
                            .strong()
                            .color(theme::TEXT_DANGER),
                    )
                    .wrap(),
                );
            }
            if !evaluation.reasons.is_empty() {
                egui::CollapsingHeader::new(
                    egui::RichText::new(format!(
                        "Fattori di valutazione ({})",
                        evaluation.reasons.len()
                    ))
                    .size(10.0)
                    .color(theme::TEXT_SECONDARY),
                )
                .id_salt(("treaty_reasons", format!("{:?}", meta.kind)))
                .default_open(false)
                .show(ui, |ui| {
                    for reason in &evaluation.reasons {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&reason.label)
                                        .size(9.5)
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:+.0}", reason.delta))
                                            .size(9.5)
                                            .strong()
                                            .color(delta_tone(reason.delta, false)),
                                    );
                                },
                            );
                        });
                    }
                });
            }
            if let (Some(host), Some(guest)) =
                (&evaluation.host_official, &evaluation.guest_official)
            {
                ui.label(
                    egui::RichText::new(format!("Delegazioni: {host} ↔ {guest}"))
                        .size(9.0)
                        .color(theme::TEXT_MUTED),
                );
            }
            ui.add_space(4.0);
            let enabled = evaluation.can_propose && role_government;
            let response = theme::button_sized_surface(
                ui,
                "Proponi",
                ButtonVariant::Primary,
                ButtonSize::Small,
                egui::vec2(96.0, 28.0),
                ButtonSurface::Standard,
                enabled,
            );
            let response = if enabled {
                response.on_hover_text(format!(
                    "Proponi il {} a {}",
                    meta.label, evaluation.target_iso
                ))
            } else {
                let hint = evaluation
                    .blocker
                    .clone()
                    .unwrap_or_else(|| "Riservato al Governo in carica".to_string());
                response.on_disabled_hover_text(hint)
            };
            if response.clicked() && enabled {
                *clicked = Some(meta.kind);
            }
        });
}

fn exchange_matches_target(record: &ExchangeRecord, target_iso: &str) -> bool {
    record.host_iso == target_iso || record.guest_iso == target_iso
}

fn exchange_outcome_style(
    outcome: &str,
) -> (&'static str, egui::Color32, egui::Color32, egui::Color32) {
    match outcome {
        "breakthrough" => (
            "Svolta",
            theme::TEXT_OK,
            theme::EMERALD_SOFT,
            theme::ACCENT_EMERALD,
        ),
        "positive" => (
            "Intesa",
            theme::TEXT_WARN,
            theme::AMBER_SOFT,
            theme::ACCENT_AMBER,
        ),
        _ => (
            "Cauti",
            theme::TEXT_MUTED,
            theme::BG_CARD_HOVER,
            theme::BORDER_SUBTLE,
        ),
    }
}

fn draw_exchange_history(
    ui: &mut egui::Ui,
    diplomacy: &DiplomacyState,
    target_iso: &str,
    target_name: &str,
) {
    let records: Vec<&ExchangeRecord> = diplomacy
        .exchange_log
        .iter()
        .filter(|record| exchange_matches_target(record, target_iso))
        .collect();
    if records.is_empty() {
        ui.label(
            egui::RichText::new(format!("Nessun vertice registrato con {target_name}."))
                .size(11.0)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    for record in records {
        let (label, fg, bg, border) = exchange_outcome_style(&record.outcome);
        egui::Frame::new()
            .fill(theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {}",
                            record.date_str,
                            crate::diplomacy::summit_track_short_label(record.track)
                        ))
                        .size(9.5)
                        .color(theme::TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        inspector_pill(ui, label, fg, bg, border);
                    });
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&record.headline)
                            .size(11.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&record.effects_summary)
                            .size(10.5)
                            .color(theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "{} ↔ {}",
                            record.host_official_name, record.guest_official_name
                        ))
                        .size(9.5)
                        .color(theme::TEXT_MUTED),
                    )
                    .wrap(),
                );
            });
        ui.add_space(5.0);
    }
}

fn draw_summit_row(
    ui: &mut egui::Ui,
    meta: crate::diplomacy::SummitTrackMeta,
    availability: &SummitAvailability,
    host_present: bool,
    guest_present: bool,
    clicked: &mut Option<SummitTrack>,
) {
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(meta.label)
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if availability.cd_left > 0 {
                        inspector_pill(
                            ui,
                            &format!("Ricarica {}g", availability.cd_left),
                            theme::TEXT_WARN,
                            theme::AMBER_SOFT,
                            theme::ACCENT_AMBER,
                        );
                    } else {
                        inspector_pill(
                            ui,
                            &format!("{:.0} CP{treasury}", meta.political_cost),
                            theme::SELECTED_TEXT,
                            theme::SELECTED_BG,
                            theme::BORDER_STRONG,
                        );
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.description)
                        .size(10.5)
                        .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.effects_preview)
                        .size(10.0)
                        .color(theme::TEXT_SOFT_BRASS),
                )
                .wrap(),
            );
            ui.label(
                egui::RichText::new(format!(
                    "Costo: {:.0} CP{treasury} · Ricarica: {} gg",
                    meta.political_cost, meta.cooldown_days
                ))
                .size(9.5)
                .color(theme::TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !host_present {
                    ui.label(
                        egui::RichText::new("Dicastero vacante")
                            .size(9.5)
                            .strong()
                            .color(theme::TEXT_DANGER),
                    );
                }
                if !guest_present {
                    ui.label(
                        egui::RichText::new("Controparte assente")
                            .size(9.5)
                            .strong()
                            .color(theme::TEXT_DANGER),
                    );
                }
                let enabled = availability.enabled;
                let tooltip = summit_tooltip(meta, host_present, guest_present);
                let response = theme::button_sized_surface(
                    ui,
                    "Tieni Vertice",
                    ButtonVariant::Primary,
                    ButtonSize::Small,
                    egui::vec2(118.0, 28.0),
                    ButtonSurface::Standard,
                    enabled,
                );
                let response = if enabled {
                    response.on_hover_text(&tooltip)
                } else {
                    response.on_disabled_hover_text(&tooltip)
                };
                if response.clicked() && enabled {
                    *clicked = Some(meta.track);
                }
            });
        });
}

/// Treaty Negotiator modal: Treaties / Summits / History tabs for one target.
#[allow(clippy::too_many_arguments)]
fn draw_treaty_negotiator(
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
                                    font_id: egui::FontId::proportional(10.0),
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
    world_ui: &mut WorldUiState,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    // Header card: nation name + ISO pill + player role badge.
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    egui::RichText::new(&nation.name)
                        .size(16.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                inspector_pill(
                    ui,
                    &nation.iso_num,
                    theme::TEXT_SOFT_BRASS,
                    theme::BRASS_SOFT,
                    theme::BORDER_STRONG,
                );
                if world.5.player_government {
                    inspector_pill(
                        ui,
                        "Governo",
                        theme::TEXT_OK,
                        theme::EMERALD_SOFT,
                        theme::ACCENT_EMERALD,
                    );
                } else {
                    inspector_pill(
                        ui,
                        "Opposizione",
                        theme::TEXT_WARN,
                        theme::AMBER_SOFT,
                        theme::ACCENT_AMBER,
                    );
                }
            });
        });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for candidate in InspectorTab::ALL {
            if theme::segmented_button(ui, candidate.title(), *tab == candidate, true).clicked() {
                *tab = candidate;
            }
        }
    });
    // Local feedback banner (A05): visible even when the drawer is closed.
    if !notice.message.is_empty() {
        let mut clear_notice = false;
        egui::Frame::new()
            .fill(theme::BRASS_SOFT)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    crate::icons::icon(ui, Icon::AlertTriangle, 14.0, theme::ACCENT_BRASS);
                    let text_w = (ui.available_width() - 30.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(text_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&notice.message)
                                        .size(10.5)
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .wrap(),
                            );
                        },
                    );
                    if theme::icon_button(
                        ui,
                        Icon::Close,
                        ButtonVariant::Ghost,
                        ButtonSize::Small,
                        Some("Chiudi messaggio"),
                    )
                    .clicked()
                    {
                        clear_notice = true;
                    }
                });
            });
        if clear_notice {
            notice.message.clear();
        }
    }
    ui.add_space(6.0);
    egui::ScrollArea::vertical().show(ui, |ui| match *tab {
        InspectorTab::Overview => match selected_economy {
            Some(economy) => {
                let gap = 6.0;
                let tile_w = ((ui.available_width() - gap) / 2.0).max(80.0);
                let growth_color = if economy.gdp_growth_pct >= 0.0 {
                    theme::TEXT_OK
                } else {
                    theme::TEXT_DANGER
                };
                let inflation_color = if economy.inflation_pct >= 5.0 {
                    theme::TEXT_DANGER
                } else if economy.inflation_pct >= 3.2 {
                    theme::TEXT_WARN
                } else {
                    theme::TEXT_PRIMARY
                };
                let spread_color = if economy.spread_bps > 220.0 {
                    theme::TEXT_DANGER
                } else if economy.spread_bps > 140.0 {
                    theme::TEXT_WARN
                } else {
                    theme::TEXT_PRIMARY
                };
                let treasury_color = if economy.treasury_b < 0.0 {
                    theme::TEXT_DANGER
                } else {
                    theme::TEXT_PRIMARY
                };
                egui::Grid::new("inspector_overview_tiles")
                    .num_columns(2)
                    .spacing([gap, gap])
                    .show(ui, |ui| {
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "PIL",
                            &format!("{:.2} mld $", economy.gdp_b),
                            theme::TEXT_PRIMARY,
                        );
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "Crescita",
                            &format!("{:.2}%", economy.gdp_growth_pct),
                            growth_color,
                        );
                        ui.end_row();
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "Inflazione",
                            &format!("{:.2}%", economy.inflation_pct),
                            inflation_color,
                        );
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "Debito/PIL",
                            &format!("{:.2}%", economy.debt_to_gdp_pct),
                            theme::TEXT_PRIMARY,
                        );
                        ui.end_row();
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "Spread",
                            &format!("{:.1} pb", economy.spread_bps),
                            spread_color,
                        );
                        inspector_stat_tile(
                            ui,
                            tile_w,
                            "Cassa",
                            &format!("{:.2} mld $", economy.treasury_b),
                            treasury_color,
                        );
                        ui.end_row();
                    });
                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                    .inner_margin(egui::Margin::symmetric(9, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (label, value) in [
                            (
                                "Saldo mese",
                                format!("{:.2} mld $", economy.monthly_balance_b),
                            ),
                            (
                                "Disoccupazione",
                                format!("{:.2}%", economy.unemployment_pct),
                            ),
                            (
                                "Energia",
                                format!("{:.2}%", economy.energy_reserve_ratio * 100.0),
                            ),
                            (
                                "Ricerca",
                                format!(
                                    "{:.1} / {:.1} / {:.1}",
                                    economy.research[0], economy.research[1], economy.research[2]
                                ),
                            ),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(label)
                                        .size(10.0)
                                        .color(theme::TEXT_SECONDARY),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(&value)
                                                .size(10.5)
                                                .strong()
                                                .color(theme::TEXT_PRIMARY),
                                        );
                                    },
                                );
                            });
                        }
                    });
                if world.4.eu_federated && economy.has_alliance("UE") {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("★ FEDERAZIONE EUROPEA")
                            .size(10.5)
                            .strong()
                            .color(theme::ACCENT_BRASS),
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
                world_ui,
                overlay,
                sfx,
            );
        }
        InspectorTab::Intel => {
            draw_inspector_intel(ui, nation, clock, world, economies, notice);
        }
    });
}

/// Same short sentence in every panel when opposition actions are blocked
/// (issue #17 adapted to native). Government panels show nothing.
const OPPOSITION_NOTICE_TEXT: &str = "Solo il Governo può usare questi comandi.";

fn opposition_notice(ui: &mut egui::Ui, government: bool) {
    if !government {
        ui.label(egui::RichText::new(OPPOSITION_NOTICE_TEXT).color(theme::TEXT_MUTED));
    }
}

#[allow(clippy::too_many_arguments)]
fn perform_hold_summit(
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match hold_summit(
        diplomacy,
        intel,
        wars,
        &mut nations,
        day,
        target_iso,
        track,
        free,
    ) {
        Ok(outcome) => {
            news.push_drafts(&outcome.news);
            sfx.play(SfxKind::UiClick);
            outcome.message
        }
        Err(err) => {
            sfx.play(SfxKind::Alert);
            map_summit_error(&err)
        }
    };
    write_back(economies, &nations);
    message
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
    world_ui: &mut WorldUiState,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let player_econ = player_nation(economies);
    if let Some(economy) = selected_economy {
        if let Some(bloc) = economy.bloc {
            ui.label(
                egui::RichText::new(format!("Blocco {}", bloc.label()))
                    .size(11.0)
                    .color(theme::TEXT_SECONDARY),
            );
        }
    }
    ui.label(
        egui::RichText::new(format!(
            "Relazioni {:.0}",
            world.3.relation(player_iso(), &nation.iso_num)
        ))
        .size(11.5)
        .strong()
        .color(theme::TEXT_PRIMARY),
    );
    if let Some(economy) = selected_economy {
        let labels = economy.sanction_labels();
        if !labels.is_empty() {
            ui.label(
                egui::RichText::new(format!("Sanzionata: {}", labels.join(", ")))
                    .size(10.5)
                    .color(theme::ACCENT_CRIMSON),
            );
        }
        if let Some(head) = cabinet::head_of_government(&economy.politicians) {
            ui.label(
                egui::RichText::new(format!("Capo del Governo: {}", head.full_name()))
                    .size(10.5)
                    .color(theme::TEXT_SECONDARY),
            );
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
                    .color(theme::TEXT_SECONDARY),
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
        ui.add_space(6.0);
        inspector_section_heading(ui, Icon::Globe, "PROPOSTE DIPLOMATICHE IN ARRIVO");
        ui.add_space(3.0);
        for proposal in incoming {
            let mut answer: Option<bool> = None;
            egui::Frame::new()
                .fill(theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&proposal.title)
                                .size(11.0)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, "Accetta", ButtonVariant::Primary, ButtonSize::Small)
                            .clicked()
                        {
                            answer = Some(true);
                        }
                        if theme::button(ui, "Rifiuta", ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            answer = Some(false);
                        }
                    });
                });
            if let Some(accept) = answer {
                sfx.play(SfxKind::UiClick);
                answer_proposal(
                    &mut world.4,
                    &mut world.3,
                    &world.2,
                    &world.5,
                    clock,
                    economies,
                    &proposal.id,
                    accept,
                    news,
                );
            }
            ui.add_space(4.0);
        }
    }
    let government = world.5.player_government;
    let target = nation.iso_num.clone();
    let player_iso_value = player_iso();
    let player_cp = player_econ
        .as_ref()
        .map(|economy| economy.political_capital)
        .unwrap_or(0.0);
    let at_war = world.2.at_war(player_iso_value, &target);
    let target_annexed = selected_economy
        .as_ref()
        .is_some_and(|economy| economy.is_annexed());
    let player_war = world.2.fronts.iter().find(|war| {
        (war.attacker == player_iso_value && war.defender == target)
            || (war.defender == player_iso_value && war.attacker == target)
    });
    let war_capitulated = player_war.is_some_and(|war| war.is_capitulated());
    if let Some(war) = player_war {
        let progress = war::player_front_progress(war, player_iso_value);
        ui.label(
            egui::RichText::new(format!(
                "Guerra: {} · progresso {:+.0}% · intensità {:.0}%",
                war::front_label(progress),
                progress,
                war.intensity
            ))
            .size(10.5)
            .color(theme::ACCENT_CRIMSON_TEXT),
        );
    }
    opposition_notice(ui, government);

    // Vertici tra Funzionari (web ForeignNationCard:673-759).
    if !at_war && !target_annexed {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            crate::icons::icon(ui, Icon::Users, 12.0, theme::TEXT_MUTED);
            section_heading(ui, "VERTICI TRA FUNZIONARI");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::button(ui, "Storico", ButtonVariant::Ghost, ButtonSize::Small)
                    .on_hover_text("Apri lo storico dei vertici con questa nazione")
                    .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    overlay.open_treaty_negotiator(target.clone(), TreatyNegotiatorTab::History);
                }
            });
        });
        ui.add_space(3.0);
        let gap = 6.0;
        let button_w = ((ui.available_width() - gap) / 2.0).max(90.0);
        let mut clicked_track: Option<SummitTrack> = None;
        egui::Grid::new("inspector_summit_tracks")
            .num_columns(2)
            .spacing([gap, 5.0])
            .show(ui, |ui| {
                for (index, track) in SummitTrack::ORDER.into_iter().enumerate() {
                    let meta = track.meta();
                    let cd_left = summit_cooldown_remaining(&world.4, &target, track, clock.day);
                    let host_present = player_econ
                        .as_ref()
                        .and_then(|economy| summit_official(economy, track, false))
                        .is_some();
                    let guest_present = selected_economy
                        .as_ref()
                        .and_then(|economy| summit_official(economy, track, true))
                        .is_some();
                    let availability = summit_availability(
                        meta,
                        cd_left,
                        host_present,
                        guest_present,
                        government,
                        player_cp,
                        player_econ
                            .as_ref()
                            .map(|economy| economy.treasury_b)
                            .unwrap_or(0.0),
                    );
                    let tooltip = summit_tooltip(meta, host_present, guest_present);
                    let response = summit_track_button(
                        ui,
                        meta.short_label,
                        &availability.cost_label,
                        button_w,
                        availability.enabled,
                    )
                    .on_hover_text(tooltip);
                    if response.clicked() && availability.enabled {
                        clicked_track = Some(track);
                    }
                    if index % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        if let Some(track) = clicked_track {
            notice.message = perform_hold_summit(
                &mut world.4,
                &mut world.3,
                &world.2,
                economies,
                clock.day,
                &target,
                track,
                false,
                news,
                sfx,
            );
        }
    }

    // Trattati Bilaterali (web ForeignNationCard:581-669).
    ui.add_space(6.0);
    inspector_section_heading(ui, Icon::FileText, "TRATTATI BILATERALI");
    ui.add_space(3.0);
    draw_active_treaties_list(
        ui, world, clock, economies, notice, news, sfx, world_ui, &target, government,
    );
    ui.add_space(5.0);
    let negotiator = themed_tooltip(
        theme::button_sized_surface(
            ui,
            "Negozia Trattato Bilaterale",
            ButtonVariant::Primary,
            ButtonSize::Small,
            egui::vec2(ui.available_width().max(120.0), 30.0),
            ButtonSurface::Standard,
            !at_war,
        ),
        !at_war,
        &format!("Apri il negoziatore trattati con {}", nation.name),
    );
    if negotiator.clicked() && !at_war {
        sfx.play(SfxKind::UiClick);
        overlay.open_treaty_negotiator(target.clone(), TreatyNegotiatorTab::Treaties);
    }

    // Relazioni, Sanzioni & Guerra (web ForeignNationCard:761-838).
    ui.add_space(8.0);
    let section_title = if government {
        "RELAZIONI, SANZIONI & GUERRA".to_string()
    } else {
        "RELAZIONI, SANZIONI & GUERRA (SOLO GOVERNO)".to_string()
    };
    inspector_section_heading(ui, Icon::Scale, &section_title);
    ui.add_space(3.0);
    let is_sanctioned = world.3.sanctions_against(player_iso_value, &target);
    let active_instruments = world.3.instruments_from(player_iso_value, &target);
    if is_sanctioned {
        let labels = active_instruments
            .iter()
            .map(|instrument| instrument.label())
            .collect::<Vec<_>>()
            .join(", ");
        ui.label(
            egui::RichText::new(format!("Sanzioni attive: {labels}"))
                .size(10.5)
                .strong()
                .color(theme::ACCENT_CRIMSON),
        );
    }
    let open_instruments: Vec<crate::intel::SanctionInstrument> =
        crate::intel::SanctionInstrument::ALL
            .into_iter()
            .filter(|instrument| !active_instruments.contains(instrument))
            .collect();
    let sanction_cost = if is_sanctioned { 4 } else { 8 };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for instrument in open_instruments {
            let label = format!("Sanz. {}", instrument.label());
            let tooltip = format!(
                "Impone sanzioni {} contro {} ({} CP)",
                instrument.plural_label(),
                nation.name,
                sanction_cost
            );
            let response = theme::button_enabled(
                ui,
                &label,
                ButtonVariant::Secondary,
                ButtonSize::Small,
                government,
            );
            let response = themed_tooltip(response, government, &tooltip);
            if response.clicked() && government {
                sfx.play(SfxKind::UiClick);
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
        if is_sanctioned {
            let response = theme::button_enabled(
                ui,
                "Revoca Sanzioni",
                ButtonVariant::Secondary,
                ButtonSize::Small,
                government,
            );
            let response = themed_tooltip(response, government, "Revoca le sanzioni attive (5 CP)");
            if response.clicked() && government {
                sfx.play(SfxKind::UiClick);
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
        }
    });
    let both_eu = player_econ
        .as_ref()
        .is_some_and(|economy| economy.has_alliance("UE"))
        && selected_economy
            .as_ref()
            .is_some_and(|economy| economy.has_alliance("UE"));
    if both_eu && !world.4.eu_federated {
        ui.add_space(4.0);
        let response = theme::button_sized_surface(
            ui,
            "Vertice Federazione Europea",
            ButtonVariant::Secondary,
            ButtonSize::Small,
            egui::vec2(ui.available_width(), 30.0),
            ButtonSurface::Standard,
            government,
        );
        let response = themed_tooltip(
            response,
            government,
            "Costo 14 CP · relazioni minime +55 · entrambe le nazioni in UE",
        );
        if response.clicked() && government {
            sfx.play(SfxKind::UiClick);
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
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for action in crate::foreign::ForeignAction::ALL
            .into_iter()
            .filter(|action| {
                !matches!(
                    action,
                    crate::foreign::ForeignAction::Sanction
                        | crate::foreign::ForeignAction::LiftSanction
                        | crate::foreign::ForeignAction::PushEuFederation
                        | crate::foreign::ForeignAction::TradeDeal
                        | crate::foreign::ForeignAction::EnergyDeal
                ) && !(matches!(action, crate::foreign::ForeignAction::DeclareWar) && at_war)
                    && !(matches!(action, crate::foreign::ForeignAction::ProposePeace) && !at_war)
            })
        {
            let (label, enabled, tooltip) = match action {
                crate::foreign::ForeignAction::DeclareWar => {
                    let mut label = format!("Dichiara Guerra · {:.0} CP", war::WAR_DECLARE_COST);
                    if player_cp < war::WAR_DECLARE_COST {
                        label.push_str(&format!(" (ne hai {:.0})", player_cp));
                    }
                    (
                        label,
                        government && player_cp >= war::WAR_DECLARE_COST,
                        format!(
                            "Dichiara guerra a {} ({} CP)",
                            nation.name,
                            war::WAR_DECLARE_COST
                        ),
                    )
                }
                crate::foreign::ForeignAction::ProposePeace => {
                    let label = if war_capitulated {
                        "Trattato dalla sezione Guerra".to_string()
                    } else {
                        format!("Chiedi cessate il fuoco · {:.0} CP", war::PEACE_COST)
                    };
                    (
                        label,
                        government && !war_capitulated,
                        format!(
                            "Chiedi cessate il fuoco con {} ({} CP)",
                            nation.name,
                            war::PEACE_COST
                        ),
                    )
                }
                other => {
                    let tooltip = match other {
                        crate::foreign::ForeignAction::Improve => {
                            "Migliora le relazioni bilaterali (5 CP)".to_string()
                        }
                        crate::foreign::ForeignAction::Denounce => {
                            "Condanna pubblica: relazioni -22, stabilità +1 (4 CP)".to_string()
                        }
                        crate::foreign::ForeignAction::Aid => {
                            "Invia aiuti economici: $4B, relazioni +24 (4 CP)".to_string()
                        }
                        crate::foreign::ForeignAction::Alliance => {
                            "Proponi alleanza: relazioni min +60 (18 CP)".to_string()
                        }
                        _ => other.title().to_string(),
                    };
                    (other.title().to_string(), government, tooltip)
                }
            };
            let response = theme::button_enabled(
                ui,
                &label,
                ButtonVariant::Secondary,
                ButtonSize::Small,
                enabled,
            );
            let response = themed_tooltip(response, enabled, &tooltip);
            if response.clicked() && enabled {
                sfx.play(SfxKind::UiClick);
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
    });
}

#[allow(clippy::too_many_arguments)]
fn intel_status_color(status: &str) -> egui::Color32 {
    match status {
        "Pronto" => crate::theme::TEXT_OK,
        "Schierato" => crate::theme::ACCENT_STEEL,
        "Compromesso" => crate::theme::TEXT_WARN,
        _ => crate::theme::TEXT_DANGER,
    }
}

fn draw_inspector_intel(
    ui: &mut egui::Ui,
    nation: &Nation,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    if !world.5.player_government {
        opposition_notice(ui, false);
        return;
    }
    let target = nation.iso_num.clone();
    let Some(agency) = world.3.agency(player_iso()).cloned() else {
        ui.label("Agenzia assente");
        return;
    };
    let (capital, treasury) = player_nation(economies)
        .map(|player| (player.political_capital, player.treasury_b))
        .unwrap_or((0.0, -30.0));
    ui.label(
        egui::RichText::new(format!(
            "Operazioni coperte contro {} · {:.0} IP disponibili",
            nation.name,
            agency.intel_points().floor()
        ))
        .size(11.0)
        .strong()
        .color(crate::theme::TEXT_SECONDARY),
    );
    let col_w = ((ui.available_width() - 7.0) / 2.0).max(90.0);
    let mut launch: Option<crate::intel::OpKind> = None;
    egui::Grid::new("inspector-intel-ops")
        .num_columns(2)
        .spacing([7.0, 5.0])
        .show(ui, |ui| {
            for (index, kind) in crate::intel::OpKind::ALL.into_iter().enumerate() {
                let (cost_ip, cost_b, cost_cp, min_infiltration, min_dossier, duration) =
                    kind.ui_cost();
                let enabled = agency.intel_points() >= cost_ip
                    && capital >= cost_cp
                    && treasury > -30.0;
                let cost = format!(
                    "Costo: {cost_ip:.0} IP · ${cost_b:.1}B · {cost_cp:.0} CP · {duration}g\nPrerequisiti: Infiltrazione {min_infiltration:.0}% · Dossier {min_dossier:.0}%"
                );
                let tooltip = if enabled {
                    cost
                } else {
                    format!("{cost}\nRisorse o prerequisiti insufficienti")
                };
                let response = theme::button_sized_surface(
                    ui,
                    kind.label(),
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    egui::vec2(col_w, 24.0),
                    ButtonSurface::Standard,
                    enabled,
                )
                .on_hover_text(tooltip);
                if response.clicked() && enabled {
                    launch = Some(kind);
                }
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    if let Some(kind) = launch {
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
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Agenti")
            .size(11.0)
            .strong()
            .color(crate::theme::TEXT_SECONDARY),
    );
    let cards = agency.agent_cards();
    let mut assign_id: Option<String> = None;
    let mut exfil = false;
    if cards.is_empty() {
        ui.label(
            egui::RichText::new("Nessun agente operativo.")
                .size(11.0)
                .color(crate::theme::TEXT_MUTED),
        );
    }
    for card in &cards {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(&card.label)
                    .size(11.0)
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(format!("· {}", card.status))
                    .size(10.0)
                    .strong()
                    .color(intel_status_color(card.status)),
            );
            if let Some(assigned) = &card.assigned {
                ui.label(
                    egui::RichText::new(format!("→ {assigned}"))
                        .size(10.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            if card.ready
                && theme::button(ui, "Assegna", ButtonVariant::Secondary, ButtonSize::Small)
                    .clicked()
            {
                assign_id = Some(card.id.clone());
            }
        });
    }
    if theme::button(ui, "Ripiega rete", ButtonVariant::Ghost, ButtonSize::Small)
        .on_hover_text(format!("Ritira la rete e libera l'agente da {target}"))
        .clicked()
    {
        exfil = true;
    }
    if let Some(id) = assign_id {
        notice.message = run_intel_assign(&mut world.3, &world.5, economies, &target, &id);
    }
    if exfil {
        notice.message = run_intel_exfil(&mut world.3, &world.5, economies, &target);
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
            let avail = ui.available_width();
            let delta_text = format!("{}{delta:.1}{unit}", if delta >= 0.0 { "+" } else { "" });
            let delta_color = if delta >= 0.0 {
                parse_hex_color("#10b981", crate::theme::ACCENT_EMERALD)
            } else {
                parse_hex_color("#f43f5e", crate::theme::ACCENT_CRIMSON)
            };
            let value_galley = ui.painter().layout_no_wrap(
                fmt(latest),
                egui::FontId::proportional(14.0),
                crate::theme::TEXT_PRIMARY,
            );
            let delta_galley = ui.painter().layout_no_wrap(
                delta_text,
                egui::FontId::proportional(11.0),
                delta_color,
            );
            let right_w = value_galley.size().x + 6.0 + delta_galley.size().x;
            let title_galley = truncate_galley(
                ui,
                &title.to_uppercase(),
                11.0,
                crate::theme::TEXT_SECONDARY,
                (avail - right_w - 8.0).max(40.0),
            );
            let head_h = title_galley.size().y.max(value_galley.size().y);
            let (head_rect, head_response) =
                ui.allocate_exact_size(egui::vec2(avail, head_h), egui::Sense::hover());
            let painter = ui.painter();
            painter.galley(
                egui::pos2(
                    head_rect.left(),
                    head_rect.top() + (head_h - title_galley.size().y) * 0.5,
                ),
                title_galley,
                crate::theme::TEXT_SECONDARY,
            );
            let value_x = head_rect.right() - right_w;
            painter.galley(
                egui::pos2(
                    value_x,
                    head_rect.top() + (head_h - value_galley.size().y) * 0.5,
                ),
                value_galley,
                crate::theme::TEXT_PRIMARY,
            );
            painter.galley(
                egui::pos2(
                    head_rect.right() - delta_galley.size().x,
                    head_rect.top() + (head_h - delta_galley.size().y) * 0.5,
                ),
                delta_galley,
                delta_color,
            );
            head_response.on_hover_text(title);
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
            // Area fill as triangles between consecutive points and baseline
            // (web SparklineChart polygon fill; never a non-convex polygon).
            let bottom = rect.top() + (h - 2.0) / h * rect.height();
            let fill = egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 42);
            let mut mesh = egui::Mesh::default();
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let ba = egui::pos2(a.x, bottom);
                let bb = egui::pos2(b.x, bottom);
                let index = mesh.vertices.len() as u32;
                mesh.colored_vertex(a, fill);
                mesh.colored_vertex(b, fill);
                mesh.colored_vertex(bb, fill);
                mesh.colored_vertex(ba, fill);
                mesh.add_triangle(index, index + 1, index + 2);
                mesh.add_triangle(index, index + 2, index + 3);
            }
            if !mesh.is_empty() {
                painter.add(egui::Shape::mesh(mesh));
            }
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
                let label_w = ui.available_width();
                let (label_rect, _) =
                    ui.allocate_exact_size(egui::vec2(label_w, 13.0), egui::Sense::hover());
                let painter = ui.painter();
                let font = egui::FontId::proportional(10.0);
                let left = painter.layout_no_wrap(
                    labels[0].clone(),
                    font.clone(),
                    crate::theme::TEXT_MUTED,
                );
                let right = painter.layout_no_wrap(
                    labels[labels.len() - 1].clone(),
                    font.clone(),
                    crate::theme::TEXT_MUTED,
                );
                let mid_label = &labels[labels.len() / 2];
                let mid = painter.layout_no_wrap(mid_label.clone(), font, crate::theme::TEXT_MUTED);
                painter.galley(
                    egui::pos2(label_rect.left(), label_rect.top()),
                    left,
                    crate::theme::TEXT_MUTED,
                );
                painter.galley(
                    egui::pos2(label_rect.center().x - mid.size().x * 0.5, label_rect.top()),
                    mid,
                    crate::theme::TEXT_MUTED,
                );
                painter.galley(
                    egui::pos2(label_rect.right() - right.size().x, label_rect.top()),
                    right,
                    crate::theme::TEXT_MUTED,
                );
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
    let cards: [(&str, &[f64], egui::Color32, &str, bool); 4] = [
        (
            "PIL ($ Mld)",
            &gdp,
            parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
            "",
            true,
        ),
        (
            "Consenso (%)",
            &approval,
            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            "%",
            false,
        ),
        (
            "Copertura Energia (%)",
            &energy,
            parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            "%",
            false,
        ),
        (
            "Inflazione (%)",
            &inflation,
            parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
            "%",
            false,
        ),
    ];
    if ui.available_width() > 560.0 {
        for chunk in cards.chunks(2) {
            ui.columns(2, |columns| {
                for (index, (title, values, color, unit, is_gdp)) in chunk.iter().enumerate() {
                    draw_sparkline_card(
                        &mut columns[index],
                        title,
                        values,
                        &labels,
                        *color,
                        unit,
                        *is_gdp,
                    );
                }
            });
            ui.add_space(6.0);
        }
    } else {
        for (title, values, color, unit, is_gdp) in cards {
            draw_sparkline_card(ui, title, values, &labels, color, unit, is_gdp);
            ui.add_space(6.0);
        }
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CausalLevel {
    Ok,
    Warn,
    Critical,
}

impl CausalLevel {
    fn color(self) -> egui::Color32 {
        match self {
            Self::Ok => parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            Self::Warn => parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            Self::Critical => parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
        }
    }

    fn bg(self) -> egui::Color32 {
        match self {
            Self::Ok => egui::Color32::from_rgba_unmultiplied(110, 168, 125, 28),
            Self::Warn => egui::Color32::from_rgba_unmultiplied(201, 157, 80, 33),
            Self::Critical => egui::Color32::from_rgba_unmultiplied(194, 93, 93, 36),
        }
    }

    fn arrow_color(self) -> egui::Color32 {
        match self {
            Self::Ok => egui::Color32::from_rgb(100, 112, 124),
            Self::Warn => parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            Self::Critical => parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct CausalChainNode {
    label: &'static str,
    value: String,
    level: CausalLevel,
    tab: UiTab,
    hint: String,
}

#[derive(Clone, Copy, Debug)]
struct CausalInputs {
    energy_ratio: f64,
    oil_shortage_pct: f64,
    electricity_price_idx: f64,
    inflation_pct: f64,
    approval_pct: f64,
    unrest_pct: f64,
    active_strikes: usize,
    energy_supply_gw: f64,
    energy_demand_gw: f64,
    vat_tax: f64,
}

fn causal_inputs(economy: &NationEconomy) -> CausalInputs {
    CausalInputs {
        energy_ratio: economy.energy_reserve_ratio,
        oil_shortage_pct: economy.oil_shortage_pct(),
        electricity_price_idx: economy.electricity_price_idx,
        inflation_pct: economy.inflation_pct,
        approval_pct: economy.approval_pct,
        unrest_pct: economy.unrest_pct,
        active_strikes: economy.active_strikes().len(),
        energy_supply_gw: economy.energy_supply_gw(),
        energy_demand_gw: economy.energy_demand_gw(),
        vat_tax: economy.vat_tax(),
    }
}

/// Web `OverviewPanel.tsx:102-189` causal chain nodes (pure thresholds).
fn causal_chain_nodes(input: &CausalInputs) -> Vec<CausalChainNode> {
    let energy_pct = (input.energy_ratio * 100.0).round() as i64;
    let grid_level = if input.energy_ratio < 0.96 || input.oil_shortage_pct > 12.0 {
        CausalLevel::Critical
    } else if input.energy_ratio < 1.02 || input.oil_shortage_pct > 3.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };
    let grid_hint = format!(
        "Fornitura {:.1} / {:.1} GW{}",
        input.energy_supply_gw,
        input.energy_demand_gw,
        if input.oil_shortage_pct > 0.0 {
            format!(" · Carenza gas {}%", input.oil_shortage_pct.round() as i64)
        } else {
            String::new()
        }
    );

    let bill_idx = input.electricity_price_idx.round() as i64;
    let bill_level = if bill_idx >= 128 {
        CausalLevel::Critical
    } else if bill_idx >= 110 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let inflation_level = if input.inflation_pct >= 5.0 {
        CausalLevel::Critical
    } else if input.inflation_pct >= 3.2 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let family_level = if input.approval_pct < 42.0 {
        CausalLevel::Critical
    } else if input.approval_pct < 50.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };

    let strike_level = if input.active_strikes > 0 || input.unrest_pct >= 50.0 {
        CausalLevel::Critical
    } else if input.unrest_pct >= 34.0 {
        CausalLevel::Warn
    } else {
        CausalLevel::Ok
    };
    let strike_value = if input.active_strikes > 0 {
        format!(
            "{} attiv{}",
            input.active_strikes,
            if input.active_strikes == 1 { "o" } else { "i" }
        )
    } else {
        format!("{}%", input.unrest_pct.round() as i64)
    };

    vec![
        CausalChainNode {
            label: "Gas & Rete",
            value: format!("{energy_pct}%"),
            level: grid_level,
            tab: UiTab::Energy,
            hint: grid_hint,
        },
        CausalChainNode {
            label: "Bollette",
            value: format!("idx {bill_idx}"),
            level: bill_level,
            tab: UiTab::Energy,
            hint: format!("Indice prezzo elettricità {bill_idx} (base 100)"),
        },
        CausalChainNode {
            label: "Inflazione",
            value: format!("{:.1}%", input.inflation_pct),
            level: inflation_level,
            tab: UiTab::Economy,
            hint: format!(
                "Carovita annuo {:.1}% · IVA {:.0}%",
                input.inflation_pct, input.vat_tax
            ),
        },
        CausalChainNode {
            label: "Famiglie",
            value: format!("{}%", input.approval_pct.round() as i64),
            level: family_level,
            tab: UiTab::Politics,
            hint: format!("Consenso medio {:.1}%", input.approval_pct),
        },
        CausalChainNode {
            label: "Scioperi",
            value: strike_value,
            level: strike_level,
            tab: UiTab::Politics,
            hint: format!(
                "Tensioni sociali {}% · {} scioperi attivi",
                input.unrest_pct.round() as i64,
                input.active_strikes
            ),
        },
    ]
}

fn causal_bottlenecks(nodes: &[CausalChainNode]) -> Vec<&CausalChainNode> {
    nodes
        .iter()
        .filter(|node| node.level != CausalLevel::Ok)
        .collect()
}

fn causal_footer_text(nodes: &[CausalChainNode]) -> String {
    let active = causal_bottlenecks(nodes);
    if active.is_empty() {
        "Filiera nazionale in equilibrio: nessun collo di bottiglia critico rilevato.".to_string()
    } else {
        let parts: Vec<String> = active
            .iter()
            .map(|node| format!("{} ({})", node.label, node.value))
            .collect();
        format!("Pressione attiva su: {}", parts.join(" · "))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct OverviewKpiCard {
    label: &'static str,
    value: String,
    color: egui::Color32,
    tab: UiTab,
    title: String,
}

fn overview_good_color() -> egui::Color32 {
    parse_hex_color("#98c4a3", crate::theme::TEXT_OK)
}

fn overview_warn_color() -> egui::Color32 {
    parse_hex_color("#dec084", crate::theme::TEXT_WARN)
}

fn overview_bad_color() -> egui::Color32 {
    parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
}

/// Web `OverviewPanel.tsx:286-374` macro strip: inflation, unemployment,
/// stability and monthly balance cards with click navigation.
fn overview_kpi_cards(economy: &NationEconomy) -> Vec<OverviewKpiCard> {
    let inflation_color = if economy.inflation_pct >= 5.0 {
        overview_bad_color()
    } else if economy.inflation_pct >= 3.2 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let unemployment_color = if economy.unemployment_pct >= 10.0 {
        overview_bad_color()
    } else if economy.unemployment_pct >= 7.5 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let stability_color = if economy.stability_pct < 45.0 {
        overview_bad_color()
    } else if economy.stability_pct < 65.0 {
        overview_warn_color()
    } else {
        overview_good_color()
    };
    let balance_color = if economy.monthly_balance_b >= 0.0 {
        overview_good_color()
    } else if economy.monthly_balance_b < -5.0 {
        overview_bad_color()
    } else {
        overview_warn_color()
    };
    vec![
        OverviewKpiCard {
            label: "Inflazione",
            value: format!("{:.1}%", economy.inflation_pct),
            color: inflation_color,
            tab: UiTab::Economy,
            title: "Apri Economia — tasse, IVA e prezzi".into(),
        },
        OverviewKpiCard {
            label: "Disoccup.",
            value: format!("{:.1}%", economy.unemployment_pct),
            color: unemployment_color,
            tab: UiTab::Economy,
            title: "Apri Economia — crescita e occupazione".into(),
        },
        OverviewKpiCard {
            label: "Stabilità",
            value: format!("{:.0}%", economy.stability_pct.round()),
            color: stability_color,
            tab: UiTab::Politics,
            title: "Apri Politica — Aula, consenso e tensioni".into(),
        },
        OverviewKpiCard {
            label: "Saldo / mese",
            value: format_signed_billions(economy.monthly_balance_b),
            color: balance_color,
            tab: UiTab::Economy,
            title: format!(
                "Entrate +{} · Spese+Int -{}",
                format_billions(economy.monthly_revenue_b),
                format_billions(economy.monthly_expense_b + economy.monthly_interest_b)
            ),
        },
    ]
}

fn draw_overview_kpi_strip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let cards = overview_kpi_cards(economy);
    let gap = 7.0;
    let avail = ui.available_width();
    let card_w = ((avail - gap * 3.0) / 4.0).max(60.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for card in &cards {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(card_w, 48.0), egui::Sense::click());
            let painter = ui.painter();
            painter.rect(
                rect,
                egui::CornerRadius::same(7),
                if response.hovered() {
                    crate::theme::BG_CARD_HOVER
                } else {
                    crate::theme::BG_CARD
                },
                egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 71),
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                egui::pos2(rect.left() + 9.0, rect.top() + 8.0),
                egui::Align2::LEFT_TOP,
                card.label.to_uppercase(),
                egui::FontId::proportional(9.5),
                parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED),
            );
            painter.text(
                egui::pos2(rect.left() + 9.0, rect.top() + 21.0),
                egui::Align2::LEFT_TOP,
                &card.value,
                egui::FontId::proportional(14.0),
                card.color,
            );
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(&card.title);
            if response.clicked() {
                sfx.play(SfxKind::UiClick);
                *tab = card.tab;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(6.0);
}

fn draw_overview_quick_nav(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let energy_alert = economy.energy_reserve_ratio < 0.98;
    let items: [(&str, Icon, egui::Color32, UiTab, bool); 3] = [
        (
            "Economia",
            Icon::BarChart3,
            parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
            UiTab::Economy,
            false,
        ),
        (
            "Energia",
            Icon::Zap,
            if energy_alert {
                parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
            } else {
                parse_hex_color("#dec084", crate::theme::TEXT_WARN)
            },
            UiTab::Energy,
            energy_alert,
        ),
        (
            "Politica",
            Icon::Scale,
            parse_hex_color("#9bc0db", crate::theme::ACCENT_STEEL),
            UiTab::Politics,
            false,
        ),
    ];
    let gap = 7.0;
    let avail = ui.available_width();
    let button_w = ((avail - gap * 2.0) / 3.0).max(50.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (label, icon, icon_color, target, alert) in items {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(button_w, 32.0), egui::Sense::click());
            let hovered = response.hovered();
            let painter = ui.painter();
            let border = if alert {
                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 128)
            } else {
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 87)
            };
            painter.rect(
                rect,
                egui::CornerRadius::same(crate::theme::RADIUS_XS),
                if hovered {
                    crate::theme::BG_CARD_HOVER
                } else {
                    egui::Color32::from_rgba_unmultiplied(28, 35, 44, 240)
                },
                egui::Stroke::new(1.0, border),
                egui::StrokeKind::Inside,
            );
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 16.0, rect.center().y),
                egui::vec2(13.0, 13.0),
            );
            crate::icons::paint(painter, icon, icon_rect, icon_color);
            painter.text(
                egui::pos2(rect.left() + 27.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::proportional(11.5),
                crate::theme::TEXT_PRIMARY,
            );
            let chevron_rect = egui::Rect::from_center_size(
                egui::pos2(rect.right() - 13.0, rect.center().y),
                egui::vec2(12.0, 12.0),
            );
            crate::icons::paint(
                painter,
                Icon::ChevronRight,
                chevron_rect,
                parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED),
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Apri scheda {label}"))
                .clicked()
            {
                sfx.play(SfxKind::UiClick);
                *tab = target;
                overlay.drawer_open = true;
            }
        }
    });
    ui.add_space(6.0);
}

fn draw_causal_chain_card(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let nodes = causal_chain_nodes(&causal_inputs(economy));
    let has_critical = nodes.iter().any(|node| node.level == CausalLevel::Critical);
    let footer = causal_footer_text(&nodes);
    let footer_color = if causal_bottlenecks(&nodes).is_empty() {
        parse_hex_color("#8fd1a0", crate::theme::TEXT_OK)
    } else {
        parse_hex_color("#dec084", crate::theme::TEXT_WARN)
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(
            1.0,
            if has_critical {
                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 107)
            } else {
                crate::theme::BORDER_SUBTLE
            },
        ))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let icon_rect = egui::Rect::from_center_size(
                    ui.cursor().min + egui::vec2(6.5, 7.0),
                    egui::vec2(13.0, 13.0),
                );
                crate::icons::paint(
                    ui.painter(),
                    Icon::Activity,
                    icon_rect,
                    parse_hex_color("#c8ae74", crate::theme::ACCENT_BRASS),
                );
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("CATENA CAUSA-EFFETTO")
                        .size(11.5)
                        .strong()
                        .color(parse_hex_color("#e0dcd0", crate::theme::TEXT_PRIMARY)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("Clicca un nodo per intervenire")
                            .size(10.0)
                            .color(parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED)),
                    );
                });
            });
            ui.add_space(8.0);
            let avail = ui.available_width();
            let arrow_w = 14.0;
            let node_w = ((avail - arrow_w * (nodes.len().saturating_sub(1) as f32))
                / nodes.len() as f32)
                .max(48.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (index, node) in nodes.iter().enumerate() {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(node_w, 42.0), egui::Sense::click());
                    let color = node.level.color();
                    let border_color =
                        egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 112);
                    let hovered = response.hovered();
                    let painter = ui.painter();
                    painter.rect(
                        rect,
                        egui::CornerRadius::same(6),
                        node.level.bg(),
                        egui::Stroke::new(1.0, if hovered { color } else { border_color }),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        egui::pos2(rect.center().x, rect.top() + 7.0),
                        egui::Align2::CENTER_TOP,
                        node.label,
                        egui::FontId::proportional(9.5),
                        parse_hex_color("#cfd7df", crate::theme::TEXT_PRIMARY),
                    );
                    painter.text(
                        egui::pos2(rect.center().x, rect.top() + 23.0),
                        egui::Align2::CENTER_TOP,
                        &node.value,
                        egui::FontId::proportional(11.5),
                        color,
                    );
                    let response = response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(format!("{} — Clicca per aprire la scheda", node.hint));
                    if response.clicked() {
                        sfx.play(SfxKind::UiClick);
                        *tab = node.tab;
                        overlay.drawer_open = true;
                    }
                    if index + 1 < nodes.len() {
                        let (arrow_rect, _) =
                            ui.allocate_exact_size(egui::vec2(arrow_w, 42.0), egui::Sense::hover());
                        let icon_rect = egui::Rect::from_center_size(
                            arrow_rect.center(),
                            egui::vec2(12.0, 12.0),
                        );
                        crate::icons::paint(
                            ui.painter(),
                            Icon::ArrowRight,
                            icon_rect,
                            node.level.arrow_color(),
                        );
                    }
                }
            });
            ui.add_space(7.0);
            ui.add(
                egui::Label::new(egui::RichText::new(footer).size(10.5).color(footer_color)).wrap(),
            );
        });
    ui.add_space(6.0);
}

fn draw_mandate_objectives(ui: &mut egui::Ui, objectives: &[crate::mandate::Objective]) {
    for objective in objectives {
        let (status, status_color) = if objective.done {
            (
                "Completato",
                parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD),
            )
        } else if objective.failed {
            (
                "Fallito",
                parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
            )
        } else {
            (
                "In corso",
                parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
            )
        };
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&objective.title)
                            .size(12.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::Frame::new()
                            .fill(crate::theme::with_opacity(status_color, 0.16))
                            .stroke(egui::Stroke::new(
                                1.0,
                                crate::theme::with_opacity(status_color, 0.45),
                            ))
                            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_XS))
                            .inner_margin(egui::Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(status.to_uppercase())
                                        .size(9.5)
                                        .strong()
                                        .color(status_color),
                                );
                            });
                    });
                });
                ui.add_space(4.0);
                let progress_text = format!(
                    "{:.0}/{:.0} {}%",
                    objective.current, objective.target, objective.progress
                );
                let painter = ui.painter();
                let text_galley = painter.layout_no_wrap(
                    progress_text,
                    egui::FontId::proportional(10.5),
                    crate::theme::TEXT_MUTED,
                );
                let meter_w = (ui.available_width() - text_galley.size().x - 8.0).max(40.0);
                ui.horizontal(|ui| {
                    crate::theme::meter(
                        ui,
                        objective.progress as f32 / 100.0,
                        status_color,
                        meter_w,
                        5.0,
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{:.0}/{:.0} {}%",
                            objective.current, objective.target, objective.progress
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                });
            });
        ui.add_space(5.0);
    }
}

fn switch_map_view(view: &mut MapView, next: MapView, focus: &mut NationFocus) {
    *view = next;
    crate::picking::clear_map_hover(focus);
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_state(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    world: &mut WorldResources,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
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
    // Quick government overview strip for the player nation (web OverviewPanel:504-553).
    if is_player {
        if let Some(economy) = selected_economy {
            draw_overview_kpi_strip(ui, economy, tab, overlay, sfx);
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
            ui.add_space(6.0);
            draw_overview_quick_nav(ui, economy, tab, overlay, sfx);
            draw_causal_chain_card(ui, economy, tab, overlay, sfx);
        }
    }
    if !world.7.objectives.is_empty() {
        ui.separator();
        draw_mandate_objectives(ui, &world.7.objectives);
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
        theme::meter(ui, (v / 100.0) as f32, color, 0.0, 4.0);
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
        theme::meter(ui, (v / 100.0) as f32, color, 0.0, 5.0);
    });
}

fn ministry_icon(icon_key: &str) -> Icon {
    match icon_key {
        "crown" => Icon::Crown,
        "landmark" => Icon::Landmark,
        "globe" => Icon::Globe,
        "shield" => Icon::Shield,
        "shield-alert" => Icon::AlertTriangle,
        "zap" => Icon::Zap,
        "heart-pulse" => Icon::Activity,
        "scale" => Icon::Scale,
        "eye" => Icon::Eye,
        _ => Icon::Activity,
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

/// Legacy engine entry point kept referenced so the cabinet mission API stays
/// compiled for saves/tests; the UI now uses `Vertici tra Funzionari`.
#[allow(dead_code)]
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
    // Keep the legacy cabinet mission surface compiled for saves/tests.
    let _ = MissionMinistry::ALL;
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
    sfx: &mut SfxRequests,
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
    let active_scandal_ids: Vec<String> = active_scandals
        .iter()
        .map(|person| person.id.clone())
        .collect();
    if !active_scandal_ids.is_empty() && active_scandal_ids != gov_ui.last_scandal_ids {
        sfx.play(SfxKind::Scandal);
    }
    gov_ui.last_scandal_ids = active_scandal_ids;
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
                            crate::icons::icon(
                                ui,
                                ministry_icon(meta.icon_key),
                                14.0,
                                crate::theme::ACCENT_BRASS,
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
        let screen = ctx.viewport_rect();
        let width = 520.0_f32.min(screen.width() - 32.0).max(320.0);
        let scroll_h = (screen.height() - 240.0).max(160.0);
        let _ = backdrop(&ctx, "appoint-backdrop", 176);
        egui::Window::new(format!("Nomina Ministeriale · {}", ministry.label()))
            .id(egui::Id::new("appoint-ministry-modal"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .frame(modal_frame(
                egui::Color32::from_rgba_unmultiplied(20, 25, 31, 250),
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128),
            ))
            .min_width(width)
            .max_width(width)
            .show(&ctx, |ui| {
                ui.set_width(width);
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 18,
                        right: 12,
                        top: 12,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 9.0;
                            let (icon_box, _) = ui
                                .allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
                            ui.painter().rect(
                                icon_box,
                                egui::CornerRadius::same(7),
                                crate::theme::BRASS_SOFT,
                                egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                                egui::StrokeKind::Inside,
                            );
                            let glyph_rect = egui::Rect::from_center_size(
                                icon_box.center(),
                                egui::vec2(17.0, 17.0),
                            );
                            crate::icons::paint(
                                ui.painter(),
                                Icon::Users,
                                glyph_rect,
                                crate::theme::ACCENT_BRASS,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    egui::RichText::new("NOMINA MINISTERIALE")
                                        .size(9.5)
                                        .strong()
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.label(
                                    egui::RichText::new(ministry.label())
                                        .size(15.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::icon_button(
                                        ui,
                                        Icon::Close,
                                        ButtonVariant::Ghost,
                                        ButtonSize::Small,
                                        Some("Chiudi (Esc)"),
                                    )
                                    .clicked()
                                    {
                                        close_modal = true;
                                    }
                                },
                            );
                        });
                    });
                ui.separator();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(18, 12))
                    .show(ui, |ui| {
                        ui.set_width(width - 36.0);
                        egui::ScrollArea::vertical()
                            .id_salt("appoint-modal-scroll")
                            .max_height(scroll_h)
                            .show(ui, |ui| {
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
                                        let remove_cost = if incumbent.in_scandal {
                                            2.0
                                        } else if player
                                            .parties
                                            .iter()
                                            .find(|party| party.id == incumbent.party_id)
                                            .is_some_and(|party| {
                                                party.in_coalition && incumbent.loyalty >= 65.0
                                            })
                                        {
                                            6.0
                                        } else {
                                            4.0
                                        };
                                        let dismiss_label =
                                            format!("Rimuovi Attuale ({remove_cost:.0} CP)");
                                        let dismiss_response = themed_tooltip(
                                            theme::button_enabled(
                                                ui,
                                                &dismiss_label,
                                                ButtonVariant::Secondary,
                                                ButtonSize::Small,
                                                is_gov,
                                            ),
                                            is_gov,
                                            "Rimuovi l'attuale ministro e apri la nomina",
                                        );
                                        if dismiss_response.clicked() && is_gov {
                                            pending = Some(GovAction::Dismiss(ministry));
                                            close_modal = true;
                                        }
                                    });
                                }
                                ui.separator();
                                theme::text_input(
                                    ui,
                                    "appoint_candidate_search",
                                    &mut gov_ui.candidate_search,
                                    "Cerca candidato per nome, ideologia o partito...",
                                    0.0,
                                    30.0,
                                    Some(Icon::Search),
                                );
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    for person in &candidates {
                                        let score = cabinet::replacement_candidate_score(
                                            person,
                                            &player.parties,
                                        );
                                        egui::Frame::new()
                                            .fill(crate::theme::BG_INPUT)
                                            .stroke(egui::Stroke::new(
                                                1.0,
                                                crate::theme::BORDER_SUBTLE,
                                            ))
                                            .corner_radius(egui::CornerRadius::same(5))
                                            .inner_margin(egui::Margin::symmetric(6, 4))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    draw_politician_portrait(ui, person, 36.0);
                                                    ui.vertical(|ui| {
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    person.full_name(),
                                                                )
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
                                                                person.ideology_label,
                                                                person.competence,
                                                                score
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
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            let nomina_label =
                                                                format!("Nomina ({:.0} CP)", cost);
                                                            if theme::button_enabled(
                                                                ui,
                                                                &nomina_label,
                                                                ButtonVariant::Primary,
                                                                ButtonSize::Small,
                                                                is_gov,
                                                            )
                                                            .clicked()
                                                                && is_gov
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
                            });
                    });
                ui.separator();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.set_width(width - 36.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::button(
                                ui,
                                "Chiudi",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });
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
            let screen = ctx.viewport_rect();
            let width = 600.0_f32.min(screen.width() - 32.0).max(320.0);
            let scroll_h = (screen.height() - 200.0).max(160.0);
            let _ = backdrop(&ctx, "dossier-backdrop", 176);
            egui::Window::new("Dossier Istituzionale")
                .id(egui::Id::new("dossier-modal"))
                .title_bar(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .movable(false)
                .frame(modal_frame(
                    egui::Color32::from_rgba_unmultiplied(20, 25, 31, 250),
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128),
                ))
                .min_width(width)
                .max_width(width)
                .show(&ctx, |ui| {
                    ui.set_width(width);
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 18,
                            right: 12,
                            top: 12,
                            bottom: 10,
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 9.0;
                                let (icon_box, _) = ui.allocate_exact_size(
                                    egui::vec2(32.0, 32.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect(
                                    icon_box,
                                    egui::CornerRadius::same(7),
                                    crate::theme::BRASS_SOFT,
                                    egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                                    egui::StrokeKind::Inside,
                                );
                                let glyph_rect = egui::Rect::from_center_size(
                                    icon_box.center(),
                                    egui::vec2(17.0, 17.0),
                                );
                                crate::icons::paint(
                                    ui.painter(),
                                    Icon::FileText,
                                    glyph_rect,
                                    crate::theme::ACCENT_BRASS,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        egui::RichText::new("DOSSIER ISTITUZIONALE")
                                            .size(9.5)
                                            .strong()
                                            .color(crate::theme::ACCENT_BRASS),
                                    );
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .size(15.0)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::icon_button(
                                            ui,
                                            Icon::Close,
                                            ButtonVariant::Ghost,
                                            ButtonSize::Small,
                                            Some("Chiudi (Esc)"),
                                        )
                                        .clicked()
                                        {
                                            close_dossier = true;
                                        }
                                    },
                                );
                            });
                        });
                    ui.separator();
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(18, 12))
                        .show(ui, |ui| {
                            ui.set_width(width - 36.0);
                            egui::ScrollArea::vertical()
                                .id_salt("dossier-modal-scroll")
                                .max_height(scroll_h)
                                .show(ui, |ui| {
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
                                        if theme::button(
                                            ui,
                                            "Chiedi Dimissioni",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Dismiss,
                                            ));
                                        }
                                        if theme::button(
                                            ui,
                                            "Difendi in TV",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Defend,
                                            ));
                                        }
                                        if theme::button(
                                            ui,
                                            "Commissione d’Inchiesta",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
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
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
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
                            if theme::button(
                                ui,
                                "Revoca Incarico",
                                ButtonVariant::Danger,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                pending = Some(GovAction::Dismiss(ministry));
                            }
                            if theme::button(
                                ui,
                                "Sostituisci",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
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
                            if theme::button(
                                ui,
                                "Nomina",
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                pending = Some(GovAction::Appoint(
                                    gov_ui.dossier_ministry,
                                    person.id.clone(),
                                ));
                            }
                        }
                    });
                            });
                    });
                    ui.separator();
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(18, 10))
                        .show(ui, |ui| {
                            ui.set_width(width - 36.0);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button(
                                        ui,
                                        "Chiudi Dossier",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        close_dossier = true;
                                    }
                                },
                            );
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct LafferMetrics {
    over_laffer: bool,
    effective: f64,
    efficiency_pct: i32,
    peak_pct: Option<f64>,
}

/// Web `EconomyPanel.tsx` Laffer metrics for one tax slider. `peak == None`
/// (energy excise) leaves the slider plain: effective = value, no peak bar.
fn laffer_row_metrics(value: f64, min: f64, max: f64, peak: Option<f64>) -> LafferMetrics {
    match peak {
        Some(peak) => {
            let over_laffer = value > peak;
            let effective = laffer_rate(value, peak);
            let efficiency_pct = if value > 0.0 {
                (effective / value * 100.0).round() as i32
            } else {
                100
            };
            let span = max - min;
            let peak_pct = if span > 0.0 {
                (((peak - min) / span) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            LafferMetrics {
                over_laffer,
                effective,
                efficiency_pct,
                peak_pct: Some(peak_pct),
            }
        }
        None => LafferMetrics {
            over_laffer: false,
            effective: value,
            efficiency_pct: 100,
            peak_pct: None,
        },
    }
}

type SliderPreview<'a> = &'a mut dyn FnMut(&mut egui::Ui, f64);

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
    laffer_peak: Option<f64>,
    preview: Option<SliderPreview<'_>>,
) -> Option<f64> {
    let metrics = laffer_row_metrics(value, min, max, laffer_peak);
    let mut next = value;
    let mut commit = false;
    let mut frame = egui::Frame::new();
    if metrics.over_laffer {
        frame = frame
            .fill(crate::theme::LAFFER_ROW_OVER_BG)
            .stroke(egui::Stroke::new(1.0, crate::theme::LAFFER_ROW_OVER_BORDER))
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(9, 7));
    }
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(12.5)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            if let Some(peak) = laffer_peak {
                let (bg, border, text) = if metrics.over_laffer {
                    (
                        crate::theme::LAFFER_OVER_BG,
                        crate::theme::LAFFER_OVER_BORDER,
                        crate::theme::LAFFER_OVER_TEXT,
                    )
                } else {
                    (
                        crate::theme::LAFFER_OK_BG,
                        crate::theme::LAFFER_OK_BORDER,
                        crate::theme::LAFFER_OK_TEXT,
                    )
                };
                let badge_text = if metrics.over_laffer {
                    format!("Oltre Laffer ({peak:.0}%)")
                } else {
                    format!("Picco Laffer {peak:.0}%)")
                };
                let tooltip = if metrics.over_laffer {
                    format!(
                        "Aliquota oltre la soglia Laffer ({peak:.0}%): resa fiscale effettiva {:.1}% ({}%)",
                        metrics.effective, metrics.efficiency_pct
                    )
                } else {
                    format!(
                        "Soglia curva di Laffer: oltre il {peak:.0}% crescono evasione ed erosione della base imponibile"
                    )
                };
                let badge = egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(badge_text)
                                .size(9.5)
                                .strong()
                                .color(text),
                        );
                    });
                badge.response.on_hover_text(tooltip);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(&value_text)
                        .size(11.5)
                        .strong()
                        .color(value_color),
                );
            });
        });
        let response = ui.add_enabled(
            enabled,
            egui::Slider::new(&mut next, min..=max)
                .step_by(0.5)
                .show_value(false),
        );
        if let Some(preview) = preview {
            preview(ui, next);
        }
        if let Some(peak_pct) = metrics.peak_pct {
            let width = ui.available_width().max(1.0);
            let (track_rect, bar_response) =
                ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
            let bar_rect = egui::Rect::from_min_max(
                egui::pos2(track_rect.left(), track_rect.center().y - 2.0),
                egui::pos2(track_rect.right(), track_rect.center().y + 2.0),
            );
            ui.painter().rect_filled(
                bar_rect,
                egui::CornerRadius::same(2),
                crate::theme::LAFFER_BAR_OK,
            );
            let peak_x = bar_rect.left() + bar_rect.width() * (peak_pct as f32 / 100.0).clamp(0.0, 1.0);
            if peak_x < bar_rect.right() {
                let red_rect =
                    egui::Rect::from_min_max(egui::pos2(peak_x, bar_rect.top()), bar_rect.max);
                let shape = theme::horizontal_stops_shape(
                    red_rect,
                    egui::CornerRadius {
                        nw: 0,
                        sw: 0,
                        ne: 2,
                        se: 2,
                    },
                    &[
                        (0.0, crate::theme::LAFFER_BAR_OVER_START),
                        (1.0, crate::theme::LAFFER_BAR_OVER_END),
                    ],
                );
                ui.painter().add(shape);
            }
            let tick = egui::Rect::from_center_size(
                egui::pos2(peak_x, track_rect.center().y),
                egui::vec2(2.0, 8.0),
            );
            ui.painter().rect_filled(
                tick,
                egui::CornerRadius::same(1),
                crate::theme::LAFFER_BAR_TICK,
            );
            let peak_label = laffer_peak.unwrap_or(0.0);
            bar_response.on_hover_text(format!(
                "Zona ottimale fino al {peak_label:.0}% · Rendimenti decrescenti oltre {peak_label:.0}%"
            ));
        }
        if metrics.over_laffer {
            ui.horizontal(|ui| {
                crate::icons::icon(
                    ui,
                    Icon::AlertTriangle,
                    12.0,
                    crate::theme::LAFFER_WARNING_TEXT,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "Rendimento decrescente: gettito effettivo {:.1}% ({}% resa) — evasione in aumento.",
                            metrics.effective, metrics.efficiency_pct
                        ))
                        .size(11.0)
                        .color(crate::theme::LAFFER_WARNING_TEXT),
                    )
                    .wrap(),
                );
            });
        } else {
            ui.label(
                egui::RichText::new(hint)
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
            );
        }
        commit = enabled && ((response.changed() && !response.dragged()) || response.drag_stopped());
    });
    if commit && (next - value).abs() > 1e-9 {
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
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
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
            });
        ui.add_space(4.0);
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        for (tab, label) in [
            (EconomySubTab::Taxes, "Tasse"),
            (EconomySubTab::Spend, "Spesa"),
            (EconomySubTab::Chains, "Filiere"),
        ] {
            if theme::segmented_button(ui, label, economy_ui.sub_tab == tab, true).clicked() {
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
        egui::Frame::new()
            .fill(crate::theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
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
                                crate::theme::ACCENT_STEEL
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
                let laffer_peak = LAFFER_PEAKS.for_key(field);
                let shown = economy_ui
                    .draft
                    .target(field)
                    .map(|value| value.clamp(min, max))
                    .unwrap_or(current);
                let over = laffer_row_metrics(shown, min, max, laffer_peak).over_laffer;
                let value_text = if (shown - current).abs() > 0.005 {
                    format!("{shown:.1}% (bozza)")
                } else {
                    format!("{current:.1}%")
                };
                let mut draft = economy_ui.draft.clone();
                let mut preview_cb = |ui: &mut egui::Ui, candidate: f64| {
                    if !read_only {
                        draft.set(field, candidate);
                    }
                    let line = preview_tax_change(economy, field, candidate)
                        .map(|preview| {
                            format!(
                                "Gettito stimato: {} | Saldo {:+.2} mld $/mese | Consenso {:+.1} pt | Inflazione {:+.2} pt{}",
                                format_billions(preview.revenue_b),
                                preview.balance_delta_b,
                                preview.approval_delta_pt,
                                preview.inflation_delta_pt,
                                if preview.over_laffer {
                                    " | oltre soglia Laffer"
                                } else {
                                    ""
                                }
                            )
                        })
                        .or_else(|| {
                            estimated_tax_revenue_b(economy, field).map(|revenue| {
                                format!("Gettito stimato: {}", format_billions(revenue))
                            })
                        });
                    if let Some(line) = line {
                        ui.label(
                            egui::RichText::new(line)
                                .size(10.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                    }
                };
                let _ = economy_slider_row(
                    ui,
                    label,
                    hint,
                    shown,
                    min,
                    max,
                    !read_only,
                    value_text,
                    if over {
                        crate::theme::LAFFER_OVER_VALUE
                    } else {
                        crate::theme::LAFFER_OK_VALUE
                    },
                    laffer_peak,
                    Some(&mut preview_cb),
                );
                if !read_only {
                    economy_ui.draft = draft;
                }
            }
            let changes = if economy_ui.draft.is_empty() {
                Vec::new()
            } else {
                economy_ui.draft.changes(economy)
            };
            if !changes.is_empty() {
                let cp_cost = maneuver_cp_cost(changes.len());
                let total_balance: f64 = changes
                    .iter()
                    .map(|change| change.preview.balance_delta_b)
                    .sum();
                let total_approval: f64 = changes
                    .iter()
                    .map(|change| change.preview.approval_delta_pt)
                    .sum();
                let total_inflation: f64 = changes
                    .iter()
                    .map(|change| change.preview.inflation_delta_pt)
                    .sum();
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Bozza Manovra Economica")
                                .size(12.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        for change in &changes {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {:.1}% -> {:.1}% · Gettito {} · Saldo {:+.2} mld $/mese · Consenso {:+.1} pt · Inflazione {:+.2} pt",
                                    change.label,
                                    change.from,
                                    change.to,
                                    format_billions(change.preview.revenue_b),
                                    change.preview.balance_delta_b,
                                    change.preview.approval_delta_pt,
                                    change.preview.inflation_delta_pt
                                ))
                                .size(10.5)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        }
                        ui.label(
                            egui::RichText::new(format!(
                                "Totale: Saldo {:+.2} mld $/mese · Consenso {:+.1} pt · Inflazione {:+.2} pt · Costo {:.0} CP",
                                total_balance, total_approval, total_inflation, cp_cost
                            ))
                            .size(11.0)
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                        let can_confirm = !read_only && economy.political_capital >= cp_cost;
                        ui.horizontal(|ui| {
                            if theme::button_enabled(
                                ui,
                                "Conferma Manovra",
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                                can_confirm,
                            )
                            .clicked()
                                && can_confirm
                            {
                                let mut nations = nation_slice(economies);
                                match confirm_tax_maneuver(
                                    &mut nations,
                                    &world.0,
                                    &world.2,
                                    &world.4,
                                    clock.day,
                                    &economy_ui.draft,
                                    !read_only,
                                ) {
                                    Ok(outcome) => {
                                        news.push_draft(&outcome.news);
                                        write_back(economies, &nations);
                                        economy_ui.draft.clear();
                                        notice.message = outcome.message;
                                        evaluate_mandate_after_fiscal(
                                            world, economies, clock, news,
                                        );
                                    }
                                    Err(message) => notice.message = message,
                                }
                            }
                            if theme::button(
                                ui,
                                "Annulla bozza",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                economy_ui.draft.clear();
                                notice.message = "Bozza della Manovra annullata.".into();
                            }
                        });
                    });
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
                    None,
                    None,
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
                                    .color(crate::theme::TEXT_CRITICAL),
                                );
                            } else if bal.net_export > 0.0 {
                                ui.label(
                                    egui::RichText::new(format!("EXPORT +{:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::TEXT_OK),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!("IMPORT {:.0}", bal.net_export))
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::TEXT_SECONDARY),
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
                        crate::theme::ACCENT_CRIMSON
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
/// Plant construction metadata mirrored from web `PLANT_BLUEPRINTS` (same
/// values as `economy.rs::plant_blueprint`, which is private to that module).
struct PlantBuildOption {
    kind: &'static str,
    name: &'static str,
    capacity_gw: f64,
    cost_b: f64,
    build_days: u32,
    co2_per_gw: f64,
    color: &'static str,
    needs_fuel: bool,
    description: &'static str,
}

const PLANT_BUILD_OPTIONS: [PlantBuildOption; 6] = [
    PlantBuildOption {
        kind: "nuclear",
        name: "Centrale Nucleare SMR / Gen-IV",
        capacity_gw: 3.2,
        cost_b: 11.5,
        build_days: 420,
        co2_per_gw: 0.1,
        color: "#38bdf8",
        needs_fuel: false,
        description:
            "Altissima potenza stabile 24/7, zero emissioni, costo iniziale e tempi elevati.",
    },
    PlantBuildOption {
        kind: "solar",
        name: "Parco Fotovoltaico + Batterie",
        capacity_gw: 1.2,
        cost_b: 2.2,
        build_days: 90,
        co2_per_gw: 0.15,
        color: "#facc15",
        needs_fuel: false,
        description:
            "Veloce da installare, bassi costi operativi e apprezzata dagli ambientalisti.",
    },
    PlantBuildOption {
        kind: "wind",
        name: "Parco Eolico Offshore",
        capacity_gw: 1.6,
        cost_b: 3.4,
        build_days: 150,
        co2_per_gw: 0.12,
        color: "#34d399",
        needs_fuel: false,
        description: "Ottima capacità rinnovabile costante in mare aperto, zero carburante.",
    },
    PlantBuildOption {
        kind: "hydro",
        name: "Impianto Idroelettrico & Pompaggio",
        capacity_gw: 2.0,
        cost_b: 5.5,
        build_days: 240,
        co2_per_gw: 0.08,
        color: "#60a5fa",
        needs_fuel: false,
        description: "Energia pulita modulabile che stabilizza la rete elettrica nazionale.",
    },
    PlantBuildOption {
        kind: "gas",
        name: "Centrale a Ciclo Combinato (Gas)",
        capacity_gw: 1.8,
        cost_b: 2.8,
        build_days: 140,
        co2_per_gw: 3.4,
        color: "#fb923c",
        needs_fuel: true,
        description: "Costruzione rapida ed erogazione flessibile, ma esposta al prezzo del gas.",
    },
    PlantBuildOption {
        kind: "coal",
        name: "Centrale Termoelettrica a Carbone",
        capacity_gw: 2.2,
        cost_b: 2.0,
        build_days: 120,
        co2_per_gw: 7.8,
        color: "#94a3b8",
        needs_fuel: true,
        description:
            "Economica e potente, ma molto inquinante e osteggiata da giovani e ambientalisti.",
    },
];

#[derive(Clone, Debug, PartialEq)]
struct PlantLineInfo {
    index: usize,
    kind: String,
    capacity_gw: f64,
    build_days_left: Option<u32>,
    label: String,
}

/// Parses the `plant_lines()` string format (`{index} {kind} {gw} GW
/// [cantiere {days}g]`) into a readable label for the Energy list and mix.
fn parse_plant_line(line: &str) -> Option<PlantLineInfo> {
    let mut parts = line.split_whitespace();
    let index = parts.next()?.parse::<usize>().ok()?;
    let kind = parts.next()?.to_string();
    let capacity_gw = parts.next()?.parse::<f64>().ok()?;
    let unit = parts.next()?;
    if unit != "GW" {
        return None;
    }
    let rest: Vec<&str> = parts.collect();
    let build_days_left = if rest.first() == Some(&"cantiere") {
        rest.get(1)?
            .strip_suffix('g')
            .and_then(|days| days.parse::<u32>().ok())
    } else {
        None
    };
    let kind_name = plant_kind_name(&kind);
    let label = match build_days_left {
        Some(days) => format!("{kind_name} · {capacity_gw:.1} GW · cantiere {days}g"),
        None => format!("{kind_name} · {capacity_gw:.1} GW"),
    };
    Some(PlantLineInfo {
        index,
        kind,
        capacity_gw,
        build_days_left,
        label,
    })
}

fn plant_kind_name(kind: &str) -> &'static str {
    match kind {
        "solare" => "Parco Solare",
        "eolico" => "Parco Eolico",
        "gas" => "Centrale a Gas",
        "idro" => "Impianto Idroelettrico",
        "carbone" => "Centrale a Carbone",
        "nucleare" => "Centrale Nucleare",
        _ => "Impianto",
    }
}

fn plant_kind_color(kind: &str) -> egui::Color32 {
    let hex = PLANT_BUILD_OPTIONS
        .iter()
        .find(|option| option.kind == kind)
        .map(|option| option.color)
        .unwrap_or("#94a3b8");
    parse_hex_color(hex, crate::theme::TEXT_MUTED)
}

/// Operational capacity per plant kind (building sites excluded), sorted by
/// capacity descending. Feeds the energy mix bar.
fn energy_mix(lines: &[String]) -> Vec<(String, f64)> {
    let mut totals: Vec<(String, f64)> = Vec::new();
    for line in lines {
        let Some(info) = parse_plant_line(line) else {
            continue;
        };
        if info.build_days_left.is_some() {
            continue;
        }
        if let Some(entry) = totals.iter_mut().find(|(kind, _)| *kind == info.kind) {
            entry.1 += info.capacity_gw;
        } else {
            totals.push((info.kind.clone(), info.capacity_gw));
        }
    }
    totals.sort_by(|left, right| right.1.total_cmp(&left.1));
    totals
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct EnergyStats {
    coverage_pct: i32,
    supply_gw: f64,
    demand_gw: f64,
    margin_gw: f64,
    price_idx: f64,
}

fn energy_stats(economy: &NationEconomy) -> EnergyStats {
    let supply_gw = economy.energy_supply_gw();
    let demand_gw = economy.energy_demand_gw();
    EnergyStats {
        coverage_pct: (economy.energy_reserve_ratio * 100.0).round() as i32,
        supply_gw,
        demand_gw,
        margin_gw: supply_gw - demand_gw,
        price_idx: economy.electricity_price_idx,
    }
}

fn energy_stat_tile(ui: &mut egui::Ui, label: &str, value: String, color: egui::Color32) {
    egui::Frame::new()
        .fill(crate::theme::ROW_DARK_BG)
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(10.5)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(egui::RichText::new(value).size(14.0).strong().color(color));
        });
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
    let government = world.5.player_government;
    let Some(economy) = selected_economy else {
        if selected.is_some() {
            ui.label("Economia non ancora portata");
        } else {
            ui.label("Nessuna nazione selezionata");
        }
        opposition_notice(ui, government);
        return;
    };
    let stats = energy_stats(economy);
    let coverage_color = if stats.coverage_pct < 96 {
        crate::theme::TEXT_DANGER
    } else if stats.coverage_pct < 104 {
        crate::theme::TEXT_WARN
    } else {
        crate::theme::TEXT_OK
    };
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Zap, 18.0, crate::theme::ACCENT_AMBER);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Rete Elettrica Nazionale")
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    let detail = if stats.margin_gw >= 0.0 {
                        format!("Margine di riserva sicuro (+{:.1} GW)", stats.margin_gw)
                    } else {
                        format!(
                            "ATTENZIONE: Deficit di {:.1} GW — le industrie stanno rallentando!",
                            stats.margin_gw.abs()
                        )
                    };
                    ui.label(
                        egui::RichText::new(detail)
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{}%", stats.coverage_pct))
                                .size(20.0)
                                .strong()
                                .color(coverage_color),
                        );
                        ui.label(
                            egui::RichText::new("COPERTURA")
                                .size(10.0)
                                .strong()
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                });
            });
            ui.add_space(6.0);
            ui.columns(3, |columns| {
                energy_stat_tile(
                    &mut columns[0],
                    "Produzione",
                    format!("{:.1} GW", stats.supply_gw),
                    crate::theme::TEXT_OK,
                );
                energy_stat_tile(
                    &mut columns[1],
                    "Domanda Rete",
                    format!("{:.1} GW", stats.demand_gw),
                    crate::theme::TEXT_WARN,
                );
                energy_stat_tile(
                    &mut columns[2],
                    "Prezzo Elettricità",
                    format!("idx {:.0}", stats.price_idx),
                    crate::theme::TEXT_PRIMARY,
                );
            });
            let buildings = economy.building_plants();
            if buildings > 0 {
                ui.label(
                    egui::RichText::new(format!("Cantieri energetici attivi: {buildings}"))
                        .size(11.0)
                        .color(crate::theme::TEXT_WARN),
                );
            }
            let lines = economy.plant_lines();
            let mix = energy_mix(&lines);
            if !mix.is_empty() {
                let total: f64 = mix.iter().map(|(_, gw)| *gw).sum();
                if total > 0.0 {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Mix energetico operativo")
                            .size(10.0)
                            .strong()
                            .color(crate::theme::TEXT_MUTED),
                    );
                    let width = ui.available_width().max(40.0);
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
                    let mut x = rect.left();
                    for (kind, gw) in &mix {
                        let segment = (rect.width() * (*gw as f32 / total as f32)).max(1.0);
                        let seg_rect = egui::Rect::from_min_max(
                            egui::pos2(x, rect.top()),
                            egui::pos2((x + segment).min(rect.right()), rect.bottom()),
                        );
                        ui.painter().rect_filled(
                            seg_rect,
                            egui::CornerRadius::same(2),
                            plant_kind_color(kind),
                        );
                        x += segment;
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (kind, gw) in &mix {
                            let name = plant_kind_name(kind);
                            let (dot_rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                3.5,
                                plant_kind_color(kind),
                            );
                            ui.label(
                                egui::RichText::new(format!("{name} {gw:.1} GW"))
                                    .size(10.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        }
                    });
                }
            }
        });
    ui.add_space(6.0);
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    opposition_notice(ui, government);
    if !(government && is_player) {
        return;
    }
    let Some(player) = player_nation(economies) else {
        return;
    };
    let nuclear_locked = player_iso() == "380" && !player.has_law("nuclear_revival");
    let mut build_kind: Option<&'static str> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Costruisci Nuove Centrali (Visibili su Mappa e Globo)")
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            for option in &PLANT_BUILD_OPTIONS {
                let locked = option.kind == "nuclear" && nuclear_locked;
                let treasury_blocked = player.treasury_b <= -30.0;
                let enabled = !locked && !treasury_blocked;
                let border = if option.kind == "nuclear" && nuclear_locked {
                    crate::theme::OPPOSITION_BORDER
                } else {
                    crate::theme::ROW_DARK_BORDER
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, border))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) = ui.allocate_exact_size(
                                egui::vec2(9.0, 9.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                4.5,
                                parse_hex_color(option.color, crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(option.name)
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let reason = if locked || treasury_blocked {
                                        if locked {
                                            "Approva prima la legge sul nucleare (Piano Nucleare SMR)"
                                        } else {
                                            "Cassa oltre il limite di debito (-30 mld $)"
                                        }
                                    } else {
                                        ""
                                    };
                                    let button = theme::button_enabled(
                                        ui,
                                        "Costruisci",
                                        ButtonVariant::Primary,
                                        ButtonSize::Small,
                                        enabled,
                                    );
                                    let button = if reason.is_empty() {
                                        button.on_hover_text(format!(
                                            "{} · {:.1} GW · costo {} · cantiere {}g\n{}",
                                            option.name,
                                            option.capacity_gw,
                                            format_billions(option.cost_b),
                                            option.build_days,
                                            option.description
                                        ))
                                    } else {
                                        button.on_hover_text(format!(
                                            "Bloccato: {reason}\n{}",
                                            option.description
                                        ))
                                    };
                                    if button.clicked() && enabled {
                                        build_kind = Some(option.kind);
                                    }
                                },
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "+{:.1} GW",
                                    option.capacity_gw
                                ))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::TEXT_OK),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Costo: {}",
                                    format_billions(option.cost_b)
                                ))
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("Cantiere: {}g", option.build_days))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("CO2: {:.2}/GW", option.co2_per_gw))
                                    .size(11.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            if option.needs_fuel {
                                ui.label(
                                    egui::RichText::new("Fossile")
                                        .size(10.5)
                                        .strong()
                                        .color(crate::theme::TEXT_WARN),
                                );
                            }
                        });
                        if option.kind == "nuclear" && nuclear_locked {
                            ui.horizontal(|ui| {
                                crate::icons::icon(
                                    ui,
                                    Icon::AlertTriangle,
                                    11.0,
                                    crate::theme::TEXT_WARN,
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Approva prima il \"Piano Nucleare SMR\" in Parlamento!",
                                    )
                                    .size(11.0)
                                    .color(crate::theme::TEXT_WARN),
                                );
                            });
                        }
                    });
                ui.add_space(4.0);
            }
        });
    if let Some(kind) = build_kind {
        notice.message = run_plant(
            &world.0, &world.2, &world.4, &world.5, clock, economies, kind,
        );
    }
    ui.add_space(6.0);
    let Some(economy) = player_nation(economies) else {
        return;
    };
    let lines = economy.plant_lines();
    let mut decommission_index: Option<usize> = None;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("Impianti Energetici ({})", lines.len()))
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            if lines.is_empty() {
                ui.label(
                    egui::RichText::new("Nessun impianto presente.")
                        .size(11.5)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            for line in &lines {
                let Some(info) = parse_plant_line(line) else {
                    ui.label(line);
                    continue;
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) =
                                ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                dot_rect.center(),
                                4.0,
                                plant_kind_color(&info.kind),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&info.label)
                                        .size(12.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                let status = if info.build_days_left.is_some() {
                                    "In costruzione".to_string()
                                } else {
                                    format!("{:.1} GW operativi", info.capacity_gw)
                                };
                                ui.label(
                                    egui::RichText::new(status)
                                        .size(10.5)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button(
                                        ui,
                                        "Dismetti",
                                        ButtonVariant::Danger,
                                        ButtonSize::Small,
                                    )
                                    .on_hover_text(if info.build_days_left.is_some() {
                                        "Annulla il cantiere (recupera il 40% del costo)"
                                    } else {
                                        "Dismetti l’impianto"
                                    })
                                    .clicked()
                                    {
                                        decommission_index = Some(info.index);
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(4.0);
            }
        });
    if let Some(index) = decommission_index {
        notice.message = run_decommission(
            &world.0, &world.2, &world.4, &world.5, clock, economies, index,
        );
    }
}

fn stance_color(stance: crate::laws::VoteStance) -> egui::Color32 {
    match stance {
        crate::laws::VoteStance::Yes => crate::theme::VOTE_YES_TEXT,
        crate::laws::VoteStance::No => crate::theme::VOTE_NO_TEXT,
        crate::laws::VoteStance::Abstain => crate::theme::VOTE_ABSTAIN_TEXT,
    }
}

fn signed_score(value: f64) -> String {
    format!("{}{value:.2}", if value >= 0.0 { "+" } else { "" })
}

/// Tooltip for a hemicycle dot / party chip (web `tooltipText`).
fn vote_tooltip(party_name: &str, seats: u32, vote: Option<&crate::laws::PartyVote>) -> String {
    match vote {
        Some(vote) => {
            let factors = vote
                .factors
                .iter()
                .map(|factor| {
                    format!(
                        "{} {}{:.2}",
                        factor.label,
                        if factor.delta >= 0.0 { "+" } else { "" },
                        factor.delta
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            format!(
                "{party_name} ({}, score {}): {factors}",
                vote.stance.label(),
                signed_score(vote.score)
            )
        }
        None => format!("{party_name} ({seats} seggi)"),
    }
}

/// Party votes sorted by seats descending (web primary-reason grid order).
fn sorted_party_votes(forecast: &crate::laws::VoteForecast) -> Vec<&crate::laws::PartyVote> {
    let mut votes: Vec<&crate::laws::PartyVote> = forecast.party_votes.iter().collect();
    votes.sort_by_key(|vote| std::cmp::Reverse(vote.seats));
    votes
}

/// Web `canToppleGov = approvalPct < 42 || stabilityPct < 45`.
fn can_topple_government(approval_pct: f64, stability_pct: f64) -> bool {
    approval_pct < 42.0 || stability_pct < 45.0
}

fn draw_hemicycle(
    ui: &mut egui::Ui,
    parties: &[crate::cabinet::Party],
    total_seats: u32,
    forecast: Option<&crate::laws::VoteForecast>,
    inspected: &mut Option<String>,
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
                                .color(crate::theme::VOTE_NO_TEXT),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} Sì", forecast.yes_seats))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::VOTE_YES_TEXT),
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
                party_id: String,
                party_name: String,
                seats: u32,
            }
            let mut sorted: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted.sort_by(|a, b| {
                let key_a = a.econ_axis * 0.72 + a.social_axis * 0.28;
                let key_b = b.econ_axis * 0.72 + b.social_axis * 0.28;
                key_a.total_cmp(&key_b)
            });
            let visual_total = total_seats.clamp(60, 150);
            struct SeatAssignment {
                color: egui::Color32,
                party_id: String,
                party_name: String,
                seats: u32,
            }
            let mut seat_assignments: Vec<SeatAssignment> = Vec::new();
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
                    seat_assignments.push(SeatAssignment {
                        color,
                        party_id: party.id.clone(),
                        party_name: party.name.clone(),
                        seats: party.seats,
                    });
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
                    color: assignment.color,
                    party_id: assignment.party_id.clone(),
                    party_name: assignment.party_name.clone(),
                    seats: assignment.seats,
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
                        let vote = forecast.and_then(|forecast| {
                            forecast
                                .party_votes
                                .iter()
                                .find(|vote| vote.party_id == dot.party_id)
                        });
                        hover_text = Some(match vote {
                            Some(vote) => format!(
                                "{} · {}",
                                vote.stance.name_it(),
                                vote_tooltip(&dot.party_name, dot.seats, Some(vote))
                            ),
                            None => vote_tooltip(&dot.party_name, dot.seats, None),
                        });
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
            // Party chips sorted by seats descending (hover/click inspects).
            let mut sorted_parties: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted_parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for party in sorted_parties {
                    let party_color =
                        parse_hex_color(&party.display_color(), crate::theme::ACCENT_BRASS);
                    let vote = forecast.and_then(|forecast| {
                        forecast
                            .party_votes
                            .iter()
                            .find(|vote| vote.party_id == party.id)
                    });
                    let stance = vote.map(|vote| vote.stance);
                    let is_inspected =
                        forecast.is_some() && inspected.as_deref() == Some(party.id.as_str());
                    let (bg, border) = if is_inspected {
                        (
                            crate::theme::PARTY_INSPECTED_BG,
                            crate::theme::PARTY_INSPECTED_BORDER,
                        )
                    } else {
                        match stance {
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
                        }
                    };
                    let chip = egui::Frame::new()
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
                                    ui.label(
                                        egui::RichText::new(stance.label())
                                            .size(9.5)
                                            .strong()
                                            .color(stance_color(stance)),
                                    );
                                } else if party.in_coalition {
                                    ui.label(
                                        egui::RichText::new("GOV")
                                            .size(9.5)
                                            .strong()
                                            .color(crate::theme::SLIDER_HANDLE_HOVER),
                                    );
                                }
                            });
                        });
                    if forecast.is_some() {
                        let response = ui.interact(
                            chip.response.rect,
                            ui.id().with(("party-chip", party.id.as_str())),
                            egui::Sense::click(),
                        );
                        let response = response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(vote_tooltip(&party.name, party.seats, vote));
                        if response.clicked() {
                            if inspected.as_deref() == Some(party.id.as_str()) {
                                *inspected = None;
                            } else {
                                *inspected = Some(party.id.clone());
                            }
                        } else if response.hovered() {
                            *inspected = Some(party.id.clone());
                        }
                    }
                }
            });
            if let Some(forecast) = forecast {
                if !forecast.party_votes.is_empty() {
                    ui.add_space(6.0);
                    let active_vote = inspected.as_deref().and_then(|party_id| {
                        forecast
                            .party_votes
                            .iter()
                            .find(|vote| vote.party_id == party_id)
                    });
                    if let Some(vote) = active_vote {
                        egui::Frame::new()
                            .fill(crate::theme::VOTE_PANEL_BG)
                            .stroke(egui::Stroke::new(1.0, crate::theme::VOTE_PANEL_BORDER))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} ({} seggi)",
                                            vote.party_name, vote.seats
                                        ))
                                        .size(11.5)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} · {}",
                                                    vote.stance.label(),
                                                    signed_score(vote.score)
                                                ))
                                                .size(11.5)
                                                .strong()
                                                .color(stance_color(vote.stance)),
                                            );
                                        },
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    for factor in &vote.factors {
                                        let (bg, fg) = if factor.delta > 0.0 {
                                            (
                                                crate::theme::VOTE_FACTOR_POS_BG,
                                                crate::theme::VOTE_YES_TEXT,
                                            )
                                        } else if factor.delta < 0.0 {
                                            (
                                                crate::theme::VOTE_FACTOR_NEG_BG,
                                                crate::theme::VOTE_NO_TEXT,
                                            )
                                        } else {
                                            (
                                                crate::theme::VOTE_FACTOR_ZERO_BG,
                                                crate::theme::VOTE_ABSTAIN_TEXT,
                                            )
                                        };
                                        egui::Frame::new()
                                            .fill(bg)
                                            .corner_radius(egui::CornerRadius::same(4))
                                            .inner_margin(egui::Margin::symmetric(6, 2))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}: {}{:.2}",
                                                        factor.label,
                                                        if factor.delta >= 0.0 { "+" } else { "" },
                                                        factor.delta
                                                    ))
                                                    .size(10.5)
                                                    .color(fg),
                                                );
                                            });
                                    }
                                });
                            });
                    } else {
                        egui::Frame::new()
                            .fill(crate::theme::VOTE_PANEL_BG_SOFT)
                            .stroke(egui::Stroke::new(
                                1.0,
                                crate::theme::VOTE_PANEL_BORDER_SOFT,
                            ))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(
                                        "Motivo principale di voto (passa su un partito per i fattori)",
                                    )
                                    .size(9.5)
                                    .strong()
                                    .color(crate::theme::LAFFER_OK_TEXT),
                                );
                                let votes = sorted_party_votes(forecast);
                                let col_w = ((ui.available_width() - 10.0) / 2.0).max(60.0);
                                for chunk in votes.chunks(2) {
                                    ui.horizontal(|ui| {
                                        for (position, vote) in chunk.iter().enumerate() {
                                            if position == 1 {
                                                ui.add_space(10.0);
                                            }
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_w, 16.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.set_width(col_w);
                                                    ui.label(
                                                        egui::RichText::new(&vote.short_name)
                                                            .size(10.5)
                                                            .strong()
                                                            .color(stance_color(vote.stance)),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(
                                                                &vote.primary_reason,
                                                            )
                                                            .size(10.5)
                                                            .color(crate::theme::TEXT_REASON),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(&vote.primary_reason);
                                                },
                                            );
                                        }
                                    });
                                }
                            });
                    }
                }
            }
        });
}

struct CampaignActionUi {
    title: &'static str,
    description: &'static str,
    summary: &'static str,
    political_cost: f64,
    funds_cost_m: f64,
    cooldown_days: u32,
}

/// Web `CAMPAIGN_ACTIONS` copy plus the engine cost tuple from
/// `CampaignAction::cost` (`campaign.rs`): costs are displayed before running
/// the action and mirrored to keep disabled states in sync.
fn campaign_action_ui(action: crate::campaign::CampaignAction) -> CampaignActionUi {
    use crate::campaign::CampaignAction as Action;
    match action {
        Action::PiazzaRally => CampaignActionUi {
            title: "Comizio Nazionale in Piazza",
            description:
                "Riempi la piazza principale presentando le tue 3 idee di programma: spinge subito i sondaggi del partito e l’entusiasmo degli elettori.",
            summary: "+2.4% / +4.8% sondaggi · +6 Slancio · +35 XP Carriera",
            political_cost: 8.0,
            funds_cost_m: 1.2,
            cooldown_days: 20,
        },
        Action::TvDebate => CampaignActionUi {
            title: "Dibattito Televisivo in Prima Serata",
            description:
                "Confronto live in TV nazionale: scala con Carisma, Competenza e Coerenza delle tue idee. Una grande prova sposta milioni di indecisi!",
            summary: "Alto impatto (-1% / +6.2% sondaggi) · +8 Slancio · +50 XP",
            political_cost: 10.0,
            funds_cost_m: 0.8,
            cooldown_days: 30,
        },
        Action::SocialBlitz => CampaignActionUi {
            title: "Campagna Social & Video Virali",
            description:
                "Lancia clip brevi, infografiche e sponsorizzazioni sulle tue idee chiave per conquistare Giovani, Ceto Medio e astensionisti.",
            summary: "+1.6% / +3.2% sondaggi · +4 Slancio · +25 XP",
            political_cost: 5.0,
            funds_cost_m: 0.9,
            cooldown_days: 14,
        },
        Action::RegionalTour => CampaignActionUi {
            title: "Tour Territoriale nelle Province",
            description:
                "Incontra lavoratori, agricoltori, pensionati e imprese locali su tutto il territorio nazionale consolidando la base e l’affluenza.",
            summary: "+2.0% / +3.8% sondaggi · +2.5% Affluenza · +32 XP",
            political_cost: 7.0,
            funds_cost_m: 1.0,
            cooldown_days: 22,
        },
        Action::OpponentDossier => CampaignActionUi {
            title: "Dossier Mediatico contro gli Avversari",
            description:
                "Smaschera i punti deboli della coalizione rivale davanti alla stampa: più forte se economia o energia sono in difficoltà, ma attenzione al contraccolpo!",
            summary: "-3.5% rivale · +1.8% / +4.2% tuo partito · Rischio credibilità",
            political_cost: 9.0,
            funds_cost_m: 1.1,
            cooldown_days: 28,
        },
        Action::FundraiserConvention => CampaignActionUi {
            title: "Convention & Raccolta Fondi",
            description:
                "Organizza la convention programmatica del tuo partito: ricarica Fondi Campagna, Capitale Politico e consolida la credibilità del leader.",
            summary: "+$2.8M–$4.2M Fondi · +12 CP · +3 Credibilità · +40 XP",
            political_cost: 0.0,
            funds_cost_m: 0.0,
            cooldown_days: 35,
        },
    }
}

/// Engine titles for the three Aula actions (keeps the full
/// `OppositionAction::ALL` contract in sync with the UI list).
fn aula_opposition_summary() -> String {
    crate::politics::OppositionAction::ALL
        .iter()
        .filter(|action| {
            matches!(
                action,
                crate::politics::OppositionAction::Obstruction
                    | crate::politics::OppositionAction::ShadowBudget
                    | crate::politics::OppositionAction::NoConfidence
            )
        })
        .map(|action| action.title())
        .collect::<Vec<_>>()
        .join(" · ")
}

#[allow(clippy::too_many_arguments)]
fn opposition_action_row(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    danger: bool,
    button_label: &str,
    variant: ButtonVariant,
    enabled: bool,
    disabled_hint: &str,
) -> bool {
    let mut clicked = false;
    let (bg, border, title_color, desc_color) = if danger {
        (
            crate::theme::DANGER_ROW_BG,
            crate::theme::DANGER_ROW_BORDER,
            crate::theme::TEXT_DANGER_PALE,
            crate::theme::TEXT_DANGER_MUTED,
        )
    } else {
        (
            crate::theme::ROW_DARK_BG,
            crate::theme::ROW_DARK_BORDER,
            crate::theme::TEXT_PRIMARY,
            crate::theme::TEXT_MUTED_COOL,
        )
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(12.0)
                        .strong()
                        .color(title_color),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let response = theme::button_enabled(
                        ui,
                        button_label,
                        variant,
                        ButtonSize::Small,
                        enabled,
                    );
                    let response = if !enabled && !disabled_hint.is_empty() {
                        response.on_hover_text(disabled_hint)
                    } else {
                        response
                    };
                    if response.clicked() && enabled {
                        clicked = true;
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(description)
                        .size(10.5)
                        .color(desc_color),
                )
                .wrap(),
            );
        });
    clicked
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
    sfx: &mut SfxRequests,
) {
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    if !is_player {
        ui.label("Seleziona la tua nazione per aprire la scheda Politica.");
        opposition_notice(ui, world.5.player_government);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        for tab in PoliticsSubTab::ALL {
            if theme::segmented_button(ui, tab.label(), politics_ui.tab == tab, true).clicked() {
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
        draw_hemicycle(
            ui,
            &nation.parties,
            nation.total_seats,
            forecast.as_ref(),
            &mut politics_ui.inspected_party,
        );
        ui.add_space(6.0);
    }
    match politics_ui.tab {
        PoliticsSubTab::Situation => {
            ui.columns(3, |columns| {
                for (index, (label, value, color)) in [
                    (
                        "CAPITALE POLITICO",
                        format!("{:.0}/100", nation.political_capital.round()),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "CONSENSO",
                        format!("{:.0}%", nation.approval_pct),
                        if nation.approval_pct >= 45.0 {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_DANGER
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
            if !government {
                let capital = nation.political_capital;
                let can_topple = can_topple_government(nation.approval_pct, nation.stability_pct);
                let mut action: Option<crate::politics::OppositionAction> = None;
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("Azioni Parlamentari di Opposizione")
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::TEXT_SOFT_BRASS),
                            )
                            .on_hover_text(format!(
                                "Azioni d'Aula: {}",
                                aula_opposition_summary()
                            ));
                            if theme::button(
                                ui,
                                "Comizi & Propaganda in Campagna →",
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                politics_ui.tab = PoliticsSubTab::Elections;
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    "Strumenti d’Aula per logorare la maggioranza e forzare la crisi di governo. Per comizi, dibattiti TV e blitz social usa la scheda Campagna.",
                                )
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                        if opposition_action_row(
                            ui,
                            "Ostruzionismo Parlamentare",
                            "Migliora la coesione d'opposizione e blocca l'agenda: Stabilità Gov -4.5%, Consenso Gov -2.5%, Tensioni +2.5% (10 CP).",
                            false,
                            "10 CP",
                            ButtonVariant::Secondary,
                            capital >= 10.0,
                            "Servono 10 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::Obstruction);
                        }
                        if opposition_action_row(
                            ui,
                            "Contro-Manovra Ombra",
                            "Presenta un bilancio alternativo in Parlamento: forte balzo nei sondaggi (+4.4%) e pressione su ceto medio/imprese (14 CP).",
                            false,
                            "14 CP",
                            ButtonVariant::Primary,
                            capital >= 14.0,
                            "Servono 14 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::ShadowBudget);
                        }
                        let confidence_desc = format!(
                            "Fa cadere l'esecutivo e porta subito alle urne. Richiede Consenso Gov < 42% (ora {:.0}%) o Stabilità < 45% (ora {:.0}%). Costo: 20 CP.",
                            nation.approval_pct, nation.stability_pct
                        );
                        if opposition_action_row(
                            ui,
                            "Mozione di Sfiducia in Aula",
                            &confidence_desc,
                            true,
                            "Sfiducia",
                            ButtonVariant::Danger,
                            can_topple && capital >= 20.0,
                            "Richiede Consenso Gov < 42% o Stabilità < 45% e 20 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::NoConfidence);
                        }
                    });
                if let Some(action) = action {
                    notice.message =
                        run_opposition_action(&mut world.5, clock, economies, news, action);
                }
                ui.add_space(6.0);
            }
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
                        crate::icons::icon(ui, Icon::FileText, 14.0, crate::theme::ACCENT_BRASS);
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
                        "Mediazione e concessioni (+10 CP)",
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(
                                "Negozia emendamenti e concessioni in aula: -$3B di cassa per spingere i partiti indecisi verso il SÌ.",
                            )
                            .size(10.5)
                            .color(crate::theme::TEXT_MUTED),
                        )
                        .wrap(),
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
                                crate::theme::VOTE_YES_TEXT
                            } else {
                                crate::theme::VOTE_NO_TEXT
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
                            let propose = theme::button_enabled(
                                ui,
                                label,
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                                can_propose,
                            );
                            let propose = if !can_propose {
                                propose.on_hover_text(if active {
                                    "Legge già in vigore"
                                } else if !government {
                                    "Solo il Governo può proporre leggi"
                                } else if exclusive_blocked || alliance_blocked {
                                    "Prerequisiti della legge non soddisfatti"
                                } else {
                                    "Capitale Politico insufficiente"
                                })
                            } else {
                                propose
                            };
                            if propose.clicked() && can_propose {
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
                                        if outcome.passed {
                                            sfx.play(SfxKind::LawPassed);
                                        } else {
                                            sfx.play(SfxKind::LawRejected);
                                        }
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
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                if theme::segmented_button(ui, "Tutte", politics_ui.category.is_none(), true)
                    .clicked()
                {
                    politics_ui.category = None;
                }
                for (index, category) in crate::laws::Category::ALL.iter().enumerate() {
                    if theme::segmented_button(
                        ui,
                        category.label(),
                        politics_ui.category == Some(index),
                        true,
                    )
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
                            let title = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(law.title).size(12.5).strong().color(
                                        if is_selected {
                                            crate::theme::SELECTED_TEXT
                                        } else {
                                            text_color
                                        },
                                    ),
                                )
                                .sense(egui::Sense::click()),
                            );
                            if title
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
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
                    .fill(crate::theme::DANGER_ROW_BG)
                    .stroke(egui::Stroke::new(
                        1.0,
                        crate::theme::DANGER_ROW_BORDER,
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
                            .color(crate::theme::TEXT_CRITICAL),
                        );
                        for (sector, days_left) in strikes {
                            ui.label(
                                egui::RichText::new(format!(
                                    "• Settore {sector} — ancora {days_left} giorni (riduce produzione e gettito)"
                                ))
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                        }
                    });
            }
            for group in &nation.social_groups {
                let meta = crate::economy::social_group_meta(group.id);
                let approval_color = if group.approval >= 55.0 {
                    crate::theme::TEXT_OK
                } else if group.approval >= 38.0 {
                    crate::theme::TEXT_WARN
                } else {
                    crate::theme::TEXT_DANGER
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
                                                crate::theme::VOTE_NO_TEXT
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
            let campaign = world.5.clone();
            let day = clock.day;
            let capital = nation.political_capital;
            // Campaign KPI row (web CampaignPanel: resources).
            ui.columns(3, |columns| {
                let kpis = [
                    (
                        "SLANCIO",
                        format!("{:+.1}", campaign.momentum),
                        if campaign.momentum >= 0.0 {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_DANGER
                        },
                    ),
                    (
                        "FONDI",
                        format!("${:.1}M", campaign.funds_m),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "CREDIBILITÀ",
                        format!("{:.0}", campaign.credibility),
                        crate::theme::TEXT_PRIMARY,
                    ),
                ];
                for (index, (label, value, color)) in kpis.into_iter().enumerate() {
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
                            ui.label(egui::RichText::new(value).size(16.0).strong().color(color));
                        });
                }
            });
            ui.add_space(6.0);
            let mut pending_campaign: Option<crate::campaign::CampaignAction> = None;
            let mut pending_snap = false;
            for action in crate::campaign::CampaignAction::ALL {
                let meta = campaign_action_ui(action);
                let ready_day = campaign.cooldowns.get(action.id()).copied().unwrap_or(0);
                let cd_left = ready_day.saturating_sub(day);
                let lack_cp = capital < meta.political_cost;
                let lack_funds = campaign.funds_m < meta.funds_cost_m;
                let enabled = cd_left == 0 && !lack_cp && !lack_funds;
                let is_fundraiser = matches!(
                    action,
                    crate::campaign::CampaignAction::FundraiserConvention
                );
                let button_label = if cd_left > 0 {
                    format!("{cd_left}g")
                } else if is_fundraiser {
                    "Avvia".to_string()
                } else {
                    "Lancia".to_string()
                };
                let variant = if is_fundraiser {
                    ButtonVariant::Emerald
                } else {
                    ButtonVariant::Primary
                };
                let disabled_hint = if cd_left > 0 {
                    format!("Disponibile tra {cd_left} giorni")
                } else if lack_cp {
                    format!("Servono {:.0} CP", meta.political_cost)
                } else if lack_funds {
                    format!("Servono ${:.1}M di fondi", meta.funds_cost_m)
                } else {
                    String::new()
                };
                let cost_line = if meta.political_cost > 0.0 || meta.funds_cost_m > 0.0 {
                    let funds = if meta.funds_cost_m > 0.0 {
                        format!(" · ${:.1}M", meta.funds_cost_m)
                    } else {
                        String::new()
                    };
                    format!(
                        "Costo: {:.0} CP{funds} · Recupero cooldown {}g",
                        meta.political_cost, meta.cooldown_days
                    )
                } else {
                    format!("Ricompensa crediti · cooldown {}g", meta.cooldown_days)
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG_DEEP)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(meta.title)
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let button = theme::button_enabled(
                                        ui,
                                        &button_label,
                                        variant,
                                        ButtonSize::Small,
                                        enabled,
                                    );
                                    let button = if enabled {
                                        button.on_hover_text(cost_line.clone())
                                    } else {
                                        button.on_hover_text(disabled_hint.clone())
                                    };
                                    if button.clicked() && enabled {
                                        pending_campaign = Some(action);
                                    }
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(meta.description)
                                    .size(10.5)
                                    .color(crate::theme::TEXT_MUTED_COOL),
                            )
                            .wrap(),
                        );
                        ui.label(
                            egui::RichText::new(meta.summary)
                                .size(10.0)
                                .strong()
                                .color(crate::theme::ACCENT_BRASS),
                        );
                        ui.label(
                            egui::RichText::new(cost_line)
                                .size(10.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                    });
                ui.add_space(4.0);
            }
            ui.add_space(2.0);
            if government {
                let days_to_election = nation.next_election_day.saturating_sub(day);
                let can_snap = days_to_election > 95 && capital >= 15.0;
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(200, 174, 116, 20))
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            crate::icons::icon(ui, Icon::Vote, 14.0, crate::theme::ACCENT_BRASS);
                            ui.label(
                                egui::RichText::new("Sciogli le Camere (Elezioni Anticipate)")
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let button = theme::button_enabled(
                                        ui,
                                        "Convoca",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        can_snap,
                                    );
                                    let button = if can_snap {
                                        button.on_hover_text("Convoca elezioni anticipate tra 90 giorni (15 CP)")
                                    } else if days_to_election <= 95 {
                                        button.on_hover_text("Elezioni già imminenti (≤ 95 giorni)")
                                    } else {
                                        button.on_hover_text("Servono 15 CP")
                                    };
                                    if button.clicked() && can_snap {
                                        pending_snap = true;
                                    }
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    "Sfrutta i sondaggi favorevoli e convoca il voto tra 90 giorni per consolidare la maggioranza (Costo: 15 CP).",
                                )
                                .size(10.5)
                                .color(crate::theme::TEXT_MUTED_COOL),
                            )
                            .wrap(),
                        );
                    });
            } else {
                egui::Frame::new()
                    .fill(crate::theme::DANGER_ROW_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            crate::icons::icon(ui, Icon::Vote, 14.0, crate::theme::ACCENT_BRASS);
                            ui.label(
                                egui::RichText::new(
                                    "Azione Parlamentare: Ostruzionismo, Contro-Manovra & Sfiducia",
                                )
                                .size(12.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button(
                                        ui,
                                        "Apri Aula →",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        politics_ui.tab = PoliticsSubTab::Situation;
                                    }
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "Tutte le mosse d'Aula sono riunite nella scheda Aula. Stato sfiducia: Consenso Gov {:.0}% (<42%), Stabilità {:.0}% (<45%).",
                                    nation.approval_pct, nation.stability_pct
                                ))
                                .size(10.5)
                                .color(crate::theme::TEXT_MUTED_COOL),
                            )
                            .wrap(),
                        );
                    });
            }
            if let Some(action) = pending_campaign {
                notice.message = run_campaign_action(&mut world.5, clock, economies, action);
            }
            if pending_snap {
                notice.message = run_snap_election(&mut world.5, clock, economies);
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
            theme::meter(
                ui,
                (diplomacy.eu_federation_progress / 100.0).clamp(0.0, 1.0) as f32,
                crate::theme::ACCENT_BRASS,
                0.0,
                6.0,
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

/// Number of rows shown in the World list given the current cap.
fn world_visible_count(total: usize, limit: usize) -> usize {
    total.min(limit.max(1))
}

/// Next World list cap after pressing `Mostra altre`.
fn world_next_limit(limit: usize, total: usize) -> usize {
    limit.saturating_add(WORLD_PAGE).min(total.max(limit))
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
            .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(format!(
                        "{} proposte diplomatiche estere in attesa di risposta",
                        incoming.len()
                    ))
                    .size(11.5)
                    .strong()
                    .color(crate::theme::TEXT_SOFT_BRASS),
                );
                let mut accepted: Option<(String, bool)> = None;
                for proposal in &incoming {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&proposal.title)
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                    ui.horizontal(|ui| {
                        if theme::button(ui, "Accetta", ButtonVariant::Primary, ButtonSize::Small)
                            .clicked()
                        {
                            accepted = Some((proposal.id.clone(), true));
                        }
                        if theme::button(ui, "Rifiuta", ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            accepted = Some((proposal.id.clone(), false));
                        }
                    });
                    ui.add_space(2.0);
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
            .color(crate::theme::ACCENT_CRIMSON_TEXT),
        );
    }
    // 3 KPI cards (web DiplomacyPanel:745-786).
    ui.columns(3, |columns| {
        for (index, (label, value, color)) in [
            (
                "ACCORDI COMM.",
                player.partner_isos().len().to_string(),
                crate::theme::ACCENT_STEEL,
            ),
            (
                "PARTNER ENERGIA",
                player.energy_partner_isos().len().to_string(),
                crate::theme::ACCENT_AMBER,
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
    let search_response = theme::text_input(
        ui,
        "world-search",
        &mut world_ui.search,
        "Cerca una nazione (es. Germania, USA, Cina, Ucraina)...",
        0.0,
        32.0,
        Some(Icon::Search),
    );
    if search_response.changed() {
        world_ui.world_limit = WORLD_PAGE;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        for filter in WorldFilter::ALL {
            if theme::segmented_button(ui, filter.label(), world_ui.filter == filter, true)
                .clicked()
            {
                world_ui.filter = filter;
                world_ui.world_limit = WORLD_PAGE;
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
    let total_rows = rows.len();
    let visible_rows = world_visible_count(total_rows, world_ui.world_limit);
    let mut show_more = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Mostrate {visible_rows} di {total_rows}"))
                .size(10.5)
                .color(crate::theme::TEXT_MUTED),
        );
        if visible_rows < total_rows {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::button(
                    ui,
                    "Mostra altre",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                )
                .clicked()
                {
                    show_more = true;
                }
            });
        }
    });
    rows.truncate(visible_rows);
    let can_gov_act = world.5.player_government;
    let mut pending_action: Option<(String, crate::foreign::ForeignAction)> = None;
    let mut pending_select: Option<(String, bool)> = None;
    for (nation, rel, treaties, at_war, has_trade, has_energy, sanctioned) in rows {
        let iso = nation.iso_num.clone();
        let rel_color = if at_war {
            crate::theme::ACCENT_CRIMSON
        } else if rel >= 40 {
            crate::theme::ACCENT_EMERALD
        } else if rel >= 0 {
            crate::theme::TEXT_SECONDARY
        } else {
            crate::theme::TEXT_DANGER
        };
        let rel_text = if at_war {
            "IN GUERRA".to_string()
        } else {
            format!("{}{rel}", if rel >= 0 { "+" } else { "" })
        };
        let meta_text = format!(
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
        );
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
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let rel_width = ui
                        .painter()
                        .layout_no_wrap(
                            rel_text.clone(),
                            egui::FontId::proportional(13.0),
                            rel_color,
                        )
                        .size()
                        .x;
                    let name_width = (ui.available_width() - rel_width - 16.0).max(60.0);
                    let name_response = ui.add_sized(
                        [name_width, 18.0],
                        egui::Label::new(
                            egui::RichText::new(&nation.name)
                                .size(13.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                        )
                        .truncate()
                        .sense(egui::Sense::click()),
                    );
                    let name_response = name_response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(&nation.name);
                    if name_response.clicked() {
                        pending_select = Some((iso.clone(), false));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(rel_text.clone())
                                .size(13.0)
                                .strong()
                                .color(rel_color),
                        );
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(&meta_text)
                            .size(10.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    if treaties > 0 {
                        ui.label(
                            egui::RichText::new(format!("{treaties}T"))
                                .size(10.0)
                                .strong()
                                .color(crate::theme::TEXT_SOFT_BRASS),
                        );
                    }
                    if has_trade {
                        ui.label(
                            egui::RichText::new("Comm.")
                                .size(10.0)
                                .color(crate::theme::ACCENT_STEEL),
                        );
                    }
                    if has_energy {
                        ui.label(
                            egui::RichText::new("Energia")
                                .size(10.0)
                                .color(crate::theme::ACCENT_AMBER),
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
                        if theme::button(ui, "Dialogo", ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::Improve));
                        }
                        if theme::button(
                            ui,
                            "Trattati & Vertici",
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            pending_select = Some((iso.clone(), true));
                        }
                    });
                }
            });
    }
    if show_more {
        world_ui.world_limit = world_next_limit(world_ui.world_limit, total_rows);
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
    Posture(DefensePosture),
    Modernization(DefensePriority),
    Aid(String, AidKind),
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
        theme::meter(
            ui,
            ((value / 100.0).clamp(0.0, 1.0)).max(0.02) as f32,
            fill,
            0.0,
            5.0,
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
    sfx: &mut SfxRequests,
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
            egui::RichText::new("Difesa in pace")
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        if !government {
            ui.label(
                egui::RichText::new(
                    "Sei all'opposizione: solo il Governo imposta postura, modernizzazione e aiuti.",
                )
                .size(11.0)
                .color(crate::theme::ACCENT_AMBER),
            );
        }
        if let Some(economy) = &player_economy {
            let profile = war::defense_profile(economy);
            ui.label(
                egui::RichText::new(format!(
                    "Deterrenza {:.0} · Prontezza {:.0} · Forze {:.0}/{:.0}/{:.0}",
                    profile.deterrence,
                    profile.readiness,
                    economy.forces.land,
                    economy.forces.air,
                    economy.forces.sea
                ))
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.label(
                egui::RichText::new("Postura")
                    .size(11.0)
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.horizontal_wrapped(|ui| {
                for item in DefensePosture::ALL {
                    if war_choice_button(
                        ui,
                        item.label(),
                        item == economy.defense_posture,
                        government,
                    ) {
                        action = Some(WarUiAction::Posture(item));
                    }
                }
            });
            ui.label(
                egui::RichText::new(economy.defense_posture.hint())
                    .size(10.0)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new("Priorità modernizzazione")
                    .size(11.0)
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.horizontal_wrapped(|ui| {
                for item in DefensePriority::ALL {
                    if war_choice_button(
                        ui,
                        item.label(),
                        item == economy.defense_priority,
                        government,
                    ) {
                        action = Some(WarUiAction::Modernization(item));
                    }
                }
            });
            ui.label(
                egui::RichText::new(
                    "Aiuti a una nazione in conflitto: militari ($2.5B, forze al destinatario) o finanziari ($4.0B, cassa al destinatario); +relazioni.",
                )
                .size(10.5)
                .color(crate::theme::TEXT_MUTED),
            );
            let targets = war::aid_targets(&wars_snapshot, &nations, player);
            if targets.is_empty() {
                ui.label(
                    egui::RichText::new("Nessuna nazione in conflitto disponibile per gli aiuti.")
                        .size(11.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            for target in targets {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{} · {}", target.name, target.role))
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    for kind in AidKind::ALL {
                        let affordable = economy.treasury_b >= kind.cost_b();
                        let label = format!("{} ({:.1}B $)", kind.label(), kind.cost_b());
                        if war_choice_button(ui, &label, false, government && affordable) {
                            action = Some(WarUiAction::Aid(target.iso_num.clone(), kind));
                        }
                    }
                });
            }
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
                theme::meter(
                    ui,
                    ratio as f32,
                    if progress >= 0.0 {
                        crate::theme::ACCENT_EMERALD
                    } else {
                        crate::theme::ACCENT_CRIMSON
                    },
                    0.0,
                    7.0,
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
                    sfx.play(SfxKind::TreatySigned);
                    news.push(item.day, item.text());
                    Ok(item.body)
                }
                Err(message) => Err(message),
            },
            WarUiAction::Posture(posture) => {
                war::set_defense_posture(&mut nations, player, government, posture)
            }
            WarUiAction::Modernization(priority) => {
                war::set_defense_priority(&mut nations, player, government, priority)
            }
            WarUiAction::Aid(target, kind) => match war::send_aid(
                &mut nations,
                &world.2,
                &mut world.3,
                player,
                &target,
                kind,
                government,
                clock.day,
            ) {
                Ok(report) => {
                    news.push_draft(&report.news);
                    Ok(report.message)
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
fn intel_kpi_card(ui: &mut egui::Ui, label: &str, value: &str, detail: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(egui::RichText::new(value).size(15.0).strong().color(color));
            if !detail.is_empty() {
                ui.label(
                    egui::RichText::new(detail)
                        .size(9.5)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
        });
}

fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    _selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    opposition_notice(ui, world.5.player_government);
    if !world.5.player_government {
        return;
    }
    let Some(agency) = world.3.agency(player_iso()).cloned() else {
        ui.label("Nessuna agenzia di intelligence disponibile per questa nazione.");
        return;
    };
    ui.add_space(4.0);
    ui.columns(4, |columns| {
        intel_kpi_card(
            &mut columns[0],
            "IP DISPONIBILI",
            &format!("{:.0}/100", agency.intel_points().floor()),
            "",
            crate::theme::ACCENT_BRASS,
        );
        intel_kpi_card(
            &mut columns[1],
            "AGENTI",
            &format!("{}/6", agency.agent_count()),
            "",
            crate::theme::TEXT_PRIMARY,
        );
        intel_kpi_card(
            &mut columns[2],
            "BUDGET",
            agency.budget_level.label(),
            &format!(
                "{:.1} mld/mese · +{:.0} IP/m",
                agency.budget_level.monthly_cost(),
                agency.budget_level.monthly_points()
            ),
            crate::theme::ACCENT_STEEL,
        );
        intel_kpi_card(
            &mut columns[3],
            "POSTURA",
            agency.posture.label(),
            "Controspionaggio",
            crate::theme::TEXT_PRIMARY,
        );
    });
    ui.add_space(6.0);
    let mut pending_budget: Option<crate::intel::BudgetLevel> = None;
    let mut pending_posture: Option<crate::intel::Posture> = None;
    let mut pending_sweep = false;
    let mut pending_recruit = false;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("Budget operativo")
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                for level in crate::intel::BudgetLevel::ALL {
                    let active = agency.budget_level == level;
                    let response = theme::segmented_button(ui, level.label(), active, true)
                        .on_hover_text(format!(
                            "{}: {:.1} mld/mese · +{:.0} IP/mese",
                            level.label(),
                            level.monthly_cost(),
                            level.monthly_points()
                        ));
                    if response.clicked() {
                        pending_budget = Some(level);
                    }
                }
            });
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("Postura di controspionaggio")
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                for posture in crate::intel::Posture::ALL {
                    let active = agency.posture == posture;
                    if theme::segmented_button(ui, posture.label(), active, true).clicked() {
                        pending_posture = Some(posture);
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let can_sweep = agency.intel_points() >= 12.0;
                let sweep = theme::button_enabled(
                    ui,
                    "Rastrella",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    can_sweep,
                )
                .on_hover_text(if can_sweep {
                    "Rastrellamento controspionaggio: 12 IP · disponibile ogni 30 giorni"
                } else {
                    "Servono 12 IP per il rastrellamento"
                });
                if sweep.clicked() && can_sweep {
                    pending_sweep = true;
                }
                let can_recruit = agency.intel_points() >= 15.0 && agency.agent_count() < 6;
                let recruit = theme::button_enabled(
                    ui,
                    "Recluta",
                    ButtonVariant::Emerald,
                    ButtonSize::Small,
                    can_recruit,
                )
                .on_hover_text(if can_recruit {
                    "Recluta un nuovo agente: 15 IP · $0.4B · massimo 6 agenti"
                } else if agency.agent_count() >= 6 {
                    "Organico completo: massimo 6 agenti"
                } else {
                    "Servono 15 IP per reclutare un agente"
                });
                if recruit.clicked() && can_recruit {
                    pending_recruit = true;
                }
            });
        });
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Users, 14.0, crate::theme::ACCENT_BRASS);
                ui.label(
                    egui::RichText::new(format!(
                        "Organico Agenti Operativi ({}/6)",
                        agency.agent_count()
                    ))
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
                );
            });
            let cards = agency.agent_cards();
            if cards.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nessun agente operativo. Recluta un agente (15 IP · $0.4B).",
                    )
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            }
            for card in &cards {
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(&card.label)
                                    .size(11.5)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(card.status)
                                    .size(10.0)
                                    .strong()
                                    .color(intel_status_color(card.status)),
                            );
                            if let Some(assigned) = &card.assigned {
                                ui.label(
                                    egui::RichText::new(format!("→ {assigned}"))
                                        .size(10.0)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            }
                        });
                    });
            }
        });
    if let Some(level) = pending_budget {
        notice.message = run_intel_budget(&mut world.3, &world.5, economies, level);
    }
    if let Some(posture) = pending_posture {
        notice.message = run_intel_posture(&mut world.3, &world.5, economies, posture);
    }
    if pending_sweep {
        notice.message = run_intel_sweep(&mut world.3, &world.5, clock, economies);
    }
    if pending_recruit {
        notice.message = run_intel_recruit(&mut world.3, &world.5, clock, economies);
    }
}

/// Italian labels for the News tab category filter chips (web NewsPanel).
fn news_category_label(category: &str) -> &'static str {
    match category {
        "war" => "Guerra",
        "energy" => "Energia",
        "economy" => "Economia",
        "politics" => "Politica",
        "diplomacy" => "Diplomazia",
        "intelligence" => "Intel",
        "crisis" => "Crisi",
        _ => "Generale",
    }
}

const NEWS_CATEGORY_ORDER: [&str; 7] = [
    "war",
    "energy",
    "economy",
    "politics",
    "diplomacy",
    "intelligence",
    "general",
];

/// Categories present in the news log, in the web NewsPanel chip order.
fn news_filter_categories(news: &NewsLog) -> Vec<String> {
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

fn news_severity_colors(severity: &str) -> (egui::Color32, egui::Color32) {
    match severity {
        "critical" => (
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122),
            parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER),
        ),
        "warning" => (
            egui::Color32::from_rgba_unmultiplied(201, 157, 80, 107),
            parse_hex_color("#dec084", crate::theme::TEXT_WARN),
        ),
        _ => (
            egui::Color32::from_rgba_unmultiplied(154, 165, 177, 46),
            parse_hex_color("#8baec7", crate::theme::ACCENT_STEEL),
        ),
    }
}

fn draw_news_card(ui: &mut egui::Ui, item: &NewsItem, index: usize, clickable: bool) -> bool {
    let (border, accent) = news_severity_colors(&item.severity);
    let card = egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin {
            left: 14,
            right: 11,
            top: 9,
            bottom: 9,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(news_category_label(&item.category).to_uppercase())
                        .size(10.0)
                        .strong()
                        .color(accent),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format_sim_date(item.day))
                            .size(10.5)
                            .color(crate::theme::TEXT_MUTED),
                    );
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&item.title)
                        .size(12.5)
                        .strong()
                        .color(parse_hex_color("#ece7da", crate::theme::TEXT_PRIMARY)),
                )
                .wrap(),
            );
            if !item.body.is_empty() {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&item.body)
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            }
        });
    let rect = card.response.rect;
    let painter = ui.painter();
    painter.rect_filled(
        egui::Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + 3.0, rect.bottom()),
        ),
        egui::CornerRadius {
            nw: 10,
            sw: 10,
            ne: 0,
            se: 0,
        },
        accent,
    );
    let response = ui.interact(
        rect,
        ui.id()
            .with(("news-card", index, item.day, item.title.as_str())),
        egui::Sense::click(),
    );
    if clickable {
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.hovered() {
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(10),
                egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                egui::StrokeKind::Inside,
            );
        }
        response.clicked()
    } else {
        false
    }
}

fn draw_tab_news(
    ui: &mut egui::Ui,
    news: &NewsLog,
    world_ui: &mut WorldUiState,
    focus: &mut NationFocus,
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
    ui.spacing_mut().item_spacing.y = 7.0;
    for (index, item) in filtered.iter().enumerate() {
        let clickable =
            !item.nation_iso.is_empty() && world_isos().any(|iso| iso == item.nation_iso.as_str());
        if draw_news_card(ui, item, index, clickable) && clickable {
            sfx.play(SfxKind::NationSelect);
            let iso = item.nation_iso.clone();
            focus.selected = Some(iso.clone());
            focus.hovered = None;
            focus.hovered_province = None;
            if iso != player_iso() {
                overlay.drawer_open = false;
            }
        }
    }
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

/// Footer drawer buttons are disabled while the phase is not Running, an
/// overlay modal is open or a pending event/outcome blocks the clock.
fn drawer_footer_blocked(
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
fn draw_drawer_footer(
    ui: &mut egui::Ui,
    phase: PlayPhase,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let blocked = drawer_footer_blocked(
        phase,
        overlay,
        world.6.pending.is_some(),
        world.7.outcome.is_some(),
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
            advance_one_day(clock, world, economies, news);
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
                advance_one_day(clock, world, economies, news);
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

fn rail_button(
    ui: &mut egui::Ui,
    tab: UiTab,
    active: bool,
    warning: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(58.0, 52.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let (fill, stroke, color) = if active {
            (
                theme::RAIL_ACTIVE_BG,
                egui::Stroke::new(1.0, theme::RAIL_ACTIVE_BORDER),
                theme::SELECTED_TEXT,
            )
        } else if hovered {
            (
                theme::RAIL_HOVER_BG,
                egui::Stroke::NONE,
                theme::TEXT_PRIMARY,
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                egui::Stroke::NONE,
                theme::TEXT_SECONDARY,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_SM),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.center().y - 8.0),
            egui::vec2(18.0, 18.0),
        );
        crate::icons::paint(painter, rail_icon(tab), icon_rect, color);
        painter.text(
            egui::pos2(rect.center().x, rect.center().y + 14.0),
            egui::Align2::CENTER_CENTER,
            tab.title(),
            egui::FontId::proportional(9.5),
            color,
        );
        if warning {
            // `.nav-rail-badge`: 15px crimson dot at 4px from top/right.
            painter.circle(
                egui::pos2(rect.right() - 11.5, rect.top() + 11.5),
                7.5,
                theme::ACCENT_CRIMSON,
                egui::Stroke::new(1.0, theme::BG_CHROME),
            );
        }
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip.to_string())
}

fn draw_tab_rail(
    ui: &mut egui::Ui,
    tab: &mut UiTab,
    alerts: RailAlerts,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for candidate in UiTab::ALL {
            let active = *tab == candidate && overlay.drawer_open;
            let warning = alerts.alert_for(candidate);
            let tooltip = alerts.tooltip_for(candidate);
            if rail_button(ui, candidate, active, warning, &tooltip).clicked() {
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

fn legend_color(rgb: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Gradient bar painted by sampling the pure stop interpolation from
/// `game::legend_gradient_color` in thin strips, with a subtle border.
fn paint_legend_gradient(painter: &egui::Painter, rect: egui::Rect, stops: &[MapLegendStop]) {
    const STRIPS: usize = 32;
    let strip_w = rect.width() / STRIPS as f32;
    for index in 0..STRIPS {
        let t = (index as f32 + 0.5) / STRIPS as f32;
        let color = legend_color(crate::game::legend_gradient_color(stops, t));
        let x0 = (rect.left() + index as f32 * strip_w - 0.5).max(rect.left());
        let x1 = (rect.left() + (index + 1) as f32 * strip_w + 0.5).min(rect.right());
        let strip =
            egui::Rect::from_min_max(egui::pos2(x0, rect.top()), egui::pos2(x1, rect.bottom()));
        painter.rect_filled(strip, egui::CornerRadius::same(0), color);
    }
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(2),
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
}

/// `.map-legend`: compact chrome chip with bold mode label + visual legend
/// (discrete swatches for Politica/Blocco, real-stop gradient bar for the
/// thematic views) and the full contextual text in the tooltip. Shared by the
/// contextual view legend and the map-only wrapper for tests.
fn draw_legend_chip(ui: &mut egui::Ui, mode: MapMode, detail: &str) {
    const LABEL_FONT: f32 = 10.5;
    const LEGEND_FONT: f32 = 9.5;
    const GAP: f32 = 6.0;
    const GROUP_GAP: f32 = 7.0;
    const SWATCH: f32 = 10.0;
    const SWATCH_GAP: f32 = 3.0;
    const BAR_HEIGHT: f32 = 7.0;
    const BAR_LABEL_GAP: f32 = 3.0;
    const LABEL_GAP: f32 = 4.0;

    let label = format!("{}:", mode.label());
    let model = mode.legend_model();
    let full = format!("{label} {detail}");
    let label_galley = ui.painter().layout_no_wrap(
        label.clone(),
        egui::FontId::proportional(LABEL_FONT),
        theme::MAP_LEGEND_LABEL,
    );
    let legend_font = egui::FontId::proportional(LEGEND_FONT);
    let label_galleys: Vec<Option<std::sync::Arc<egui::Galley>>> = model
        .stops
        .iter()
        .map(|stop| {
            if stop.label.is_empty() {
                None
            } else {
                Some(ui.painter().layout_no_wrap(
                    stop.label.to_string(),
                    legend_font.clone(),
                    theme::TEXT_SECONDARY,
                ))
            }
        })
        .collect();
    let legend_size = match model.kind {
        MapLegendKind::Discrete => {
            let mut width = 0.0;
            for (index, (stop, galley)) in model.stops.iter().zip(&label_galleys).enumerate() {
                if index > 0 {
                    width += GROUP_GAP;
                }
                width += SWATCH;
                if !stop.label.is_empty() {
                    if let Some(galley) = galley {
                        width += SWATCH_GAP + galley.size().x;
                    }
                }
            }
            egui::vec2(width.max(SWATCH), SWATCH)
        }
        MapLegendKind::Gradient => {
            let labeled: Vec<&std::sync::Arc<egui::Galley>> =
                label_galleys.iter().flatten().collect();
            let labels_w: f32 = labeled.iter().map(|galley| galley.size().x).sum::<f32>()
                + LABEL_GAP * labeled.len().saturating_sub(1) as f32;
            let labels_h = labeled
                .iter()
                .map(|galley| galley.size().y)
                .fold(0.0_f32, f32::max);
            egui::vec2(labels_w.max(84.0), BAR_HEIGHT + BAR_LABEL_GAP + labels_h)
        }
    };
    let content_size = egui::vec2(
        label_galley.size().x + GAP + legend_size.x,
        label_galley.size().y.max(legend_size.y),
    );
    egui::Frame::new()
        .fill(theme::BG_CHROME)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
        .shadow(theme::shadow_light())
        .inner_margin(egui::Margin::symmetric(11, 5))
        .show(ui, |ui| {
            let (rect, response) = ui.allocate_exact_size(content_size, egui::Sense::hover());
            let painter = ui.painter();
            let cy = rect.center().y;
            painter.galley(
                egui::pos2(rect.left(), cy - label_galley.size().y * 0.5),
                label_galley.clone(),
                theme::MAP_LEGEND_LABEL,
            );
            let legend_left = rect.left() + label_galley.size().x + GAP;
            match model.kind {
                MapLegendKind::Discrete => {
                    let mut x = legend_left;
                    for (index, (stop, galley)) in
                        model.stops.iter().zip(&label_galleys).enumerate()
                    {
                        if index > 0 {
                            x += GROUP_GAP;
                        }
                        let swatch_rect = egui::Rect::from_min_size(
                            egui::pos2(x, cy - SWATCH * 0.5),
                            egui::vec2(SWATCH, SWATCH),
                        );
                        painter.rect_filled(
                            swatch_rect,
                            egui::CornerRadius::same(2),
                            legend_color(stop.color),
                        );
                        painter.rect_stroke(
                            swatch_rect,
                            egui::CornerRadius::same(2),
                            egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
                            egui::StrokeKind::Inside,
                        );
                        x += SWATCH;
                        if let Some(galley) = galley {
                            x += SWATCH_GAP;
                            painter.galley(
                                egui::pos2(x, cy - galley.size().y * 0.5),
                                galley.clone(),
                                theme::TEXT_SECONDARY,
                            );
                            x += galley.size().x;
                        }
                    }
                }
                MapLegendKind::Gradient => {
                    let legend_top = cy - legend_size.y * 0.5;
                    let bar_rect = egui::Rect::from_min_size(
                        egui::pos2(legend_left, legend_top),
                        egui::vec2(legend_size.x, BAR_HEIGHT),
                    );
                    paint_legend_gradient(painter, bar_rect, &model.stops);
                    let labels = label_galleys.iter().flatten();
                    let count = label_galleys.iter().flatten().count();
                    let labels_top = bar_rect.bottom() + BAR_LABEL_GAP;
                    for (slot, galley) in labels.enumerate() {
                        let anchor = if count <= 1 {
                            0.0
                        } else {
                            slot as f32 / (count - 1) as f32
                        };
                        let x = bar_rect.left() + (bar_rect.width() - galley.size().x) * anchor;
                        painter.galley(
                            egui::pos2(x, labels_top),
                            galley.clone(),
                            theme::TEXT_SECONDARY,
                        );
                    }
                }
            }
            response.on_hover_text(full);
        });
}

/// Contextual bottom legend: globe vs flat map, active color mode and globe
/// marker layer state.
fn draw_view_legend(
    ui: &mut egui::Ui,
    view: MapView,
    mode: MapMode,
    hovered_name: Option<&str>,
    markers_visible: bool,
) {
    let detail = view_legend_detail(view, mode, markers_visible, hovered_name);
    draw_legend_chip(ui, mode, &detail);
}

/// Map-mode legend chip kept for the existing shell widget test.
#[cfg(test)]
fn draw_map_legend(ui: &mut egui::Ui, mode: MapMode, hovered_name: Option<&str>) {
    let detail = match hovered_name {
        Some(name) => format!("{} · {}", mode.legend(), name),
        None => mode.legend().to_string(),
    };
    draw_legend_chip(ui, mode, &detail);
}

/// `.map-mode-btn`: segmented Mappa / Globo 3D button with 13px icon.
fn map_view_button(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), theme::TEXT_SECONDARY);
    let size = egui::vec2(20.0 + 13.0 + 5.0 + probe.size().x, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let (fill, stroke, color) = if active {
            (
                theme::SELECTED_BG,
                egui::Stroke::new(1.0, theme::SELECTED_BORDER),
                theme::SELECTED_TEXT,
            )
        } else if hovered {
            (
                theme::TICKER_HOVER_BG,
                egui::Stroke::NONE,
                theme::TEXT_PRIMARY,
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                egui::Stroke::NONE,
                theme::TEXT_SECONDARY,
            )
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_XS),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let content_w = 13.0 + 5.0 + probe.size().x;
        let start_x = rect.center().x - content_w * 0.5;
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(start_x + 6.5, rect.center().y),
            egui::vec2(13.0, 13.0),
        );
        crate::icons::paint(painter, glyph, icon_rect, color);
        painter.text(
            egui::pos2(start_x + 13.0 + 5.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// `.map-mode-select`: themed `ComboBox` for the 6 `MapMode` entries.
/// Returns true when the selection changed.
fn map_mode_combo(ui: &mut egui::Ui, map_mode: &mut MapMode) -> bool {
    let mut changed = false;
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.weak_bg_fill = theme::BG_INPUT_DARK;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_SUBTLE);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, theme::TEXT_PRIMARY);
        visuals.widgets.hovered.weak_bg_fill = theme::BG_CARD_HOVER;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_MEDIUM);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        visuals.widgets.open.weak_bg_fill = theme::BG_CARD_HOVER;
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, theme::BORDER_STRONG);
        visuals.widgets.open.corner_radius = egui::CornerRadius::same(theme::RADIUS_XS);
        ui.spacing_mut().button_padding = egui::vec2(8.0, 5.0);
        ui.spacing_mut().icon_width = 10.0;
        let mut picked: Option<MapMode> = None;
        egui::ComboBox::from_id_salt("map_mode_select")
            .selected_text(
                egui::RichText::new(map_mode.label())
                    .size(12.0)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            )
            .width(150.0)
            .show_ui(ui, |ui| {
                for candidate in MapMode::ALL {
                    let selected = *map_mode == candidate;
                    let text =
                        egui::RichText::new(candidate.label())
                            .size(12.0)
                            .color(if selected {
                                theme::SELECTED_TEXT
                            } else {
                                theme::TEXT_PRIMARY
                            });
                    if ui.selectable_label(selected, text).clicked() {
                        picked = Some(candidate);
                    }
                }
            });
        if let Some(next) = picked {
            if next != *map_mode {
                *map_mode = next;
                changed = true;
            }
        }
    });
    changed
}

fn career_rank_title(rank: crate::campaign::CareerRank) -> &'static str {
    use crate::campaign::CareerRank;
    match rank {
        CareerRank::Activist => "Attivista",
        CareerRank::Deputy => "Deputato",
        CareerRank::PartyLeader => "Capo Partito",
        CareerRank::OppositionChief => "Capo Opposizione",
        CareerRank::HeadOfGovernment => "Capo del Governo",
        CareerRank::Statesman => "Statista",
    }
}

/// Clickable HUD nation chip: name + role (Governo / Carriera / Opposizione).
fn draw_hud_nation_chip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    campaign: &CampaignState,
) -> egui::Response {
    let (role, role_color) = if campaign.player_government {
        (
            "Governo".to_string(),
            parse_hex_color("#74a882", crate::theme::ACCENT_EMERALD),
        )
    } else if campaign.active {
        (
            format!("Carriera · {}", career_rank_title(campaign.rank)).to_uppercase(),
            parse_hex_color("#c9a359", crate::theme::ACCENT_AMBER),
        )
    } else {
        (
            "Opposizione".to_string(),
            parse_hex_color("#c9a359", crate::theme::ACCENT_AMBER),
        )
    };
    let title_color = crate::theme::TEXT_PRIMARY;
    let name = truncate_galley(ui, &economy.name, 13.5, title_color, 150.0);
    let role_galley = truncate_galley(ui, &role, 9.5, role_color, 150.0);
    let pad_x = 10.0;
    let pad_y = 4.0;
    let content_w = name.size().x.max(role_galley.size().x);
    let width = content_w + pad_x * 2.0;
    let height = name.size().y + 1.0 + role_galley.size().y + pad_y * 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered() || response.has_focus();
    let (fill, border) = if hovered {
        (crate::theme::BG_CARD_HOVER, crate::theme::BORDER_STRONG)
    } else {
        (crate::theme::BG_CARD, crate::theme::BORDER_SUBTLE)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(rect.left() + pad_x, rect.top() + pad_y),
        name.clone(),
        title_color,
    );
    painter.galley(
        egui::pos2(
            rect.left() + pad_x,
            rect.top() + pad_y + 1.0 + name.size().y,
        ),
        role_galley,
        role_color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Centra la mappa sulla tua nazione")
}

/// HUD KPI chip content (main value + optional coloured sub-value).
fn hud_kpi_content(
    kpi: HudKpi,
    economy: &NationEconomy,
) -> (String, Option<(String, egui::Color32)>) {
    match kpi {
        HudKpi::Gdp => {
            let growth = economy.gdp_growth_pct;
            let growth_text = format!("{}{:.1}%", if growth >= 0.0 { "+" } else { "" }, growth);
            let growth_color = if growth >= 0.0 {
                parse_hex_color("#74a882", crate::theme::ACCENT_EMERALD)
            } else {
                parse_hex_color("#c76868", crate::theme::ACCENT_CRIMSON)
            };
            (
                format_billions(economy.gdp_b),
                Some((growth_text, growth_color)),
            )
        }
        HudKpi::Treasury => (format_billions(economy.treasury_b), None),
        HudKpi::DebtSpread => {
            let spread_color = if economy.spread_bps > 200.0 {
                parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER)
            } else {
                parse_hex_color("#9bc0db", crate::theme::ACCENT_STEEL)
            };
            (
                format!("{:.0}%", economy.debt_to_gdp_pct),
                Some((format!("{:.0}", economy.spread_bps.round()), spread_color)),
            )
        }
        HudKpi::Energy => (
            format!("{:.0}%", (economy.energy_reserve_ratio * 100.0).round()),
            None,
        ),
        HudKpi::Approval => (format!("{:.0}%", economy.approval_pct.round()), None),
    }
}

fn hud_chip_palette(state: HudChipState) -> (egui::Color32, egui::Color32) {
    match state {
        HudChipState::Neutral => (crate::theme::HUD_CHIP_BG, crate::theme::BORDER_SUBTLE),
        HudChipState::Ok => (crate::theme::HUD_CHIP_BG, crate::theme::HUD_CHIP_OK_BORDER),
        HudChipState::Warn => (
            crate::theme::HUD_CHIP_WARN_BG,
            crate::theme::HUD_CHIP_WARN_BORDER,
        ),
        HudChipState::Danger => (
            crate::theme::HUD_CHIP_DANGER_BG,
            crate::theme::HUD_CHIP_DANGER_BORDER,
        ),
    }
}

/// Clickable HUD KPI chip (web `.hud-kpi-chip.clickable`), state ring + hover
/// highlight; the breakdown popover is drawn separately for the hovered chip.
fn draw_hud_kpi_chip(
    ui: &mut egui::Ui,
    kpi: HudKpi,
    economy: &NationEconomy,
    inspected: bool,
) -> egui::Response {
    let state = hud_chip_state(kpi, economy);
    let (main, extra) = hud_kpi_content(kpi, economy);
    let label_galley = ui.painter().layout_no_wrap(
        kpi.label().to_string(),
        egui::FontId::proportional(9.5),
        crate::theme::TEXT_MUTED,
    );
    let main_galley = ui.painter().layout_no_wrap(
        main,
        egui::FontId::proportional(13.5),
        crate::theme::TEXT_PRIMARY,
    );
    let extra_galley = extra.map(|(text, color)| {
        ui.painter()
            .layout_no_wrap(text, egui::FontId::proportional(10.5), color)
    });
    let value_w = main_galley.size().x
        + extra_galley
            .as_ref()
            .map_or(0.0, |galley| 4.0 + galley.size().x);
    let pad_x = 10.0;
    let pad_y = 4.0;
    let width = label_galley.size().x.max(value_w) + pad_x * 2.0;
    let width = width.max(82.0);
    let height = label_galley.size().y + 1.0 + main_galley.size().y + pad_y * 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let (mut fill, mut border) = hud_chip_palette(state);
    if response.hovered() || inspected {
        fill = crate::theme::BG_CARD_HOVER;
        border = crate::theme::BORDER_STRONG;
    }
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(rect.left() + pad_x, rect.top() + pad_y),
        label_galley.clone(),
        crate::theme::TEXT_MUTED,
    );
    let value_y = rect.top() + pad_y + label_galley.size().y + 1.0;
    painter.galley(
        egui::pos2(rect.left() + pad_x, value_y),
        main_galley.clone(),
        crate::theme::TEXT_PRIMARY,
    );
    if let Some(extra_galley) = extra_galley {
        let extra_y = value_y + (main_galley.size().y - extra_galley.size().y) * 0.5;
        painter.galley(
            egui::pos2(rect.left() + pad_x + main_galley.size().x + 4.0, extra_y),
            extra_galley,
            crate::theme::TEXT_SECONDARY,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// HUD date box `.hud-date-box`: `01 Gen 2026`, amber paused state + IN PAUSA pill.
fn draw_hud_date_box(ui: &mut egui::Ui, day: u32, speed: GameSpeed) -> egui::Response {
    let paused = speed == GameSpeed::Paused;
    let date_text = format_sim_date(day);
    let date_galley = ui.painter().layout_no_wrap(
        date_text,
        egui::FontId::proportional(12.5),
        crate::theme::TEXT_PRIMARY,
    );
    let pill_galley = ui.painter().layout_no_wrap(
        "IN PAUSA".to_string(),
        egui::FontId::proportional(9.0),
        crate::theme::HUD_PAUSE_PILL_TEXT,
    );
    let pill_size = egui::vec2(pill_galley.size().x + 10.0, pill_galley.size().y + 2.0);
    let gap = if paused { 7.0 } else { 0.0 };
    let content_w = date_galley.size().x + gap + if paused { pill_size.x } else { 0.0 };
    let width = (content_w + 20.0).max(96.0);
    let height = date_galley.size().y.max(pill_size.y) + 10.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(crate::theme::RADIUS_SM),
        if paused {
            crate::theme::HUD_PAUSED_BG
        } else {
            crate::theme::HUD_DATE_BOX_BG
        },
        egui::Stroke::new(
            1.0,
            if paused {
                crate::theme::HUD_PAUSED_BORDER
            } else {
                crate::theme::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );
    let start_x = rect.left() + (rect.width() - content_w) * 0.5;
    painter.galley(
        egui::pos2(start_x, rect.center().y - date_galley.size().y * 0.5),
        date_galley.clone(),
        crate::theme::TEXT_PRIMARY,
    );
    if paused {
        let pill_rect = egui::Rect::from_min_size(
            egui::pos2(
                start_x + date_galley.size().x + gap,
                rect.center().y - pill_size.y * 0.5,
            ),
            pill_size,
        );
        painter.rect_filled(
            pill_rect,
            egui::CornerRadius::same(crate::theme::RADIUS_XS),
            crate::theme::HUD_PAUSE_PILL_BG,
        );
        painter.galley(
            pill_rect.center() - pill_galley.size() * 0.5,
            pill_galley,
            crate::theme::HUD_PAUSE_PILL_TEXT,
        );
    }
    response.on_hover_text(if paused {
        "Simulazione in pausa — premi Play o Spazio per riprendere".to_string()
    } else {
        format!("Velocità {} attiva", speed.label())
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpeedButtonStyle {
    Idle,
    Active,
    PausedMain,
    SelectedPaused,
}

/// `.speed-btn` HUD speed/pause button with the web active / selected-paused /
/// paused styles driven by theme tokens.
fn speed_button(
    ui: &mut egui::Ui,
    label: Option<&str>,
    glyph: Option<Icon>,
    style: SpeedButtonStyle,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
    let hovered = response.hovered();
    let (fill, content_color, border) = match style {
        SpeedButtonStyle::PausedMain => (
            crate::theme::SPEED_PAUSED_BG,
            crate::theme::SPEED_PAUSED_TEXT,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::Active => (
            crate::theme::SPEED_ACTIVE_BG,
            crate::theme::SPEED_ACTIVE_TEXT,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::SelectedPaused => (
            crate::theme::SPEED_SELECTED_PAUSED_BG,
            crate::theme::SPEED_SELECTED_PAUSED_TEXT,
            crate::theme::SPEED_SELECTED_PAUSED_BORDER,
        ),
        SpeedButtonStyle::Idle if hovered => (
            crate::theme::SPEED_HOVER_BG,
            crate::theme::TEXT_PRIMARY,
            egui::Color32::TRANSPARENT,
        ),
        SpeedButtonStyle::Idle => (
            egui::Color32::TRANSPARENT,
            crate::theme::TEXT_SECONDARY,
            egui::Color32::TRANSPARENT,
        ),
    };
    let painter = ui.painter();
    if border != egui::Color32::TRANSPARENT {
        painter.rect(
            rect,
            egui::CornerRadius::same(4),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
    } else if fill != egui::Color32::TRANSPARENT {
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
/// 1x/2x/4x/8x labels, green active speed and amber paused preselection.
fn draw_speed_controls(
    ui: &mut egui::Ui,
    time_speed: &mut ClockSpeed,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let paused = time_speed.speed == GameSpeed::Paused;
    let border = if paused {
        crate::theme::SPEED_CONTROLS_PAUSED_BORDER
    } else {
        crate::theme::BORDER_SUBTLE
    };
    egui::Frame::new()
        .fill(crate::theme::SPEED_BG)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            // The HUD right slot is laid out right-to-left: children added
            // first end up on the right, so add 8x..1x then the pause button
            // to display pause, 1x, 2x, 4x, 8x left-to-right.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);
                for candidate in GameSpeed::ALL
                    .into_iter()
                    .filter(|candidate| *candidate != GameSpeed::Paused)
                    .rev()
                {
                    let label = candidate.label();
                    let preselected = paused && overlay.pause_last_running_speed == candidate;
                    let active = !paused && time_speed.speed == candidate;
                    let style = if preselected {
                        SpeedButtonStyle::SelectedPaused
                    } else if active {
                        SpeedButtonStyle::Active
                    } else {
                        SpeedButtonStyle::Idle
                    };
                    let tooltip = if paused {
                        format!(
                            "Preseleziona velocità {label} (resta in pausa finché non premi Play o Spazio)"
                        )
                    } else {
                        format!("Velocità {label}")
                    };
                    if speed_button(ui, Some(label), None, style, &tooltip).clicked() {
                        overlay.select_speed(time_speed, candidate, sfx);
                    }
                }
                let pause_style = if paused {
                    SpeedButtonStyle::PausedMain
                } else {
                    SpeedButtonStyle::Idle
                };
                let pause_clicked = speed_button(
                    ui,
                    None,
                    Some(if paused { Icon::Play } else { Icon::Pause }),
                    pause_style,
                    if paused {
                        "Riprendi simulazione"
                    } else {
                        "Metti in pausa"
                    },
                )
                .clicked();
                if pause_clicked {
                    overlay.toggle_pause(time_speed, sfx);
                }
            });
        });
}

fn kpi_tone_color(tone: KpiTone) -> egui::Color32 {
    match tone {
        KpiTone::Positive => crate::theme::TEXT_OK,
        KpiTone::Negative => crate::theme::TEXT_DANGER,
        KpiTone::Neutral => crate::theme::TEXT_WARN,
    }
}

/// Hover/focus breakdown popover (web `.hud-kpi-popover`): dark surface, brass
/// border, title/summary header, subtitle, factor rows with tone deltas, foot.
fn draw_hud_kpi_popover(
    ctx: &egui::Context,
    anchor: egui::Rect,
    breakdown: &KpiBreakdown,
    screen: egui::Rect,
) -> egui::Rect {
    const WIDTH: f32 = 268.0;
    let x = (anchor.center().x - WIDTH * 0.5).clamp(
        screen.left() + 8.0,
        (screen.right() - 8.0 - WIDTH).max(screen.left() + 8.0),
    );
    let y = anchor.bottom() + 7.0;
    let title_color = parse_hex_color("#e5cf99", crate::theme::ACCENT_BRASS);
    let subtitle_color = parse_hex_color("#9ea8b3", crate::theme::TEXT_MUTED);
    let label_color = parse_hex_color("#cfd7df", crate::theme::TEXT_PRIMARY);
    let foot_color = parse_hex_color("#7d8a96", crate::theme::TEXT_MUTED);
    let response = egui::Area::new(egui::Id::new("hud-kpi-popover"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(egui::pos2(x, y))
        .default_width(WIDTH)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(crate::theme::BG_POPOVER)
                .stroke(egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 122),
                ))
                .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .shadow(egui::Shadow {
                    offset: [0, 14],
                    blur: 34,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(3, 6, 10, 184),
                })
                .show(ui, |ui| {
                    let inner_w = WIDTH - 24.0;
                    ui.set_width(inner_w);
                    let summary_galley = ui.painter().layout_no_wrap(
                        breakdown.summary_value.clone(),
                        egui::FontId::proportional(12.5),
                        crate::theme::TEXT_PRIMARY,
                    );
                    let title_max = (inner_w - summary_galley.size().x - 8.0).max(40.0);
                    let title_galley = truncate_galley(
                        ui,
                        &breakdown.title.to_uppercase(),
                        11.0,
                        title_color,
                        title_max,
                    );
                    let head_h = title_galley.size().y.max(summary_galley.size().y);
                    let (head_rect, head_resp) =
                        ui.allocate_exact_size(egui::vec2(inner_w, head_h), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.galley(
                        egui::pos2(head_rect.left(), head_rect.top()),
                        title_galley,
                        title_color,
                    );
                    painter.galley(
                        egui::pos2(
                            head_rect.right() - summary_galley.size().x,
                            head_rect.top() + (head_h - summary_galley.size().y) * 0.5,
                        ),
                        summary_galley,
                        crate::theme::TEXT_PRIMARY,
                    );
                    head_resp.on_hover_text(format!(
                        "{} — {}",
                        breakdown.title, breakdown.summary_value
                    ));
                    if !breakdown.subtitle.is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&breakdown.subtitle)
                                    .size(10.5)
                                    .color(subtitle_color),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(4.0);
                    let (sep_rect, _) =
                        ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        sep_rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                    );
                    ui.add_space(5.0);
                    for (index, factor) in breakdown.factors.iter().enumerate() {
                        let row_w = ui.available_width();
                        let delta_galley = ui.painter().layout_no_wrap(
                            factor.formatted.clone(),
                            egui::FontId::proportional(11.0),
                            kpi_tone_color(factor.tone),
                        );
                        let label_max = (row_w - delta_galley.size().x - 8.0).max(60.0);
                        let label_galley = ui.painter().layout(
                            factor.label.clone(),
                            egui::FontId::proportional(11.0),
                            label_color,
                            label_max,
                        );
                        let row_h = label_galley.size().y.max(delta_galley.size().y);
                        let (row_rect, _) =
                            ui.allocate_exact_size(egui::vec2(row_w, row_h), egui::Sense::hover());
                        let painter = ui.painter();
                        painter.galley(
                            egui::pos2(row_rect.left(), row_rect.top()),
                            label_galley,
                            label_color,
                        );
                        painter.galley(
                            egui::pos2(
                                row_rect.right() - delta_galley.size().x,
                                row_rect.top() + (row_h - delta_galley.size().y) * 0.5,
                            ),
                            delta_galley,
                            kpi_tone_color(factor.tone),
                        );
                        if index + 1 < breakdown.factors.len() {
                            ui.add_space(4.0);
                        }
                    }
                    ui.add_space(5.0);
                    let (sep2_rect, _) =
                        ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        sep2_rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(154, 165, 177, 31),
                    );
                    ui.add_space(4.0);
                    let foot_galley = ui.painter().layout_no_wrap(
                        "Clicca per aprire la scheda".to_string(),
                        egui::FontId::proportional(9.5),
                        foot_color,
                    );
                    let (foot_rect, _) = ui.allocate_exact_size(
                        egui::vec2(inner_w, foot_galley.size().y),
                        egui::Sense::hover(),
                    );
                    ui.painter().galley(
                        egui::pos2(foot_rect.right() - foot_galley.size().x, foot_rect.top()),
                        foot_galley,
                        foot_color,
                    );
                });
        });
    response.response.rect
}

fn ticker_severity_dot_color(severity: &str) -> egui::Color32 {
    match severity {
        "warning" => parse_hex_color("#c99d50", crate::theme::ACCENT_AMBER),
        "critical" => parse_hex_color("#c25d5d", crate::theme::ACCENT_CRIMSON),
        _ => parse_hex_color("#7d9cb5", crate::theme::ACCENT_STEEL),
    }
}

/// Full-width bottom news ticker strip (web `App.tsx:2084-2110`): LIVE label,
/// up to 5 newest structured items with severity dot, date, truncated title,
/// separators, hover wash and click to the News tab. Clipped horizontally.
fn draw_news_ticker(
    ui: &mut egui::Ui,
    news: &NewsLog,
    focus: &mut NationFocus,
    tab: &mut UiTab,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let full_rect = ui.max_rect();
    let painter = ui.painter().clone();
    painter.hline(
        full_rect.x_range(),
        full_rect.top() + 0.5,
        egui::Stroke::new(1.0, crate::theme::TICKER_BORDER),
    );
    let label_galley = painter.layout_no_wrap(
        "LIVE".to_string(),
        egui::FontId::proportional(10.5),
        crate::theme::ACCENT_BRASS,
    );
    let label_w = 13.0 * 2.0 + label_galley.size().x;
    let label_rect =
        egui::Rect::from_min_size(full_rect.min, egui::vec2(label_w, full_rect.height()));
    painter.rect_filled(label_rect, 0.0, crate::theme::TICKER_LABEL_BG);
    painter.vline(
        label_rect.right(),
        full_rect.y_range(),
        egui::Stroke::new(1.0, crate::theme::TICKER_LABEL_BORDER),
    );
    painter.galley(
        egui::pos2(
            label_rect.left() + 13.0,
            label_rect.center().y - label_galley.size().y * 0.5,
        ),
        label_galley,
        crate::theme::ACCENT_BRASS,
    );
    let viewport = egui::Rect::from_min_max(
        egui::pos2(label_rect.right() + 12.0, full_rect.top()),
        egui::pos2(full_rect.right() - 12.0, full_rect.bottom()),
    );
    if viewport.width() <= 4.0 {
        return;
    }
    let clip_painter = painter.with_clip_rect(egui::Rect::from_min_max(
        egui::pos2(label_rect.right(), full_rect.top()),
        full_rect.max,
    ));
    let items = news.latest_items(5);
    if items.is_empty() {
        clip_painter.text(
            egui::pos2(viewport.left(), viewport.center().y),
            egui::Align2::LEFT_CENTER,
            "Nessuna notizia",
            egui::FontId::proportional(11.5),
            crate::theme::TEXT_MUTED,
        );
        return;
    }
    let sep_galley = painter.layout_no_wrap(
        "•".to_string(),
        egui::FontId::proportional(12.0),
        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 102),
    );
    let gap = 10.0;
    let fixed: Vec<f32> = items
        .iter()
        .map(|item| {
            let date = format!("[{}]", format_sim_date(item.day));
            let date_galley = painter.layout_no_wrap(
                date,
                egui::FontId::proportional(10.5),
                crate::theme::TEXT_MUTED,
            );
            16.0 + 6.0 + 6.0 + date_galley.size().x + 6.0
        })
        .collect();
    let title_natural: Vec<f32> = items
        .iter()
        .map(|item| {
            let galley = painter.layout_no_wrap(
                item.title.clone(),
                egui::FontId::proportional(11.5),
                crate::theme::TEXT_SECONDARY,
            );
            galley.size().x.min(350.0)
        })
        .collect();
    let count = items.len() as f32;
    let gaps = (items.len() * 2 - 2) as f32 * gap;
    let seps = (items.len() - 1) as f32 * sep_galley.size().x;
    let fixed_total: f32 = fixed.iter().sum();
    let natural_total: f32 = fixed_total + title_natural.iter().sum::<f32>() + gaps + seps;
    let title_cap = if natural_total <= viewport.width() {
        350.0
    } else {
        ((viewport.width() - fixed_total - seps - gaps) / count).clamp(40.0, 350.0)
    };
    let mut x = viewport.left();
    for (index, item) in items.iter().enumerate() {
        let date_text = format!("[{}]", format_sim_date(item.day));
        let date_galley = painter.layout_no_wrap(
            date_text,
            egui::FontId::proportional(10.5),
            crate::theme::TEXT_MUTED,
        );
        let severity_color = match item.severity.as_str() {
            "warning" => parse_hex_color("#fde68a", crate::theme::TEXT_WARNING_SOFT),
            "critical" => parse_hex_color("#fda4af", crate::theme::TEXT_CRITICAL),
            _ => crate::theme::TEXT_SECONDARY,
        };
        let title_galley = truncate_galley(
            ui,
            &item.title,
            if item.severity == "critical" {
                11.8
            } else {
                11.5
            },
            severity_color,
            title_cap,
        );
        let item_w = fixed[index] + title_galley.size().x;
        if x >= viewport.right() - 4.0 {
            break;
        }
        let item_rect = egui::Rect::from_min_size(
            egui::pos2(x, viewport.center().y - 12.0),
            egui::vec2(item_w, 24.0),
        );
        let clipped = item_rect.intersect(viewport);
        let response = ui.interact(
            clipped,
            ui.id()
                .with(("ticker-item", index, item.day, item.title.as_str())),
            egui::Sense::click(),
        );
        let hovered = response.hovered();
        if hovered {
            clip_painter.rect_filled(
                item_rect,
                egui::CornerRadius::same(5),
                crate::theme::TICKER_HOVER_BG,
            );
        }
        let dot_center = egui::pos2(x + 8.0 + 3.0, viewport.center().y);
        clip_painter.circle_filled(dot_center, 3.0, ticker_severity_dot_color(&item.severity));
        clip_painter.galley(
            egui::pos2(
                x + 8.0 + 6.0 + 6.0,
                viewport.center().y - date_galley.size().y * 0.5,
            ),
            date_galley.clone(),
            crate::theme::TEXT_MUTED,
        );
        let title_x = x + 8.0 + 6.0 + 6.0 + date_galley.size().x + 6.0;
        let title_color = if hovered {
            crate::theme::TEXT_PRIMARY
        } else {
            severity_color
        };
        clip_painter.galley(
            egui::pos2(title_x, viewport.center().y - title_galley.size().y * 0.5),
            title_galley,
            title_color,
        );
        let response = response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("{} — {}", item.title, item.body));
        if response.clicked() {
            sfx.play(SfxKind::UiClick);
            focus.selected = Some(player_iso().to_string());
            focus.hovered = None;
            focus.hovered_province = None;
            *tab = UiTab::News;
            overlay.drawer_open = true;
            return;
        }
        x += item_w;
        if index + 1 < items.len() {
            x += gap;
            clip_painter.galley(
                egui::pos2(x, viewport.center().y - sep_galley.size().y * 0.5),
                sep_galley.clone(),
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 102),
            );
            x += sep_galley.size().x + gap;
        }
    }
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
            color: theme::TEXT_MUTED,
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
        theme::BRASS_SOFT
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
        theme::SELECTED_TEXT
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
    let subtitle = truncate_galley(ui, latest_hint, 10.5, theme::TEXT_MUTED, max_text_w);
    let title_h = title.size().y;
    let total_h = title_h + 2.0 + subtitle.size().y;
    let y0 = rect.center().y - total_h * 0.5;
    painter.galley(egui::pos2(text_x, y0), title, theme::TEXT_PRIMARY);
    painter.galley(
        egui::pos2(text_x, y0 + title_h + 2.0),
        subtitle,
        theme::TEXT_MUTED,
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
                            .color(theme::TEXT_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            egui::RichText::new("PIL 2026")
                                .size(10.0)
                                .color(theme::TEXT_MUTED),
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
                                (
                                    &format!("({} anni)", head.age),
                                    11.0,
                                    theme::TEXT_MUTED,
                                    0.0,
                                ),
                            ],
                        );
                        let wrap = (ui.available_width() - 4.0).max(60.0);
                        let ideology = truncate_galley(
                            ui,
                            &head.ideology_label,
                            10.5,
                            theme::TEXT_MUTED,
                            wrap,
                        );
                        ui.painter()
                            .galley(ui.cursor().min, ideology.clone(), theme::TEXT_MUTED);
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
                                        .color(theme::TEXT_SECONDARY),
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
                                            .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.label(
                                            egui::RichText::new("·")
                                                .size(11.0)
                                                .color(theme::TEXT_SECONDARY)
                                                .weak(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Mappa Tattica 2D & Globo 3D")
                                                .size(11.0)
                                                .color(theme::TEXT_SECONDARY),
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
                                    egui::RichText::new(format!(
                                        "Edizione Desktop v{} · Offline",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(11.0)
                                    .color(theme::TEXT_MUTED),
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
                            theme::ROW_DARK_BG_DEEP,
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
                                    theme::SELECTED_TEXT,
                                    theme::SELECTED_TEXT,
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
                                    .color(theme::TEXT_MUTED),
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
                                                    .color(theme::TEXT_MUTED),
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
                            let start_w = if total_w >= 420.0 {
                                (total_w - load_size.x - 8.0).max(0.0)
                            } else {
                                0.0
                            };
                            let mut start_clicked = false;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                let can_start = picked.is_some();
                                let start_response = theme::button_with_icon_sized(
                                    ui,
                                    "Inizia Simulazione 2026",
                                    Icon::Play,
                                    ButtonVariant::Primary,
                                    ButtonSize::Medium,
                                    egui::vec2(start_w, 40.0),
                                    ButtonSurface::Standard,
                                    can_start,
                                );
                                let start_response = if can_start {
                                    start_response
                                } else {
                                    start_response
                                        .on_disabled_hover_text("Seleziona una nazione")
                                        .on_hover_text("Seleziona una nazione")
                                };
                                if start_response.clicked() && can_start {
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
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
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

/// Apply a successfully loaded save: pause the clock, close the modal stack
/// but keep the command drawer open on the current tab so the load notice is
/// visible (web load keeps the drawer; issue #29/A14).
fn enter_loaded_world(overlay: &mut UiOverlayState, time_speed: &mut ClockSpeed) {
    time_speed.set_speed(GameSpeed::Paused);
    overlay.close_all_overlays();
    overlay.drawer_open = true;
    overlay.pause_last_running_speed = GameSpeed::X1;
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
    economy_ui: &mut EconomyUiState,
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
                        economy_ui.draft.clear();
                        enter_loaded_world(overlay, time_speed);
                        *phase = PlayPhase::Running;
                        focus.hovered = None;
                        focus.hovered_province = None;
                        focus.selected = Some(player_iso().to_string());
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
    politics_ui.inspected_party = None;
    economy_ui.sub_tab = EconomySubTab::Taxes;
    economy_ui.draft.clear();
    world_ui.search.clear();
    world_ui.filter = WorldFilter::Major;
    world_ui.world_limit = WORLD_PAGE;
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
        news.push_draft(&crate::news::NewsDraft {
            day: clock.day,
            category: "politics",
            severity: "info",
            title: format!("Simulazione avviata: {nation_name} (Governo)"),
            body: "Hai assunto la guida dell’esecutivo: bilancio, tasse, energia, leggi e diplomazia sono ora nelle tue mani.".into(),
            nation_iso: iso.to_string(),
        });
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

    #[test]
    fn hud_kpi_states_match_web_thresholds_on_day0_and_edges() {
        let mut italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
        assert_eq!(hud_chip_state(HudKpi::Gdp, &italy), HudChipState::Neutral);
        assert_eq!(hud_chip_state(HudKpi::Treasury, &italy), HudChipState::Warn);
        assert_eq!(
            hud_chip_state(HudKpi::DebtSpread, &italy),
            HudChipState::Neutral
        );
        assert_eq!(hud_chip_state(HudKpi::Energy, &italy), HudChipState::Ok);
        assert_eq!(hud_chip_state(HudKpi::Approval, &italy), HudChipState::Ok);

        italy.monthly_balance_b = -4.0;
        assert_eq!(
            hud_chip_state(HudKpi::Treasury, &italy),
            HudChipState::Neutral
        );
        italy.monthly_balance_b = -4.01;
        assert_eq!(hud_chip_state(HudKpi::Treasury, &italy), HudChipState::Warn);

        italy.spread_bps = 220.0;
        assert_eq!(
            hud_chip_state(HudKpi::DebtSpread, &italy),
            HudChipState::Neutral
        );
        italy.spread_bps = 220.01;
        assert_eq!(
            hud_chip_state(HudKpi::DebtSpread, &italy),
            HudChipState::Danger
        );

        italy.energy_reserve_ratio = 0.96;
        assert_eq!(hud_chip_state(HudKpi::Energy, &italy), HudChipState::Ok);
        italy.energy_reserve_ratio = 0.959;
        assert_eq!(hud_chip_state(HudKpi::Energy, &italy), HudChipState::Danger);

        italy.approval_pct = 48.0;
        assert_eq!(hud_chip_state(HudKpi::Approval, &italy), HudChipState::Ok);
        italy.approval_pct = 47.99;
        assert_eq!(hud_chip_state(HudKpi::Approval, &italy), HudChipState::Warn);
        italy.approval_pct = 38.0;
        assert_eq!(hud_chip_state(HudKpi::Approval, &italy), HudChipState::Warn);
        italy.approval_pct = 37.99;
        assert_eq!(
            hud_chip_state(HudKpi::Approval, &italy),
            HudChipState::Danger
        );
    }

    #[test]
    fn hud_kpi_content_and_tabs_match_web() {
        let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
        assert_eq!(HudKpi::Gdp.tab(), UiTab::Economy);
        assert_eq!(HudKpi::Treasury.tab(), UiTab::Economy);
        assert_eq!(HudKpi::DebtSpread.tab(), UiTab::Economy);
        assert_eq!(HudKpi::Energy.tab(), UiTab::Energy);
        assert_eq!(HudKpi::Approval.tab(), UiTab::Politics);

        let (main, extra) = hud_kpi_content(HudKpi::Gdp, &italy);
        assert_eq!(main, format_billions(italy.gdp_b));
        let (growth, growth_color) = extra.expect("gdp growth sub-value");
        assert_eq!(
            growth,
            format!(
                "{}{:.1}%",
                if italy.gdp_growth_pct >= 0.0 { "+" } else { "" },
                italy.gdp_growth_pct
            )
        );
        assert_eq!(
            growth_color,
            parse_hex_color(
                if italy.gdp_growth_pct >= 0.0 {
                    "#74a882"
                } else {
                    "#c76868"
                },
                crate::theme::ACCENT_EMERALD
            )
        );
        let (debt, spread) = hud_kpi_content(HudKpi::DebtSpread, &italy);
        assert_eq!(debt, format!("{:.0}%", italy.debt_to_gdp_pct));
        assert_eq!(
            spread.expect("spread").0,
            format!("{:.0}", italy.spread_bps.round())
        );
        let (energy, _) = hud_kpi_content(HudKpi::Energy, &italy);
        assert_eq!(
            energy,
            format!("{:.0}%", (italy.energy_reserve_ratio * 100.0).round())
        );

        let snapshot = crate::economy::opening_snapshot("380", true);
        let wars = crate::war::ActiveWars::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        let breakdowns = crate::economy::compute_nation_breakdowns(
            &italy,
            &snapshot.nations,
            &wars,
            &diplomacy,
            0,
        );
        for kpi in HudKpi::ALL {
            let breakdown = kpi.breakdown(&breakdowns);
            assert!(!breakdown.title.is_empty());
            assert!(!breakdown.factors.is_empty());
        }
    }

    fn causal_base() -> CausalInputs {
        CausalInputs {
            energy_ratio: 1.05,
            oil_shortage_pct: 0.0,
            electricity_price_idx: 105.0,
            inflation_pct: 2.0,
            approval_pct: 55.0,
            unrest_pct: 20.0,
            active_strikes: 0,
            energy_supply_gw: 45.0,
            energy_demand_gw: 43.0,
            vat_tax: 22.0,
        }
    }

    #[test]
    fn causal_chain_thresholds_match_web_overview() {
        let nodes = causal_chain_nodes(&causal_base());
        assert_eq!(nodes.len(), 5);
        assert!(nodes.iter().all(|node| node.level == CausalLevel::Ok));
        assert_eq!(
            causal_footer_text(&nodes),
            "Filiera nazionale in equilibrio: nessun collo di bottiglia critico rilevato."
        );

        let mut input = causal_base();
        input.energy_ratio = 1.019;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Warn);
        input.energy_ratio = 1.02;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Ok);
        input.energy_ratio = 0.959;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Critical);
        input.energy_ratio = 1.05;
        input.oil_shortage_pct = 3.0;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Ok);
        input.oil_shortage_pct = 3.01;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Warn);
        input.oil_shortage_pct = 12.01;
        assert_eq!(causal_chain_nodes(&input)[0].level, CausalLevel::Critical);

        let mut input = causal_base();
        input.electricity_price_idx = 109.4;
        assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Ok);
        input.electricity_price_idx = 110.0;
        assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Warn);
        input.electricity_price_idx = 127.9;
        assert_eq!(causal_chain_nodes(&input)[1].level, CausalLevel::Critical);

        let mut input = causal_base();
        input.inflation_pct = 3.19;
        assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Ok);
        input.inflation_pct = 3.2;
        assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Warn);
        input.inflation_pct = 5.0;
        assert_eq!(causal_chain_nodes(&input)[2].level, CausalLevel::Critical);

        let mut input = causal_base();
        input.approval_pct = 50.0;
        assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Ok);
        input.approval_pct = 49.99;
        assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Warn);
        input.approval_pct = 41.99;
        assert_eq!(causal_chain_nodes(&input)[3].level, CausalLevel::Critical);

        let mut input = causal_base();
        input.unrest_pct = 33.9;
        assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Ok);
        input.unrest_pct = 34.0;
        assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Warn);
        input.unrest_pct = 50.0;
        assert_eq!(causal_chain_nodes(&input)[4].level, CausalLevel::Critical);
        input.unrest_pct = 20.0;
        input.active_strikes = 1;
        let strike_node = &causal_chain_nodes(&input)[4];
        assert_eq!(strike_node.level, CausalLevel::Critical);
        assert_eq!(strike_node.value, "1 attivo");
        input.active_strikes = 2;
        assert_eq!(causal_chain_nodes(&input)[4].value, "2 attivi");
    }

    #[test]
    fn causal_chain_matches_italy_day0_values() {
        let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
        let inputs = causal_inputs(&italy);
        let nodes = causal_chain_nodes(&inputs);
        let values: Vec<&str> = nodes.iter().map(|node| node.value.as_str()).collect();
        assert_eq!(values, vec!["98%", "idx 121", "2.1%", "50%", "24%"]);
        // Live Italia Day-0 has oil shortage > 12%, so Gas & Rete is critical
        // (web rule: energy < 0.96 || oilShortage > 12) while the displayed
        // coverage value stays 98%.
        assert!(inputs.oil_shortage_pct > 12.0);
        assert!(nodes[0].hint.contains("Carenza gas"));
        let levels: Vec<CausalLevel> = nodes.iter().map(|node| node.level).collect();
        assert_eq!(
            levels,
            vec![
                CausalLevel::Critical,
                CausalLevel::Warn,
                CausalLevel::Ok,
                CausalLevel::Warn,
                CausalLevel::Ok
            ]
        );
        assert_eq!(causal_bottlenecks(&nodes).len(), 3);
        assert_eq!(
            causal_footer_text(&nodes),
            "Pressione attiva su: Gas & Rete (98%) · Bollette (idx 121) · Famiglie (50%)"
        );
        let tabs: Vec<UiTab> = nodes.iter().map(|node| node.tab).collect();
        assert_eq!(
            tabs,
            vec![
                UiTab::Energy,
                UiTab::Energy,
                UiTab::Economy,
                UiTab::Politics,
                UiTab::Politics
            ]
        );
    }

    #[test]
    fn overview_kpi_cards_thresholds_and_titles() {
        let mut economy = crate::economy::opening_nation_for("380", "380").expect("italy");
        let card = |cards: &[OverviewKpiCard], label: &str| {
            cards
                .iter()
                .find(|card| card.label == label)
                .cloned()
                .expect("card")
        };
        let bad = parse_hex_color("#e07b7b", crate::theme::TEXT_DANGER);
        let warn = parse_hex_color("#dec084", crate::theme::TEXT_WARN);
        let good = parse_hex_color("#98c4a3", crate::theme::TEXT_OK);

        economy.inflation_pct = 5.0;
        assert_eq!(card(&overview_kpi_cards(&economy), "Inflazione").color, bad);
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Inflazione").value,
            "5.0%"
        );
        economy.inflation_pct = 3.2;
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Inflazione").color,
            warn
        );
        economy.inflation_pct = 3.19;
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Inflazione").color,
            good
        );

        economy.unemployment_pct = 10.0;
        assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, bad);
        economy.unemployment_pct = 7.5;
        assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, warn);
        economy.unemployment_pct = 7.49;
        assert_eq!(card(&overview_kpi_cards(&economy), "Disoccup.").color, good);

        economy.stability_pct = 44.9;
        assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, bad);
        economy.stability_pct = 45.0;
        assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, warn);
        economy.stability_pct = 65.0;
        assert_eq!(card(&overview_kpi_cards(&economy), "Stabilità").color, good);

        economy.monthly_balance_b = 0.0;
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Saldo / mese").color,
            good
        );
        economy.monthly_balance_b = -5.0;
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Saldo / mese").color,
            warn
        );
        economy.monthly_balance_b = -5.01;
        assert_eq!(
            card(&overview_kpi_cards(&economy), "Saldo / mese").color,
            bad
        );
        let cards = overview_kpi_cards(&economy);
        assert_eq!(
            card(&cards, "Saldo / mese").value,
            format_signed_billions(-5.01)
        );
        assert!(card(&cards, "Saldo / mese").title.contains("Entrate +"));
    }

    #[test]
    fn tooltip_anchor_flips_with_available_space_and_clamps_in_viewport() {
        let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 720.0));
        let (pos, pivot) = tooltip_anchor(egui::pos2(100.0, 100.0), viewport);
        assert_eq!(pivot, egui::Align2::LEFT_TOP);
        assert_eq!(pos, egui::pos2(114.0, 114.0));
        let (pos, pivot) = tooltip_anchor(egui::pos2(1200.0, 100.0), viewport);
        assert_eq!(pivot, egui::Align2::RIGHT_TOP);
        assert_eq!(pos, egui::pos2(1186.0, 114.0));
        let (pos, pivot) = tooltip_anchor(egui::pos2(100.0, 700.0), viewport);
        assert_eq!(pivot, egui::Align2::LEFT_BOTTOM);
        assert_eq!(pos, egui::pos2(114.0, 686.0));
        let (pos, pivot) = tooltip_anchor(egui::pos2(1200.0, 700.0), viewport);
        assert_eq!(pivot, egui::Align2::RIGHT_BOTTOM);
        assert_eq!(pos, egui::pos2(1186.0, 686.0));

        // Real Area with constrain_to clamps the measured tooltip in the viewport.
        let ctx = egui::Context::default();
        let small = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(420.0, 300.0));
        let pointer = egui::pos2(410.0, 290.0);
        let (pos, pivot) = tooltip_anchor(pointer, small);
        let mut last_rect = egui::Rect::NOTHING;
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(small),
                    ..Default::default()
                },
                |ui| {
                    let ctx = ui.ctx().clone();
                    let area = egui::Area::new(egui::Id::new("tooltip-clamp-test"))
                        .order(egui::Order::Tooltip)
                        .interactable(false)
                        .fixed_pos(pos)
                        .pivot(pivot)
                        .constrain_to(small)
                        .show(&ctx, |ui| {
                            ui.set_width(220.0);
                            ui.label("Tooltip di prova\nRiga 2\nRiga 3\nRiga 4\nRiga 5");
                        });
                    last_rect = area.response.rect;
                },
            );
            output.textures_delta.clear();
        }
        assert!(
            last_rect.min.x >= small.min.x - 0.5
                && last_rect.min.y >= small.min.y - 0.5
                && last_rect.max.x <= small.max.x + 0.5
                && last_rect.max.y <= small.max.y + 0.5,
            "tooltip rect {last_rect:?} not clamped inside {small:?}"
        );
    }

    #[test]
    fn drawer_footer_blocked_covers_phase_modals_events_and_outcome() {
        let overlay = UiOverlayState::default();
        assert!(!drawer_footer_blocked(
            PlayPhase::Running,
            &overlay,
            false,
            false
        ));
        assert!(drawer_footer_blocked(
            PlayPhase::Menu,
            &overlay,
            false,
            false
        ));
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &overlay,
            true,
            false
        ));
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &overlay,
            false,
            true
        ));
        let modal = UiOverlayState {
            pause_open: true,
            ..Default::default()
        };
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &modal,
            false,
            false
        ));
        let modal = UiOverlayState {
            settings_open: true,
            ..Default::default()
        };
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &modal,
            false,
            false
        ));
        let modal = UiOverlayState {
            save_load_open: true,
            ..Default::default()
        };
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &modal,
            false,
            false
        ));
        let modal = UiOverlayState {
            treaty_negotiator_iso: Some("076".into()),
            ..Default::default()
        };
        assert!(drawer_footer_blocked(
            PlayPhase::Running,
            &modal,
            false,
            false
        ));
    }

    #[test]
    fn enter_loaded_world_keeps_drawer_open_and_pause() {
        let mut overlay = UiOverlayState {
            pause_open: true,
            save_load_open: true,
            drawer_open: false,
            ..Default::default()
        };
        let mut speed = ClockSpeed {
            speed: GameSpeed::X4,
            carry_secs: 0.2,
        };
        enter_loaded_world(&mut overlay, &mut speed);
        assert_eq!(speed.speed, GameSpeed::Paused);
        assert_eq!(speed.carry_secs, 0.0);
        assert!(overlay.drawer_open);
        assert!(!overlay.pause_open);
        assert!(!overlay.save_load_open);
        assert!(!overlay.settings_open);
        assert_eq!(overlay.pause_last_running_speed, GameSpeed::X1);
    }

    #[test]
    fn switch_map_view_clears_hover_but_keeps_selection() {
        let mut view = MapView::Globe;
        let mut focus = NationFocus {
            hovered: Some("276".into()),
            hovered_province: Some("Bayern".into()),
            selected: Some("380".into()),
        };
        switch_map_view(&mut view, MapView::Map, &mut focus);
        assert_eq!(view, MapView::Map);
        assert_eq!(focus.hovered, None);
        assert_eq!(focus.hovered_province, None);
        assert_eq!(focus.selected.as_deref(), Some("380"));
    }

    #[test]
    fn label_box_is_rejected_over_shell_and_outside_margin() {
        let rect = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1000.0, 700.0));
        let block = ShellPointerBlock {
            dock: Some(UiRect {
                min: Vec2::new(800.0, 600.0),
                max: Vec2::new(990.0, 690.0),
            }),
            ..Default::default()
        };
        // Centre outside the dock rect but the label box overlaps its edge.
        let overlapping =
            egui::Rect::from_center_size(egui::pos2(760.0, 620.0), egui::vec2(120.0, 12.0));
        assert!(!label_box_visible(&rect, &block, &overlapping));
        let clear = egui::Rect::from_center_size(egui::pos2(500.0, 350.0), egui::vec2(100.0, 12.0));
        assert!(label_box_visible(&rect, &block, &clear));
        let edge = egui::Rect::from_center_size(egui::pos2(20.0, 350.0), egui::vec2(80.0, 12.0));
        assert!(!label_box_visible(&rect, &block, &edge));
    }

    #[test]
    fn globe_label_budget_narrows_when_zoomed_out() {
        assert_eq!(globe_label_budget(6.0), 18);
        assert_eq!(globe_label_budget(4.5), 24);
        assert_eq!(globe_label_budget(3.2), 32);
        assert!(globe_label_budget(6.0) < globe_label_budget(3.2));
    }

    #[test]
    fn floating_shell_geometry_matches_web_clamps_and_offsets() {
        assert_eq!(drawer_width(1000.0), 460.0);
        assert!((drawer_width(1400.0) - 476.0).abs() < 0.01);
        assert_eq!(drawer_width(1600.0), 540.0);
        assert_eq!(drawer_width(1920.0), 540.0);
        assert_eq!(inspector_width(900.0), 324.0);
        assert_eq!(inspector_width(1000.0), 356.0);
        assert_eq!(inspector_width(1920.0), 356.0);
        assert_eq!(rail_area_offset(), [12.0, 70.0]);
        assert_eq!(drawer_area_offset(), [94.0, 70.0]);
        assert_eq!(dock_area_offset(), [-14.0, -48.0]);
        assert_eq!(inspector_area_offset(), [-14.0, 70.0]);
        assert_eq!(rail_max_height(660.0), 526.0);
        assert_eq!(rail_max_height(900.0), 766.0);
        assert_eq!(drawer_height(900.0), 782.0);
        assert_eq!(inspector_max_height(900.0), 682.0);
        assert_eq!(drawer_footer_height(0.0), 51.0);
        assert_eq!(drawer_footer_height(14.0), 71.0);
    }

    #[test]
    fn rail_icons_and_alerts_match_web_items() {
        assert_eq!(rail_icon(UiTab::State), Icon::Activity);
        assert_eq!(rail_icon(UiTab::Government), Icon::Landmark);
        assert_eq!(rail_icon(UiTab::Economy), Icon::BarChart3);
        assert_eq!(rail_icon(UiTab::Energy), Icon::Zap);
        assert_eq!(rail_icon(UiTab::Politics), Icon::Scale);
        assert_eq!(rail_icon(UiTab::World), Icon::Globe);
        assert_eq!(rail_icon(UiTab::War), Icon::Swords);
        assert_eq!(rail_icon(UiTab::Intelligence), Icon::Eye);
        assert_eq!(rail_icon(UiTab::News), Icon::Newspaper);
        assert_eq!(drawer_icon(UiTab::Government), Icon::Briefcase);
        assert_eq!(drawer_icon(UiTab::State), Icon::Activity);
        let alerts = RailAlerts {
            government: true,
            energy: true,
            politics: true,
            world_proposals: 2,
            war: true,
        };
        assert!(alerts.alert_for(UiTab::Government));
        assert!(alerts.alert_for(UiTab::Energy));
        assert!(alerts.alert_for(UiTab::Politics));
        assert!(alerts.alert_for(UiTab::World));
        assert!(alerts.alert_for(UiTab::War));
        assert!(!alerts.alert_for(UiTab::State));
        assert!(!alerts.alert_for(UiTab::Economy));
        assert!(!alerts.alert_for(UiTab::Intelligence));
        assert!(!alerts.alert_for(UiTab::News));
        assert_eq!(
            alerts.tooltip_for(UiTab::World),
            "Mondo — 2 proposte diplomatiche in arrivo"
        );
        let single = RailAlerts {
            world_proposals: 1,
            ..Default::default()
        };
        assert_eq!(
            single.tooltip_for(UiTab::World),
            "Mondo — 1 proposta diplomatica in arrivo"
        );
        let quiet = RailAlerts::default();
        assert_eq!(quiet.tooltip_for(UiTab::World), "Mondo, Trattati & Vertici");
        assert_eq!(quiet.tooltip_for(UiTab::News), "Notizie");
    }

    #[test]
    fn floating_shell_widgets_paint_headless_in_middle_order() {
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let area = egui::Area::new(egui::Id::new("shell-test"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::LEFT_TOP, rail_area_offset())
                .show(ui.ctx(), |ui| {
                    draw_map_legend(ui, MapMode::Politica, Some("Italia"));
                    let map = map_view_button(
                        ui,
                        "Mappa",
                        Icon::Map,
                        true,
                        "Mappa tattica piana stile Hearts of Iron IV",
                    );
                    assert!(map.rect.width() > 13.0);
                    let mut mode = MapMode::Politica;
                    assert!(!map_mode_combo(ui, &mut mode));
                    let rail = rail_button(ui, UiTab::World, true, true, "Mondo");
                    assert_eq!(rail.rect.size(), egui::vec2(58.0, 52.0));
                });
            assert!(area.response.rect.is_positive());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn news_category_labels_and_filter_order_match_web() {
        assert_eq!(news_category_label("war"), "Guerra");
        assert_eq!(news_category_label("energy"), "Energia");
        assert_eq!(news_category_label("economy"), "Economia");
        assert_eq!(news_category_label("politics"), "Politica");
        assert_eq!(news_category_label("diplomacy"), "Diplomazia");
        assert_eq!(news_category_label("intelligence"), "Intel");
        assert_eq!(news_category_label("general"), "Generale");

        let mut news = NewsLog::default();
        for category in ["energy", "war", "politics", "energy", "general"] {
            news.push_draft(&crate::news::NewsDraft {
                day: 1,
                category,
                severity: "info",
                title: "Titolo".into(),
                body: "Corpo".into(),
                nation_iso: String::new(),
            });
        }
        assert_eq!(
            news_filter_categories(&news),
            vec!["war", "energy", "politics", "general"]
        );
    }

    #[test]
    fn laffer_metrics_match_web_peaks_and_efficiency() {
        assert_eq!(LAFFER_PEAKS.for_key("income"), Some(40.0));
        assert_eq!(LAFFER_PEAKS.for_key("corporate"), Some(32.0));
        assert_eq!(LAFFER_PEAKS.for_key("vat"), Some(24.0));
        assert_eq!(LAFFER_PEAKS.for_key("tariffs"), Some(22.0));
        assert_eq!(LAFFER_PEAKS.for_key("wealth"), Some(8.0));
        assert_eq!(LAFFER_PEAKS.for_key("excise"), None);

        let peak_pct = |key: &str, min: f64, max: f64| {
            laffer_row_metrics(min, min, max, LAFFER_PEAKS.for_key(key))
                .peak_pct
                .expect("peak pct")
        };
        assert!((peak_pct("income", 10.0, 55.0) - 66.6667).abs() < 0.01);
        assert!((peak_pct("corporate", 8.0, 45.0) - 64.8649).abs() < 0.01);
        assert!((peak_pct("vat", 5.0, 30.0) - 76.0).abs() < 0.001);
        assert!((peak_pct("tariffs", 0.0, 40.0) - 55.0).abs() < 0.001);
        assert!((peak_pct("wealth", 0.0, 15.0) - 53.3333).abs() < 0.01);

        let at_peak = laffer_row_metrics(40.0, 10.0, 55.0, Some(40.0));
        assert!(!at_peak.over_laffer);
        assert_eq!(at_peak.effective, 40.0);
        assert_eq!(at_peak.efficiency_pct, 100);

        let over = laffer_row_metrics(50.0, 10.0, 55.0, Some(40.0));
        assert!(over.over_laffer);
        assert!((over.effective - 44.5).abs() < 1e-9);
        assert_eq!(over.efficiency_pct, 89);

        let zero = laffer_row_metrics(0.0, 0.0, 15.0, Some(8.0));
        assert_eq!(zero.efficiency_pct, 100);

        let excise = laffer_row_metrics(18.0, 0.0, 45.0, None);
        assert!(!excise.over_laffer);
        assert_eq!(excise.peak_pct, None);
        assert_eq!(excise.effective, 18.0);
        assert_eq!(excise.efficiency_pct, 100);
    }

    #[test]
    fn vote_transparency_helpers_match_web() {
        assert!(!can_topple_government(42.0, 45.0));
        assert!(can_topple_government(41.9, 80.0));
        assert!(can_topple_government(80.0, 44.9));

        let forecast = crate::laws::VoteForecast {
            law_id: "test",
            yes_seats: 55,
            no_seats: 45,
            abstain_seats: 0,
            will_pass: true,
            party_votes: vec![
                crate::laws::PartyVote {
                    party_id: "a".into(),
                    party_name: "Alfa".into(),
                    short_name: "AL".into(),
                    color: "#ffffff".into(),
                    seats: 10,
                    stance: crate::laws::VoteStance::No,
                    score: -0.4,
                    factors: vec![crate::laws::VoteFactor {
                        label: "Ideologia",
                        delta: -0.5,
                    }],
                    primary_reason: "Ideologia (-0.50)".into(),
                },
                crate::laws::PartyVote {
                    party_id: "b".into(),
                    party_name: "Beta".into(),
                    short_name: "BE".into(),
                    color: "#ffffff".into(),
                    seats: 40,
                    stance: crate::laws::VoteStance::Yes,
                    score: 0.3,
                    factors: vec![
                        crate::laws::VoteFactor {
                            label: "Ideologia",
                            delta: 0.4,
                        },
                        crate::laws::VoteFactor {
                            label: "Coalizione",
                            delta: 0.45,
                        },
                    ],
                    primary_reason: "Coalizione (+0.45)".into(),
                },
                crate::laws::PartyVote {
                    party_id: "c".into(),
                    party_name: "Gamma".into(),
                    short_name: "GA".into(),
                    color: "#ffffff".into(),
                    seats: 25,
                    stance: crate::laws::VoteStance::Abstain,
                    score: 0.01,
                    factors: vec![],
                    primary_reason: "Equilibrio in aula".into(),
                },
            ],
        };
        let ordered: Vec<&str> = sorted_party_votes(&forecast)
            .iter()
            .map(|vote| vote.party_id.as_str())
            .collect();
        assert_eq!(ordered, vec!["b", "c", "a"]);

        let tooltip = vote_tooltip(
            "Beta",
            40,
            forecast
                .party_votes
                .iter()
                .find(|vote| vote.party_id == "b"),
        );
        assert_eq!(
            tooltip,
            "Beta (SÌ, score +0.30): Ideologia +0.40 · Coalizione +0.45"
        );
        assert_eq!(vote_tooltip("Alfa", 10, None), "Alfa (10 seggi)");
        assert_eq!(signed_score(0.3), "+0.30");
        assert_eq!(signed_score(-0.4), "-0.40");
    }

    #[test]
    fn world_pagination_starts_at_sixty_and_reveals_more() {
        let state = WorldUiState::default();
        assert_eq!(state.world_limit, WORLD_PAGE);
        assert_eq!(WORLD_PAGE, 60);
        assert_eq!(world_visible_count(173, 60), 60);
        assert_eq!(world_visible_count(30, 60), 30);
        assert_eq!(world_visible_count(173, 120), 120);
        assert_eq!(world_next_limit(60, 173), 120);
        assert_eq!(world_next_limit(120, 173), 173);
        assert_eq!(world_next_limit(173, 173), 173);
    }

    #[test]
    fn plant_lines_parse_mix_and_energy_stats() {
        let building = parse_plant_line("0 solare 1.2 GW cantiere 90g").expect("building line");
        assert_eq!(building.index, 0);
        assert_eq!(building.kind, "solare");
        assert_eq!(building.capacity_gw, 1.2);
        assert_eq!(building.build_days_left, Some(90));
        assert_eq!(building.label, "Parco Solare · 1.2 GW · cantiere 90g");

        let operational = parse_plant_line("3 nucleare 3.2 GW").expect("operational line");
        assert_eq!(operational.index, 3);
        assert_eq!(operational.build_days_left, None);
        assert_eq!(operational.label, "Centrale Nucleare · 3.2 GW");

        let lines = vec![
            "0 solare 1.2 GW".to_string(),
            "1 solare 0.8 GW cantiere 30g".to_string(),
            "2 gas 1.8 GW".to_string(),
            "3 nucleare 3.2 GW".to_string(),
        ];
        let mix = energy_mix(&lines);
        assert_eq!(mix.len(), 3);
        assert_eq!(mix[0].0, "nucleare");
        assert!((mix[0].1 - 3.2).abs() < 1e-9);
        assert_eq!(mix[1].0, "gas");
        assert!((mix[1].1 - 1.8).abs() < 1e-9);
        assert_eq!(mix[2].0, "solare");
        assert!((mix[2].1 - 1.2).abs() < 1e-9);

        let italy = crate::economy::opening_nation_for("380", "380").expect("italy opening");
        let stats = energy_stats(&italy);
        assert_eq!(stats.coverage_pct, 98);
        assert!((stats.supply_gw - italy.energy_supply_gw()).abs() < 1e-9);
        assert!((stats.demand_gw - italy.energy_demand_gw()).abs() < 1e-9);
        assert!((stats.margin_gw - (stats.supply_gw - stats.demand_gw)).abs() < 1e-9);
        assert!((stats.price_idx - italy.electricity_price_idx).abs() < 1e-9);
    }

    #[test]
    fn campaign_metadata_and_aula_summary_cover_engine_actions() {
        for action in crate::campaign::CampaignAction::ALL {
            let meta = campaign_action_ui(action);
            assert!(!meta.title.is_empty());
            assert!(!meta.description.is_empty());
            assert!(!meta.summary.is_empty());
            assert!(meta.cooldown_days > 0);
            assert!(meta.political_cost >= 0.0);
            assert!(meta.funds_cost_m >= 0.0);
        }
        let summary = aula_opposition_summary();
        assert!(summary.contains("Ostruzionismo Parlamentare"));
        assert!(summary.contains("Contro-manovra"));
        assert!(summary.contains("Mozione di sfiducia"));

        assert_eq!(ministry_icon("crown"), Icon::Crown);
        assert_eq!(ministry_icon("landmark"), Icon::Landmark);
        assert_eq!(ministry_icon("globe"), Icon::Globe);
        assert_eq!(ministry_icon("shield"), Icon::Shield);
        assert_eq!(ministry_icon("shield-alert"), Icon::AlertTriangle);
        assert_eq!(ministry_icon("zap"), Icon::Zap);
        assert_eq!(ministry_icon("heart-pulse"), Icon::Activity);
        assert_eq!(ministry_icon("scale"), Icon::Scale);
        assert_eq!(ministry_icon("eye"), Icon::Eye);
    }

    #[test]
    fn government_modal_guards_and_esc_target_order() {
        let mut gov = GovernmentUiState::default();
        assert!(!government_modal_open(&gov));
        let overlay = UiOverlayState::default();
        assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::None);

        gov.replace_ministry = Some(Ministry::Economy);
        assert!(government_modal_open(&gov));
        assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::Appoint);

        let mut overlay_negotiator = UiOverlayState::default();
        overlay_negotiator.open_treaty_negotiator("076", TreatyNegotiatorTab::Treaties);
        assert_eq!(
            esc_modal_target(&overlay_negotiator, &gov),
            EscModalTarget::Negotiator
        );

        gov.replace_ministry = None;
        gov.dossier = Some("politico_1".into());
        assert!(government_modal_open(&gov));
        assert_eq!(esc_modal_target(&overlay, &gov), EscModalTarget::Dossier);

        gov.dossier = None;
        assert!(!government_modal_open(&gov));
    }

    #[test]
    fn summit_availability_tooltip_and_error_mapping() {
        let foreign = SummitTrack::Foreign.meta();
        assert_eq!(foreign.political_cost, 6.0);
        let ready = summit_availability(foreign, 0, true, true, true, 50.0, 10.0);
        assert!(ready.enabled);
        assert!(!ready.host_missing && !ready.guest_missing);
        assert_eq!(ready.cost_label, "6CP");

        let cooling = summit_availability(foreign, 12, true, true, true, 50.0, 10.0);
        assert!(!cooling.enabled);
        assert_eq!(cooling.cost_label, "12g");

        let no_host = summit_availability(foreign, 0, false, true, true, 50.0, 10.0);
        assert!(!no_host.enabled && no_host.host_missing);
        let no_guest = summit_availability(foreign, 0, true, false, true, 50.0, 10.0);
        assert!(!no_guest.enabled && no_guest.guest_missing);
        let poor = summit_availability(foreign, 0, true, true, true, 2.0, 10.0);
        assert!(!poor.enabled);
        let opposition = summit_availability(foreign, 0, true, true, false, 50.0, 10.0);
        assert!(!opposition.enabled);

        let energy = SummitTrack::Energy.meta();
        assert!(energy.treasury_cost_b > 0.0);
        let floor = -30.0 + energy.treasury_cost_b;
        assert!(
            summit_availability(energy, 0, true, true, true, 50.0, floor).enabled,
            "treasury exactly at -30 must be allowed"
        );
        assert!(
            !summit_availability(energy, 0, true, true, true, 50.0, floor - 0.1).enabled,
            "treasury below -30 must block the summit"
        );

        let hog = SummitTrack::HeadsOfGovernment.meta();
        let tooltip = summit_tooltip(hog, false, false);
        assert!(tooltip.starts_with("Vertice Capi di Governo (10 CP"));
        assert!(tooltip.contains(&format_billions(hog.treasury_cost_b)));
        assert!(tooltip.contains("—"));
        assert!(tooltip.contains("[Dicastero vacante]"));
        assert!(tooltip.contains("[Controparte assente]"));
        let clean_tooltip = summit_tooltip(foreign, true, true);
        assert!(!clean_tooltip.contains("[Dicastero vacante]"));
        assert!(!clean_tooltip.contains("[Controparte assente]"));

        assert_eq!(
            map_summit_error("vertice in ricarica"),
            "Vertice in ricarica"
        );
        assert_eq!(
            map_summit_error("capitale insufficiente"),
            "Capitale Politico insufficiente"
        );
        assert_eq!(
            map_summit_error("cassa insufficiente"),
            "Fondi in cassa insufficienti"
        );
        assert_eq!(
            map_summit_error("dicastero vacante"),
            "Dicastero vacante: nomina un ministro"
        );
        assert_eq!(
            map_summit_error("guerra"),
            "Impossibile tenere vertici durante una guerra"
        );
        assert_eq!(map_summit_error("altro"), "altro");
    }

    #[test]
    fn treaty_probability_outcome_and_history_helpers() {
        assert_eq!(treaty_probability_colors(70).0, theme::TEXT_OK);
        assert_eq!(treaty_probability_colors(69).0, theme::TEXT_WARN);
        assert_eq!(treaty_probability_colors(40).0, theme::TEXT_WARN);
        assert_eq!(treaty_probability_colors(39).0, theme::TEXT_DANGER);

        assert_eq!(exchange_outcome_style("breakthrough").0, "Svolta");
        assert_eq!(exchange_outcome_style("positive").0, "Intesa");
        assert_eq!(exchange_outcome_style("stalled").0, "Cauti");

        let record = ExchangeRecord {
            id: "ex_1".into(),
            day: 12,
            date_str: "13 Gen 2026".into(),
            host_iso: "380".into(),
            guest_iso: "076".into(),
            track: SummitTrack::Foreign,
            host_official_id: "h".into(),
            guest_official_id: "g".into(),
            host_official_name: "Host".into(),
            guest_official_name: "Guest".into(),
            outcome: "positive".into(),
            headline: "Intesa".into(),
            effects_summary: "+10 Relazioni".into(),
        };
        assert!(exchange_matches_target(&record, "076"));
        assert!(exchange_matches_target(&record, "380"));
        assert!(!exchange_matches_target(&record, "250"));
    }

    #[test]
    fn active_pair_treaties_filters_pair_and_keeps_real_indices() {
        let diplomacy = DiplomacyState {
            treaties: vec![
                Treaty {
                    kind: TreatyKind::PreferentialTrade,
                    a: "380".into(),
                    b: "076".into(),
                    level: 2,
                    expires_day: 720,
                    active: true,
                },
                Treaty {
                    kind: TreatyKind::DefensePact,
                    a: "076".into(),
                    b: "380".into(),
                    level: 1,
                    expires_day: 1080,
                    active: false,
                },
                Treaty {
                    kind: TreatyKind::NonAggression,
                    a: "380".into(),
                    b: "250".into(),
                    level: 1,
                    expires_day: 540,
                    active: true,
                },
            ],
            proposals: Vec::new(),
            exchanges: 0,
            exchange_log: Vec::new(),
            summit_cooldowns: Default::default(),
            eu_federation_progress: 22.0,
            eu_federated: false,
        };
        let rows = active_pair_treaties(&diplomacy, "380", "076");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, 0);
        assert_eq!(rows[0].1.kind, TreatyKind::PreferentialTrade);
        let reversed = active_pair_treaties(&diplomacy, "076", "380");
        assert_eq!(reversed.len(), 1);
        assert_eq!(reversed[0].0, 0);
        assert_eq!(
            crate::diplomacy::get_treaties_between(&diplomacy, "380", "076").len(),
            1
        );
        assert_eq!(
            treaty_revoke_key(&diplomacy.treaties[0]),
            "PreferentialTrade|380|076"
        );
        assert_ne!(
            treaty_revoke_key(&diplomacy.treaties[0]),
            treaty_revoke_key(&diplomacy.treaties[2])
        );
    }

    #[test]
    fn label_priority_order_puts_player_selected_hovered_first() {
        let ranked = vec![
            ("840".to_string(), 100.0),
            ("156".to_string(), 90.0),
            ("380".to_string(), 80.0),
            ("643".to_string(), 70.0),
        ];
        let order = label_candidate_order(ranked, "380", Some("643"), Some("840"));
        assert_eq!(&order[..3], &["380", "643", "840"]);
        assert_eq!(order[3], "156");
        assert_eq!(order.iter().filter(|iso| iso.as_str() == "380").count(), 1);
        // Artificial list larger than the top-40 window still starts with priority.
        let many: Vec<(String, f64)> = (0..60)
            .map(|index| (format!("{index:03}"), 1000.0 - index as f64))
            .collect();
        let selected = label_candidate_order(many, "380", Some("999"), Some("998"));
        assert_eq!(&selected[..3], &["380", "999", "998"]);
        assert_eq!(selected.len(), 43);
    }

    #[test]
    fn close_zoom_nation_label_fade_is_progressive_and_keeps_priority() {
        assert_eq!(nation_label_fade(240.0, false), 1.0);
        assert_eq!(nation_label_fade(120.0, false), 1.0);
        let mid = nation_label_fade(80.0, false);
        assert!(mid < 1.0 && mid > NATION_LABEL_MIN_FADE);
        assert!((nation_label_fade(40.0, false) - NATION_LABEL_MIN_FADE).abs() < 1e-6);
        let samples: Vec<f32> = [120.0, 100.0, 80.0, 60.0, 40.0]
            .into_iter()
            .map(|height| nation_label_fade(height, false))
            .collect();
        assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
        for height in [240.0, 120.0, 80.0, 40.0] {
            assert_eq!(nation_label_fade(height, true), 1.0);
        }
        assert_eq!(nation_label_fade(f32::MAX, false), 1.0);
        assert!(is_priority_label("380", "380", None, None));
        assert!(is_priority_label("643", "380", Some("643"), None));
        assert!(is_priority_label("840", "380", None, Some("840")));
        assert!(!is_priority_label("156", "380", Some("643"), Some("840")));
    }

    #[test]
    fn label_declutter_prioritizes_nations_and_gives_provinces_more_padding() {
        let mut accepted = Vec::new();
        let nation_pos = egui::pos2(100.0, 100.0);
        assert!(label_box_accepted(
            &mut accepted,
            label_box(nation_pos, "Nazione", 12.0),
            NATION_LABEL_PADDING
        ));
        // Same spot: province label rejected, never over a nation box.
        assert!(!label_box_accepted(
            &mut accepted,
            label_box(nation_pos, "P", 9.0),
            PROVINCE_LABEL_PADDING
        ));
        // Nearby outside the nation box: accepted with nation padding,
        // rejected with the wider province padding.
        let near = egui::pos2(132.0, 100.0);
        let mut probe = accepted.clone();
        assert!(label_box_accepted(
            &mut probe,
            label_box(near, "P", 9.0),
            NATION_LABEL_PADDING
        ));
        assert!(!label_box_accepted(
            &mut accepted,
            label_box(near, "P", 9.0),
            PROVINCE_LABEL_PADDING
        ));
    }

    #[test]
    fn province_labels_gate_smaller_font_and_keep_clear_of_viewport_shell() {
        assert!(province_labels_allowed(119.9));
        assert!(!province_labels_allowed(120.0));
        assert!(!province_labels_allowed(240.0));
        for nation_font in [8.0, 11.0, 15.0] {
            assert!(province_label_font(nation_font) < nation_font);
        }
        assert!(theme::MAP_LABEL_PROVINCE.to_array()[3] < theme::TEXT_PRIMARY.to_array()[3]);
        let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 720.0));
        let block = ShellPointerBlock {
            hud: Some(UiRect {
                min: Vec2::new(0.0, 0.0),
                max: Vec2::new(300.0, 60.0),
            }),
            dock: None,
            panel: None,
            rail: None,
            inspector: None,
            ticker: None,
            modal_open: false,
        };
        let clear = egui::Rect::from_center_size(egui::pos2(640.0, 360.0), egui::vec2(80.0, 12.0));
        assert!(label_box_visible(&viewport, &block, &clear));
        let under_shell =
            egui::Rect::from_center_size(egui::pos2(150.0, 55.0), egui::vec2(80.0, 12.0));
        assert!(!label_box_visible(&viewport, &block, &under_shell));
        let offscreen =
            egui::Rect::from_center_size(egui::pos2(1275.0, 360.0), egui::vec2(80.0, 12.0));
        assert!(!label_box_visible(&viewport, &block, &offscreen));
    }

    #[test]
    fn map_legend_chips_paint_compactly_in_every_mode() {
        for mode in MapMode::ALL {
            let ctx = egui::Context::default();
            theme::apply_theme(&ctx);
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let area = egui::Area::new(egui::Id::new("legend-test"))
                    .order(egui::Order::Middle)
                    .show(ui.ctx(), |ui| {
                        ui.spacing_mut().item_spacing.y = 7.0;
                        draw_map_legend(ui, mode, None);
                        draw_map_legend(ui, mode, Some("Italia"));
                    });
                assert!(
                    area.response.rect.width() <= 360.0,
                    "{mode:?} legend chip too wide: {}",
                    area.response.rect.width()
                );
            });
            output.textures_delta.clear();
        }
    }
}
