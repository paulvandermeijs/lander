//! # Heading
//!
//! Turns the lander a little towards where it flies, so all of its sides catch
//! the light. It faces straight ahead again before it lands. Only the picture
//! turns: the physics stay in the flight plane.

use bevy::prelude::*;
use bevy_rapier3d::prelude::Velocity;

use super::{MAX_TILT, STANDING_HEIGHT, SmoothPose, tilt};
use crate::terrain::Terrain;

/// Farthest turn away from facing straight ahead, in radians.
const MAX_HEADING: f32 = 0.55;

/// Sideways speed at which the lander is turned all the way, in m/s.
const FULL_TURN_SPEED: f32 = 5.0;

/// Fastest turn in radians per second.
const TURN_RATE: f32 = 0.9;

/// Share of the remaining turn that is made up for per second.
const EAGERNESS: f32 = 3.0;

/// Height of the feet above the ground below which the lander faces straight
/// ahead, and the height from which it can turn all the way.
const STRAIGHT_BELOW: f32 = 4.0;
const FREE_ABOVE: f32 = 14.0;

pub(super) fn turn(
    time: Res<Time>,
    terrain: Res<Terrain>,
    mut landers: Query<(&mut SmoothPose, &Velocity)>,
) {
    for (mut smooth, velocity) in &mut landers {
        let position = smooth.pose.translation;
        let height = position.y - STANDING_HEIGHT - terrain.height(position.x, 0.0);
        let lean = tilt(smooth.pose.rotation);
        let target = wanted_heading(velocity.linear.x, height, lean);
        let rate = ((target - smooth.heading) * EAGERNESS).clamp(-TURN_RATE, TURN_RATE);
        smooth.heading += rate * time.delta_secs();
    }
}

// Helper functions

/// A lander that leans too far to land has no need to face straight ahead.
fn wanted_heading(drift: f32, height: f32, lean: f32) -> f32 {
    let landing = lean.abs() <= MAX_TILT;
    let freedom = if landing {
        ((height - STRAIGHT_BELOW) / (FREE_ABOVE - STRAIGHT_BELOW)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    (drift / FULL_TURN_SPEED).clamp(-1.0, 1.0) * MAX_HEADING * freedom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lander_turns_towards_where_it_flies() {
        assert!(wanted_heading(5.0, 20.0, 0.1) > 0.4);
        assert!(wanted_heading(-5.0, 20.0, 0.1) < -0.4);
    }

    #[test]
    fn lander_faces_straight_ahead_close_to_the_ground() {
        assert!(wanted_heading(5.0, 3.0, 0.1).abs() < f32::EPSILON);
        assert!(wanted_heading(5.0, 3.0, MAX_TILT + 0.1) > 0.4);
    }
}
