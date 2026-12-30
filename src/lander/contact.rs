//! # Contact
//!
//! Decides whether touching the ground is a landing or a crash.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use super::{Lander, LanderCollider, Phase, Wreck, tilt, wreck};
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

/// Seconds off the ground before touching it counts as a new contact. Legs that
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
        if !lander.touches_ground() {
            lander.airborne += time.delta_secs();
        }
    }
}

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
        let (first, second, started) = match *collision {
            CollisionEvent::Started(first, second, _) => (first, second, true),
            CollisionEvent::Stopped(first, second, _) => (first, second, false),
        };
        let (part_entity, other) = if parts.contains(first) {
            (first, second)
        } else {
            (second, first)
        };
        let Ok((part, parent)) = parts.get(part_entity) else {
            continue;
        };
        if !ground.contains(other) {
            continue;
        }
        let Ok((_, mut lander, transform, _)) = landers.get_mut(parent.parent()) else {
            continue;
        };

        if !started {
            lander.pads_down.remove(&part_entity);
            continue;
        }

        let velocity = lander.speed_before_step;
        let lean = tilt(transform.rotation);
        let verdict = match part {
            LanderCollider::Hull => Some(CrashReason::HullContact),
            LanderCollider::Pad => judge_impact(-velocity.y, velocity.x, lean),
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
                parent.parent(),
                last_moments,
                &mut wrecks,
                &mut events,
            );
            break;
        }

        if lander.pads_down.is_empty() {
            let speed = velocity.length();
            lander.touchdown_speed = speed;
            if lander.airborne >= FLIGHT_SECONDS {
                events.write(MissionEvent::GroundContact { speed });
            }
            lander.airborne = 0.0;
        }
        lander.pads_down.insert(part_entity);
    }

    for (_, mut lander, _, velocity) in &mut landers {
        lander.speed_before_step = velocity.linear;
        lander.spin_before_step = velocity.angular.z;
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
        // The body can't pitch, so on uneven ground only the front or the back
        // pair of legs may touch.
        let standing = lander.pads_down.len() >= 2;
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
