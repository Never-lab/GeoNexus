use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    campaign::CampaignState,
    countries::{lat_lon_to_vec3, Nation, NationCentroid},
    diplomacy::DiplomacyState,
    economy::{advance_world, economy_for, world_isos, ClimateState, GlobalMarket, NationEconomy},
    economy::{player_iso, set_player_iso},
    events::{resolve_choice, EventState},
    game::{
        days_due, ClockSpeed, GameClock, GameSpeed, MapMode, MapView, PlayPhase,
        FEATURED_NATIONS, MAX_FRAME_SECS,
    },
    globe::GLOBE_RADIUS,
    intel::IntelState,
    mandate::{self, MandateState},
    news::NewsLog,
    picking::{NationFocus, ShellPointerBlock, UiRect},
    save::{read_save, save_path, write_save, NativeSave, SaveNotice},
    war::ActiveWars,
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
            .add_systems(Update, advance_continuous_time)
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShellState<'w> {
    phase: ResMut<'w, PlayPhase>,
    view: ResMut<'w, MapView>,
    focus: ResMut<'w, NationFocus>,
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
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_premultiplied(42, 51, 62, 245);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(22, 27, 34);
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(236, 231, 218));
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(154, 165, 177, 43));
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(170, 180, 192, 71));
        style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(200, 174, 116, 115));
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(5);
        style.visuals.panel_fill = egui::Color32::from_rgb(25, 31, 39);
        style.visuals.window_fill = egui::Color32::from_rgb(18, 23, 29);
        style.visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(200, 174, 116, 46);
        style.visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 174, 116));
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
            hud_chip(
                ui,
                "DATA",
                format!("{year:04}-{month:02}-{day:02}"),
                None,
            );
            if let Some(economy) = &player {
                hud_chip(ui, "NAZIONE", economy.name.clone(), None);
                hud_chip(ui, "PIL", format!("{:.0}", economy.gdp_b), None);
                // Soglie gia' usate altrove: cassa < 0 = scoperto (mandate.rs/fiscali),
                // energia < 1.0 carente e < 0.97 critica (events.rs),
                // spread > 140 warning e >= 165 danger (events.rs).
                let treasury_color = (economy.treasury_b < 0.0)
                    .then_some(crate::theme::ACCENT_CRIMSON);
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
                egui::RichText::new(map_mode.legend())
                    .color(crate::theme::TEXT_SECONDARY),
            );
        });
    });
    let rail = egui::Panel::left("nav-rail")
        .min_size(72.0)
        .max_size(72.0)
        .show(&mut root, |ui| {
            draw_tab_rail(ui, &mut tab);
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
                .show(ui, |ui| {
                    match active {
                        UiTab::State => draw_tab_state(
                            ui, focus, selected, &selected_economy, hovered, &mut world,
                        ),
                        UiTab::Government => draw_tab_government(
                            ui, selected, &mut world, &mut economies, &mut notice,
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
                            ui, selected, &mut clock, &mut world, &mut economies,
                            &mut notice, &mut news,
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
                        UiTab::War => {
                            draw_tab_war(ui, selected, &selected_economy, &world)
                        }
                        UiTab::Intelligence => draw_tab_intelligence(
                            ui,
                            selected,
                            &clock,
                            &mut world,
                            &mut economies,
                            &mut notice,
                        ),
                        UiTab::News => draw_tab_news(ui, &news),
                    }
                });
            ui.separator();
            draw_drawer_footer(ui, &mut clock, &mut world, &mut economies, &mut notice, &mut news);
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
                            egui::RichText::new("Nessuna notizia")
                                .color(crate::theme::TEXT_MUTED),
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
            ),
        }
    }
    Ok(())
}

