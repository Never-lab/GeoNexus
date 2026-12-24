use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, MapSurface},
    game::{MapView, PlayPhase},
    globe::{AtmosphereSurface, StarsSurface},
    settings::{graphics_profile, GameSettings},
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_view_visibility(
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    settings: Option<Res<GameSettings>>,
    mut globe: Query<
        &mut Visibility,
        (
            With<GlobeSurface>,
            Without<MapSurface>,
            Without<AtmosphereSurface>,
            Without<StarsSurface>,
        ),
    >,
    mut map: Query<&mut Visibility, (With<MapSurface>, Without<GlobeSurface>)>,
    mut atmosphere: Query<
        &mut Visibility,
        (
            With<AtmosphereSurface>,
            Without<MapSurface>,
            Without<StarsSurface>,
        ),
    >,
    mut stars: Query<
        &mut Visibility,
        (
            With<StarsSurface>,
            Without<MapSurface>,
            Without<AtmosphereSurface>,
        ),
    >,
) {
    let show_map = *phase == PlayPhase::Running && *view == MapView::Map;
    let profile = settings
        .as_deref()
        .map(|settings| graphics_profile(&settings.graphics));
    let show_atmosphere = profile.as_ref().is_none_or(|profile| profile.atmosphere);
    let show_stars = profile.as_ref().is_none_or(|profile| profile.stars);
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
    for mut visibility in &mut atmosphere {
        *visibility = if !show_map && show_atmosphere {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut stars {
        *visibility = if show_stars {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
