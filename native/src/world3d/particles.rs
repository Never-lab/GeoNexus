//! Reusable particles (#153): a finished wake, contrail or smoke puff is hidden
//! and used again by the next one, instead of being despawned and spawned.

use bevy::prelude::*;

use crate::game::MapView;
use crate::vfx_smoke::{BillboardVfx, VolumetricSmokeMaterial, VolumetricVfxAssets};
use crate::world3d::military::{TrailKind, TrailParticle, VolumetricBattleParticle};
use crate::world3d::models::World3dPalette;

/// Most entities per pool; past the cap a new particle is skipped. The whole
/// `map-war` bench scene has about 1200 entities more than the globe.
pub(crate) const MAX_TRAILS: usize = 1536;
const MAX_PUFFS: usize = 768;

#[derive(Default)]
struct Pool {
    idle: Vec<Entity>,
    spawned: usize,
}

/// Idle particles, forgotten when the game ends. They carry no `MapSurface`/`GlobeSurface`, or `view.rs`
/// would show them again: `show_particle` decides instead.
#[derive(Resource, Default)]
pub(crate) struct ParticlePools {
    wakes: Pool,
    contrails: Pool,
    puffs: Pool,
}

impl ParticlePools {
    fn trails(&mut self, kind: TrailKind) -> &mut Pool {
        match kind {
            TrailKind::Wake => &mut self.wakes,
            TrailKind::Contrail => &mut self.contrails,
        }
    }

    pub(crate) fn release_trail(&mut self, kind: TrailKind, entity: Entity) {
        self.trails(kind).idle.push(entity);
    }

    pub(crate) fn release_puff(&mut self, entity: Entity) {
        self.puffs.idle.push(entity);
    }
}

/// Visibility of a live particle that belongs to `particle_view`.
pub(crate) fn show_particle(
    visibility: &mut Mut<Visibility>,
    particle_view: MapView,
    current: MapView,
) {
    visibility.set_if_neq(if particle_view == current {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}

/// Starts a wake or contrail: `commands.queue(emit_trail(...))`.
pub(crate) fn emit_trail(
    palette: &World3dPalette,
    transform: Transform,
    particle: TrailParticle,
) -> impl FnOnce(&mut World) {
    let mesh = palette.contact_shadow_quad.clone();
    let material = match particle.kind {
        TrailKind::Wake => palette.wake_foam_mat.clone(),
        TrailKind::Contrail => palette.contrail_mat.clone(),
    };
    move |world| {
        let mut pools = world.resource_mut::<ParticlePools>();
        let full = pools.wakes.spawned + pools.contrails.spawned >= MAX_TRAILS;
        let pool = pools.trails(particle.kind);
        if let Some(entity) = pool.idle.pop() {
            if let Ok(mut entity) = world.get_entity_mut(entity) {
                // Same components as below: no archetype move.
                entity.insert((transform, particle, Visibility::Visible));
            }
        } else if !full {
            pool.spawned += 1;
            world.spawn((
                Name::new("TrailParticle"),
                Mesh3d(mesh),
                MeshMaterial3d(material),
                transform,
                particle,
                Visibility::Visible,
                Pickable::IGNORE,
            ));
        }
    }
}

/// Starts a smoke, fire or exhaust puff: `commands.queue(emit_puff(...))`.
pub(crate) fn emit_puff(
    vfx: &VolumetricVfxAssets,
    material: Handle<VolumetricSmokeMaterial>,
    transform: Transform,
    billboard: BillboardVfx,
    particle: VolumetricBattleParticle,
) -> impl FnOnce(&mut World) {
    let mesh = vfx.billboard_quad.clone();
    move |world| {
        let pool = &mut world.resource_mut::<ParticlePools>().into_inner().puffs;
        let look = (
            transform,
            billboard,
            particle,
            MeshMaterial3d(material),
            Visibility::Visible,
        );
        if let Some(entity) = pool.idle.pop() {
            if let Ok(mut entity) = world.get_entity_mut(entity) {
                entity.insert(look);
            }
        } else if pool.spawned < MAX_PUFFS {
            pool.spawned += 1;
            world.spawn((
                Name::new("BattleParticle"),
                Mesh3d(mesh),
                look,
                Pickable::IGNORE,
            ));
        }
    }
}
