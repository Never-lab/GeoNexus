use bevy::{
    picking::{hover::HoverMap, pointer::PointerId},
    prelude::*,
    window::PrimaryWindow,
};
use bevy_egui::input::EguiWantsInput;

use crate::audio::{SfxKind, SfxRequests};
use crate::camera::MapCamera;
use crate::countries::{Nation, NationPaint};
use crate::economy::NationEconomy;
use crate::game::{MapView, PlayPhase};
use crate::globe::{PlantMarker, PlantMarkerInfo};
use crate::map::{inverse_miller_y, wrap_lon, ProvinceIndex};

/// Web `cam.zoom >= 1.35` mapped to the native orthographic height
/// (`229.36 / 1.35 ≈ 170`, see `map::flat_y_range`).
pub const PROVINCE_HOVER_MAX_HEIGHT: f32 = 170.0;
/// Web hover highlight gate: `cam.zoom >= 2.2` -> `229.36 / 2.2 ≈ 104.2`.
pub const PROVINCE_HIGHLIGHT_MAX_HEIGHT: f32 = 104.0;
const MAX_PROVINCE_LAT: f64 = 84.0;

const CLICK_DRAG_LIMIT: f32 = 6.0;
pub const HOVER_FACTOR: f32 = 1.18;
const SELECTED_BRASS_MIX: f32 = 0.25;
const SELECTED_BRASS: [f32; 3] = [200.0 / 255.0, 174.0 / 255.0, 116.0 / 255.0];

pub struct PickingPlugin;

impl Plugin for PickingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NationFocus>()
            .init_resource::<DragDistance>()
            .init_resource::<ShellPointerBlock>()
            .init_resource::<HoveredPlantMarker>()
            .add_systems(
                Update,
                (
                    track_drag_distance,
                    attach_nation_picking,
                    attach_plant_marker_picking,
                    clear_hover_over_ui,
                    update_hovered_nation,
                    update_hovered_province,
                    refresh_nation_look,
                    update_window_title,
                )
                    .chain(),
            )
            .add_observer(clear_selection_on_ocean_click);
    }
}

/// Hovered globe power-plant marker (tooltip type + GW).
#[derive(Resource, Default)]
pub struct HoveredPlantMarker {
    pub entity: Option<Entity>,
    pub info: Option<PlantMarkerInfo>,
}

impl HoveredPlantMarker {
    pub fn clear(&mut self) {
        self.entity = None;
        self.info = None;
    }
}

#[derive(Resource, Default)]
pub struct NationFocus {
    pub hovered: Option<String>,
    pub hovered_province: Option<String>,
    pub hovered_province_index: Option<usize>,
    pub selected: Option<String>,
}

/// Play-shell rects in logical pixels. The play panels are drawn on a second
/// background `Ui`, so egui does not treat the pointer as over them.
#[derive(Resource, Default, Clone, Copy)]
pub struct ShellPointerBlock {
    pub hud: Option<UiRect>,
    pub dock: Option<UiRect>,
    pub panel: Option<UiRect>,
    pub rail: Option<UiRect>,
    pub inspector: Option<UiRect>,
    pub ticker: Option<UiRect>,
    /// A modal (Pause/Settings/SaveLoad/crisis/outcome) is open: block the
    /// whole viewport so clicks/scrolls/hover never reach the map.
    pub modal_open: bool,
}

#[derive(Clone, Copy)]
pub struct UiRect {
    pub min: Vec2,
    pub max: Vec2,
}

impl UiRect {
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }
}

pub fn shell_blocks_pointer(
    egui: &EguiWantsInput,
    block: &ShellPointerBlock,
    window: Option<&Window>,
) -> bool {
    if block.modal_open || egui.wants_any_pointer_input() {
        return true;
    }
    let Some(cursor) = window.and_then(Window::cursor_position) else {
        return false;
    };
    [
        block.hud,
        block.dock,
        block.panel,
        block.rail,
        block.inspector,
        block.ticker,
    ]
    .into_iter()
    .flatten()
    .any(|rect| rect.contains(cursor))
}

