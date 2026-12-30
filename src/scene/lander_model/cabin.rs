//! # Cabin
//!
//! The round crew cabin with its antenna, and the attitude thrusters.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use super::{THRUSTERS, tanks};
use crate::scene::{Finish, Kit};

/// Middle of the cabin, above the footpads.
pub(super) const CENTER: Vec3 = Vec3::new(0.0, 6.2, 0.0);

const RADIUS: f32 = 1.05;

pub(super) fn cabin(kit: &mut Kit, origin: Vec3) {
    let (center, radius) = (origin + CENTER, RADIUS);
    kit.ball(Finish::White, center, radius);
    let pose = Transform::from_translation(center);
    kit.hoop(
        Finish::Steel,
        pose * Transform::from_xyz(0.0, -0.12, 0.0),
        radius,
        0.03,
    );

    // Cradle between the frame and the belt of the cabin.
    for index in 0..8 {
        let node = |index: f32, radius: f32, height: f32| {
            let angle = index * FRAC_PI_4;
            origin + Vec3::new(angle.sin() * radius, height, angle.cos() * radius)
        };
        let index = index as f32;
        for side in [0.0, 1.0] {
            let foot = node(index + side, 0.98, tanks::FRAME.1);
            let head = node(index + 0.5, radius + 0.01, center.y - origin.y - 0.12);
            kit.pipe(Finish::Steel, &[foot, head], 0.026);
        }
    }

    // One large and one small window.
    for (x, y, size) in [(0.12, 0.3, 0.3), (-0.55, 0.3, 0.15)] {
        let direction = Vec3::new(x, y, 1.0).normalize();
        let port = Transform::from_translation(center + direction * radius)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction));
        kit.revolve(
            Finish::Steel,
            port,
            &[
                (size + 0.06, -0.05),
                (size + 0.06, 0.08),
                (size, 0.08),
                (size, 0.0),
            ],
            48,
        );
        kit.revolve(Finish::LampWarm, port, &[(size, 0.05), (0.0, 0.05)], 48);
    }

    // Docking port on top and a dish on an arm.
    let hatch = Transform::from_translation(center + Vec3::Y * (radius - 0.08));
    kit.revolve(
        Finish::Aluminium,
        hatch,
        &[(0.34, 0.0), (0.34, 0.2), (0.28, 0.24), (0.0, 0.24)],
        40,
    );
    let foot = center + Vec3::new(0.8, 0.55, -0.35);
    let head = center + Vec3::new(1.6, 0.95, -0.2);
    kit.pipe(Finish::Steel, &[foot, head], 0.04);
    dish(kit, head, Vec3::new(0.35, 0.8, 0.5).normalize(), 0.48);
}

/// Four small nozzles on an arm. `side` mirrors them to one of the corners.
pub(super) fn thrusters(kit: &mut Kit, origin: Vec3, side: Vec3) {
    let center = origin + THRUSTERS * side;
    let root = origin + Vec3::new(1.05, 5.05, 0.75) * side;
    kit.pipe(Finish::Steel, &[root, center], 0.045);
    kit.ball(Finish::Steel, center, 0.15);
    for direction in [Vec3::Y, Vec3::NEG_Y, Vec3::X * side.x, Vec3::Z * side.z] {
        let pose = Transform::from_translation(center)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction));
        kit.revolve(
            Finish::Nozzle,
            pose,
            &[(0.04, 0.12), (0.07, 0.2), (0.105, 0.34)],
            24,
        );
    }
}

// Helper functions

/// An antenna dish that looks along `aim`.
fn dish(kit: &mut Kit, position: Vec3, aim: Vec3, radius: f32) {
    let pose =
        Transform::from_translation(position).with_rotation(Quat::from_rotation_arc(Vec3::Y, aim));
    let bowl: Vec<_> = (0..=10)
        .map(|step| {
            let t = step as f32 / 10.0;
            (radius * t, radius * 0.38 * t * t)
        })
        .collect();
    kit.revolve(Finish::White, pose, &bowl, 48);
    let inside: Vec<_> = bowl.iter().rev().map(|&(r, h)| (r, h + 0.012)).collect();
    kit.revolve(Finish::White, pose, &inside, 48);
    let feed = pose * Vec3::new(0.0, radius * 0.7, 0.0);
    kit.pipe(Finish::Steel, &[position, feed], 0.014);
    kit.ball(Finish::Steel, feed, 0.04);
}