/// Label mondo sul globo: painter puro (niente Area/widget), proiettate dal
/// centroide di ogni nazione candidata. Candidati: top 40 per PIL + giocatore
/// + selezionata/hoverata, deduplicati per iso. Culling emisfero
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
fn label_pos_visible(
    rect: &egui::Rect,
    block: &ShellPointerBlock,
    pos: egui::Pos2,
) -> bool {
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
fn map_label_font_size(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    rect: &egui::Rect,
) -> f32 {
    let (Ok(p0), Ok(p1)) = (
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 0.0, 0.01)),
        camera.world_to_viewport(cam_transform, Vec3::new(0.0, 1.0, 0.01)),
    ) else {
        return 11.0;
    };
    let px_per_unit = (p1 - p0).length();
    if px_per_unit <= 0.0 || rect.height() <= 0.0 {
        return 11.0;
    }
    let ortho_height = rect.height() / px_per_unit;
    (2640.0 / ortho_height).clamp(8.0, 15.0)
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
/// culling. World point from map.rs flat meshes: x=lon (wrapped to
/// [-180,180]), y=lat (positive north), nations at z=0, borders at z=0.005
/// (sea -0.02, graticule -0.01), so z=0.01 sits just above the countries.
/// Centroids come from the existing `NationCentroid` components (globe
/// entities carry them; map entities do not, and visibility does not remove
/// components). Same top-left `world_to_viewport` -> egui conversion as globe.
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
    let font_size = map_label_font_size(camera, cam_transform, &rect);
    let mut accepted: Vec<egui::Rect> = Vec::new();
    for iso in &wanted {
        let Some((name, (lat, lon))) = by_iso.get(iso) else {
            continue;
        };
        let world = Vec3::new(*lon, *lat, MAP_LABEL_Z);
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
                                egui::RichText::new(format!(
                                    "PIL {:.2} mld $",
                                    economy.gdp_b
                                ))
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
                                egui::RichText::new(format!(
                                    "Spread {:.2} pb",
                                    economy.spread_bps
                                ))
                                .color(secondary),
                            );
                            if let Some(bloc) = economy.bloc {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Blocco {}",
                                        bloc.label()
                                    ))
                                    .color(secondary),
                                );
                            }
                        }
                        None => {
                            ui.label(
                                egui::RichText::new("Economia non ancora portata")
                                    .color(secondary),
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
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
                ui.label(format!(
                    "Disoccupazione {:.2}%",
                    economy.unemployment_pct
                ));
                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                ui.label(format!(
                    "Saldo mese {:.2} mld $",
                    economy.monthly_balance_b
                ));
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
                ui, nation, selected_economy, clock, world, &mut economies, notice,
            );
        }
        InspectorTab::Intel => {
            draw_inspector_intel(ui, nation, clock, world, &mut economies, notice);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_inspector_diplomacy(
    ui: &mut egui::Ui,
    nation: &Nation,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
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
    let incoming: Vec<_> = world
        .4
        .proposals
        .iter()
        .filter(|proposal| {
            proposal.to_iso == player_iso() && proposal.from_iso == nation.iso_num
        })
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
                        &mut economies,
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
                        &mut economies,
                        &proposal.id,
                        false,
                    );
                }
            });
        }
    }
    if world.5.player_government {
        ui.separator();
        let target = nation.iso_num.clone();
        for action in crate::foreign::ForeignAction::ALL {
            if ui.button(action.title()).clicked() {
                notice.message = run_foreign_action(
                    &mut world.3,
                    &mut world.2,
                    &mut world.4,
                    &world.5,
                    &mut economies,
                    &target,
                    action,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_inspector_intel(
    ui: &mut egui::Ui,
    nation: &Nation,
    clock: &GameClock,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                        &mut economies,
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
                    notice.message = run_intel_assign(
                        &mut world.3,
                        &world.5,
                        &economies,
                        &target,
                        &id,
                    );
                }
            }
            if ui.button("Ripiega rete").clicked() {
                notice.message =
                    run_intel_exfil(&mut world.3, &world.5, &economies, &target);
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
                objective.title,
                objective.current,
                objective.target,
                objective.progress
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_government(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    if world.5.player_government && selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        if let Some(economy) = player_nation(&economies) {
            for ministry in [
                crate::cabinet::Ministry::Economy,
                crate::cabinet::Ministry::Foreign,
                crate::cabinet::Ministry::Defense,
                crate::cabinet::Ministry::Interior,
                crate::cabinet::Ministry::Energy,
                crate::cabinet::Ministry::Health,
                crate::cabinet::Ministry::Justice,
                crate::cabinet::Ministry::Intelligence,
            ] {
                let holder = economy
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(ministry))
                    .map(|person| person.id.clone())
                    .unwrap_or_else(|| "vacante".into());
                ui.horizontal(|ui| {
                    ui.label(format!("{}: {holder}", ministry.label()));
                    if ui.button(format!("Revoca {}", ministry.label())).clicked() {
                        notice.message = run_cabinet(
                            &world.5,
                            &mut economies,
                            Some(ministry),
                            None,
                        );
                    }
                });
            }
            let reserves: Vec<String> = economy
                .politicians
                .iter()
                .filter(|person| person.ministry.is_none())
                .map(|person| person.id.clone())
                .collect();
            for id in reserves {
                ui.label(&id);
                ui.horizontal(|ui| {
                    for ministry in [
                        crate::cabinet::Ministry::Economy,
                        crate::cabinet::Ministry::Foreign,
                        crate::cabinet::Ministry::Defense,
                        crate::cabinet::Ministry::Interior,
                        crate::cabinet::Ministry::Energy,
                        crate::cabinet::Ministry::Health,
                        crate::cabinet::Ministry::Justice,
                        crate::cabinet::Ministry::Intelligence,
                    ] {
                        if ui.button(ministry.label()).clicked() {
                            notice.message = run_cabinet(
                                &world.5,
                                &mut economies,
                                Some(ministry),
                                Some(id.clone()),
                            );
                        }
                    }
                });
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_economy(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    match selected {
        Some(_) => match selected_economy {
            Some(economy) => {
                                ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                                ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                                ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                                ui.label(format!(
                                    "Disoccupazione {:.2}%",
                                    economy.unemployment_pct
                                ));
                                ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                                ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                                ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                                ui.label(format!(
                                    "Saldo mese {:.2} mld $",
                                    economy.monthly_balance_b
                                ));
            }
            None => {
                ui.label("Economia non ancora portata");
            }
        },
        None => {
            ui.label("Nessuna nazione selezionata");
        }
    }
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
                            &world.0,
                            &world.2,
                            &world.4,
                            &world.5,
                            &clock,
                            &mut economies,
                            field,
                            delta,
                            tax,
                        );
                    }
                }
            }
        }
        ui.horizontal(|ui| {
            if ui.button("IRPEF +1").clicked() {
                notice.message = run_fiscal(
                    &world.0,
                    &world.2,
                    &world.4,
                    &world.5,
                    &clock,
                    &mut economies,
                    "income",
                    1.0,
                    true,
                );
            }
            if ui.button("Sanita +0.2").clicked() {
                notice.message = run_fiscal(
                    &world.0,
                    &world.2,
                    &world.4,
                    &world.5,
                    &clock,
                    &mut economies,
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                        &world.0,
                        &world.2,
                        &world.4,
                        &world.5,
                        &clock,
                        &mut economies,
                        kind,
                    );
                }
            }
        });
        if let Some(economy) = player_nation(&economies) {
            let lines = economy.plant_lines();
            for (index, line) in lines.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(line);
                    if ui.button(format!("Dismetti {index}")).clicked() {
                        notice.message = run_decommission(
                            &world.0,
                            &world.2,
                            &world.4,
                            &world.5,
                            &clock,
                            &mut economies,
                            index,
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                notice.message =
                    run_campaign_action(&mut world.5, &clock, &mut economies, action);
            }
        }
        if world.5.player_government && ui.button("Elezioni anticipate").clicked() {
            notice.message = run_snap_election(&mut world.5, &clock, &mut economies);
        }
        if !world.5.player_government {
            for action in crate::politics::OppositionAction::ALL {
                if ui.button(action.title()).clicked() {
                    notice.message = run_opposition_action(
                        &mut world.5,
                        &clock,
                        &mut economies,
                        action,
                    );
                }
            }
        }
    }
    if world.5.player_government && selected.is_some_and(|nation| nation.iso_num == player_iso()) {
        ui.separator();
        let active = player_nation(&economies)
            .map(|nation| nation.law_ids.clone())
            .unwrap_or_default();
        for law in crate::laws::catalog() {
            if active.iter().any(|id| id == law.id) {
                ui.label(format!("In vigore: {}", law.title));
                continue;
            }
            if ui.button(format!("Proponi {}", law.title)).clicked() {
                propose_player_law(&world.5, &mut economies, law.id);
                if let Some(nation) = player_nation(&economies) {
                    let had_outcome = world.7.outcome.is_some();
                    mandate::evaluate(
                        &mut world.7,
                        &nation,
                        &world.5,
                        clock.day,
                        clock.is_month_end(),
                    );
                    push_outcome_if_new(news, &world, had_outcome, clock.day);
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                        &clock,
                        &mut economies,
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
                        &clock,
                        &mut economies,
                        &proposal.id,
                        false,
                    );
                }
            });
        }
    }
    // Azioni estere sulla selezione: sub-tab Diplomacy dell'inspector.
}