#[derive(Resource, Default)]
struct DragDistance {
    pixels: f32,
    down_pos: Option<Vec2>,
    last_pos: Option<Vec2>,
}

#[derive(Component)]
pub struct Ocean;

/// Clears nation/province hover (web `clearHover`): used on pointer down,
/// wheel zoom, map drag and Map/Globe switches (issue #29 tooltip stickiness).
pub fn clear_map_hover(focus: &mut NationFocus) {
    focus.hovered = None;
    focus.hovered_province = None;
    focus.hovered_province_index = None;
}

fn track_drag_distance(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut drag: ResMut<DragDistance>,
    mut focus: ResMut<NationFocus>,
    mut hovered_plant: ResMut<HoveredPlantMarker>,
) {
    let cursor = windows.iter().next().and_then(Window::cursor_position);
    if mouse_buttons.just_pressed(MouseButton::Left) {
        drag.pixels = 0.0;
        drag.down_pos = cursor;
        drag.last_pos = cursor;
        clear_map_hover(&mut focus);
        hovered_plant.clear();
    }
    if mouse_buttons.pressed(MouseButton::Left) || mouse_buttons.just_released(MouseButton::Left) {
        drag.pixels += mouse_motion.delta.length();
        if let Some(pos) = cursor {
            if let Some(prev) = drag.last_pos {
                let step = pos.distance(prev);
                if step > mouse_motion.delta.length() {
                    drag.pixels += step - mouse_motion.delta.length();
                }
            }
            if let Some(start) = drag.down_pos {
                drag.pixels = drag.pixels.max(pos.distance(start));
            }
            drag.last_pos = Some(pos);
        }
    }
    if mouse_buttons.just_released(MouseButton::Left) {
        drag.down_pos = None;
        drag.last_pos = None;
    }
}

fn attach_nation_picking(mut commands: Commands, nations: Query<Entity, Added<Nation>>) {
    for entity in &nations {
        commands.entity(entity).observe(on_nation_click);
    }
}

fn attach_plant_marker_picking(mut commands: Commands, markers: Query<Entity, Added<PlantMarker>>) {
    for entity in &markers {
        commands
            .entity(entity)
            .observe(on_plant_marker_over)
            .observe(on_plant_marker_out);
    }
}

fn on_plant_marker_over(
    over: On<PointerOver>,
    markers: Query<&PlantMarker>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hovered: ResMut<HoveredPlantMarker>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next()) {
        return;
    }
    let Ok(marker) = markers.get(over.entity) else {
        return;
    };
    hovered.entity = Some(over.entity);
    hovered.info = Some(marker.info.clone());
}

fn on_plant_marker_out(out: On<PointerOut>, mut hovered: ResMut<HoveredPlantMarker>) {
    if hovered.entity == Some(out.entity) {
        hovered.clear();
    }
}

/// Resolves the sovereign owner ISO for any territory: if `iso` was fully
/// annexed by another nation, returns its `controller_iso` so hovering and
/// clicking on annexed land interacts with the unified conquering nation!
fn resolve_sovereign_iso<'a>(
    iso: &'a str,
    economies: &'a Query<(&Nation, &NationEconomy)>,
) -> &'a str {
    economies
        .iter()
        .find(|(n, _)| n.iso_num == iso)
        .filter(|(_, eco)| eco.annexed && !eco.controller_iso.is_empty())
        .map(|(_, eco)| eco.controller_iso.as_str())
        .unwrap_or(iso)
}

