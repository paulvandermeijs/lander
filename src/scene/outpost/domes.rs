//! # Domes
//!
//! Low white domes on golden rings.

use std::{f32::consts::TAU, ops::RangeInclusive};

use bevy::prelude::*;

use super::shared::{circle, meridian, turned, window};
use crate::scene::{Finish, Kit};

/// A dome of the given radius and height on a white plinth. The windows sit
/// between the ribs; number zero faces the viewer.
pub(super) fn dome(
    kit: &mut Kit,
    floor: Vec3,
    (radius, height): (f32, f32),
    windows: RangeInclusive<i16>,
) {
    let pose = Transform::from_translation(floor);
    let plinth = [
        (radius + 0.3, -4.0),
        (radius + 0.3, 0.45),
        (radius + 0.2, 0.55),
        (radius - 0.2, 0.55),
    ];
    kit.revolve(Finish::White, pose, &plinth, 96);
    let foot = floor + Vec3::Y * 0.55;
    let lifted = Transform::from_translation(foot);
    kit.hoop(Finish::SatinGold, lifted, radius + 0.06, 0.16);
    kit.dome(Finish::White, lifted, radius, height);
    for spoke in circle(10, 0.5) {
        let rib = meridian(foot, spoke, (radius + 0.01, height + 0.01), 0.82);
        kit.pipe(Finish::Steel, &rib, 0.05);
    }

    // A lit skylight in a steel ring on top.
    let crown = Transform::from_translation(foot + Vec3::Y * height * 0.94);
    let width = radius * 0.27;
    let ring = [
        (width + 0.12, 0.0),
        (width + 0.12, 0.22),
        (width, 0.28),
        (0.0, 0.28),
    ];
    kit.revolve(Finish::Steel, crown, &ring, 64);
    let glass = crown * Transform::from_xyz(0.0, 0.28, 0.0);
    kit.dome(Finish::LampWarm, glass, width * 0.88, width * 0.4);

    for index in windows {
        let turn = f32::from(index) * TAU / 10.0;
        let rise = 0.52_f32;
        let spoke = Vec3::new(turn.sin(), 0.0, turn.cos());
        let position = foot + spoke * rise.cos() * radius + Vec3::Y * rise.sin() * height;
        let outward = spoke * rise.cos() / radius + Vec3::Y * rise.sin() / height;
        window(kit, position, outward, radius * 0.1);
    }
}

/// A round entrance that sticks out of a dome towards the viewer.
pub(super) fn airlock(kit: &mut Kit, start: Vec3, length: f32) {
    let pose = turned(start, Vec3::Z);
    let shell = [
        (1.25, 0.0),
        (1.25, length - 0.25),
        (1.17, length - 0.07),
        (1.0, length),
        (0.0, length),
    ];
    kit.revolve(Finish::White, pose, &shell, 64);
    kit.hoop(
        Finish::Steel,
        pose * Transform::from_xyz(0.0, length - 1.2, 0.0),
        1.25,
        0.06,
    );
    let front = pose * Transform::from_xyz(0.0, length, 0.0);
    kit.hoop(Finish::Orange, front, 0.86, 0.06);
    kit.revolve(
        Finish::Steel,
        front,
        &[(0.8, 0.0), (0.8, 0.06), (0.74, 0.1), (0.0, 0.1)],
        48,
    );
    let port = front.translation + Vec3::new(0.0, 0.2, 0.1);
    window(kit, port, Vec3::Z, 0.26);
}
