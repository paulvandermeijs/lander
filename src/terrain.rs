//! # Terrain
//!
//! The lunar surface: its shape, the collider and the visible mesh.

pub mod grid;
pub mod shape;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

pub use shape::Terrain;

/// Marks colliders that belong to the ground.
#[derive(Component)]
pub struct Ground;

/// Marks everything that disappears when another sector is built.
#[derive(Component)]
pub struct SectorEntity;

/// Steps that run when the terrain has changed. They live in `PreUpdate`, away
/// from the systems that change it, so clearing never removes new entities.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SectorSystems {
    Clear,
    Build,
}

/// Rebuilds the ground collider whenever the terrain changes.
pub fn plugin(app: &mut App) {
    app.configure_sets(
        PreUpdate,
        (SectorSystems::Clear, SectorSystems::Build)
            .chain()
            .run_if(resource_exists_and_changed::<Terrain>),
    )
    .add_systems(
        PreUpdate,
        (
            clear_sector.in_set(SectorSystems::Clear),
            spawn_ground_collider.in_set(SectorSystems::Build),
        ),
    );
}

// Helper functions

fn clear_sector(mut commands: Commands, entities: Query<Entity, With<SectorEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn spawn_ground_collider(mut commands: Commands, terrain: Res<Terrain>) {
    for patch in grid::collision_patches(&terrain) {
        let collider = match Collider::trimesh(patch.positions, patch.triangles) {
            Ok(collider) => collider,
            Err(err) => {
                error!("couldn't build the ground collider: {err:?}");
                continue;
            }
        };
        commands.spawn((
            Name::new("Ground collider"),
            Ground,
            SectorEntity,
            RigidBody::Fixed,
            collider,
            Friction::coefficient(0.9),
            Transform::default(),
        ));
    }
}