/// Follows the entity under the pointer every frame. Enter and leave events are
/// not enough: a click, a wheel step or a panel clears the hover while the
/// pointer stays on the same nation, and no new enter event would restore it.
#[allow(clippy::too_many_arguments)]
fn update_hovered_nation(
    hover_map: Res<HoverMap>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    nations: Query<&Nation>,
    economies: Query<(&Nation, &NationEconomy)>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
) {
    let blocked = mouse_buttons.pressed(MouseButton::Left)
        || shell_blocks_pointer(&egui, &block, windows.iter().next());
    let under_pointer = hover_map
        .get(&PointerId::Mouse)
        .filter(|_| !blocked)
        .and_then(|hits| hits.keys().find_map(|entity| nations.get(*entity).ok()));
    let iso = under_pointer.map(|nation| resolve_sovereign_iso(&nation.iso_num, &economies));
    if focus.hovered.as_deref() != iso {
        let iso = iso.map(str::to_string);
        clear_map_hover(&mut focus);
        focus.hovered = iso;
    }
}

fn clear_hover_over_ui(
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
    mut hovered_plant: ResMut<HoveredPlantMarker>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next()) {
        // Write only when there is something to clear: touching `focus` every
        // frame would re-run the whole nation recolor while over a panel.
        if focus.hovered.is_some()
            || focus.hovered_province.is_some()
            || focus.hovered_province_index.is_some()
        {
            clear_map_hover(&mut focus);
        }
        if hovered_plant.entity.is_some() {
            hovered_plant.clear();
        }
    }
}

/// Pure zoom/gate check for the admin-1 hover name (web `cam.zoom >= 1.35`,
/// never under modals). `visible_height` is in map degrees for both views.
pub fn province_hover_allowed(visible_height: f32, running: bool, modal_open: bool) -> bool {
    running && !modal_open && visible_height <= PROVINCE_HOVER_MAX_HEIGHT
}

/// Pure zoom/gate check for the admin-1 hover outline (web `cam.zoom >= 2.2`).
pub fn province_highlight_allowed(
    ortho_height: f32,
    map_view: bool,
    running: bool,
    modal_open: bool,
) -> bool {
    running && map_view && !modal_open && ortho_height <= PROVINCE_HIGHLIGHT_MAX_HEIGHT
}

/// Flat-map world position -> (lon normalized, lat) through the inverse
/// Miller projection; rejects positions outside the projected world or ±84°.
pub fn cursor_world_to_lon_lat(world: Vec2) -> Option<(f64, f64)> {
    if !world.x.is_finite() || !world.y.is_finite() {
        return None;
    }
    let (y_min, y_max) = crate::map::flat_y_range();
    if world.y < y_min || world.y > y_max {
        return None;
    }
    let lat = inverse_miller_y(world.y as f64);
    if !lat.is_finite() || lat.abs() > MAX_PROVINCE_LAT {
        return None;
    }
    Some((wrap_lon(world.x as f64), lat))
}

type ProvinceProbeKey = (Vec2, Vec3, f32, Option<String>);

