use bevy::{prelude::*, window::PrimaryWindow};

use crate::countries::{Nation, NationPaint};

const CLICK_DRAG_LIMIT: f32 = 6.0;

pub struct PickingPlugin;

impl Plugin for PickingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NationFocus>()
            .init_resource::<DragDistance>()
            .add_systems(Startup, spawn_focus_label)
            .add_systems(
                Update,
                (track_drag_distance, attach_nation_picking, refresh_nation_look, update_focus_label)
                    .chain(),
            )
            .add_observer(clear_selection_on_ocean_click);
    }
}

#[derive(Resource, Default)]
pub struct NationFocus {
    pub hovered: Option<Entity>,
    pub selected: Option<Entity>,
}

#[derive(Resource, Default)]
struct DragDistance {
    pixels: f32,
}

#[derive(Component)]
struct FocusLabel;

#[derive(Component)]
pub struct Ocean;

fn spawn_focus_label(mut commands: Commands) {
    commands.spawn((
        FocusLabel,
        Text::new("Hover or click a nation"),
        TextFont {
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
    ));
}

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

fn on_nation_over(over: On<PointerOver>, mut focus: ResMut<NationFocus>) {
    focus.hovered = Some(over.entity);
}

fn on_nation_out(out: On<PointerOut>, mut focus: ResMut<NationFocus>) {
    if focus.hovered == Some(out.entity) {
        focus.hovered = None;
    }
}

fn on_nation_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    nations: Query<&Nation>,
    mut focus: ResMut<NationFocus>,
) {
    if click.button != PointerButton::Primary || !is_click(drag.pixels) {
        return;
    }
    if nations.get(click.entity).is_err() {
        return;
    }
    focus.selected = Some(click.entity);
    if let Ok(nation) = nations.get(click.entity) {
        info!("Selected {} ({})", nation.name, nation.iso_num);
    }
}

fn clear_selection_on_ocean_click(
    click: On<PointerClick>,
    drag: Res<DragDistance>,
    oceans: Query<&Ocean>,
    mut focus: ResMut<NationFocus>,
) {
    if click.button != PointerButton::Primary || !is_click(drag.pixels) {
        return;
    }
    if oceans.get(click.entity).is_ok() {
        focus.selected = None;
    }
}

fn refresh_nation_look(
    focus: Res<NationFocus>,
    nations: Query<(Entity, &NationPaint, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !focus.is_changed() {
        return;
    }
    for (entity, paint, material) in &nations {
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let selected = focus.selected == Some(entity);
        let hovered = focus.hovered == Some(entity);
        material.base_color = nation_look(paint.base, hovered, selected);
        material.emissive = if selected {
            LinearRgba::rgb(0.18, 0.16, 0.08)
        } else if hovered {
            LinearRgba::rgb(0.08, 0.08, 0.06)
        } else {
            LinearRgba::BLACK
        };
    }
}

fn update_focus_label(
    focus: Res<NationFocus>,
    nations: Query<&Nation>,
    mut labels: Query<&mut Text, With<FocusLabel>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !focus.is_changed() {
        return;
    }
    let selected = focus
        .selected
        .and_then(|entity| nations.get(entity).ok())
        .map(|nation| format!("{} ({})", nation.name, nation.iso_num));
    let hovered = focus
        .hovered
        .and_then(|entity| nations.get(entity).ok())
        .map(|nation| format!("{} ({})", nation.name, nation.iso_num));

    let text = match (selected, hovered) {
        (Some(selected), Some(hovered)) if selected != hovered => {
            format!("Selected {selected}\nHover {hovered}")
        }
        (Some(selected), _) => format!("Selected {selected}"),
        (None, Some(hovered)) => format!("Hover {hovered}"),
        (None, None) => "Hover or click a nation".into(),
    };

    for mut label in &mut labels {
        **label = text.clone();
    }
    if let Ok(mut window) = windows.single_mut() {
        window.title = match focus.selected.and_then(|entity| nations.get(entity).ok()) {
            Some(nation) => format!("GeoNexus - {}", nation.name),
            None => "GeoNexus".into(),
        };
    }
}

pub fn is_click(drag_pixels: f32) -> bool {
    drag_pixels <= CLICK_DRAG_LIMIT
}

fn nation_look(base: Color, hovered: bool, selected: bool) -> Color {
    let lift = if selected {
        0.28
    } else if hovered {
        0.16
    } else {
        0.0
    };
    let [r, g, b, a] = base.to_srgba().to_f32_array();
    Color::srgba(
        (r + lift).min(1.0),
        (g + lift).min(1.0),
        (b + lift).min(1.0),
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
}
