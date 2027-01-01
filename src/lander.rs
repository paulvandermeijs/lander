//! # Lander
//!
//! The spacecraft: its state, its rigid body and the systems that fly it.

mod contact;
mod flight;
mod heading;
mod suspension;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::{
    mission::{AppState, MissionEvent, MissionRules},
    terrain::Terrain,
};

pub use contact::{CrashReason, MAX_DESCENT_SPEED, MAX_DRIFT_SPEED, MAX_TILT, judge_impact};
pub use suspension::{EXTENSION, LEGS, Suspension, TRAVEL};

/// Height of the centre of mass above level ground when standing with a full
/// tank. The legs hang `EXTENSION` lower in flight.
pub const STANDING_HEIGHT: f32 = 2.6;

/// Horizontal distance of the footpads of the front legs from the centre, to
/// either side.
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
    /// Which feet stood on the ground after the last step, in the order of
    /// `LEGS`.
    grounded: [bool; 3],
    resting: f32,
    /// Seconds since the feet on the left and on the right left the ground.
    airborne: [f32; 2],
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
        self.grounded.contains(&true)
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
            grounded: [false; 3],
            resting: 0.0,
            airborne: [0.0; 2],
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
    /// How far the picture of the lander is turned to the right, in radians.
    pub heading: f32,
}

impl SmoothPose {
    /// Pose of what the player sees, turned towards where the lander flies.
    pub fn turned(&self) -> Transform {
        self.pose * Transform::from_rotation(Quat::from_rotation_y(self.heading))
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum LanderCollider {
    /// Foot of a leg that can't give way any further.
    Foot,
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
            (
                flight::steer,
                suspension::push,
                flight::burn,
                flight::update_mass,
            )
                .chain()
                .before(PhysicsSet::SyncBackend),
        )
        .add_systems(
            FixedUpdate,
            (
                contact::time_flight,
                contact::judge_contacts,
                suspension::feel_ground,
                contact::land_on_feet,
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
            (
                spawn.after(MissionRules),
                interpolate_pose,
                heading::turn,
                suspension::interpolate,
                flight::warn_low_fuel,
            )
                .chain(),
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
    let pose = Transform::from_xyz(base.x, base.y + STANDING_HEIGHT, 0.0);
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
        heading: 0.0,
    };

    commands
        .spawn((
            Name::new("Lander"),
            Lander::new(),
            Suspension::at_rest(),
            pose,
            smooth_pose,
            Visibility::default(),
            body,
        ))
        .with_children(|parent| {
            let hull = hull().map(|shape| (LanderCollider::Hull, shape));
            let stops = suspension::stops().map(|shape| (LanderCollider::Foot, shape));
            for (part, (offset, collider)) in hull.into_iter().chain(stops) {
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

/// Engines, the tanks with the machinery behind them, and the cabin.
fn hull() -> [(Transform, Collider); 3] {
    [
        (1.0, Collider::cylinder(0.25, 0.7)),
        (2.3, Collider::cylinder(1.1, 2.0)),
        (4.7, Collider::cylinder(1.3, 2.1)),
    ]
    .map(|(height, shape)| {
        (
            Transform::from_xyz(0.0, height - STANDING_HEIGHT, 0.0),
            shape,
        )
    })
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
