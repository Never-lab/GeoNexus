use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, MapSurface},
    game::{MapView, PlayPhase},
};

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            sync_view_visibility.after(crate::ships::sync_trade_ships),
        );
    }
}

fn sync_view_visibility(
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    mut globe: Query<&mut Visibility, (With<GlobeSurface>, Without<MapSurface>)>,
    mut map: Query<&mut Visibility, (With<MapSurface>, Without<GlobeSurface>)>,
) {
    let show_map = *phase == PlayPhase::Running && *view == MapView::Map;
    for mut visibility in &mut globe {
        *visibility = if show_map {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut visibility in &mut map {
        *visibility = if show_map {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
