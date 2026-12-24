use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    cabinet::{self, CabinetDirectiveId, Ministry, MissionMinistry, ScandalChoice},
    campaign::CampaignState,
    countries::{lat_lon_to_vec3, Nation, NationCentroid},
    diplomacy::DiplomacyState,
    economy::{advance_world, economy_for, world_isos, ClimateState, GlobalMarket, NationEconomy},
    economy::{player_iso, set_player_iso},
    events::{resolve_choice, EventState},
    game::{
        days_due, ClockSpeed, GameClock, GameSpeed, MapMode, MapView, PlayPhase, FEATURED_NATIONS,
        MAX_FRAME_SECS,
    },
    globe::GLOBE_RADIUS,
    intel::IntelState,
    mandate::{self, MandateState},
    news::NewsLog,
    picking::{NationFocus, ShellPointerBlock, UiRect},
    politicians::{ministry_meta, trait_meta},
    save::{read_save, save_path, write_save, NativeSave, SaveNotice},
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
            .add_systems(Update, advance_continuous_time)
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShellState<'w> {
    phase: ResMut<'w, PlayPhase>,
    view: ResMut<'w, MapView>,
    focus: ResMut<'w, NationFocus>,
    gov_ui: ResMut<'w, GovernmentUiState>,
    provinces: Option<Res<'w, crate::map::ProvinceLabels>>,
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
) -> Result {
    // §4: apply egui style each frame before panels
    let ctx = contexts.ctx_mut()?;
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        // spacing button_padding = (13,8), item_spacing.x = 7
        style.spacing.button_padding = egui::vec2(13.0, 8.0);
        style.spacing.item_spacing = egui::vec2(7.0, 4.0);
        // visuals.widgets inativa/hovered/active = base .btn
        // fill/border/text + corner_radius = 5
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 38, 47);
        style.visuals.widgets.hovered.bg_fill =
            egui::Color32::from_rgba_premultiplied(42, 51, 62, 245);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(22, 27, 34);
        style.visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.active.fg_stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_premultiplied(154, 165, 177, 43),
        );
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_premultiplied(170, 180, 192, 71),
        );
        style.visuals.widgets.active.bg_stroke = egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_premultiplied(200, 174, 116, 115),
        );
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(5);
        style.visuals.panel_fill = egui::Color32::from_rgb(25, 31, 39);
        style.visuals.window_fill = egui::Color32::from_rgb(18, 23, 29);
        style.visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(200, 174, 116, 46);
        style.visuals.selection.stroke =
            egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 174, 116));
    });
    // ensure z-order: hud 20, drawer 25 (set via block rects below)
    let phase = &mut shell.phase;
    let view = &mut shell.view;
    let focus = &mut shell.focus;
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
        *block = ShellPointerBlock::default();
        draw_menu(
            ctx,
            focus,
            phase,
            view,
            &mut clock,
            &mut world,
            &mut economies,
            &mut notice,
            &mut news,
        );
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
            ui.horizontal(|ui| {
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
                    draw_speed_controls(ui, &mut time_speed);
                });
            });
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
            draw_tab_rail(ui, &mut tab, gov_warning);
        });
    let panel = egui::Panel::left("command")
        .min_size(500.0)
        .max_size(500.0)
        .show(&mut root, |ui| {
            let active = *tab;
            ui.label(
                egui::RichText::new(active.title())
                    .size(16.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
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
                    ),
                    UiTab::World => draw_tab_world(
                        ui,
                        selected,
                        &selected_economy,
                        &clock,
                        &mut world,
                        &mut economies,
                        &mut notice,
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
            );
        });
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
    block.inspector = inspector.as_ref().map(|resp| ui_rect(resp.response.rect));
    block.hud = Some(ui_rect(hud.response.rect));
    block.dock = Some(ui_rect(dock.response.rect));
    block.panel = Some(ui_rect(panel.response.rect));
    block.rail = Some(ui_rect(rail.response.rect));
    draw_hover_tooltip(ctx, hovered, hovered_economy.as_ref(), &world.3, &block);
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
    // Nation labels: only in-game (never menu). Globe and flat map share
    // candidates/gating/style; only the world point and hemisphere culling differ.
    if **phase == PlayPhase::Running {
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

/// Tooltip cursore sulla nazione hoverata. Niente input: Area su layer
/// Tooltip, non interagibile e senza sense. Le metriche sono le stesse gia'
/// mostrate per le nazioni in HUD/tab Economia/tab Energia/inspector Diplomacy.
fn draw_hover_tooltip(
    ctx: &egui::Context,
    nation: Option<&Nation>,
    economy: Option<&NationEconomy>,
    intel: &IntelState,
    block: &ShellPointerBlock,
) {
    let Some(nation) = nation else {
        return;
    };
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
    const H: f32 = 160.0;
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
                    );
                }
            });
        }
    }
    let government = world.5.player_government;
    let target = nation.iso_num.clone();
    let player_iso = player_iso();
    let player_cp = player_nation(economies)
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
    for action in crate::foreign::ForeignAction::ALL {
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
    match selected {
        Some(nation) if nation.iso_num != player_iso() => {
            // Label economiche estere: spostate nell'inspector (sub-tab Overview).
            ui.label(format!("{} ({})", nation.name, nation.iso_num));
            ui.label("Dettagli nell'inspector a destra.");
        }
        Some(nation) => {
            ui.label(format!("{} ({})", nation.name, nation.iso_num));
            match selected_economy {
                Some(economy) => {
                    ui.label(format!(
                        "Ricerca {:.1} / {:.1} / {:.1}",
                        economy.research[0], economy.research[1], economy.research[2]
                    ));
                }
                None => {
                    ui.label("Economia non ancora portata");
                }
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
    if selected.is_some_and(|nation| nation.iso_num == player_iso()) {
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

/// Deterministic procedural portrait painted from `PortraitSpec` (web
/// `PoliticianPortrait` colors/glasses/beard/hair style/age lines).
fn draw_politician_portrait(ui: &mut egui::Ui, person: &crate::cabinet::Politician, size: f32) {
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
    let Some(player_index) = nations
        .iter()
        .position(|nation| nation.iso_num == player_iso())
    else {
        return "Nazione non trovata".into();
    };
    let Some(target_index) = nations
        .iter()
        .position(|nation| nation.iso_num == target_iso)
    else {
        return "Nazione di destinazione non trovata.".into();
    };
    let mut player = nations[player_index].clone();
    let mut target = nations[target_index].clone();
    let result = cabinet::send_ministerial_mission(
        &mut player,
        &mut target,
        intel,
        wars,
        mission,
        campaign.player_government,
        day,
    );
    let message = match result {
        Ok((message, drafts)) => {
            news.push_drafts(&drafts);
            message
        }
        Err(message) => message,
    };
    if player_index == target_index {
        return message;
    }
    nations[player_index] = player;
    nations[target_index] = target;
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
fn draw_tab_economy(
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
                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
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
        if let Some(economy) = selected_economy {
            for (label, current, range, field, tax) in [
                ("IRPEF", economy.income_tax(), 10.0..=55.0, "income", true),
                ("IVA", economy.vat_tax(), 5.0..=30.0, "vat", true),
                (
                    "Sanita",
                    economy.budget_healthcare(),
                    1.0..=14.0,
                    "healthcare",
                    false,
                ),
            ] {
                let mut value = current;
                let response = ui.add_sized(
                    [220.0, 20.0],
                    egui::Slider::new(&mut value, range).text(label),
                );
                if response.drag_stopped() {
                    let delta = value - current;
                    if delta.abs() > 1e-9 {
                        notice.message = run_fiscal(
                            &world.0, &world.2, &world.4, &world.5, clock, economies, field, delta,
                            tax,
                        );
                    }
                }
            }
        }
        ui.horizontal(|ui| {
            if ui.button("IRPEF +1").clicked() {
                notice.message = run_fiscal(
                    &world.0, &world.2, &world.4, &world.5, clock, economies, "income", 1.0, true,
                );
            }
            if ui.button("Sanita +0.2").clicked() {
                notice.message = run_fiscal(
                    &world.0,
                    &world.2,
                    &world.4,
                    &world.5,
                    clock,
                    economies,
                    "healthcare",
                    0.2,
                    false,
                );
            }
        });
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

#[allow(clippy::too_many_arguments)]
fn draw_tab_politics(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    if selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        ui.separator();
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
                    notice.message = run_opposition_action(&mut world.5, clock, economies, action);
                }
            }
        }
    }
    opposition_notice(ui, world.5.player_government);
    if world.5.player_government && selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        ui.separator();
        let active = player_nation(economies)
            .map(|nation| nation.law_ids.clone())
            .unwrap_or_default();
        for law in crate::laws::catalog() {
            if active.iter().any(|id| id == law.id) {
                ui.label(format!("In vigore: {}", law.title));
                continue;
            }
            if ui.button(format!("Proponi {}", law.title)).clicked() {
                propose_player_law(&world.5, economies, law.id);
                if let Some(nation) = player_nation(economies) {
                    let had_outcome = world.7.outcome.is_some();
                    mandate::evaluate(
                        &mut world.7,
                        &nation,
                        &world.5,
                        clock.day,
                        clock.is_month_end(),
                    );
                    push_outcome_if_new(news, world, had_outcome, clock.day);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_world(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    _notice: &mut SaveNotice,
) {
    // Blocco/relazioni della selezione estera: sub-tab Diplomacy dell'inspector.
    // Qui resta solo il blocco se la selezione e' il giocatore.
    if selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        if let Some(economy) = selected_economy {
            if let Some(bloc) = economy.bloc {
                ui.label(format!("Blocco {}", bloc.label()));
            }
        }
    }
    let foreign_iso = selected
        .filter(|nation| nation.iso_num != player_iso())
        .map(|nation| nation.iso_num.as_str());
    let incoming: Vec<_> = world
        .4
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso())
        // Proposte dalla selezione estera: sub-tab Diplomacy dell'inspector.
        .filter(|proposal| foreign_iso.is_none_or(|iso| proposal.from_iso != iso))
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
                    );
                }
            });
        }
    }
    // Azioni estere sulla selezione: sub-tab Diplomacy dell'inspector.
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

