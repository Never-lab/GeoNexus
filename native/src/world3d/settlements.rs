//! Towns grown by the economy, airports and building sites of ports and
//! airports on the 2.5D map (#242, #244).

use bevy::prelude::*;

use super::infra::{separate_plant_from_cities, CitySkylineRoot, MapInfraRoot};
use super::models::{spawn_settlement_children, BlenderModelOverrides, ModelSlot, World3dPalette};
use super::{map_building_transform, map_size, map_unit_scale};
use crate::cities::{TownLevel, WorldCities};
use crate::countries::{CountryLandIndex, MapSurface};
use crate::economy::{HubKind, NationEconomy};

/// What stands at a site; part of the key that decides when to rebuild.
#[derive(Clone, Copy, Debug, PartialEq, Hash)]
pub(crate) struct Settlement {
    pub slot: ModelSlot,
    lat_bits: u32,
    lon_bits: u32,
    /// Airports stay where the player put them, towns make room.
    fixed: bool,
}

impl Settlement {
    fn new(slot: ModelSlot, lat: f32, lon: f32, fixed: bool) -> Self {
        Self {
            slot,
            lat_bits: lat.to_bits(),
            lon_bits: lon.to_bits(),
            fixed,
        }
    }

    pub(crate) fn site(&self) -> (f32, f32) {
        (f32::from_bits(self.lat_bits), f32::from_bits(self.lon_bits))
    }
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
        Some(Settlement::new(slot, hub.lat, hub.lon, true))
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
            Settlement::new(slot, site.lat, site.lon, false)
        });
    hubs.chain(towns).collect()
}

fn base_scale(slot: ModelSlot) -> f32 {
    match slot {
        ModelSlot::Village => map_size::VILLAGE,
        ModelSlot::Town => map_size::TOWN,
        ModelSlot::CitySkyline => map_size::NEW_CITY,
        _ => map_size::AIRPORT,
    }
}

/// `taken` are the sites of plants and data centers already on the map.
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
) {
    for item in list {
        let (lat, lon) = item.site();
        let (lat, lon) = if item.fixed {
            (lat, lon)
        } else {
            separate_plant_from_cities(iso, lat, lon, Some(cities), land, &taken)
        };
        taken.push((lat, lon));
        let base_scale = base_scale(item.slot);
        let scale = map_unit_scale(map_height, base_scale);
        let foot = (scale * 0.52).clamp(0.10, 0.70);
        commands
            .spawn((
                Name::new(format!("Settlement3D {:?}", item.slot)),
                MapSurface,
                MapInfraRoot { base_scale },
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
}
