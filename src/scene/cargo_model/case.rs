//! # Case
//!
//! A white hard case with crisp edges and a flush seam under the lid.

use bevy::prelude::*;

use super::{Finish, Kit};

/// Returns where the lamp goes.
pub(super) fn build(kit: &mut Kit) -> Vec3 {
    const EDGE: f32 = 0.035;
    let at = Transform::from_xyz;
    // The body and the lid meet at 0.7; the seam fills the groove between them.
    for (middle, half) in [(0.385, 0.315), (0.83, 0.13)] {
        let half = Vec3::new(0.64, half, 0.52);
        kit.rounded_box(Finish::White, at(0.0, middle, 0.0), half, EDGE);
    }
    let seam = Vec3::new(0.637, 0.06, 0.517);
    kit.rounded_box(Finish::Orange, at(0.0, 0.7, 0.0), seam, EDGE);

    for x in [-0.4, 0.4] {
        let skid = Vec3::new(0.07, 0.045, 0.46);
        kit.rounded_box(Finish::Steel, at(x, 0.045, 0.0), skid, 0.02);
        for z in [-0.52, 0.52] {
            let latch = Vec3::new(0.05, 0.085, 0.014);
            kit.rounded_box(Finish::Steel, at(x, 0.7, z), latch, 0.01);
        }
    }
    for x in [-1.0_f32, 1.0] {
        let grip = [(0.63, -0.17), (0.685, -0.15), (0.685, 0.15), (0.63, 0.17)];
        let grip = grip.map(|(reach, z)| Vec3::new(x * reach, 0.46, z));
        kit.pipe(Finish::Steel, &grip, 0.02);
    }

    Vec3::Y * 0.955
}
