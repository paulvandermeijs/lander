//! # Tanks
//!
//! The ring of golden tanks and the curved frame around it.

use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};

use bevy::prelude::*;

use crate::scene::{Finish, Kit};

/// Bottom and top of the frame, above the footpads.
pub(super) const FRAME: (f32, f32) = (2.05, 5.05);

/// Middle of every tank, above the footpads.
pub(super) fn positions() -> impl Iterator<Item = Vec3> {
    (0..8).map(|index| {
        let angle = FRAC_PI_8 + index as f32 * FRAC_PI_4;
        Vec3::new(angle.sin() * 1.5, 3.55, angle.cos() * 1.5)
    })
}

pub(super) fn tank(kit: &mut Kit, center: Vec3) {
    let pose = Transform::from_translation(center);
    kit.tank(Finish::PolishedGold, pose, 0.47, 1.24);
    for height in [-0.7, 0.7] {
        let pose = pose * Transform::from_xyz(0.0, height, 0.0);
        kit.hoop(Finish::Steel, pose, 0.472, 0.016);
    }
}

pub(super) fn frame(kit: &mut Kit, origin: Vec3) {
    // Central column.
    let column = Transform::from_translation(origin + Vec3::Y * 3.6);
    kit.tank(Finish::Steel, column, 0.72, 1.5);

    // Ribs that curve around the tanks from the base to the cabin.
    let (low, high) = FRAME;
    for index in 0..8 {
        let angle = index as f32 * FRAC_PI_4;
        let spoke = Vec3::new(angle.sin(), 0.0, angle.cos());
        let rib: Vec<Vec3> = (0..=28)
            .map(|step| {
                let t = step as f32 / 28.0 * 2.0 - 1.0;
                let radius = 0.95 + 1.1 * (1.0 - t.abs().powi(5)).powf(0.45);
                let height = low.midpoint(high) + (high - low) / 2.0 * t;
                origin + spoke * radius + Vec3::Y * height
            })
            .collect();
        kit.pipe(Finish::Steel, &rib, 0.038);
        // Pressure spheres between the ribs and the cabin.
        if index % 2 == 1 {
            kit.ball(Finish::Steel, origin + spoke * 1.15 + Vec3::Y * 4.98, 0.2);
        }
    }
    let middle = Transform::from_translation(origin + Vec3::Y * low.midpoint(high));
    kit.hoop(Finish::Steel, middle, 2.05, 0.035);
    let top = Transform::from_translation(origin + Vec3::Y * high);
    kit.hoop(Finish::Steel, top, 0.98, 0.06);
}
