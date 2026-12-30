//! # Lander
//!
//! The spacecraft: its state, its rigid body and the systems that fly it.

mod contact;
mod flight;

use std::collections::HashSet;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::{
    mission::{AppState, MissionEvent},
    terrain::Terrain,
};

pub use contact::{CrashReason, MAX_DESCENT_SPEED, MAX_DRIFT_SPEED, MAX_TILT, judge_impact};

/// Height of the centre of mass above the ground when standing on level ground.
pub const STANDING_HEIGHT: f32 = 2.6;

/// Horizontal distance of the footpads from the centre, along both axes.
pub const PAD_OFFSET: f32 = 3.1;

/// Lander state that the rules, the interface and the effects share.
#[derive(Component, Debug)]
pub struct Lander {
    /// Remaining fuel between 0 and 1.
    pub fuel: f32,
    /// Actual engine output between 0 and 1.
    pub throttle: f32,
    /// Actual turn command, which drives the attitude thrusters.
    pub turning: f32,
    /// Mass of the cargo on board in kilograms.
    pub payload: f32,
    pub phase: Phase,
    pads_down: HashSet<Entity>,
    resting: f32,
    /// Seconds since the last footpad left the ground.
    airborne: f32,
    speed_before_step: Vec3,
    spin_before_step: f32,
    touchdown_speed: f32,
    stranded: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Flying,
    /// Standing still, at a site or somewhere in the open.
    Landed {
        site: Option<usize>,
    },
}

impl Lander {
    /// Whether at least one footpad touches the ground.
    pub fn touches_ground(&self) -> bool {
        !self.pads_down.is_empty()
    }

    /// The site the lander is standing on, if any.
    pub fn landed_site(&self) -> Option<usize> {
        match self.phase {
            Phase::Landed { site } => site,
            Phase::Flying => None,
        }
    }

    fn new() -> Self {
        Self {
            fuel: 1.0,
            throttle: 0.0,
            turning: 0.0,
            payload: 0.0,
            phase: Phase::Flying,
            pads_down: HashSet::new(),
            resting: 0.0,
            airborne: 0.0,
            speed_before_step: Vec3::ZERO,
            spin_before_step: 0.0,
            touchdown_speed: 0.0,
            stranded: 0.0,
        }
    }
}

/// Asks for a fresh lander on the base, replacing the current one.
#[derive(Message)]
pub struct SpawnLander;

/// The last known motion of a lander that was just lost.
#[derive(Message, Clone, Copy)]
pub struct Wreck {
    pub pose: Transform,
    pub velocity: Vec3,
    pub spin: f32,
    pub reason: CrashReason,
}

/// Pose to draw this frame, interpolated between physics steps.
#[derive(Component, Debug, Clone, Copy)]
pub struct SmoothPose {
    previous: Transform,
    current: Transform,
    pub pose: Transform,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum LanderCollider {
    Pad,
    Hull,
}

/// Systems that decide what happens to the lander after a physics step.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LanderRules;

/// Flies the lander and judges its contacts with the ground.
pub fn plugin(app: &mut App) {
    app.add_message::<SpawnLander>()
        .add_message::<Wreck>()
        .add_systems(
            FixedUpdate,
            (flight::steer, flight::burn, flight::update_mass)
                .chain()
                .before(PhysicsSet::SyncBackend),
        )
        .add_systems(
            FixedUpdate,
            (
                contact::time_flight,
                contact::judge_contacts,
                contact::settle,
                contact::give_up_when_stranded,
                record_pose,
            )
                .chain()
                .in_set(LanderRules)
                .after(PhysicsSet::Writeback),
        )
        .add_systems(
            Update,
            (spawn, interpolate_pose, flight::warn_low_fuel).chain(),
        )
        .add_systems(OnExit(AppState::Playing), release_controls);
}

// Helper functions

fn spawn(
    mut commands: Commands,
    mut requests: MessageReader<SpawnLander>,
    terrain: Res<Terrain>,
    previous: Query<Entity, With<Lander>>,
) {
    if requests.read().count() == 0 {
        return;
    }
    for entity in &previous {
        commands.entity(entity).despawn();
    }

    let base = terrain.sites[0];
    let pose = Transform::from_xyz(base.x, base.y + STANDING_HEIGHT + 0.15, 0.0);
    let body = (
        RigidBody::Dynamic,
        LockedAxes::TRANSLATION_LOCKED_Z
            | LockedAxes::ROTATION_LOCKED_X
            | LockedAxes::ROTATION_LOCKED_Y,
        Velocity::zero(),
        ExternalForce::default(),
        flight::mass_properties(1.0, 0.0),
        Ccd::enabled(),
        Sleeping::disabled(),
    );
    let smooth_pose = SmoothPose {
        previous: pose,
        current: pose,
        pose,
    };

    commands
        .spawn((
            Name::new("Lander"),
            Lander::new(),
            pose,
            smooth_pose,
            Visibility::default(),
            body,
        ))
        .with_children(|parent| {
            for (offset, collider, part) in colliders() {
                parent.spawn((
                    part,
                    collider,
                    offset,
                    ColliderMassProperties::Mass(0.0),
                    ActiveEvents::COLLISION_EVENTS,
                    Friction::coefficient(0.9),
                    Restitution::coefficient(0.0),
                ));
            }
        });
}

fn colliders() -> Vec<(Transform, Collider, LanderCollider)> {
    // Engines and base, the ring of tanks and the round cabin.
    let hull = [
        (1.45, Collider::cylinder(0.7, 1.62)),
        (3.6, Collider::cylinder(1.45, 2.05)),
        (6.2, Collider::ball(1.05)),
    ];
    let hull = hull.map(|(height, shape)| {
        let center = Transform::from_xyz(0.0, height - STANDING_HEIGHT, 0.0);
        (center, shape, LanderCollider::Hull)
    });
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
    let pads = corners.map(|(x, z)| {
        (
            Transform::from_xyz(x * PAD_OFFSET, 0.1 - STANDING_HEIGHT, z * PAD_OFFSET),
            Collider::round_cylinder(0.05, 0.4, 0.05),
            LanderCollider::Pad,
        )
    });

    hull.into_iter().chain(pads).collect()
}

fn record_pose(mut landers: Query<(&Transform, &mut SmoothPose)>) {
    for (transform, mut smooth) in &mut landers {
        smooth.previous = smooth.current;
        smooth.current = *transform;
    }
}

fn interpolate_pose(time: Res<Time<Fixed>>, mut landers: Query<&mut SmoothPose>) {
    let progress = time.overstep_fraction();
    for mut smooth in &mut landers {
        let translation = smooth
            .previous
            .translation
            .lerp(smooth.current.translation, progress);
        let rotation = smooth
            .previous
            .rotation
            .slerp(smooth.current.rotation, progress);
        smooth.pose = Transform {
            translation,
            rotation,
            ..default()
        };
    }
}

fn release_controls(mut controls: ResMut<crate::controls::Controls>) {
    *controls = crate::controls::Controls::default();
}

/// Roll angle of the lander, zero when upright and positive when leaning left.
pub fn tilt(rotation: Quat) -> f32 {
    rotation.to_euler(EulerRot::XYZ).2
}

/// Tells everyone that the lander is gone and removes its body.
fn wreck(
    commands: &mut Commands,
    entity: Entity,
    wreck: Wreck,
    wrecks: &mut MessageWriter<Wreck>,
    events: &mut MessageWriter<MissionEvent>,
) {
    commands.entity(entity).despawn();
    wrecks.write(wreck);
    events.write(MissionEvent::Crashed(wreck.reason));
}
