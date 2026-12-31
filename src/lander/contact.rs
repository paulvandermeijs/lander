//! # Contact
//!
//! Decides whether touching the ground is a landing or a crash.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use super::{LEGS, Lander, LanderCollider, PAD_OFFSET, Phase, Suspension, Wreck, tilt, wreck};
use crate::{
    mission::MissionEvent,
    terrain::{Ground, Terrain},
};

/// Fastest descent the legs survive, in m/s.
pub const MAX_DESCENT_SPEED: f32 = 2.8;

/// Fastest sideways motion the legs survive, in m/s.
pub const MAX_DRIFT_SPEED: f32 = 1.8;

/// Steepest lean the legs survive, in radians.
pub const MAX_TILT: f32 = 0.42;

/// Seconds of standing still before a touchdown counts as a landing.
const SETTLE_SECONDS: f32 = 0.5;

/// Seconds off the ground before a foot counts as landing again. Legs that
/// settle on a slope lose their grip for a moment.
const FLIGHT_SECONDS: f32 = 0.25;

/// Seconds without fuel away from base before the crew gives up.
const STRANDED_SECONDS: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrashReason {
    TooFast,
    TooMuchDrift,
    BadAttitude,
    HullContact,
    Stranded,
}

impl CrashReason {
    /// Short explanation for the player.
    pub fn describe(self) -> &'static str {
        match self {
            Self::TooFast => "Descent rate too high",
            Self::TooMuchDrift => "Too much lateral drift",
            Self::BadAttitude => "Touched down at a bad angle",
            Self::HullContact => "Hull struck the surface",
            Self::Stranded => "Stranded without fuel",
        }
    }
}

/// Judges the speed at which a leg meets the ground.
///
/// ```
/// use lander::lander::{CrashReason, judge_impact};
///
/// assert_eq!(judge_impact(1.2, 0.4, 0.05), None);
/// assert_eq!(judge_impact(5.0, 0.4, 0.05), Some(CrashReason::TooFast));
/// ```
pub fn judge_impact(descent: f32, drift: f32, tilt: f32) -> Option<CrashReason> {
    if descent > MAX_DESCENT_SPEED {
        return Some(CrashReason::TooFast);
    }
    if drift.abs() > MAX_DRIFT_SPEED {
        return Some(CrashReason::TooMuchDrift);
    }
    if tilt.abs() > MAX_TILT {
        return Some(CrashReason::BadAttitude);
    }
    None
}

pub(super) fn time_flight(time: Res<Time>, mut landers: Query<&mut Lander>) {
    for mut lander in &mut landers {
        for airborne in &mut lander.airborne {
            *airborne += time.delta_secs();
        }
    }
}

/// Ends the flight when the hull, or a leg that can't give way any further,
/// hits the ground too hard.
pub(super) fn judge_contacts(
    mut commands: Commands,
    mut collisions: MessageReader<CollisionEvent>,
    ground: Query<(), With<Ground>>,
    parts: Query<(&LanderCollider, &ChildOf)>,
    mut landers: Query<(Entity, &mut Lander, &Transform, &Velocity)>,
    mut wrecks: MessageWriter<Wreck>,
    mut events: MessageWriter<MissionEvent>,
) {
    for collision in collisions.read() {
        let CollisionEvent::Started(first, second, _) = *collision else {
            continue;
        };
        let (part, other) = if parts.contains(first) {
            (first, second)
        } else {
            (second, first)
        };
        let Ok((part, parent)) = parts.get(part) else {
            continue;
        };
        if !ground.contains(other) {
            continue;
        }
        let Ok((entity, lander, transform, _)) = landers.get(parent.parent()) else {
            continue;
        };

        let velocity = lander.speed_before_step;
        let verdict = match part {
            LanderCollider::Hull => Some(CrashReason::HullContact),
            LanderCollider::Foot => judge_impact(-velocity.y, velocity.x, tilt(transform.rotation)),
        };
        if let Some(reason) = verdict {
            let last_moments = Wreck {
                pose: *transform,
                velocity,
                spin: lander.spin_before_step,
                reason,
            };
            wreck(
                &mut commands,
                entity,
                last_moments,
                &mut wrecks,
                &mut events,
            );
            break;
        }
    }

    for (_, mut lander, _, velocity) in &mut landers {
        lander.speed_before_step = velocity.linear;
        lander.spin_before_step = velocity.angular.z;
    }
}

