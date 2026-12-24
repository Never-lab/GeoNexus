use bevy::{prelude::*, window::PrimaryWindow};
use bevy_egui::input::EguiWantsInput;

use crate::countries::{Nation, NationPaint};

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
            .add_systems(
                Update,
                (
                    track_drag_distance,
                    attach_nation_picking,
                    clear_hover_over_ui,
                    refresh_nation_look,
                    update_window_title,
                )
                    .chain(),
            )
            .add_observer(clear_selection_on_ocean_click);
    }
}

#[derive(Resource, Default)]
pub struct NationFocus {
    pub hovered: Option<String>,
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
    if egui.wants_any_pointer_input() {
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
}

#[derive(Component)]
pub struct Ocean;

fn track_drag_distance(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    mut drag: ResMut<DragDistance>,
) {
    if mouse_buttons.just_pressed(MouseButton::Left) {
        drag.pixels = 0.0;
    }
    if mouse_buttons.pressed(MouseButton::Left) {
        drag.pixels += mouse_motion.delta.length();
    }
}

fn attach_nation_picking(mut commands: Commands, nations: Query<Entity, Added<Nation>>) {
    for entity in &nations {
        commands
            .entity(entity)
            .observe(on_nation_over)
            .observe(on_nation_out)
            .observe(on_nation_click);
    }
}

fn on_nation_over(
    over: On<PointerOver>,
    nations: Query<&Nation>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next()) {
        return;
    }
    if let Ok(nation) = nations.get(over.entity) {
        focus.hovered = Some(nation.iso_num.clone());
    }
}

fn clear_hover_over_ui(
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next()) {
        focus.hovered = None;
    }
}

fn on_nation_out(out: On<PointerOut>, nations: Query<&Nation>, mut focus: ResMut<NationFocus>) {
    if let Ok(nation) = nations.get(out.entity) {
        if focus.hovered.as_deref() == Some(nation.iso_num.as_str()) {
            focus.hovered = None;
        }
    }
}

fn on_nation_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    nations: Query<&Nation>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next())
        || click.button != PointerButton::Primary
        || !is_click(drag.pixels)
    {
        return;
    }
    let Ok(nation) = nations.get(click.entity) else {
        return;
    };
    focus.selected = Some(nation.iso_num.clone());
    info!("Selected {} ({})", nation.name, nation.iso_num);
}

fn clear_selection_on_ocean_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    oceans: Query<&Ocean>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut focus: ResMut<NationFocus>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next())
        || click.button != PointerButton::Primary
        || !is_click(drag.pixels)
    {
        return;
    }
    if oceans.get(click.entity).is_ok() {
        focus.selected = None;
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
    let emissive = if selected {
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
        let selected = focus.selected.as_deref() == Some(nation.iso_num.as_str());
        let hovered = focus.hovered.as_deref() == Some(nation.iso_num.as_str());
        let (desired, emissive) = nation_look(paint.base, selected, hovered);
        if asset.base_color != desired {
            asset.base_color = desired;
        }
        if asset.emissive != emissive {
            asset.emissive = emissive;
        }
    }
}

fn update_window_title(
    focus: Res<NationFocus>,
    nations: Query<&Nation>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !focus.is_changed() {
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        window.title = match focus.selected.as_deref().and_then(|iso| {
            nations
                .iter()
                .find(|nation| nation.iso_num == iso)
                .map(|nation| nation.name.as_str())
        }) {
            Some(name) => format!("GeoNexus - {name}"),
            None => "GeoNexus".into(),
        };
    }
}

pub fn is_click(drag_pixels: f32) -> bool {
    drag_pixels <= CLICK_DRAG_LIMIT
}

pub fn hover_tint(base: Color, factor: f32) -> Color {
    let [r, g, b, a] = base.to_srgba().to_f32_array();
    Color::srgba(
        (r * factor).min(1.0),
        (g * factor).min(1.0),
        (b * factor).min(1.0),
        a,
    )
}

pub fn selected_tint(base: Color) -> Color {
    let [r, g, b, a] = base.to_srgba().to_f32_array();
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
}
