//! # Drum
//!
//! An upright cylinder between two sturdy rings.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Finish, Kit};

/// Returns where the lamp goes.
pub(super) fn build(kit: &mut Kit) -> Vec3 {
    let shell = [
        (0.0, 0.05),
        (0.44, 0.05),
        (0.5, 0.11),
        (0.5, 0.8),
        (0.47, 0.88),
        (0.4, 0.93),
        (0.28, 0.96),
        (0.0, 0.97),
    ];
    kit.revolve(Finish::Steel, Transform::IDENTITY, &shell, 64);
    for height in [0.07, 0.8] {
        let ring = Transform::from_xyz(0.0, height, 0.0);
        kit.hoop(Finish::Steel, ring, 0.51, 0.05);
    }
    let stripe = [(0.508, 0.38), (0.508, 0.52)];
    kit.revolve(Finish::Orange, Transform::IDENTITY, &stripe, 64);

    // Struts between the rings and grips on the lid.
    for index in 0..6 {
        let angle = (index as f32 + 0.5) / 6.0 * TAU;
        let spoke = Vec3::new(angle.sin(), 0.0, angle.cos()) * 0.535;
        let ends = [spoke + Vec3::Y * 0.07, spoke + Vec3::Y * 0.8];
        kit.pipe(Finish::Steel, &ends, 0.026);
    }
    for x in [-0.3_f32, 0.3] {
        let grip = [(-0.15, 0.92), (-0.13, 1.03), (0.13, 1.03), (0.15, 0.92)];
        let grip = grip.map(|(z, height)| Vec3::new(x, height, z));
        kit.pipe(Finish::Steel, &grip, 0.022);
    }
    Vec3::Y * 0.965
}