/// Judges feet that reach the ground, before their springs slow the lander.
pub(super) fn land_on_feet(
    mut commands: Commands,
    mut landers: Query<(Entity, &mut Lander, &Suspension, &Transform, &Velocity)>,
    mut wrecks: MessageWriter<Wreck>,
    mut events: MessageWriter<MissionEvent>,
) {
    for (entity, mut lander, suspension, transform, velocity) in &mut landers {
        let was_flying = !lander.touches_ground();
        let was_grounded = std::mem::replace(&mut lander.grounded, suspension.touching);
        let landing = (0..LEGS.len()).any(|leg| suspension.touching[leg] && !was_grounded[leg]);

        let Velocity { linear, angular } = *velocity;
        let lean = tilt(transform.rotation);
        let verdict = judge_impact(-linear.y, linear.x, lean).filter(|_| landing);
        if let Some(reason) = verdict {
            let last_moments = Wreck {
                pose: *transform,
                velocity: linear,
                spin: angular.z,
                reason,
            };
            wreck(
                &mut commands,
                entity,
                last_moments,
                &mut wrecks,
                &mut events,
            );
            continue;
        }

        if was_flying && landing {
            lander.touchdown_speed = linear.length();
        }
        // The foot at the back stands in the middle and belongs to neither side.
        for (side, direction) in [Vec3::NEG_X, Vec3::X].into_iter().enumerate() {
            let touches = (0..LEGS.len())
                .any(|leg| suspension.touching[leg] && LEGS[leg].x * direction.x > 0.0);
            if !touches {
                continue;
            }
            if lander.airborne[side] >= FLIGHT_SECONDS {
                let arm = transform.rotation * direction * PAD_OFFSET;
                let speed = foot_descent(linear, angular.z, arm);
                events.write(MissionEvent::GroundContact { speed });
            }
            lander.airborne[side] = 0.0;
        }
    }
}

pub(super) fn settle(
    time: Res<Time>,
    terrain: Res<Terrain>,
    mut landers: Query<(&mut Lander, &Transform, &Velocity)>,
    mut events: MessageWriter<MissionEvent>,
) {
    for (mut lander, transform, velocity) in &mut landers {
        if lander.is_landed() {
            if !lander.touches_ground() {
                lander.phase = Phase::Flying;
                lander.resting = 0.0;
                events.write(MissionEvent::LiftedOff);
            }
            continue;
        }

        let still = velocity.linear.length() < 0.15 && velocity.angular.length() < 0.05;
        // The body can't pitch, so on rough ground a leg may be too short to
        // reach.
        let standing = lander.grounded.iter().filter(|down| **down).count() >= 2;
        if !(still && standing && lander.throttle < 0.05) {
            lander.resting = 0.0;
            continue;
        }

        lander.resting += time.delta_secs();
        if lander.resting >= SETTLE_SECONDS {
            let site = terrain.site_at(transform.translation.x);
            let speed = lander.touchdown_speed;
            lander.phase = Phase::Landed { site };
            events.write(MissionEvent::TouchedDown { site, speed });
        }
    }
}

pub(super) fn give_up_when_stranded(
    mut commands: Commands,
    time: Res<Time>,
    mut landers: Query<(Entity, &mut Lander, &Transform)>,
    mut wrecks: MessageWriter<Wreck>,
    mut events: MessageWriter<MissionEvent>,
) {
    for (entity, mut lander, transform) in &mut landers {
        let at_base = lander.landed_site() == Some(0);
        if lander.fuel > 0.0 || !lander.touches_ground() || at_base {
            lander.stranded = 0.0;
            continue;
        }

        lander.stranded += time.delta_secs();
        if lander.stranded < STRANDED_SECONDS {
            continue;
        }
        let last_moments = Wreck {
            pose: *transform,
            velocity: Vec3::ZERO,
            spin: 0.0,
            reason: CrashReason::Stranded,
        };
        wreck(
            &mut commands,
            entity,
            last_moments,
            &mut wrecks,
            &mut events,
        );
    }
}

// Helper functions

/// How fast a foot comes down, which differs per side for a turning lander.
fn foot_descent(velocity: Vec3, spin: f32, arm: Vec3) -> f32 {
    let foot = velocity + Vec3::Z.cross(arm) * spin;
    (-foot.y).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_that_swings_down_lands_harder() {
        let falling = Vec3::NEG_Y;
        let right = Vec3::X * PAD_OFFSET;

        let down = foot_descent(falling, -0.3, right);
        let up = foot_descent(falling, -0.3, -right);

        assert!(down > 1.5);
        assert!(up < 0.5);
    }
}
