//! # Landing gear
//!
//! The base with its engines, cargo forks and legs.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::lander::PAD_OFFSET;
use crate::scene::{Finish, Kit};

/// One engine of the cluster.
#[derive(Debug, Clone, Copy)]
pub struct EngineBell {
    /// Middle of the opening, above the footpads.
    pub rim: Vec3,
    pub radius: f32,
    length: f32,
}

/// The engine in the middle and the six around it.
pub fn engine_bells() -> impl Iterator<Item = EngineBell> {
    let middle = EngineBell {
        rim: Vec3::Y * 0.62,
        radius: 0.4,
        length: 1.15,
    };
    let ring = (0..6).map(|index| {
        let angle = index as f32 / 6.0 * TAU;
        EngineBell {
            rim: Vec3::new(angle.sin() * 0.98, 0.78, angle.cos() * 0.98),
            radius: 0.33,
            length: 1.0,
        }
    });

    std::iter::once(middle).chain(ring)
}

pub(super) fn base(kit: &mut Kit, origin: Vec3) {
    let pose = Transform::from_translation(origin);
    let drum = [
        (0.0, 1.66),
        (1.5, 1.66),
        (1.62, 1.76),
        (1.62, 2.06),
        (1.52, 2.16),
        (0.0, 2.16),
    ];
    kit.revolve(Finish::White, pose, &drum, 72);
    let stripe = pose * Transform::from_xyz(0.0, 1.91, 0.0);
    kit.hoop(Finish::Orange, stripe, 1.605, 0.045);

    // Forks in front of the base that carry two crates.
    for x in [-1.08, -0.36, 0.36, 1.08] {
        let root = origin + Vec3::new(x, 1.7, 1.15);
        let bend = origin + Vec3::new(x, 1.61, 1.75);
        let tip = origin + Vec3::new(x, 1.61, 3.05);
        kit.pipe(Finish::Steel, &[root, bend, tip], 0.035);
    }
    let end = origin + Vec3::new(1.08, 1.61, 3.05);
    kit.pipe(Finish::Steel, &[end, end - Vec3::X * 2.16], 0.035);
}

pub(super) fn engines(kit: &mut Kit, origin: Vec3) {
    for bell in engine_bells() {
        engine(kit, origin + bell.rim, bell.radius, bell.length);
    }
}

pub(super) fn leg(kit: &mut Kit, origin: Vec3, x: f32, z: f32) {
    let spread = Vec3::new(x, 0.0, z);
    let hip = origin + spread * 1.3 + Vec3::Y * 2.2;
    let ankle = origin + spread * PAD_OFFSET + Vec3::Y * 0.2;
    let along = |t: f32| hip.lerp(ankle, t);

    kit.pipe(Finish::White, &[along(0.0), along(0.6)], 0.115);
    kit.pipe(Finish::SatinGold, &[along(0.6), along(1.0)], 0.075);
    for t in [0.03, 0.57] {
        kit.capped_tube(Finish::Steel, along(t), along(t + 0.04), 0.14, 24);
    }

    let knee = along(0.6);
    let sideways = Vec3::new(-z, 0.0, x) * x * z;
    for side in [-1.0, 1.0] {
        let root = origin + spread * 0.95 + Vec3::Y * 1.72 + sideways * side * 0.75;
        kit.pipe(Finish::Steel, &[root, knee], 0.05);
    }

    // Footpad, a shallow round dish with a ball joint.
    let pad = Transform::from_translation(origin + spread * PAD_OFFSET);
    let dish = [
        (0.0, 0.0),
        (0.3, 0.0),
        (0.44, 0.05),
        (0.5, 0.14),
        (0.48, 0.15),
        (0.4, 0.09),
        (0.0, 0.08),
    ];
    kit.revolve(Finish::SatinGold, pad, &dish, 48);
    kit.ball(Finish::Steel, ankle, 0.13);
}

// Helper functions

/// A bell with its rim at `rim` below a round chamber.
fn engine(kit: &mut Kit, rim: Vec3, radius: f32, length: f32) {
    let pose = Transform::from_translation(rim);
    // The inside is visible from below, the nozzle material has two sides.
    let bell: Vec<_> = (0..=14)
        .map(|step| {
            let t = step as f32 / 14.0;
            let flare = (1.0 - t).powf(0.62) * 0.74 + 0.26;
            (radius * flare, length * 0.68 * t)
        })
        .collect();
    kit.revolve(Finish::Nozzle, pose, &bell, 48);
    kit.hoop(Finish::Steel, pose, radius, radius * 0.035);
    let chamber = Transform::from_translation(rim + Vec3::Y * length * 0.82);
    kit.tank(Finish::Steel, chamber, radius * 0.45, length * 0.2);
}
