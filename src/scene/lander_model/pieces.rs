//! # Pieces
//!
//! The parts of the model in `lander.glb`, in the order of its meshes. The
//! script `tools/lander-model/convert.py` prints their places and sizes.

use bevy::prelude::*;

use super::ModelPart;
use crate::lander::{EXTENSION, STANDING_HEIGHT};

/// Colliders are smaller than the parts, which are round and stick into each
/// other: full boxes would burst apart in a crash.
const COLLIDER_SHARE: f32 = 0.8;

/// Parts that are treated differently from the others.
pub(super) const CABIN: &str = "Cabin";
pub(super) const WINDOW: &str = "Window";

/// A part of the lander as it stands on level ground with a full tank.
#[derive(Debug, Clone, Copy)]
pub(super) struct Piece {
    pub name: &'static str,
    /// Middle of the part above the soles of the feet.
    pub center: Vec3,
    half_extents: Vec3,
    pub piston: Option<Piston>,
}

/// The lower part of a leg, which slides into the upper part.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Piston {
    /// Index in `LEGS`.
    leg: usize,
    rest: Vec3,
    /// How far the piston moves for every metre that it goes up.
    slide: Vec3,
}

const fn fixed(name: &'static str, center: Vec3, half_extents: Vec3) -> Piece {
    Piece {
        name,
        center,
        half_extents,
        piston: None,
    }
}

const fn piston(
    name: &'static str,
    leg: usize,
    slide: Vec3,
    center: Vec3,
    half_extents: Vec3,
) -> Piece {
    let piston = Piston {
        leg,
        rest: center,
        slide,
    };
    Piece {
        name,
        center,
        half_extents,
        piston: Some(piston),
    }
}

pub(super) const PIECES: [Piece; 18] = [
    fixed(
        "Machinery",
        Vec3::new(0.042, 2.282, 0.87),
        Vec3::new(2.356, 1.236, 2.179),
    ),
    fixed(
        CABIN,
        Vec3::new(0.081, 4.006, 0.621),
        Vec3::new(2.435, 2.08, 2.525),
    ),
    fixed(
        "Strut back",
        Vec3::new(0.116, 1.978, -1.625),
        Vec3::new(0.598, 1.172, 0.901),
    ),
    fixed(
        "Strut right",
        Vec3::new(2.364, 1.977, 1.342),
        Vec3::new(0.729, 1.174, 0.62),
    ),
    fixed(
        "Strut left",
        Vec3::new(-2.358, 1.99, 1.424),
        Vec3::new(0.725, 1.184, 0.541),
    ),
    fixed(
        "Tank right",
        Vec3::new(0.887, 2.132, 2.179),
        Vec3::new(0.695, 0.939, 0.714),
    ),
    fixed(
        "Tank left",
        Vec3::new(-0.811, 2.132, 2.194),
        Vec3::new(0.695, 0.942, 0.711),
    ),
    fixed(
        "Pod left",
        Vec3::new(-2.124, 3.7, 1.505),
        Vec3::new(0.388, 0.685, 0.666),
    ),
    fixed(
        "Pod right",
        Vec3::new(2.204, 3.703, 1.507),
        Vec3::new(0.423, 0.694, 0.668),
    ),
    fixed(
        "Antenna",
        Vec3::new(0.337, 6.451, 1.445),
        Vec3::new(0.344, 0.437, 0.375),
    ),
    fixed(
        "Dish",
        Vec3::new(-1.16, 6.36, 1.194),
        Vec3::new(0.319, 0.476, 0.359),
    ),
    fixed(
        "Engine front",
        Vec3::new(0.08, 1.116, 1.589),
        Vec3::new(0.583, 0.412, 0.584),
    ),
    fixed(
        "Engine middle",
        Vec3::new(-0.016, 1.118, -0.106),
        Vec3::new(0.584, 0.409, 0.584),
    ),
    fixed(
        "Pod back",
        Vec3::new(-0.138, 3.707, -1.66),
        Vec3::new(0.742, 0.698, 0.297),
    ),
    fixed(
        WINDOW,
        Vec3::new(1.111, 4.973, 2.432),
        Vec3::new(0.522, 0.446, 0.4),
    ),
    piston(
        "Piston back",
        2,
        Vec3::new(-0.0903, 1.0, 0.3442),
        Vec3::new(-0.024, 0.58, -2.645),
        Vec3::new(0.559, 0.58, 0.549),
    ),
    piston(
        "Piston right",
        0,
        Vec3::new(-0.3053, 1.0, -0.1632),
        Vec3::new(3.1, 0.647, 1.891),
        Vec3::new(0.578, 0.647, 0.577),
    ),
    piston(
        "Piston left",
        1,
        Vec3::new(0.3285, 1.0, -0.1654),
        Vec3::new(-3.1, 0.65, 1.89),
        Vec3::new(0.578, 0.65, 0.576),
    ),
];

impl Piece {
    /// Place relative to the centre of mass of the lander.
    pub(super) fn offset(&self) -> Vec3 {
        self.center - Vec3::Y * STANDING_HEIGHT
    }

    pub(super) fn part(&self) -> ModelPart {
        ModelPart {
            half_extents: self.half_extents * COLLIDER_SHARE,
        }
    }
}

impl Piston {
    pub(super) fn leg(&self) -> usize {
        self.leg
    }

    /// Place relative to the centre of mass for a leg that is compressed by
    /// `compression`.
    pub(super) fn offset(&self, compression: f32) -> Vec3 {
        self.rest - Vec3::Y * STANDING_HEIGHT + self.slide * (compression - EXTENSION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lander::{LEGS, TRAVEL};

    fn pistons() -> impl Iterator<Item = (Piece, Piston)> {
        PIECES
            .into_iter()
            .filter_map(|piece| Some((piece, piece.piston?)))
    }

    #[test]
    fn every_leg_has_a_foot_where_the_physics_expect_it() {
        assert_eq!(pistons().count(), LEGS.len());
        for (piece, piston) in pistons() {
            let foot = piston.offset(EXTENSION);
            let expected = LEGS[piston.leg()];

            assert!((foot.x - expected.x).abs() < 0.1, "{}", piece.name);
            assert!((foot.z - expected.y).abs() < 0.1, "{}", piece.name);
            let sole = foot.y - piece.half_extents.y;
            assert!((sole + STANDING_HEIGHT).abs() < 0.01, "{}", piece.name);
        }
    }

    #[test]
    fn foot_moves_up_as_far_as_the_leg_is_compressed() {
        for (_, piston) in pistons() {
            let rise = piston.offset(TRAVEL).y - piston.offset(0.0).y;

            assert!((rise - TRAVEL).abs() < 1e-5);
        }
    }
}
