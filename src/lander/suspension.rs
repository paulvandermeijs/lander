//! # Suspension
//!
//! Four legs with a spring and a damper. Every physics step feels how far away
//! the ground is under each foot, and pushes the lander up where a leg is
//! compressed. The feet have no body of their own, which keeps the simulation
//! stable: they would be hundreds of times lighter than the lander on top.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use super::{Lander, PAD_OFFSET, STANDING_HEIGHT};

/// Side of the lander for each leg, along the X and Z axes.
pub const LEGS: [Vec2; 4] = [
    Vec2::new(1.0, 1.0),
    Vec2::new(1.0, -1.0),
    Vec2::new(-1.0, 1.0),
    Vec2::new(-1.0, -1.0),
];

/// How far the feet hang below their place under a standing, fuelled lander.
pub const EXTENSION: f32 = 0.25;

/// Distance a foot can move before the leg is fully compressed.
pub const TRAVEL: f32 = 0.65;

/// Force of a spring in newton per metre. Four of them carry the weight of a
/// fuelled lander when they are compressed by `EXTENSION`.
const STIFFNESS: f32 = 10_500.0;

/// Resistance of a damper in newton per metre per second, about half of what
/// would stop the lander from bouncing at all.
const DAMPING: f32 = 4_200.0;

/// Sideways push of a foot that holds on to the ground, in newton per metre
/// that the lander has shifted, and per metre per second.
const GRIP_STIFFNESS: f32 = 40_000.0;
const GRIP_DAMPING: f32 = 6_000.0;

/// Share of the load on a foot that it can hold sideways before it slips.
const FRICTION: f32 = 0.9;

/// Height of the middle of a footpad above its sole.
const SOLE: f32 = 0.1;

/// State of the legs. Every value is in the order of `LEGS`.
#[derive(Component, Debug, Clone, Copy)]
pub struct Suspension {
    /// Compression to draw this frame, between 0 and `TRAVEL`.
    pub compression: Vec4,
    previous: Vec4,
    current: Vec4,
    /// Which feet touch the ground.
    pub(super) touching: [bool; 4],
    /// How far the lander has shifted sideways since the feet took hold.
    shift: Vec4,
}

impl Suspension {
    /// Legs that carry a fuelled lander.
    pub(super) fn at_rest() -> Self {
        let compression = Vec4::splat(EXTENSION);
        Self {
            compression,
            previous: compression,
            current: compression,
            touching: [false; 4],
            shift: Vec4::ZERO,
        }
    }
}

/// Footpad of a fully compressed leg, which is where the ground stops the
/// lander for good.
pub(super) fn stops() -> [(Transform, Collider); 4] {
    LEGS.map(|side| {
        let place = hanging_foot(side) + Vec3::Y * TRAVEL;
        (Transform::from_translation(place), footpad())
    })
}

/// Measures how far the ground pushes every foot up.
pub(super) fn feel_ground(
    physics: ReadRapierContext,
    mut landers: Query<(&Transform, &mut Suspension)>,
) {
    let Ok(physics) = physics.single() else {
        return;
    };
    let footpad = footpad();
    let options = ShapeCastOptions::with_max_time_of_impact(TRAVEL);

    for (body, mut suspension) in &mut landers {
        suspension.previous = suspension.current;
        let down = body.rotation * Vec3::NEG_Y;
        for (leg, side) in LEGS.into_iter().enumerate() {
            let compressed = *body * (hanging_foot(side) + Vec3::Y * TRAVEL);
            let ground = physics.cast_shape(
                compressed,
                body.rotation,
                down,
                &footpad,
                options,
                QueryFilter::only_fixed(),
            );
            let room = ground.map(|(_, hit)| hit.time_of_impact);
            suspension.touching[leg] = room.is_some();
            suspension.current[leg] = TRAVEL - room.unwrap_or(TRAVEL);
        }
    }
}

/// Adds the forces of the legs to those of the engines.
pub(super) fn push(
    time: Res<Time>,
    mut landers: Query<(&Transform, &Velocity, &mut Suspension, &mut ExternalForce), With<Lander>>,
) {
    for (body, velocity, mut suspension, mut external) in &mut landers {
        let [right, up] = [Vec3::X, Vec3::Y].map(|axis| body.rotation * axis);
        for (leg, side) in LEGS.into_iter().enumerate() {
            if !suspension.touching[leg] {
                suspension.shift[leg] = 0.0;
                continue;
            }

            let compression = suspension.current[leg];
            let arm = body.rotation * (hanging_foot(side) + Vec3::Y * compression);
            let motion = velocity.linear + velocity.angular.cross(arm);
            let load = spring_force(compression, -motion.dot(up));

            let shift = suspension.shift[leg] + motion.dot(right) * time.delta_secs();
            let (grip, shift) = grip_force(shift, motion.dot(right), load);
            suspension.shift[leg] = shift;

            let force = up * load + right * grip;
            external.force += force;
            // The lander can only turn around the Z axis.
            external.torque.z += arm.cross(force).z;
        }
    }
}

pub(super) fn interpolate(time: Res<Time<Fixed>>, mut landers: Query<&mut Suspension>) {
    let progress = time.overstep_fraction();
    for mut suspension in &mut landers {
        suspension.compression = suspension.previous.lerp(suspension.current, progress);
    }
}

// Helper functions

fn footpad() -> Collider {
    Collider::round_cylinder(0.05, 0.4, 0.05)
}

/// Place of a foot without any weight on it, relative to the centre of mass.
fn hanging_foot(side: Vec2) -> Vec3 {
    let height = SOLE - STANDING_HEIGHT - EXTENSION;
    Vec3::new(side.x * PAD_OFFSET, height, side.y * PAD_OFFSET)
}

/// Push of a leg that is being compressed at `speed`. A leg never pulls.
fn spring_force(compression: f32, speed: f32) -> f32 {
    (compression * STIFFNESS + speed * DAMPING).max(0.0)
}

/// Sideways force on a foot under `load`, and the shift that is left when the
/// foot slips.
fn grip_force(shift: f32, speed: f32, load: f32) -> (f32, f32) {
    let limit = load * FRICTION;
    let shift = shift.clamp(-limit / GRIP_STIFFNESS, limit / GRIP_STIFFNESS);
    let force = -(shift * GRIP_STIFFNESS + speed * GRIP_DAMPING);
    (force.clamp(-limit, limit), shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leg_pushes_harder_while_it_is_being_compressed_and_never_pulls() {
        let still = spring_force(0.2, 0.0);

        assert!(spring_force(0.2, 1.0) > still);
        assert!(spring_force(0.2, -0.1) < still);
        assert!(spring_force(0.1, -5.0).abs() < f32::EPSILON);
    }

    #[test]
    fn foot_slips_when_it_is_pushed_harder_than_its_load_can_hold() {
        let (force, shift) = grip_force(1.0, 0.0, 1_000.0);

        assert!((force + 1_000.0 * FRICTION).abs() < 0.1);
        assert!(shift < 0.1);
    }
}
