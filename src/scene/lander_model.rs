//! # Lander model
//!
//! A white cabin above two golden tanks, on three legs. The model is split into
//! parts so that the legs can slide and the lander can come apart.

mod asset;
mod cockpit;
mod pieces;

use bevy::prelude::*;

use super::{Finish, Finishes, Kit};
use crate::lander::{Lander, STANDING_HEIGHT, SmoothPose, Suspension};
use asset::LanderAsset;
use pieces::{CABIN, PIECES, Piston};

/// Attitude thrusters on the right, above the footpads. Those on the left mirror
/// these.
pub const THRUSTERS: Vec3 = Vec3::new(2.6, 3.7, 1.6);

/// One of the two engines.
#[derive(Debug, Clone, Copy)]
pub struct EngineBell {
    /// Middle of the opening, above the footpads.
    pub rim: Vec3,
    pub radius: f32,
}

/// The engine in the middle and the one in front of it.
pub const ENGINE_BELLS: [EngineBell; 2] = [
    EngineBell {
        rim: Vec3::new(-0.02, 0.71, -0.11),
        radius: 0.56,
    },
    EngineBell {
        rim: Vec3::new(0.08, 0.71, 1.59),
        radius: 0.56,
    },
];

/// Middle of the forks that carry the cargo, above the footpads.
const FORKS: Vec3 = Vec3::new(0.0, 1.12, 2.7);

/// Root of the visible lander, which follows the physics body.
#[derive(Component)]
pub struct LanderModel;

/// A piece that can break off, with half extents for its collider.
#[derive(Component, Clone, Copy)]
pub struct ModelPart {
    pub half_extents: Vec3,
}

/// Builds the model for every new lander and keeps it in place.
pub fn plugin(app: &mut App) {
    app.add_plugins(asset::plugin)
        .add_systems(Update, build)
        .add_systems(
            PostUpdate,
            (follow_body, follow_suspension).before(TransformSystems::Propagate),
        );
}

// Helper functions

fn build(
    mut commands: Commands,
    new_landers: Query<&SmoothPose, Added<Lander>>,
    models: Query<Entity, With<LanderModel>>,
    asset: Res<LanderAsset>,
    assets: Res<AssetServer>,
    finishes: Res<Finishes>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for smooth in &new_landers {
        for model in &models {
            commands.entity(model).despawn();
        }

        commands
            .spawn((
                Name::new("Lander model"),
                LanderModel,
                smooth.turned(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                for (index, piece) in PIECES.iter().enumerate() {
                    let mut part = parent.spawn((
                        Name::new(piece.name),
                        piece.part(),
                        Mesh3d(asset::mesh(&assets, index)),
                        MeshMaterial3d(asset.material_of(piece.name)),
                        Transform::from_translation(piece.offset()),
                    ));
                    if let Some(piston) = piece.piston {
                        part.insert(piston);
                    }
                    if piece.name == CABIN {
                        part.with_children(|cabin| {
                            cockpit::spawn(cabin, piece.center, &mut meshes, &finishes);
                        });
                    }
                }
                parent
                    .spawn((
                        Transform::from_translation(FORKS - Vec3::Y * STANDING_HEIGHT),
                        Visibility::default(),
                        ModelPart {
                            half_extents: Vec3::new(1.2, 0.05, 1.5),
                        },
                    ))
                    .with_children(|part| forks().spawn(part, &mut meshes, &finishes));
            });
    }
}

fn follow_body(bodies: Query<&SmoothPose>, mut models: Query<&mut Transform, With<LanderModel>>) {
    let (Ok(smooth), Ok(mut transform)) = (bodies.single(), models.single_mut()) else {
        return;
    };
    *transform = smooth.turned();
}

/// Slides the pistons along with the springs.
fn follow_suspension(
    landers: Query<&Suspension>,
    mut pistons: Query<(&Piston, &mut Transform), With<ChildOf>>,
) {
    let Ok(suspension) = landers.single() else {
        return;
    };
    for (piston, mut transform) in &mut pistons {
        transform.translation = piston.offset(suspension.compression[piston.leg()]);
    }
}

/// Bars below the tanks that carry two crates.
fn forks() -> Kit {
    let mut kit = Kit::default();
    for x in [-1.15, -0.62, 0.62, 1.15] {
        let bar = [Vec3::new(x, 0.08, -1.5), Vec3::new(x, 0.0, 1.5)];
        kit.pipe(Finish::Steel, &bar, 0.035);
    }
    let end = Vec3::new(1.15, 0.0, 1.5);
    kit.pipe(Finish::Steel, &[end, end - Vec3::X * 2.3], 0.035);
    kit
}
