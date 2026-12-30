use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, MapSurface},
    game::{GameSet, MapView, PlayPhase},
    globe::{AtmosphereSurface, StarsSurface},
    settings::{graphics_profile, GameSettings},
};

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                sync_view_visibility.after(crate::ships::sync_trade_ships),
                crate::terrain::sync_political_relief_visibility,
            )
                .in_set(GameSet::SyncWorld),
        );
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_view_visibility(
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    settings: Option<Res<GameSettings>>,
    mut globe: Query<
        &mut Visibility,
        (
            With<GlobeSurface>,
            Without<MapSurface>,
            Without<AtmosphereSurface>,
            Without<StarsSurface>,
            Without<crate::terrain::PoliticalReliefSurface>,
        ),
    >,
    mut map: Query<
        &mut Visibility,
        (
            With<MapSurface>,
            Without<GlobeSurface>,
            Without<crate::terrain::PoliticalReliefSurface>,
        ),
    >,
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
    let globe_target = if show_map {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let map_target = if show_map {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let atmosphere_target = if !show_map && show_atmosphere {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let stars_target = if show_stars {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    // Only mutate `Visibility` when the value actually changes so Bevy does not
    // re-run visibility/extraction/picking invalidation across ~400 entities every frame.
    for mut visibility in &mut globe {
        if *visibility != globe_target {
            *visibility = globe_target;
        }
    }
    for mut visibility in &mut map {
        if *visibility != map_target {
            *visibility = map_target;
        }
    }
    for mut visibility in &mut atmosphere {
        if *visibility != atmosphere_target {
            *visibility = atmosphere_target;
        }
    }
    for mut visibility in &mut stars {
        if *visibility != stars_target {
            *visibility = stars_target;
        }
    }
}
