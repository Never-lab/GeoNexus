//! Towns grown by the economy, airports and building sites of ports and
//! airports on the 2.5D map (#242, #244).

use bevy::prelude::*;

use super::infra::{separate_plant_from_cities, CitySkylineRoot, MapInfraRoot};
use super::models::{spawn_settlement_children, BlenderModelOverrides, ModelSlot, World3dPalette};
use super::{infra::HiddenAbove, map_building_transform, map_size, near_scale};
use crate::cities::{CityAnchor, TownLevel, WorldCities};
use crate::countries::{CountryLandIndex, MapSurface};
use crate::economy::{HubKind, NationEconomy};

/// What stands at a site.
pub(crate) struct Settlement {
    slot: ModelSlot,
    lat: f32,
    lon: f32,
    /// Towns have a name and make room; hubs stay where the player put them.
    town: Option<CityAnchor>,
}

/// Airports and building sites first, then the towns of the player's nation.
/// An open port is drawn with its sea lane.
pub(crate) fn settlements(
    nation: &NationEconomy,
    cities: &WorldCities,
    land: Option<&CountryLandIndex>,
) -> Vec<Settlement> {
    let hubs = nation.hubs.iter().filter_map(|hub| {
        let slot = match (hub.build_days_left > 0, hub.kind) {
            (true, _) => ModelSlot::Construction,
            (false, HubKind::Airport) => ModelSlot::Airport,
            (false, HubKind::Port) => return None,
        };
        Some(Settlement {
            slot,
            lat: hub.lat,
            lon: hub.lon,
            town: None,
        })
    });
    let towns = cities
        .grown_towns(nation, land)
        .into_iter()
        .map(|(site, level)| {
            let slot = match level {
                TownLevel::Village => ModelSlot::Village,
                TownLevel::Town => ModelSlot::Town,
                TownLevel::City => ModelSlot::CitySkyline,
            };
            Settlement {
                slot,
                lat: site.lat,
                lon: site.lon,
                town: Some(site.clone()),
            }
        });
    hubs.chain(towns).collect()
}

/// Degrees in the window above which a kind is less than about ten pixels wide.
fn drawn_up_to(slot: ModelSlot) -> f32 {
    match slot {
        ModelSlot::Village => 30.0,
        ModelSlot::Town => 42.0,
        _ => 56.0,
    }
}

fn base_scale(slot: ModelSlot) -> f32 {
    match slot {
        ModelSlot::Village => map_size::VILLAGE,
        ModelSlot::Town => map_size::TOWN,
        ModelSlot::CitySkyline => map_size::NEW_CITY,
        _ => map_size::AIRPORT,
    }
}

/// `taken` are the sites of plants and data centers already on the map. Returns
/// the towns where they stand.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_settlements(
    commands: &mut Commands,
    iso: &str,
    list: &[Settlement],
    cities: &WorldCities,
    land: Option<&CountryLandIndex>,
    mut taken: Vec<(f32, f32)>,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    map_height: f32,
    visibility: Visibility,
    blackout: bool,
) -> Vec<CityAnchor> {
    let mut named = Vec::new();
    for item in list {
        let (mut lat, mut lon) = (item.lat, item.lon);
        if let Some(town) = &item.town {
            (lat, lon) = separate_plant_from_cities(iso, lat, lon, Some(cities), land, &taken);
            named.push(CityAnchor {
                lat,
                lon,
                ..town.clone()
            });
        }
        taken.push((lat, lon));
        let base_scale = base_scale(item.slot);
        let above = drawn_up_to(item.slot);
        let scale = near_scale(map_height, base_scale, above);
        let foot = (scale * 0.52).clamp(0.08, 0.70);
        commands
            .spawn((
                Name::new(format!("Settlement3D {:?}", item.slot)),
                MapSurface,
                MapInfraRoot { base_scale },
                HiddenAbove(above),
                CitySkylineRoot,
                visibility,
                // The shadow is painted on the ground of the models: no turn.
                map_building_transform(lat, lon, foot, 0.022, scale, 0.0),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_settlement_children(parent, palette, overrides, item.slot, blackout);
            });
    }
    named
}
