//! # Autopilot
//!
//! Flies the lander to a site and sets it down. It proves in tests that a
//! sector can be completed and poses the game for captures.

use bevy::prelude::*;

use crate::{
    controls::Controls,
    lander::{Lander, STANDING_HEIGHT, tilt},
    terrain::Terrain,
};

/// Clearance above the highest ground on the way.
const CLEARANCE: f32 = 16.0;

/// Commands that bring the lander closer to standing at `target`, under
/// `gravity` in m/s².
pub fn fly(
    terrain: &Terrain,
    lander: &Lander,
    pose: &Transform,
    velocity: Vec3,
    target: f32,
    gravity: f32,
) -> Controls {
    let position = pose.translation;
    let distance = target - position.x;
    let altitude = position.y - STANDING_HEIGHT - terrain.height(position.x, 0.0);
    let above_target = distance.abs() < 3.0;

    let drift = (distance * 0.16).clamp(-9.0, 9.0);
    let sideways = (drift - velocity.x) * 0.6;
    let lean = if altitude < 2.0 {
        0.0
    } else {
        (-sideways / gravity).atan().clamp(-0.36, 0.36)
    };

    let climb = if above_target && velocity.x.abs() < 0.9 {
        -(altitude * 0.13 + 0.5).clamp(0.6, 7.0)
    } else {
        let cruise = highest_ground(terrain, position.x, target) + CLEARANCE;
        ((cruise - position.y) * 0.35).clamp(-5.0, 6.0)
    };
    let angle = tilt(pose.rotation);
    let lift = (climb - velocity.y) * 1.2 + gravity;
    let full_lift = lander.full_lift() * angle.cos().max(0.3);
    let landing = above_target && lander.touches_ground();
    let thrust = if landing {
        0.0
    } else {
        (lift / full_lift).clamp(0.0, 1.0)
    };

    Controls {
        thrust,
        turn: ((lean - angle) * 2.5).clamp(-1.0, 1.0),
        level: false,
    }
}

// Helper functions

fn highest_ground(terrain: &Terrain, from: f32, to: f32) -> f32 {
    let steps = ((to - from).abs() / 2.0).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|step| from.lerp(to, step as f32 / steps as f32))
        .map(|x| terrain.height(x, 0.0))
        .fold(f32::MIN, f32::max)
}