#[allow(clippy::too_many_arguments)]
fn update_hovered_province(
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform, &MapCamera)>,
    index: Option<Res<ProvinceIndex>>,
    mut focus: ResMut<NationFocus>,
    mut last_probe: Local<Option<ProvinceProbeKey>>,
) {
    let window = windows.iter().next();
    let cam_info = cameras.iter().next();
    let height = cam_info.map_or(f32::MAX, |(_, transform, map)| match **view {
        MapView::Map => map.height,
        MapView::Globe => crate::camera::globe_visible_height(transform.translation().length()),
    });
    let allowed = province_hover_allowed(height, *phase == PlayPhase::Running, block.modal_open);
    if !(allowed && focus.hovered.is_some() && !shell_blocks_pointer(&egui, &block, window)) {
        *last_probe = None;
        if focus.hovered_province.is_some() || focus.hovered_province_index.is_some() {
            focus.hovered_province = None;
            focus.hovered_province_index = None;
        }
        return;
    }
    let Some(cursor) = window.and_then(Window::cursor_position) else {
        return;
    };
    let Some((camera, cam_transform, _)) = cam_info else {
        return;
    };
    let cam_pos = cam_transform.translation();
    // Skip redundant point-in-polygon province lookup when mouse & camera are stationary.
    if let Some((prev_c, prev_cam, prev_h, ref prev_iso)) = *last_probe {
        if prev_c.distance_squared(cursor) < 0.25
            && prev_cam.distance_squared(cam_pos) < 1e-6
            && (prev_h - height).abs() < 1e-4
            && *prev_iso == focus.hovered
        {
            return;
        }
    }
    *last_probe = Some((cursor, cam_pos, height, focus.hovered.clone()));
    let hit = index.as_deref().and_then(|index| {
        let pointer = bevy_egui::egui::pos2(cursor.x, cursor.y);
        crate::ui::pointer_to_lat_lon(**view, camera, cam_transform, pointer)
            .and_then(|(lat, lon)| {
                crate::map::find_province_with_index(index, f64::from(lon), f64::from(lat))
            })
            .map(|(idx, province)| (idx, province.name.clone()))
    });
    let next_index = hit.as_ref().map(|(idx, _)| *idx);
    let next_name = hit.map(|(_, name)| name);
    if focus.hovered_province != next_name || focus.hovered_province_index != next_index {
        focus.hovered_province = next_name;
        focus.hovered_province_index = next_index;
    }
}

#[allow(clippy::too_many_arguments)]
fn on_nation_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    nations: Query<&Nation>,
    economies: Query<(&Nation, &NationEconomy)>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    placement: Option<Res<crate::ui::PlantPlacementState>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
    mut sfx: ResMut<SfxRequests>,
) {
    if placement.is_some_and(|p| p.pending_kind.is_some()) {
        return;
    }
    if shell_blocks_pointer(&egui, &block, windows.iter().next())
        || click.button != PointerButton::Primary
        || !is_click(drag.pixels)
    {
        return;
    }
    let Ok(nation) = nations.get(click.entity) else {
        return;
    };
    let effective_iso = resolve_sovereign_iso(&nation.iso_num, &economies);
    if focus.selected.as_deref() != Some(effective_iso) {
        sfx.play(SfxKind::NationSelect);
    }
    focus.selected = Some(effective_iso.to_string());
    info!("Selected {} ({})", nation.name, effective_iso);
}

/// Ocean clicks return selection to the player's nation so government panels
/// never go blank (#132).
pub fn ocean_click_selection(player_iso: &str) -> Option<String> {
    Some(player_iso.to_string())
}

#[allow(clippy::too_many_arguments)]
fn clear_selection_on_ocean_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    oceans: Query<&Ocean>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    placement: Option<Res<crate::ui::PlantPlacementState>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    if placement.is_some_and(|p| p.pending_kind.is_some()) {
        return;
    }
    if shell_blocks_pointer(&egui, &block, windows.iter().next())
        || click.button != PointerButton::Primary
        || !is_click(drag.pixels)
    {
        return;
    }
    if oceans.get(click.entity).is_ok() {
        focus.selected = ocean_click_selection(player_iso);
        focus.hovered_province = None;
        focus.hovered_province_index = None;
    }
}

/// Shared look for a nation material: selected brass tint wins over hover,
/// otherwise base; emissive follows the same focus state. Used by picking and
/// by mode/controller recoloring so hover/selection stay coherent.
pub fn nation_look(base: Color, selected: bool, hovered: bool) -> (Color, LinearRgba) {
    let color = if selected {
        selected_tint(base)
    } else if hovered {
        hover_tint(base, HOVER_FACTOR)
    } else {
        base
    };
    // Over Blue Marble the fill is invisible: a glow would repaint the nation.
    let emissive = if base.alpha() <= 0.001 {
        LinearRgba::BLACK
    } else if selected {
        LinearRgba::rgb(0.18, 0.16, 0.08)
    } else if hovered {
        LinearRgba::rgb(0.08, 0.08, 0.06)
    } else {
        LinearRgba::BLACK
    };
    (color, emissive)
}