fn draw_tab_war(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    selected_economy: &Option<NationEconomy>,
    world: &WorldResources,
) {
    match selected {
        Some(nation) => match selected_economy {
            Some(economy) => {
                ui.label(format!("Logoramento {:.2}", economy.war_exhaustion));
                ui.label(format!(
                    "Forze {:.2} / {:.2} / {:.2}",
                    economy.forces.land, economy.forces.air, economy.forces.sea
                ));
                if economy.occupied {
                    ui.label(format!("Occupata da {}", economy.controller_iso));
                }
                if let Some(war) = world.2.involves(&nation.iso_num) {
                    let foe = if war.attacker == nation.iso_num {
                        war.defender.as_str()
                    } else {
                        war.attacker.as_str()
                    };
                    ui.label(format!(
                        "Fronte vs {foe}: {:.2}  intensità {:.2}",
                        war.attacker_progress, war.intensity
                    ));
                } else {
                    ui.label("Nessun fronte attivo per questa nazione");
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
}

#[allow(clippy::too_many_arguments)]
fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    // Operazioni intel sulla selezione estera: sub-tab Intel dell'inspector.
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
                        notice.message = run_intel_budget(
                            &mut world.3,
                            &world.5,
                            &economies,
                            level,
                        );
                    }
                }
            });
            ui.horizontal(|ui| {
                for posture in crate::intel::Posture::ALL {
                    if ui.button(posture.label()).clicked() {
                        notice.message = run_intel_posture(
                            &mut world.3,
                            &world.5,
                            &economies,
                            posture,
                        );
                    }
                }
                if ui.button("Rastrella").clicked() {
                    notice.message = run_intel_sweep(
                        &mut world.3,
                        &world.5,
                        &clock,
                        &mut economies,
                    );
                }
                if ui.button("Recluta").clicked() {
                    notice.message = run_intel_recruit(
                        &mut world.3,
                        &world.5,
                        &clock,
                        &mut economies,
                    );
                }
            });
        }
    }
}

