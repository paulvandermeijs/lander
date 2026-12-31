//! # Landing gear
//!
//! The base with its engines and cargo forks.

use std::f32::consts::TAU;

use bevy::prelude::*;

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