fn refresh_nation_look(
    focus: Res<NationFocus>,
    economies: Query<(&Nation, &NationEconomy)>,
    nations: Query<(&Nation, &NationPaint, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !focus.is_changed() {
        return;
    }
    for (nation, paint, material) in &nations {
        let Some(mut asset) = materials.get_mut(&material.0) else {
            continue;
        };
        let effective_iso = resolve_sovereign_iso(&nation.iso_num, &economies);
        let selected = focus.selected.as_deref() == Some(effective_iso);
        let hovered = focus.hovered.as_deref() == Some(effective_iso);
        let (desired, emissive) = nation_look(paint.base, selected, hovered);
        if asset.base_color != desired {
            asset.base_color = desired;
        }
        if asset.emissive != emissive {
            asset.emissive = emissive;
        }
    }
}

fn window_title_for_selection<'a>(
    selected: Option<&str>,
    economies: impl Iterator<Item = (&'a str, &'a str)>,
    nations: impl Iterator<Item = (&'a str, &'a str)>,
) -> String {
    let Some(iso) = selected else {
        return "GeoNexus".into();
    };
    let name = economies
        .into_iter()
        .find(|(n_iso, _)| *n_iso == iso)
        .map(|(_, name)| name)
        .or_else(|| {
            nations
                .into_iter()
                .find(|(n_iso, _)| *n_iso == iso)
                .map(|(_, name)| name)
        });
    match name {
        Some(name) => format!("GeoNexus - {name}"),
        None => "GeoNexus".into(),
    }
}

fn update_window_title(
    focus: Res<NationFocus>,
    nations: Query<&Nation>,
    economies: Query<(&Nation, &crate::economy::NationEconomy)>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !focus.is_changed() {
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        window.title = window_title_for_selection(
            focus.selected.as_deref(),
            economies
                .iter()
                .map(|(n, e)| (n.iso_num.as_str(), e.name.as_str())),
            nations
                .iter()
                .map(|n| (n.iso_num.as_str(), n.name.as_str())),
        );
    }
}

pub fn is_click(drag_pixels: f32) -> bool {
    drag_pixels <= CLICK_DRAG_LIMIT
}

/// Brass wash marking the selected nation on the satellite view (#185).
const SATELLITE_SELECTED_ALPHA: f32 = 0.10;

pub fn hover_tint(base: Color, factor: f32) -> Color {
    let [r, g, b, a] = base.to_srgba().to_f32_array();
    // In Pure Satellite mode (`a == 0`), reveal a crisp subtle translucent
    // highlight only while hovered so the player knows which nation is under cursor.
    if a <= 0.001 && (factor - 1.0).abs() > 1e-4 {
        return Color::srgba(0.92, 0.86, 0.68, 0.14);
    }
    Color::srgba(
        (r * factor).min(1.0),
        (g * factor).min(1.0),
        (b * factor).min(1.0),
        a,
    )
}

