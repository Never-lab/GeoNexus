use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    audio::{SfxKind, SfxRequests},
    cabinet::{self, CabinetDirectiveId, Ministry, ScandalChoice},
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
        budget_bounds_of, budget_rate_of, confirm_tax_maneuver, format_billions,
        format_signed_billions, laffer_rate, world_isos, ClimateState, GlobalMarket, HubKind,
        IsoCode, KpiBreakdown, KpiTone, NationEconomy, NationKpiBreakdowns, PlayerNation,
        TaxManeuverDraft, LAFFER_PEAKS,
    },
    events::{resolve_choice, EventState},
    game::{
        advance_clock_hours, view_legend_detail, ClockSpeed, GameClock, GameSet, GameSpeed,
        MapLegendKind, MapMode, MapView, PlayPhase, FEATURED_NATIONS, MAX_FRAME_SECS,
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
        delete_save_slot, existing_slot_path, read_save_entry, save_dir, write_save_slot,
        NativeSave, SaveNotice,
    },
    settings::{FpsMeter, GameSettings},
    theme::{self, ButtonSize, ButtonVariant, CommandButton},
    war::{
        self, ActiveWars, AidKind, CampaignDirective, DefensePosture, DefensePriority,
        ReinforcementPriority, TreatyTerm,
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
            Self::Overview => "Panoramica",
            Self::Diplomacy => "Diplomazia",
            Self::Intel => "Intelligence",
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
    /// Directive whose trade-off is waiting for the player's go-ahead (#59).
    pub confirm_directive: Option<CabinetDirectiveId>,
    /// Ministry cards currently expanded in Governo (compact list by default, #140).
    pub expanded_ministries: Vec<Ministry>,
    pub intel_report_target: String,
    pub last_intel_report: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StartMenuView {
    #[default]
    Main,
    NewGame,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StateSubTab {
    #[default]
    Overview,
    Changes,
    Doctrine,
    Chokepoints,
}

impl StateSubTab {
    pub const ALL: [Self; 4] = [
        Self::Overview,
        Self::Changes,
        Self::Doctrine,
        Self::Chokepoints,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Panoramica",
            Self::Changes => "Perché è cambiato",
            Self::Doctrine => "Dottrina",
            Self::Chokepoints => "Scenari e stretti",
        }
    }
}

#[derive(Resource, Default)]
pub struct StateUiState {
    pub tab: StateSubTab,
}

pub const CUSTOM_IDEOLOGIES: [(&str, f64, f64, f64); 5] = [
    ("Centro Riformista", 0.20, 0.10, 0.35),
    ("Destra Conservatrice", 0.55, 0.65, -0.20),
    ("Sinistra Progressista", -0.55, -0.55, 0.55),
    ("Sovranista Tecnocratico", 0.35, 0.45, 0.05),
    ("Ecologista Europeo", -0.25, -0.45, 0.85),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomLeaderDraft {
    pub enabled: bool,
    pub first_name: String,
    pub last_name: String,
    pub party_name: String,
    pub party_short: String,
    pub ideology_index: usize,
    pub age: u32,
    pub portrait_index: usize,
}

impl Default for CustomLeaderDraft {
    fn default() -> Self {
        Self {
            enabled: false,
            first_name: "Marco".to_string(),
            last_name: "Valenti".to_string(),
            party_name: "Alleanza Civica 2026".to_string(),
            party_short: "AC26".to_string(),
            ideology_index: 0,
            age: 48,
            portrait_index: 0,
        }
    }
}

#[derive(Resource)]
pub struct StartMenuState {
    pub search: String,
    pub role_government: bool,
    pub view: StartMenuView,
    pub scenario: crate::nexus::ScenarioId,
    pub custom_leader: CustomLeaderDraft,
}

impl Default for StartMenuState {
    fn default() -> Self {
        Self {
            search: String::new(),
            role_government: true,
            view: StartMenuView::Main,
            scenario: crate::nexus::ScenarioId::Sandbox2026,
            custom_leader: CustomLeaderDraft::default(),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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
            Self::Major => "Potenze",
            Self::Allies => "Partner e alleati",
            Self::Rivals => "Tensioni",
            Self::All => "Tutte",
        }
    }
}

/// HUD KPI chip ids in display order (#275: Credibilità replaces Political Capital).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudKpi {
    Gdp,
    Treasury,
    DebtSpread,
    Credibility,
    Energy,
    Approval,
}

impl HudKpi {
    pub const ALL: [Self; 6] = [
        Self::Gdp,
        Self::Treasury,
        Self::DebtSpread,
        Self::Credibility,
        Self::Energy,
        Self::Approval,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gdp => "PIL",
            Self::Treasury => "Cassa",
            Self::DebtSpread => "Debito e spread",
            Self::Credibility => "Credibilità",
            Self::Energy => "Energia",
            Self::Approval => "Consenso",
        }
    }

    pub fn tab(self) -> UiTab {
        match self {
            Self::Gdp | Self::Treasury | Self::DebtSpread => UiTab::Economy,
            Self::Credibility | Self::Approval => UiTab::Politics,
            Self::Energy => UiTab::Energy,
        }
    }

    pub fn breakdown<'a>(
        self,
        breakdowns: &'a NationKpiBreakdowns,
        credibility: f64,
    ) -> std::borrow::Cow<'a, KpiBreakdown> {
        match self {
            Self::Gdp => std::borrow::Cow::Borrowed(&breakdowns.gdp),
            Self::Treasury => std::borrow::Cow::Borrowed(&breakdowns.treasury),
            Self::DebtSpread => std::borrow::Cow::Borrowed(&breakdowns.debt_spread),
            Self::Credibility => {
                let delta = credibility - crate::campaign::NEUTRAL_CREDIBILITY;
                let tone = if delta > 0.0 {
                    crate::economy::KpiTone::Positive
                } else if delta < 0.0 {
                    crate::economy::KpiTone::Negative
                } else {
                    crate::economy::KpiTone::Neutral
                };
                std::borrow::Cow::Owned(KpiBreakdown {
                    title: "Credibilità".into(),
                    summary_value: format!("{credibility:.0}/100"),
                    subtitle: "Fiducia istituzionale ed elettorale".into(),
                    factors: vec![
                        crate::economy::KpiFactor {
                            label: "Soglia neutra".into(),
                            delta: crate::campaign::NEUTRAL_CREDIBILITY,
                            formatted: format!("{:.0}", crate::campaign::NEUTRAL_CREDIBILITY),
                            tone: crate::economy::KpiTone::Neutral,
                        },
                        crate::economy::KpiFactor {
                            label: "Effetto su sondaggi ed elezioni".into(),
                            delta,
                            formatted: format!("{delta:+.0}"),
                            tone,
                        },
                    ],
                })
            }
            Self::Energy => std::borrow::Cow::Borrowed(&breakdowns.energy),
            Self::Approval => std::borrow::Cow::Borrowed(&breakdowns.approval),
        }
    }

    /// Plain-Italian educational explainer for the `?` button on each top HUD
    /// indicator so any player immediately understands what the KPI means and
    /// how to manage it in-game.
    pub fn beginner_guide(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Gdp => (
                "Cos'è il PIL (Prodotto Interno Lordo)?",
                "È il valore totale di tutto ciò che il Paese produce in un anno: fabbriche, servizi, commerci, turismo e tecnologia. La percentuale accanto (+ o -) indica se l'economia sta crescendo o andando in recessione.",
                "Consiglio: tasse troppo alte frenano il PIL; investimenti in istruzione, infrastrutture, ricerca ed energia a basso costo lo fanno crescere.",
            ),
            Self::Treasury => (
                "Cos'è la Cassa e il Bilancio Mensile?",
                "La Cassa è il denaro liquido subito disponibile nel tesoro dello Stato. Ogni mese entra il gettito fiscale ed escono spese pubbliche e interessi sul debito: se il saldo è negativo la cassa scende.",
                "Consiglio: tieni margine in cassa per costruire centrali elettriche, riforme e gestire emergenze senza finire in crisi finanziaria.",
            ),
            Self::DebtSpread => (
                "Cosa sono Debito/PIL e Spread?",
                "Il Debito/PIL confronta tutto il debito pubblico con la grandezza dell'economia (es. 135% = debito superiore a un anno di PIL). Lo Spread (in punti base) misura quanto i mercati si fidano del tuo Paese: più è alto (oltre 200), più interessi paghi ogni mese.",
                "Consiglio: riduci il deficit, fai crescere il PIL ed evita instabilità politica per far scendere lo Spread e risparmiare miliardi di interessi.",
            ),
            Self::Credibility => (
                "Cos'è la Credibilità?",
                "Misura l'affidabilità del tuo leadership presso elettori e istituzioni (da 0 a 100, soglia neutra 65). Non è una moneta da spendere, ma una conseguenza delle tue scelte.",
                "Consiglio: sopra 65 rafforza i sondaggi e il voto finale; evita sfiducie respinte, dossier azzardati o manovre incoerenti che la erodono.",
            ),
            Self::Energy => (
                "Cos'è la Copertura Energetica?",
                "Indica quanta elettricità producono le tue centrali (più eventuali importazioni) rispetto al fabbisogno di famiglie e industrie. Sotto il 100% ci sono carenze: le bollette schizzano, l'inflazione sale e le fabbriche rallentano.",
                "Consiglio: costruisci centrali nelle regioni con slot disponibili e bilancia rinnovabili con fonti stabili (nucleare, idro, gas).",
            ),
            Self::Approval => (
                "Cos'è il Consenso Popolare?",
                "È la percentuale di cittadini che approva l'operato del governo. Determina la tenuta della maggioranza in Parlamento, le elezioni e il rischio di scioperi o proteste.",
                "Consiglio: mantieni bollette basse, buoni servizi pubblici (sanità e pensioni) ed evita stangate fiscali improvvise o scandali nel gabinetto.",
            ),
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

/// Single source of truth for energy grid status thresholds across HUD, Stato,
/// and Energia (#135): `< 96%` Danger, `< 102%` Warn (amber), `>= 102%` Ok.
pub fn energy_chip_state(energy_reserve_ratio: f64) -> HudChipState {
    if energy_reserve_ratio < 0.96 {
        HudChipState::Danger
    } else if energy_reserve_ratio < 1.02 {
        HudChipState::Warn
    } else {
        HudChipState::Ok
    }
}

/// HUD chip state thresholds (unified across panels, #135, #275).
pub fn hud_chip_state(kpi: HudKpi, economy: &NationEconomy, credibility: f64) -> HudChipState {
    match kpi {
        HudKpi::Gdp => HudChipState::Neutral,
        HudKpi::Treasury => {
            if economy.treasury_b < 0.0 {
                HudChipState::Danger
            } else if economy.monthly_balance_b < -4.0 {
                HudChipState::Warn
            } else {
                HudChipState::Neutral
            }
        }
        HudKpi::DebtSpread => {
            if economy.spread_bps > 220.0 {
                HudChipState::Danger
            } else if economy.spread_bps > 150.0 {
                HudChipState::Warn
            } else {
                HudChipState::Neutral
            }
        }
        HudKpi::Credibility => {
            if credibility < 35.0 {
                HudChipState::Danger
            } else if credibility < 55.0 {
                HudChipState::Warn
            } else {
                HudChipState::Ok
            }
        }
        HudKpi::Energy => energy_chip_state(economy.energy_reserve_ratio),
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

/// Cached row data for the World tab so steady-state open frames do not
/// rebuild, format, and sort 173 nations every frame (#154).
#[derive(Clone, Debug)]
pub struct CachedWorldRow {
    pub iso: String,
    pub name: String,
    pub gdp_b: f64,
    pub meta_text: String,
    pub rel: i64,
    pub treaties: i64,
    pub at_war: bool,
    pub has_trade: bool,
    pub has_energy: bool,
    pub sanctioned: bool,
}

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
    /// Educational `?` guide popup opened on a top HUD KPI chip.
    pub hud_guide_kpi: Option<HudKpi>,
    /// Anchor rect for the educational `?` guide popup.
    pub hud_guide_anchor: Option<egui::Rect>,
    /// News tab category filter (`None` = Tutte).
    pub news_filter: Option<String>,
    /// News item highlighted & scrolled into view when clicked from the ticker (#146).
    pub highlighted_news_key: Option<(u32, String)>,
    pub scroll_to_highlighted_news: bool,
    /// Last news count seen when the player opened the News tab (for RailAlerts #136).
    pub seen_news_count: usize,
    /// Visible rows cap in the World list (`Mostra altre` adds `WORLD_PAGE`).
    pub world_limit: usize,
    /// Cached sorted rows and cache key for `draw_tab_world` (#154).
    pub cached_world_key: Option<String>,
    pub cached_world_rows: Vec<CachedWorldRow>,
    #[cfg(test)]
    pub world_rebuild_count: usize,
    /// Treaty armed for two-step revoke confirmation (shared inspector/negotiator).
    pub treaty_revoke_confirm: Option<String>,
    /// Target nation ISO armed for two-step war declaration confirmation (#138).
    pub war_declare_confirm: Option<String>,
    /// Same for a ceasefire (#193), a treaty (#201) and the return of a territory.
    pub peace_confirm: Option<String>,
    pub treaty_confirm: Option<TreatyTerm>,
    pub withdraw_confirm: Option<String>,
}

impl Default for WorldUiState {
    fn default() -> Self {
        Self {
            search: String::new(),
            filter: WorldFilter::default(),
            hovered_hud_kpi: None,
            hud_popover_rect: None,
            hud_chip_anchor: None,
            hud_guide_kpi: None,
            hud_guide_anchor: None,
            news_filter: None,
            highlighted_news_key: None,
            scroll_to_highlighted_news: false,
            seen_news_count: 0,
            world_limit: WORLD_PAGE,
            cached_world_key: None,
            cached_world_rows: Vec::new(),
            #[cfg(test)]
            world_rebuild_count: 0,
            treaty_revoke_confirm: None,
            war_declare_confirm: None,
            peace_confirm: None,
            treaty_confirm: None,
            withdraw_confirm: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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
    Sectors,
    Packages,
    Chains,
}

#[derive(Resource)]
pub struct EconomyUiState {
    pub sub_tab: EconomySubTab,
    pub draft: TaxManeuverDraft,
    /// Expected effects of the draft: one sentence per lever and one overall.
    effects: Option<EffectsCache>,
}

struct EffectsCache {
    day: u32,
    draft: TaxManeuverDraft,
    levers: Vec<(&'static str, String)>,
    total: String,
}

impl EconomyUiState {
    /// Recomputes the sentences only when the draft or the day changes.
    fn refresh_effects(
        &mut self,
        nation: &NationEconomy,
        market: &GlobalMarket,
        clock: &GameClock,
    ) {
        let changes = self.draft.changes(nation);
        if changes.is_empty() {
            self.effects = None;
            return;
        }
        if self
            .effects
            .as_ref()
            .is_some_and(|c| c.day == clock.day && c.draft == self.draft)
        {
            return;
        }
        let month = clock.month_index();
        let run = |list: &[crate::economy::TaxManeuverChange]| {
            crate::economy::expected_effects(nation, market, clock.day, month, list).sentence()
        };
        self.effects = Some(EffectsCache {
            day: clock.day,
            draft: self.draft.clone(),
            levers: changes
                .iter()
                .map(|change| (change.field, run(std::slice::from_ref(change))))
                .collect(),
            total: run(&changes),
        });
    }

    fn hint(&self, field: &str) -> Option<&str> {
        self.effects
            .as_ref()?
            .levers
            .iter()
            .find(|(key, _)| *key == field)
            .map(|(_, text)| text.as_str())
    }

    fn total_effects(&self) -> Option<&str> {
        self.effects.as_ref().map(|cache| cache.total.as_str())
    }
}

impl Default for EconomyUiState {
    fn default() -> Self {
        Self {
            sub_tab: EconomySubTab::Taxes,
            draft: TaxManeuverDraft::default(),
            effects: None,
        }
    }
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
            confirm_directive: None,
            expanded_ministries: Vec::new(),
            intel_report_target: "643".to_string(),
            last_intel_report: None,
        }
    }
}

enum GovAction {
    Appoint(Ministry, String),
    Dismiss(Ministry),
    Recruit(Option<Ministry>),
    Directive(CabinetDirectiveId),
    IntelReport(String),
    Scandal(String, ScandalChoice),
}

pub struct NationUiPlugin;

impl Plugin for NationUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<GameClock>()
            .init_resource::<ClockSpeed>()
            .init_resource::<MapMode>()
            .init_resource::<UiTab>()
            .init_resource::<InspectorTab>()
            .init_resource::<NewsLog>()
            .init_resource::<crate::nexus::NexusState>()
            .init_resource::<crate::rng::SimRng>()
            .init_resource::<StateUiState>()
            .init_resource::<GovernmentUiState>()
            .init_resource::<StartMenuState>()
            .init_resource::<WorldUiState>()
            .init_resource::<PoliticsUiState>()
            .init_resource::<EconomyUiState>()
            .init_resource::<PlantPlacementState>()
            .init_resource::<UiOverlayState>()
            .add_systems(Startup, refresh_saves_on_startup)
            .add_systems(Update, tick_ui_timers)
            .add_systems(
                Update,
                (
                    handle_shortcuts,
                    advance_continuous_time.run_if(in_state(PlayPhase::Running)),
                )
                    .chain()
                    .in_set(GameSet::Sim),
            )
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

fn refresh_saves_on_startup(
    mut overlay: ResMut<UiOverlayState>,
    mut focus: ResMut<NationFocus>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    overlay.refresh_saves();
    // Web StartScreen defaults to Italia (`menuNationIso = '380'`).
    if focus.selected.is_none() {
        focus.selected = Some(player_iso.to_string());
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
    phase: Res<State<PlayPhase>>,
    mut clock_speed: ResMut<ClockSpeed>,
    mut focus: ResMut<NationFocus>,
    mut overlay: ResMut<UiOverlayState>,
    mut gov_ui: ResMut<GovernmentUiState>,
    mut placement: ResMut<PlantPlacementState>,
    mut settings: ResMut<GameSettings>,
    events: Res<EventState>,
    mandate: Res<MandateState>,
    nexus: Res<crate::nexus::NexusState>,
    mut tab: ResMut<UiTab>,
    mut sfx: ResMut<SfxRequests>,
    player: Res<crate::economy::PlayerNation>,
    wars: Res<ActiveWars>,
) {
    let player_iso = player.iso();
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
        if placement.pending_kind.is_some() {
            sfx.play(SfxKind::UiClick);
            placement.pending_kind = None;
            return;
        }
        // A dialog hidden by a decision window is not the one Esc should close.
        let target = if decision_pending(&events, &mandate, &nexus, &wars) {
            EscModalTarget::None
        } else {
            esc_modal_target(&overlay, &gov_ui)
        };
        match target {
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
                if selected != player_iso {
                    sfx.play(SfxKind::UiClick);
                    focus.selected = Some(player_iso.to_string());
                    focus.hovered_province = None;
                    return;
                }
            }
            if overlay.drawer_open {
                sfx.play(SfxKind::UiClick);
                overlay.drawer_open = false;
                return;
            }
            if !decision_pending(&events, &mandate, &nexus, &wars) {
                overlay.open_pause(&mut clock_speed, &mut focus, &mut sfx);
            }
        }
        return;
    }

    let blocked = *phase != PlayPhase::Running
        || game_blocked_by_window(&overlay, &gov_ui, &events, &mandate, &nexus, &wars);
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
        let speed_keys = [
            (0u8, KeyCode::Digit0, KeyCode::Numpad0),
            (1, KeyCode::Digit1, KeyCode::Numpad1),
            (2, KeyCode::Digit2, KeyCode::Numpad2),
            (3, KeyCode::Digit3, KeyCode::Numpad3),
            (4, KeyCode::Digit4, KeyCode::Numpad4),
        ];
        for (digit, key, num) in speed_keys {
            if keys.just_pressed(key) || keys.just_pressed(num) {
                if let Some(speed) = speed_for_digit(digit) {
                    overlay.select_speed(&mut clock_speed, speed, &mut sfx);
                }
                return;
            }
        }
    }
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
}

mod actions;
mod clock;
mod council;
mod crisis;
mod drawer;
mod hud;
mod inspector;
mod labels;
mod map_controls;
mod plants;
mod rail;
mod session;
mod shell;
mod start;
mod tabs;
mod ticker;
mod tooltip;
mod war_windows;
mod widgets;

#[cfg(test)]
mod tests;

pub(crate) use actions::*;
pub(crate) use clock::*;
pub(crate) use council::*;
pub(crate) use crisis::*;
pub(crate) use drawer::*;
pub(crate) use hud::*;
pub(crate) use inspector::*;
pub(crate) use labels::*;
pub(crate) use map_controls::*;
pub(crate) use plants::*;
pub(crate) use rail::*;
pub(crate) use session::*;
pub(crate) use shell::*;
pub(crate) use start::*;
pub(crate) use tabs::*;
pub(crate) use ticker::*;
pub(crate) use tooltip::*;
pub(crate) use war_windows::*;
pub(crate) use widgets::*;