fn draw_tab_news(ui: &mut egui::Ui, news: &NewsLog) {
    if news.items.is_empty() {
        ui.label(
            egui::RichText::new("Nessuna notizia registrata")
                .color(crate::theme::TEXT_MUTED),
        );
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                    run_pending_choice(world, clock, &mut economies, &choice.id, news);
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
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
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
                acknowledge_player(&mut world.7, &mut economies);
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
    mut clock: &mut GameClock,
    world: &mut WorldResources,
    mut economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
) {
    ui.horizontal(|ui| {
        let blocked = time_blocked(world);
        if ui.button("Avanza giorno").clicked() && !blocked {
            advance_one_day(&mut clock, world, &mut economies, news);
        }
        if ui.button("Avanza mese").clicked() && !blocked {
            loop {
                advance_one_day(&mut clock, world, &mut economies, news);
                if clock.is_month_end() || time_blocked(world) {
                    break;
                }
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Salva").clicked() {
            let snapshot = NativeSave::capture(
                &clock, &world.0, &world.1, &world.2, &world.3, &world.4, &world.5,
                &world.6, &world.7, news, &economies,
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
                        &mut clock,
                        &mut world.0,
                        &mut world.1,
                        &mut world.2,
                        &mut world.3,
                        &mut world.4,
                        &mut world.5,
                        &mut world.6,
                        &mut world.7,
                        news,
                        &mut economies,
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

fn draw_tab_rail(ui: &mut egui::Ui, tab: &mut UiTab) {
    ui.vertical(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(2.0, 6.0);
        for candidate in UiTab::ALL {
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
            let text = egui::RichText::new(candidate.short())
                .size(10.0)
                .color(if active {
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
fn hud_chip(
    ui: &mut egui::Ui,
    label: &str,
    value: String,
    accent: Option<egui::Color32>,
) {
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

fn run_foreign_action(
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    action: crate::foreign::ForeignAction,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::foreign::act(
        action,
        intel,
        wars,
        diplomacy,
        &mut nations,
        target,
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
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    ministry: Option<crate::cabinet::Ministry>,
    politician_id: Option<String>,
) -> String {
    let Some(ministry) = ministry else {
        return "Dicastero assente".into();
    };
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            let result = if let Some(id) = politician_id {
                crate::cabinet::appoint(&mut economy, ministry, &id, campaign.player_government)
            } else {
                crate::cabinet::dismiss(&mut economy, ministry, campaign.player_government)
            };
            return match result {
                Ok(message) | Err(message) => message,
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
    );
    let had_outcome = world.7.outcome.is_some();
    if let Some(nation) = player_nation(economies) {
        mandate::evaluate(&mut world.7, &nation, &world.5, clock.day, clock.is_month_end());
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
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    advance_world(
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
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}
