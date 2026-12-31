//! # Lander model
//!
//! A round white cabin above a ring of golden tanks in a curved frame, on four
//! legs. The model is split into parts so that it can come apart.

mod cabin;
mod landing_gear;
mod legs;
mod tanks;

use bevy::prelude::*;

use super::{Finishes, Kit};
use crate::lander::{Lander, STANDING_HEIGHT, SmoothPose};
pub use landing_gear::engine_bells;

/// Attitude thrusters on the right and in front, above the footpads. The other
/// three groups mirror these.
pub const THRUSTERS: Vec3 = Vec3::new(1.95, 4.95, 1.35);

/// Offset, half extents and shapes of a piece.
type Part = (Vec3, Vec3, Kit);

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
    app.add_systems(Update, build).add_systems(
        PostUpdate,
        (follow_body, legs::follow_suspension).before(TransformSystems::Propagate),
    );
}

// Helper functions

fn build(
    mut commands: Commands,
    new_landers: Query<&SmoothPose, Added<Lander>>,
    models: Query<Entity, With<LanderModel>>,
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
                smooth.pose,
                Visibility::default(),
            ))
            .with_children(|parent| {
                for (offset, half_extents, kit) in parts() {
                    parent
                        .spawn((
                            Transform::from_translation(offset),
                            Visibility::default(),
                            ModelPart { half_extents },
                        ))
                        .with_children(|part| kit.spawn(part, &mut meshes, &finishes));
                }
                for piece in legs::pieces() {
                    parent
                        .spawn((piece, piece.pose(0.0), Visibility::default(), piece.size()))
                        .with_children(|part| piece.model().spawn(part, &mut meshes, &finishes));
                }
            });
    }
}

fn follow_body(bodies: Query<&SmoothPose>, mut models: Query<&mut Transform, With<LanderModel>>) {
    let (Ok(smooth), Ok(mut transform)) = (bodies.single(), models.single_mut()) else {
        return;
    };
    *transform = smooth.pose;
}

/// A piece modelled with the footpads at height zero, moved to its own centre.
fn part(center: Vec3, half_extents: Vec3, model: impl FnOnce(&mut Kit, Vec3)) -> Part {
    let mut kit = Kit::default();
    model(&mut kit, -center);
    (center - Vec3::Y * STANDING_HEIGHT, half_extents, kit)
}

fn parts() -> Vec<Part> {
    let mut parts = vec![
        part(
            Vec3::new(0.0, 1.9, 0.0),
            Vec3::new(1.6, 0.3, 1.6),
            landing_gear::base,
        ),
        part(
            Vec3::new(0.0, 1.05, 0.0),
            Vec3::new(1.0, 0.4, 1.0),
            landing_gear::engines,
        ),
        part(
            Vec3::new(0.0, 3.6, 0.0),
            Vec3::new(1.2, 1.2, 1.2),
            tanks::frame,
        ),
        part(cabin::CENTER, Vec3::splat(0.95), cabin::cabin),
    ];
    for center in tanks::positions() {
        let half = Vec3::new(0.4, 1.2, 0.4);
        parts.push(part(center, half, |kit, origin| {
            tanks::tank(kit, origin + center);
        }));
    }
    for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let side = Vec3::new(x, 1.0, z);
        parts.push(part(THRUSTERS * side, Vec3::splat(0.25), |kit, origin| {
            cabin::thrusters(kit, origin, side);
        }));
    }

    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_a_size_and_sits_near_the_body() {
        for (offset, half_extents, _) in parts() {
            assert!(half_extents.min_element() > 0.0);
            assert!(offset.length() < 6.0);
        }
    }
}
