//! # Canister
//!
//! A lying round tank in a frame of bent tubes, like the tanks of the lander.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::{Finish, Kit};

/// Returns where the lamp goes.
pub(super) fn build(kit: &mut Kit) -> Vec3 {
    let center = Vec3::Y * 0.5;
    let lying = Transform::from_translation(center)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::X));
    kit.tank(Finish::SatinGold, lying, 0.41, 0.64);
    for x in [-0.2, 0.2] {
        kit.hoop(
            Finish::Steel,
            lying * Transform::from_xyz(0.0, x, 0.0),
            0.413,
            0.014,
        );
    }
    let stripe = [(0.418, -0.07), (0.418, 0.07)];
    kit.revolve(Finish::Orange, lying, &stripe, 48);
    for end in [-1.0, 1.0] {
        let aim = Quat::from_rotation_arc(Vec3::Y, Vec3::X * end);
        let valve = Transform::from_translation(center + Vec3::X * end * 0.6).with_rotation(aim);
        let neck = [(0.12, 0.0), (0.12, 0.07), (0.09, 0.09), (0.0, 0.09)];
        kit.revolve(Finish::Steel, valve, &neck, 32);
    }

    // Two rounded hoops, joined by rails.
    for x in [-0.44, 0.44] {
        let hoop: Vec<Vec3> = (0..=40)
            .map(|step| {
                let angle = step as f32 / 40.0 * TAU + FRAC_PI_2 / 2.0;
                let bend = |value: f32| value.signum() * value.abs().powf(0.45) * 0.47;
                center + Vec3::new(x, bend(angle.sin()), bend(angle.cos()))
            })
            .collect();
        kit.pipe(Finish::Steel, &hoop, 0.033);
    }
    for (y, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let rail = center + Vec3::new(0.0, y, z) * 0.402;
        let half = Vec3::X * 0.6;
        kit.pipe(Finish::Steel, &[rail - half, rail + half], 0.033);
    }
    let bar = center + Vec3::Y * 0.47;
    let half = Vec3::X * 0.44;
    kit.pipe(Finish::Steel, &[bar - half, bar + half], 0.033);
    bar
}