pub fn selected_tint(base: Color) -> Color {
    let [r, g, b, a] = base.to_srgba().to_f32_array();
    if a <= 0.001 {
        return Color::srgba(
            SELECTED_BRASS[0],
            SELECTED_BRASS[1],
            SELECTED_BRASS[2],
            SATELLITE_SELECTED_ALPHA,
        );
    }
    let mix = SELECTED_BRASS_MIX;
    Color::srgba(
        r + (SELECTED_BRASS[0] - r) * mix,
        g + (SELECTED_BRASS[1] - g) * mix,
        b + (SELECTED_BRASS[2] - b) * mix,
        a,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_is_not_a_click() {
        assert!(is_click(0.0));
        assert!(is_click(CLICK_DRAG_LIMIT));
        assert!(!is_click(CLICK_DRAG_LIMIT + 0.1));
    }

    #[test]
    fn clear_map_hover_clears_nation_and_province_but_keeps_selection() {
        let mut focus = NationFocus {
            hovered: Some("276".into()),
            hovered_province: Some("Bayern".into()),
            hovered_province_index: Some(42),
            selected: Some("380".into()),
        };
        clear_map_hover(&mut focus);
        assert_eq!(focus.hovered, None);
        assert_eq!(focus.hovered_province, None);
        assert_eq!(focus.hovered_province_index, None);
        assert_eq!(focus.selected.as_deref(), Some("380"));
    }

    #[test]
    fn shell_rect_contains_its_edges() {
        let rect = UiRect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(390.0, 40.0),
        };
        assert!(rect.contains(Vec2::new(0.0, 0.0)));
        assert!(rect.contains(Vec2::new(390.0, 40.0)));
        assert!(!rect.contains(Vec2::new(391.0, 20.0)));
    }

    #[test]
    fn hover_tint_is_identity_at_factor_one() {
        let base = Color::srgb(0.2, 0.4, 0.6);
        assert_eq!(
            hover_tint(base, 1.0).to_srgba().to_f32_array(),
            base.to_srgba().to_f32_array()
        );
    }

    #[test]
    fn hover_tint_lightens_and_clamps() {
        let base = Color::srgb(0.2, 0.3, 0.95);
        let hovered = hover_tint(base, HOVER_FACTOR).to_srgba().to_f32_array();
        let base_arr = base.to_srgba().to_f32_array();
        let luminance = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        assert!(luminance(hovered) > luminance(base_arr));
        assert_eq!(hovered[2], 1.0);
    }

    #[test]
    fn nation_look_prefers_selection_and_tints_hover() {
        let base = Color::srgb(0.2, 0.3, 0.8);
        let (idle_color, idle_emissive) = nation_look(base, false, false);
        assert_eq!(
            idle_color.to_srgba().to_f32_array(),
            base.to_srgba().to_f32_array()
        );
        assert_eq!(idle_emissive, LinearRgba::BLACK);
        let (hover_color, _) = nation_look(base, false, true);
        assert_ne!(
            hover_color.to_srgba().to_f32_array(),
            base.to_srgba().to_f32_array()
        );
        let (selected_color, _) = nation_look(base, true, false);
        let (selected_hover_color, selected_emissive) = nation_look(base, true, true);
        assert_eq!(
            selected_color.to_srgba().to_f32_array(),
            selected_hover_color.to_srgba().to_f32_array()
        );
        assert_eq!(selected_emissive, LinearRgba::rgb(0.18, 0.16, 0.08));
    }

    #[test]
    fn nation_look_preserves_translucent_fill_alpha_for_hover_and_selection() {
        let base = Color::srgba(0.2, 0.3, 0.8, 0.52);
        for (selected, hovered) in [(false, false), (true, false), (false, true), (true, true)] {
            let (look, _) = nation_look(base, selected, hovered);
            assert!(
                (look.to_srgba().to_f32_array()[3] - 0.52).abs() < 1e-6,
                "selection/hover changed the fill alpha: {look:?}"
            );
        }
    }

    #[test]
    fn selection_over_blue_marble_is_a_light_wash_without_glow() {
        let hidden_fill = Color::srgba(0.2, 0.3, 0.8, 0.0);
        let (look, emissive) = nation_look(hidden_fill, true, false);
        assert!(look.alpha() <= 0.1, "the satellite image must stay visible");
        assert_eq!(emissive, LinearRgba::BLACK);
    }

    #[test]
    fn selected_tint_moves_toward_brass() {
        let base = Color::srgb(0.2, 0.3, 0.8);
        let selected = selected_tint(base).to_srgba().to_f32_array();
        let base_arr = base.to_srgba().to_f32_array();
        let dist = |c: [f32; 4]| {
            (c[0] - SELECTED_BRASS[0]).powi(2)
                + (c[1] - SELECTED_BRASS[1]).powi(2)
                + (c[2] - SELECTED_BRASS[2]).powi(2)
        };
        assert!(dist(selected) < dist(base_arr));
        assert_eq!(selected[3], base_arr[3]);
    }

    #[test]
    fn province_hover_gate_matches_zoom_170_threshold() {
        assert!(province_hover_allowed(170.0, true, false));
        assert!(!province_hover_allowed(170.1, true, false));
        assert!(!province_hover_allowed(100.0, false, false));
        assert!(!province_hover_allowed(100.0, true, true));
        assert!(province_highlight_allowed(104.0, true, true, false));
        assert!(!province_highlight_allowed(104.1, true, true, false));
        assert!(!province_highlight_allowed(80.0, true, true, true));
    }

    #[test]
    fn hover_returns_under_a_still_pointer_and_drops_when_it_leaves() {
        use bevy::picking::backend::HitData;
        let mut app = App::new();
        app.init_resource::<HoverMap>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<EguiWantsInput>()
            .init_resource::<ShellPointerBlock>()
            .init_resource::<NationFocus>()
            .add_systems(Update, update_hovered_nation);
        let nation = |iso: &str| Nation {
            iso_num: iso.into(),
            name: iso.into(),
        };
        let italy = app.world_mut().spawn(nation("380")).id();
        let france = app.world_mut().spawn(nation("250")).id();
        let point_at = |app: &mut App, entity: Option<Entity>| {
            let hits = entity
                .map(|entity| (entity, HitData::new(Entity::PLACEHOLDER, 0.0, None, None)))
                .into_iter()
                .collect();
            let mut map = app.world_mut().resource_mut::<HoverMap>();
            map.insert(PointerId::Mouse, hits);
            app.update();
        };
        let hovered = |app: &App| app.world().resource::<NationFocus>().hovered.clone();
        point_at(&mut app, Some(italy));
        assert_eq!(hovered(&app).as_deref(), Some("380"));
        // A click clears the hover; the pointer has not moved.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert_eq!(hovered(&app), None);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        app.update();
        assert_eq!(hovered(&app).as_deref(), Some("380"));
        // The province of the previous nation never survives the change.
        let mut focus = app.world_mut().resource_mut::<NationFocus>();
        focus.hovered_province = Some("Lazio".into());
        point_at(&mut app, Some(france));
        assert_eq!(hovered(&app).as_deref(), Some("250"));
        assert_eq!(app.world().resource::<NationFocus>().hovered_province, None);
        // An open modal and an empty spot both drop it.
        app.world_mut()
            .resource_mut::<ShellPointerBlock>()
            .modal_open = true;
        app.update();
        assert_eq!(hovered(&app), None);
        app.world_mut()
            .resource_mut::<ShellPointerBlock>()
            .modal_open = false;
        point_at(&mut app, None);
        assert_eq!(hovered(&app), None);
    }

    #[test]
    fn cursor_world_to_lon_lat_inverts_flat_projection() {
        let (x, y) = {
            let projected = crate::map::flat_project(9.19, 45.46);
            (projected.x, projected.y)
        };
        let (lon, lat) = cursor_world_to_lon_lat(Vec2::new(x, y)).expect("inside world");
        assert!((lon - 9.19).abs() < 1e-4, "lon {lon}");
        assert!((lat - 45.46).abs() < 1e-4, "lat {lat}");
        let (_, y_max) = crate::map::flat_y_range();
        assert!(cursor_world_to_lon_lat(Vec2::new(0.0, y_max + 5.0)).is_none());
        assert!(cursor_world_to_lon_lat(Vec2::new(f32::NAN, 0.0)).is_none());
    }

    #[test]
    fn modal_pointer_block_covers_the_whole_viewport() {
        let egui = EguiWantsInput::default();
        let mut block = ShellPointerBlock {
            modal_open: true,
            ..default()
        };
        assert!(shell_blocks_pointer(&egui, &block, None));
        block.modal_open = false;
        assert!(!shell_blocks_pointer(&egui, &block, None));
    }
}
