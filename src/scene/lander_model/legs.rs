//! # Legs
//!
//! Struts that slide into each other as the suspension gives way. Each piece is
//! modelled along the Y axis around its own middle and posed between the hull
//! and the foot.

use bevy::prelude::*;

use super::ModelPart;
use crate::{
    lander::{EXTENSION, LEGS, PAD_OFFSET, STANDING_HEIGHT, Suspension},
    scene::{Finish, Kit},
};

const SLEEVE_LENGTH: f32 = 1.98;
const PISTON_LENGTH: f32 = 1.6;

/// Length of a brace with a fuelled lander at rest.
const BRACE_LENGTH: f32 = 2.43;

/// Height of the ankle joint above the sole of the foot.
const ANKLE: f32 = 0.2;

/// A piece of a leg that moves with the suspension.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct LegPiece {
    leg: usize,
    shape: Shape,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    /// Upper half of the main strut, hinged to the hull.
    Sleeve,
    /// Lower half, which slides into the sleeve.
    Piston,
    /// A thinner strut that keeps the leg from swinging, on either side.
    Brace(f32),
    Foot,
}

/// Every piece of the four legs.
pub(super) fn pieces() -> impl Iterator<Item = LegPiece> {
    let shapes = [
        Shape::Sleeve,
        Shape::Piston,
        Shape::Brace(-1.0),
        Shape::Brace(1.0),
        Shape::Foot,
    ];
    (0..LEGS.len()).flat_map(move |leg| shapes.map(|shape| LegPiece { leg, shape }))
}

impl LegPiece {
    pub(super) fn size(self) -> ModelPart {
        let half_extents = match self.shape {
            Shape::Sleeve => Vec3::new(0.14, SLEEVE_LENGTH / 2.0, 0.14),
            Shape::Piston => Vec3::new(0.08, PISTON_LENGTH / 2.0, 0.08),
            Shape::Brace(_) => Vec3::new(0.05, BRACE_LENGTH / 2.0, 0.05),
            Shape::Foot => Vec3::new(0.45, 0.1, 0.45),
        };
        ModelPart { half_extents }
    }

    pub(super) fn model(self) -> Kit {
        let mut kit = Kit::default();
        let strut = |length: f32| [Vec3::NEG_Y, Vec3::Y].map(|end| end * length / 2.0);
        match self.shape {
            Shape::Sleeve => {
                kit.pipe(Finish::White, &strut(SLEEVE_LENGTH), 0.115);
                // Clamps at the hinge and where the piston comes out.
                for height in [-SLEEVE_LENGTH / 2.0, SLEEVE_LENGTH / 2.0 - 0.23] {
                    let clamp = Vec3::Y * height;
                    kit.capped_tube(Finish::Steel, clamp, clamp + Vec3::Y * 0.13, 0.14, 24);
                }
            }
            Shape::Piston => kit.pipe(Finish::SatinGold, &strut(PISTON_LENGTH), 0.075),
            Shape::Brace(_) => kit.pipe(Finish::Steel, &strut(BRACE_LENGTH), 0.05),
            Shape::Foot => foot(&mut kit),
        }
        kit
    }

    /// Place in the model for a leg that is compressed by `compression`.
    pub(super) fn pose(self, compression: f32) -> Transform {
        let side = LEGS[self.leg];
        let spread = Vec3::new(side.x, 0.0, side.y);
        let sole = spread * PAD_OFFSET + Vec3::Y * (compression - EXTENSION - STANDING_HEIGHT);
        let ankle = sole + Vec3::Y * ANKLE;
        let hip = spread * 1.3 + Vec3::Y * (2.2 - STANDING_HEIGHT);
        let down = (ankle - hip).normalize();
        let knee = hip + down * SLEEVE_LENGTH;

        match self.shape {
            Shape::Sleeve => between(knee, hip, SLEEVE_LENGTH),
            Shape::Piston => between(ankle, ankle - down * PISTON_LENGTH, PISTON_LENGTH),
            Shape::Brace(hand) => {
                let sideways = Vec3::new(-spread.z, 0.0, spread.x) * hand * 0.75;
                let root = spread * 0.95 + Vec3::Y * (1.72 - STANDING_HEIGHT) + sideways;
                between(knee, root, BRACE_LENGTH)
            }
            Shape::Foot => Transform::from_translation(sole),
        }
    }
}

/// Moves the legs along with the springs.
pub(super) fn follow_suspension(
    landers: Query<&Suspension>,
    mut pieces: Query<(&LegPiece, &mut Transform), With<ChildOf>>,
) {
    let Ok(suspension) = landers.single() else {
        return;
    };
    for (piece, mut transform) in &mut pieces {
        *transform = piece.pose(suspension.compression[piece.leg]);
    }
}

// Helper functions

/// Lays a strut of the given length between two points, stretched to fit.
fn between(from: Vec3, to: Vec3, length: f32) -> Transform {
    let axis = to - from;
    Transform::from_translation(from.midpoint(to))
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis.normalize()))
        .with_scale(Vec3::new(1.0, axis.length() / length, 1.0))
}

/// A shallow round dish with a ball joint.
fn foot(kit: &mut Kit) {
    let dish = [
        (0.0, 0.0),
        (0.3, 0.0),
        (0.44, 0.05),
        (0.5, 0.14),
        (0.48, 0.15),
        (0.4, 0.09),
        (0.0, 0.08),
    ];
    kit.revolve(Finish::SatinGold, Transform::IDENTITY, &dish, 48);
    kit.ball(Finish::Steel, Vec3::Y * ANKLE, 0.13);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lander::TRAVEL;

    /// The lower and the upper end of a strut.
    fn ends(shape: Shape, compression: f32) -> [Vec3; 2] {
        let piece = LegPiece { leg: 0, shape };
        let half = piece.size().half_extents.y;
        let pose = piece.pose(compression);
        [Vec3::NEG_Y, Vec3::Y].map(|end| pose * (end * half))
    }

    #[test]
    fn piston_stays_inside_the_sleeve_over_the_whole_travel() {
        for compression in [0.0, EXTENSION, TRAVEL] {
            let [knee, hip] = ends(Shape::Sleeve, compression);
            let [ankle, top] = ends(Shape::Piston, compression);

            assert!(ankle.distance(top) > ankle.distance(knee) + 0.1);
            assert!(ankle.distance(top) < ankle.distance(hip));
        }
    }

    #[test]
    fn braces_hardly_stretch_over_the_whole_travel() {
        for compression in [0.0, EXTENSION, TRAVEL] {
            let [low, high] = ends(Shape::Brace(1.0), compression);
            let stretch = low.distance(high) / BRACE_LENGTH;

            assert!((stretch - 1.0).abs() < 0.12, "stretched {stretch} times");
        }
    }

    #[test]
    fn foot_stands_on_the_ground_under_a_lander_at_rest() {
        let foot = LegPiece {
            leg: 2,
            shape: Shape::Foot,
        };

        let sole = foot.pose(EXTENSION).translation;

        assert!((sole.y + STANDING_HEIGHT).abs() < 1e-5);
    }
}
