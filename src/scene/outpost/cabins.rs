//! # Cabins
//!
//! Round cabins on legs, like the cabin of the lander.

use bevy::prelude::*;

use super::shared::{Ground, circle, foot, window};
use crate::scene::{Finish, Kit};

/// A ball in a cradle on six legs, with an airlock underneath.
pub(super) fn cabin(kit: &mut Kit, ground: Ground, center: Vec3, radius: f32) {
    kit.ball(Finish::White, center, radius);
    let site = ground(0.0, 0.0).x;
    let floor = |point: Vec3| ground(point.x - site, point.z);

    let belt = Transform::from_translation(center - Vec3::Y * radius * 0.1);
    kit.hoop(Finish::Steel, belt, radius, 0.07);
    let low = center - Vec3::Y * radius * 0.85;
    let ring = Transform::from_translation(low);
    kit.hoop(Finish::Steel, ring, radius * 0.95, 0.08);
    let heads: Vec<Vec3> = circle(12, 0.0).collect();
    for (index, foot) in circle(12, 0.5).enumerate() {
        let foot = low + foot * radius * 0.95;
        for head in [heads[index], heads[(index + 1) % 12]] {
            let head = belt.translation + head * radius * 1.01;
            kit.pipe(Finish::Steel, &[foot, head], 0.045);
        }
    }
    for spoke in circle(6, 0.5) {
        let hip = low + spoke * radius * 0.95;
        let pad = floor(center + spoke * radius * 1.25);
        let knee = hip.lerp(pad, 0.55);
        kit.pipe(Finish::White, &[hip, knee], 0.15);
        kit.pipe(Finish::SatinGold, &[knee, pad + Vec3::Y * 0.2], 0.1);
        kit.ball(Finish::Steel, hip, 0.2);
        foot(kit, pad, 0.55);
    }

    // The airlock with an orange stripe.
    let bottom = floor(center).y - center.y;
    let width = radius * 0.42;
    let drum = [
        (0.0, bottom + 0.15),
        (width, bottom + 0.15),
        (width + 0.1, bottom + 0.3),
        (width + 0.1, -radius * 0.7),
    ];
    let pose = Transform::from_translation(center);
    kit.revolve(Finish::White, pose, &drum, 64);
    let stripe = pose * Transform::from_xyz(0.0, bottom + 0.55, 0.0);
    kit.hoop(Finish::Orange, stripe, width + 0.09, 0.05);

    for (x, y, size) in [(-0.62, 0.3, 0.17), (-0.02, 0.32, 0.27), (0.6, 0.3, 0.17)] {
        let outward = Vec3::new(x, y, 0.85).normalize();
        window(kit, center + outward * radius, outward, size * radius * 0.6);
    }
    let hatch = Transform::from_translation(center + Vec3::Y * (radius - 0.12));
    let outline = [
        (radius * 0.3, 0.0),
        (radius * 0.3, 0.3),
        (radius * 0.26, 0.38),
        (0.0, 0.38),
    ];
    kit.revolve(Finish::Steel, hatch, &outline, 48);
}