/// Modale crisi: stesso rendering/handler del vecchio blocco nel tab Politica.
/// Niente `.open(..)`: in egui 0.36 la X compare solo con `open`, quindi
/// finche' `pending` esiste la modale resta (niente closable=false in API).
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
    egui::Window::new(&pending.title)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            ui.label(&pending.description);
            for choice in &pending.choices {
                if ui.button(&choice.label).clicked() {
                    run_pending_choice(world, clock, economies, &choice.id, news);
                }
                ui.label(&choice.preview);
            }
        });
}

/// Modale esito mandato: stesso testo/bottone del vecchio blocco nel tab Stato.
/// Come sopra, niente `.open(..)` => niente pulsante di chiusura.
fn draw_outcome_modal(
    ctx: &egui::Context,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    let Some(outcome) = world.7.outcome.clone() else {
        return;
    };
    egui::Window::new("Esito mandato")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            ui.label(&outcome);
            if ui.button("Continua").clicked() {
                acknowledge_player(&mut world.7, economies);
            }
        });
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
) {
    ui.horizontal(|ui| {
        let blocked = time_blocked(world);
        if ui.button("Avanza giorno").clicked() && !blocked {
            advance_one_day(clock, world, economies, news);
        }
        if ui.button("Avanza mese").clicked() && !blocked {
            loop {
                advance_one_day(clock, world, economies, news);
                if clock.is_month_end() || time_blocked(world) {
                    break;
                }
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Salva").clicked() {
            let snapshot = NativeSave::capture(
                clock, &world.0, &world.1, &world.2, &world.3, &world.4, &world.5, &world.6,
                &world.7, news, economies,
            );
            notice.message = match write_save(&save_path(), &snapshot) {
                Ok(()) => "Salvato".into(),
                Err(err) => format!("Salvataggio fallito: {err}"),
            };
        }
        if ui.button("Carica").clicked() {
            notice.message = match read_save(&save_path()) {
                Ok(save) => {
                    match save.apply(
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
                        Ok(()) => "Caricato".into(),
                        Err(err) => format!("Caricamento fallito: {err}"),
                    }
                }
                Err(err) => format!("Caricamento fallito: {err}"),
            };
        }
    });
    if !notice.message.is_empty() {
        ui.label(&notice.message);
    }
}

fn draw_tab_rail(ui: &mut egui::Ui, tab: &mut UiTab, gov_warning: bool) {
    ui.vertical(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(2.0, 6.0);
        for candidate in UiTab::ALL {
            let active = *tab == candidate;
            let warning = gov_warning && candidate == UiTab::Government;
            let fill = if active {
                crate::theme::SELECTED_BG
            } else {
                crate::theme::BUTTON_BG
            };
            let stroke = egui::Stroke::new(
                1.0,
                if warning {
                    crate::theme::ACCENT_CRIMSON
                } else if active {
                    crate::theme::BORDER_STRONG
                } else {
                    crate::theme::BORDER_SUBTLE
                },
            );
            let label = if warning {
                format!("{}!", candidate.short())
            } else {
                candidate.short().to_string()
            };
            let text = egui::RichText::new(label).size(10.0).color(if warning {
                egui::Color32::from_rgb(240, 184, 184)
            } else if active {
                crate::theme::SELECTED_TEXT
            } else {
                crate::theme::TEXT_SECONDARY
            });
            if ui
                .add_sized(
                    [58.0, 36.0],
                    egui::Button::new(text).fill(fill).stroke(stroke),
                )
                .clicked()
            {
                *tab = candidate;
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
fn draw_speed_controls(ui: &mut egui::Ui, time_speed: &mut ClockSpeed) {
    ui.horizontal(|ui| {
        for candidate in GameSpeed::ALL {
            let active = time_speed.speed == candidate;
            let width = if candidate == GameSpeed::Paused {
                52.0
            } else {
                36.0
            };
            let text = egui::RichText::new(candidate.label())
                .size(11.0)
                .strong()
                .color(if active {
                    crate::theme::SELECTED_TEXT
                } else {
                    crate::theme::TEXT_SECONDARY
                });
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
            if ui
                .add_sized(
                    [width, 36.0],
                    egui::Button::new(text).fill(fill).stroke(stroke),
                )
                .clicked()
            {
                time_speed.set_speed(candidate);
            }
        }
    });
}

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect {
        min: Vec2::new(rect.min.x, rect.min.y),
        max: Vec2::new(rect.max.x, rect.max.y),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_menu(
    ctx: &egui::Context,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    egui::Window::new("Nuova partita")
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading("GeoNexus 2026");
            ui.label("Scegli la nazione sul globo o dalla lista, poi avvia.");
            ui.separator();
            for iso in FEATURED_NATIONS {
                let name = crate::economy::nation_name(iso).unwrap_or(iso);
                let selected = focus.selected.as_deref() == Some(iso);
                if ui.selectable_label(selected, name).clicked() {
                    focus.selected = Some(iso.to_string());
                }
            }
            ui.separator();
            let picked = focus.selected.clone();
            match picked.as_deref() {
                Some(iso) => {
                    let economy = economies
                        .iter()
                        .find(|(nation, _)| nation.iso_num == iso)
                        .map(|(_, economy)| economy.clone())
                        .or_else(|| economy_for(iso));
                    if let Some(economy) = economy {
                        ui.label(format!(
                            "{}  debito {:.1}%  energia {:.0}%  spread {:.0}",
                            economy.name,
                            economy.debt_to_gdp_pct,
                            economy.energy_reserve_ratio * 100.0,
                            economy.spread_bps
                        ));
                    }
                    if ui.button("Inizia").clicked() {
                        begin_run(iso, focus, phase, view, world, economies);
                    }
                }
                None => {
                    ui.label("Nessuna nazione selezionata");
                }
            }
            if save_path().exists() && ui.button("Carica").clicked() {
                notice.message = match read_save(&save_path()) {
                    Ok(save) => match save.apply(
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
                            *phase = PlayPhase::Running;
                            *view = MapView::Map;
                            focus.selected = Some(player_iso().to_string());
                            "Caricato".into()
                        }
                        Err(err) => format!("Caricamento fallito: {err}"),
                    },
                    Err(err) => format!("Caricamento fallito: {err}"),
                };
            }
            if !notice.message.is_empty() {
                ui.label(&notice.message);
            }
        });
}

fn begin_run(
    iso: &str,
    focus: &mut NationFocus,
    phase: &mut PlayPhase,
    view: &mut MapView,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) {
    if !set_player_iso(iso) {
        return;
    }
    for (_, mut economy) in economies.iter_mut() {
        crate::economy::reseat_player_party(&mut economy, iso);
    }
    let nations: Vec<NationEconomy> = if economies.iter().next().is_some() {
        economies
            .iter()
            .map(|(_, economy)| economy.clone())
            .collect()
    } else {
        world_isos().filter_map(economy_for).collect()
    };
    crate::diplomacy::reseat_opening(&mut world.4, &world.3, &world.2, &nations);
    crate::war::allocate_player_fronts(&mut world.2, iso);
    focus.selected = Some(iso.to_string());
    *phase = PlayPhase::Running;
    // Wave 2: start on globe with ships visible (per spec visualization)
    *view = MapView::Globe;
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
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let _ = crate::diplomacy::respond(
        diplomacy,
        intel,
        wars,
        &mut nations,
        clock.day,
        campaign.player_government,
        proposal_id,
        accept,
    );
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
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let result = crate::foreign::act(
        action,
        intel,
        wars,
        diplomacy,
        &mut nations,
        target,
        campaign.player_government,
        day,
    );
    if result.is_ok() {
        let item = match action {
            crate::foreign::ForeignAction::DeclareWar => {
                Some(crate::foreign::declare_war_news(day, player_iso(), target))
            }
            crate::foreign::ForeignAction::ProposePeace => {
                Some(crate::foreign::peace_news(day, player_iso(), target))
            }
            _ => None,
        };
        if let Some(item) = item {
            news.push_draft(&item);
        }
    }
    let message = match result {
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
    action: crate::politics::OppositionAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match crate::politics::perform_opposition(
                &mut economy,
                campaign,
                clock.day,
                action,
            ) {
                Ok(message) | Err(message) => message,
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

fn propose_player_law(
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    law_id: &str,
) {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            let _ = crate::laws::propose(&mut economy, campaign.player_government, law_id, false);
            break;
        }
    }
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
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
    mut world: WorldResources,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut news: ResMut<NewsLog>,
) {
    if *phase != PlayPhase::Running || time_blocked(&world) {
        return;
    }
    let delta = time.delta_secs().min(MAX_FRAME_SECS);
    let (days, carry) = days_due(delta, time_speed.speed, time_speed.carry_secs);
    time_speed.carry_secs = carry;
    for _ in 0..days {
        advance_one_day(&mut clock, &mut world, &mut economies, &mut news);
        if time_blocked(&world) {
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
