//! # Supplies
//!
//! Golden fuel tanks and round solar arrays.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::shared::{Ground, circle, foot, turned};
use crate::scene::{Finish, Kit};

/// Direction in which the solar arrays face, roughly the sun of the first
/// sector.
const SUNNY: Vec3 = Vec3::new(0.62, 0.36, 0.7);

/// Golden tanks in a frame of bent tubes.
pub(super) fn tanks(kit: &mut Kit, ground: Ground) {
    const RADIUS: f32 = 0.95;
    const COUNT: usize = 3;
    let last = COUNT as f32 - 0.5;
    let place = |index: f32| ground(-19.8 + index * 2.25, -16.5);
    let level = place(1.0).y;
    let at = |index: f32, height: f32, z: f32| place(index).with_y(level + height) + Vec3::Z * z;

    for index in 0..COUNT {
        let index = index as f32;
        let pose = Transform::from_translation(at(index, 3.3, 0.0));
        kit.tank(Finish::PolishedGold, pose, RADIUS, 2.35);
        for height in [-1.35, 1.35] {
            let strap = pose * Transform::from_xyz(0.0, height, 0.0);
            kit.hoop(Finish::Steel, strap, RADIUS + 0.005, 0.03);
        }
        // A tap under every tank.
        kit.pipe(
            Finish::Steel,
            &[at(index, 1.0, 0.0), at(index, 0.55, 0.0)],
            0.09,
        );
        kit.ball(Finish::Steel, at(index, 0.55, 0.0), 0.16);
    }

    // Hoops between the tanks, joined by rails.
    for index in 0..=COUNT {
        let index = index as f32 - 0.5;
        for z in [-1.25, 1.25] {
            let pad = at(index, 0.0, z * 1.15).with_y(place(index).y);
            kit.pipe(
                Finish::SatinGold,
                &[pad + Vec3::Y * 0.15, at(index, 1.0, z)],
                0.07,
            );
            foot(kit, pad, 0.4);
        }
        let arch: Vec<Vec3> = (0..=32)
            .map(|step| {
                let angle = step as f32 / 32.0 * PI;
                let bend = |value: f32| value.signum() * value.abs().powf(0.4);
                at(
                    index,
                    1.0 + 4.95 * bend(angle.sin()),
                    -1.25 * bend(angle.cos()),
                )
            })
            .collect();
        kit.pipe(Finish::Steel, &arch, 0.065);
    }
    for (height, z) in [
        (1.0, 1.25),
        (1.0, -1.25),
        (3.4, 1.25),
        (3.4, -1.25),
        (5.95, 0.0),
    ] {
        kit.pipe(
            Finish::Steel,
            &[at(-0.5, height, z), at(last, height, z)],
            0.055,
        );
    }
    kit.pipe(
        Finish::Steel,
        &[at(-0.2, 0.55, 0.0), at(last + 0.5, 0.55, 0.0)],
        0.09,
    );
    let end = ground(-11.4, -16.5) + Vec3::Y * 0.08;
    kit.pipe(Finish::Steel, &[at(last + 0.5, 0.55, 0.0), end], 0.09);
}

/// A round solar array on a post.
pub(super) fn solar_disc(kit: &mut Kit, ground: Vec3) {
    const RADIUS: f32 = 2.5;
    let hub = ground + Vec3::Y * 3.6;
    kit.tube(Finish::White, ground - Vec3::Y * 0.3, hub, (0.17, 0.12), 32);
    foot(kit, ground, 0.6);
    let pose = turned(hub + SUNNY.normalize() * 0.25, SUNNY);
    kit.revolve(Finish::Solar, pose, &[(RADIUS, 0.03), (0.0, 0.03)], 72);
    kit.revolve(Finish::White, pose, &[(0.0, 0.0), (RADIUS, 0.0)], 72);
    kit.hoop(Finish::Steel, pose, RADIUS, 0.07);
    for share in [0.36, 0.68] {
        kit.hoop(Finish::Trim, pose, RADIUS * share, 0.035);
    }
    for spoke in circle(12, 0.0) {
        let ends = [pose.translation, pose * (spoke * RADIUS)];
        kit.pipe(Finish::Trim, &ends, 0.035);
    }
    kit.ball(Finish::SatinGold, pose.translation, 0.3);
}
