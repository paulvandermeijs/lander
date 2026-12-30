//! # Shared parts
//!
//! Windows, tunnels, dishes and other parts that several buildings use.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use crate::{
    cargo::{RACK_DEPTH, RACK_HEIGHT, RACK_SPACING, RACK_START},
    scene::{Finish, Kit},
};

/// Gives the ground at a place relative to the middle of the base.
pub(super) type Ground<'a> = &'a dyn Fn(f32, f32) -> Vec3;

/// A pose at `position` with its Y axis along `up`.
pub(super) fn turned(position: Vec3, up: Vec3) -> Transform {
    Transform::from_translation(position)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, up.normalize()))
}

/// A lit round window in a steel rim.
pub(super) fn window(kit: &mut Kit, position: Vec3, outward: Vec3, size: f32) {
    let pose = turned(position, outward);
    let rim = size * 1.2;
    let outline = [(rim, -0.15), (rim, 0.09), (size, 0.09), (size, 0.0)];
    kit.revolve(Finish::Steel, pose, &outline, 48);
    kit.revolve(Finish::LampWarm, pose, &[(size, 0.05), (0.0, 0.05)], 48);
}

/// A white tunnel with steel rings.
pub(super) fn tunnel(kit: &mut Kit, from: Vec3, to: Vec3, radius: f32) {
    kit.tube(Finish::White, from, to, (radius, radius), 64);
    let length = from.distance(to);
    let rings = (length / 1.1).max(2.0) as usize;
    for ring in 0..=rings {
        let position = from.lerp(to, ring as f32 / rings as f32);
        kit.hoop(Finish::Steel, turned(position, to - from), radius, 0.05);
    }
}

/// A golden foot like those of the lander, with a ball joint.
pub(super) fn foot(kit: &mut Kit, ground: Vec3, radius: f32) {
    let outline = [
        (0.0, 0.0),
        (0.6, 0.0),
        (0.88, 0.1),
        (1.0, 0.28),
        (0.96, 0.3),
        (0.8, 0.18),
        (0.0, 0.16),
    ];
    let outline = outline.map(|(r, h)| (r * radius, h * radius));
    kit.revolve(
        Finish::SatinGold,
        Transform::from_translation(ground),
        &outline,
        48,
    );
    kit.ball(
        Finish::Steel,
        ground + Vec3::Y * radius * 0.38,
        radius * 0.27,
    );
}

/// An antenna dish that looks along `aim`.
pub(super) fn dish(kit: &mut Kit, position: Vec3, aim: Vec3, radius: f32) {
    let pose = turned(position, aim);
    let bowl: Vec<_> = (0..=14)
        .map(|step| {
            let t = step as f32 / 14.0;
            (radius * t, radius * 0.36 * t * t)
        })
        .collect();
    kit.revolve(Finish::White, pose, &bowl, 64);
    let inside: Vec<_> = bowl.iter().rev().map(|&(r, h)| (r, h + 0.03)).collect();
    kit.revolve(Finish::White, pose, &inside, 64);
    let rim = pose * Transform::from_xyz(0.0, radius * 0.36 + 0.015, 0.0);
    kit.hoop(Finish::Steel, rim, radius, 0.03);
    let feed = pose * Vec3::new(0.0, radius * 0.75, 0.0);
    for index in 0..3 {
        let angle = index as f32 / 3.0 * TAU;
        let spot = Vec3::new(angle.sin() * 0.7, 0.18, angle.cos() * 0.7) * radius;
        kit.pipe(Finish::Steel, &[pose * spot, feed], 0.02);
    }
    kit.ball(Finish::Steel, feed, radius * 0.08);
}

/// A slim mast with a large dish and a red light on top.
pub(super) fn mast(kit: &mut Kit, ground: Vec3, height: f32) {
    let head = ground + Vec3::Y * height;
    kit.tube(Finish::White, ground, head, (0.16, 0.07), 32);
    let base = [(0.5, -0.3), (0.5, 0.12), (0.4, 0.2), (0.0, 0.2)];
    kit.revolve(
        Finish::Steel,
        Transform::from_translation(ground),
        &base,
        48,
    );
    for share in [0.35, 0.7, 0.9] {
        let ring = Transform::from_translation(ground + Vec3::Y * height * share);
        kit.hoop(Finish::Steel, ring, 0.13, 0.05);
    }
    kit.ball(Finish::LampRed, head + Vec3::Y * 0.1, 0.13);

    // An arm keeps the whole bowl in front of the mast.
    let aim = Vec3::new(-0.45, 0.42, 0.79);
    let joint = ground + Vec3::Y * height * 0.7;
    let hub = joint + aim.with_y(0.0).normalize() * 0.55;
    kit.pipe(Finish::Steel, &[joint, hub], 0.08);
    kit.ball(Finish::Steel, joint, 0.2);
    dish(kit, hub, aim, 1.35);
}

/// A low rack with room for `crates` delivered crates.
pub(super) fn rack(kit: &mut Kit, ground: Ground, crates: usize) {
    let length = crates as f32 * RACK_SPACING;
    let half = Vec3::new(length / 2.0, 0.09, 0.85);
    let start = ground(RACK_START, RACK_DEPTH) - Vec3::X * RACK_SPACING / 2.0;
    let height = ground(0.0, 0.0).y + RACK_HEIGHT - half.y;
    let pose = Transform::from_translation(start.with_y(height) + Vec3::X * half.x);
    kit.rounded_box(Finish::White, pose, half, 0.085);
    let stripe = Vec3::new(half.x + 0.012, 0.03, half.z + 0.012);
    kit.rounded_box(Finish::Orange, pose, stripe, 0.029);
    for index in 0..=crates {
        let reach = (index as f32 / crates as f32 * 2.0 - 1.0) * (half.x - 0.5);
        for z in [-0.55, 0.55] {
            let head = pose.translation + Vec3::new(reach, 0.0, z);
            kit.pipe(Finish::Steel, &[head, head - Vec3::Y * 0.5], 0.07);
        }
    }
}

/// Points on a circle around the Y axis.
pub(super) fn circle(count: usize, offset: f32) -> impl Iterator<Item = Vec3> {
    (0..count).map(move |index| {
        let angle = (index as f32 + offset) / count as f32 * TAU;
        Vec3::new(angle.sin(), 0.0, angle.cos())
    })
}

/// A quarter circle of points from the edge of a dome to its top.
pub(super) fn meridian(foot: Vec3, spoke: Vec3, size: (f32, f32), until: f32) -> Vec<Vec3> {
    (0..=20)
        .map(|step| {
            let angle = step as f32 / 20.0 * FRAC_PI_2 * until;
            foot + spoke * angle.cos() * size.0 + Vec3::Y * angle.sin() * size.1
        })
        .collect()
}
