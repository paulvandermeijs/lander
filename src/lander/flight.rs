//! # Flight
//!
//! Turns pilot commands into forces on the rigid body and burns fuel.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use super::{Lander, Phase, tilt};
use crate::{
    controls::Controls,
    mission::{AppState, MissionEvent},
    settings::Settings,
    terrain::Terrain,
};

const DRY_MASS: f32 = 4_000.0;
const FUEL_MASS: f32 = 2_500.0;

/// Main engine force in newton, about 2.4 times the weight of a full lander.
const MAX_THRUST: f32 = 25_500.0;

/// Seconds a full tank lasts at full thrust.
const BURN_SECONDS: f32 = 80.0;

/// How fast the engine follows the throttle, in output per second.
const THROTTLE_RATE: f32 = 5.0;

/// Fastest turn the attitude control allows, in radians per second.
const MAX_TURN_RATE: f32 = 1.1;

/// Strongest angular acceleration of the attitude thrusters.
const MAX_TURN_ACCELERATION: f32 = 2.6;

/// Angular acceleration when the lander keeps its momentum. It is weaker, so a
/// tap is a small correction that is easy to take back.
const MOMENTUM_ACCELERATION: f32 = 1.2;

/// Moment of inertia divided by mass, in square metres.
const GYRATION: f32 = 3.4;

/// Height above ground where the lander is held back.
const CEILING: f32 = 130.0;

/// Fuel level that triggers a warning.
const LOW_FUEL: f32 = 0.2;

pub(super) fn steer(
    controls: Res<Controls>,
    settings: Res<Settings>,
    terrain: Res<Terrain>,
    mut landers: Query<(&mut Lander, &Transform, &Velocity, &mut ExternalForce)>,
) {
    for (mut lander, transform, velocity, mut external) in &mut landers {
        let angle = tilt(transform.rotation);
        let spin = velocity.angular.z;
        let commanded = controls.turn != 0.0 || controls.level;
        let target = if controls.level {
            (-angle * 2.2).clamp(-MAX_TURN_RATE, MAX_TURN_RATE)
        } else {
            controls.turn * MAX_TURN_RATE
        };

        // With the feet on the ground the thrusters only fire on command,
        // otherwise they would fight the legs settling on a slope. With
        // momentum nothing stops the lander from turning in flight either.
        let steering = commanded || !(settings.momentum || lander.touches_ground());
        let strongest = if settings.momentum && !controls.level {
            MOMENTUM_ACCELERATION
        } else {
            MAX_TURN_ACCELERATION
        };
        let acceleration = if steering {
            ((target - spin) * 7.0).clamp(-strongest, strongest)
        } else {
            0.0
        };
        lander.turning = acceleration / strongest;

        let mass = mass(lander.fuel, lander.payload);
        let thrust = transform.rotation * Vec3::Y * MAX_THRUST * lander.throttle;
        let boundary = boundary_acceleration(&terrain, transform.translation, velocity.linear);
        external.force = thrust + boundary * mass;
        external.torque = Vec3::Z * acceleration * mass * GYRATION;
    }
}

pub(super) fn burn(time: Res<Time>, controls: Res<Controls>, mut landers: Query<&mut Lander>) {
    let delta = time.delta_secs();
    for mut lander in &mut landers {
        let target = if lander.fuel > 0.0 {
            controls.thrust
        } else {
            0.0
        };
        let change =
            (target - lander.throttle).clamp(-THROTTLE_RATE * delta, THROTTLE_RATE * delta);
        lander.throttle += change;
        lander.fuel = (lander.fuel - lander.throttle * delta / BURN_SECONDS).max(0.0);
    }
}

pub(super) fn update_mass(mut landers: Query<(&Lander, &mut AdditionalMassProperties)>) {
    for (lander, mut properties) in &mut landers {
        *properties = mass_properties(lander.fuel, lander.payload);
    }
}

pub(super) fn warn_low_fuel(
    landers: Query<&Lander>,
    state: Res<State<AppState>>,
    mut events: MessageWriter<MissionEvent>,
    mut warned: Local<bool>,
) {
    let Ok(lander) = landers.single() else {
        return;
    };
    let low = lander.fuel < LOW_FUEL && *state.get() == AppState::Playing;
    if low && !*warned {
        events.write(MissionEvent::FuelLow);
    }
    *warned = low;
}

pub(super) fn mass_properties(fuel: f32, payload: f32) -> AdditionalMassProperties {
    let mass = mass(fuel, payload);
    AdditionalMassProperties::MassProperties(MassProperties {
        local_center_of_mass: Vec3::ZERO,
        mass,
        principal_inertia: Vec3::splat(mass * GYRATION),
        ..default()
    })
}

impl Lander {
    /// Acceleration at full thrust in m/s², without gravity.
    pub fn full_lift(&self) -> f32 {
        MAX_THRUST / mass(self.fuel, self.payload)
    }

    /// Whether the lander is standing still.
    pub fn is_landed(&self) -> bool {
        matches!(self.phase, Phase::Landed { .. })
    }
}

// Helper functions

fn mass(fuel: f32, payload: f32) -> f32 {
    DRY_MASS + FUEL_MASS * fuel + payload
}

/// A gentle push back when the lander leaves the sector or climbs too high.
fn boundary_acceleration(terrain: &Terrain, position: Vec3, velocity: Vec3) -> Vec3 {
    let beyond = position.x.abs() - terrain.half_width;
    let mut push = Vec3::ZERO;
    if beyond > 0.0 {
        let outward = position.x.signum();
        let damping = (velocity.x * outward).max(0.0) * 0.5;
        push.x = -outward * (beyond * 0.25 + damping);
    }

    let above = position.y - terrain.height(position.x, 0.0) - CEILING;
    if above > 0.0 {
        push.y = -(above * 0.1 + velocity.y.max(0.0) * 0.5);
    }

    push.clamp_length_max(8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::GRAVITY_LEVELS;

    #[test]
    fn full_lander_with_two_heavy_crates_can_still_climb() {
        let mut lander = Lander::new();
        lander.payload = 2_000.0;

        assert!(lander.full_lift() > Settings::default().gravity() * 1.5);
    }

    #[test]
    fn full_lander_with_two_heavy_crates_can_still_climb_in_the_strongest_gravity() {
        let mut lander = Lander::new();
        lander.payload = 2_000.0;
        let strongest = GRAVITY_LEVELS.into_iter().map(|gravity_percent| {
            let settings = Settings {
                gravity_percent,
                ..default()
            };
            settings.gravity()
        });

        assert!(strongest.fold(0.0, f32::max) * 1.2 < lander.full_lift());
    }

    #[test]
    fn boundary_pushes_back_towards_the_sector() {
        let terrain = Terrain::new(1);
        let outside = Vec3::new(terrain.half_width + 20.0, 0.0, 0.0);

        let push = boundary_acceleration(&terrain, outside, Vec3::ZERO);

        assert!(push.x < 0.0);
    }
}
