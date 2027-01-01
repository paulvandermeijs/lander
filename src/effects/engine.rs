//! # Engine
//!
//! Exhaust plumes, engine glow, attitude thrusters and the landing light.

mod plume;

use bevy::prelude::*;
use rand::RngExt;

use super::particles::{Cloud, Particle, Particles};
use crate::{
    lander::{Lander, STANDING_HEIGHT, SmoothPose},
    scene::{ENGINE_BELLS, LanderModel, THRUSTERS},
    terrain::Terrain,
};

/// Light of all engines together at full throttle, in lumen.
const GLOW: f32 = 26_000_000.0;

#[derive(Component)]
struct EngineGlow;

#[derive(Component)]
struct LandingLight;

/// Attaches the engine effects to every new lander model.
pub fn plugin(app: &mut App) {
    app.add_plugins(plume::plugin).add_systems(
        Update,
        (attach, animate_glow, dim_landing_light, puff_thrusters).chain(),
    );
}

// Helper functions

fn attach(mut commands: Commands, models: Query<Entity, Added<LanderModel>>) {
    for model in &models {
        commands.entity(model).with_children(|parent| {
            for bell in ENGINE_BELLS {
                let opening = bell - Vec3::Y * STANDING_HEIGHT;
                parent.spawn((
                    EngineGlow,
                    // Shines down only: a light without shadows would pass through
                    // the nozzle and the hull.
                    SpotLight {
                        color: Color::srgb(1.0, 0.74, 0.46),
                        intensity: 0.0,
                        range: 45.0,
                        outer_angle: 1.4,
                        inner_angle: 0.9,
                        radius: 0.3,
                        ..default()
                    },
                    Transform::from_translation(opening).looking_to(Vec3::NEG_Y, Vec3::X),
                ));
            }
            parent.spawn((
                LandingLight,
                SpotLight {
                    color: Color::srgb(1.0, 0.95, 0.86),
                    intensity: 0.0,
                    range: 90.0,
                    outer_angle: 0.62,
                    inner_angle: 0.2,
                    radius: 0.05,
                    ..default()
                },
                Transform::from_xyz(0.0, -0.6, 3.1)
                    .looking_to(Vec3::new(0.0, -1.0, -0.22), Vec3::X),
            ));
        });
    }
}

fn animate_glow(
    time: Res<Time>,
    landers: Query<&Lander>,
    mut glows: Query<&mut SpotLight, With<EngineGlow>>,
) {
    let throttle = landers.single().map_or(0.0, |lander| lander.throttle);
    let flicker = plume::flicker(time.elapsed_secs(), 0.0);
    for mut light in &mut glows {
        light.intensity = GLOW / ENGINE_BELLS.len() as f32 * throttle * flicker;
    }
}

/// Dims the light on the way down, so the ground is lit evenly at any height.
fn dim_landing_light(
    terrain: Res<Terrain>,
    landers: Query<&SmoothPose>,
    mut lights: Query<&mut SpotLight, With<LandingLight>>,
) {
    let height = landers.single().map_or(0.0, |smooth| {
        let position = smooth.pose.translation;
        position.y - terrain.height(position.x, 0.0)
    });
    for mut light in &mut lights {
        light.intensity = 600_000.0 * height.clamp(0.0, 40.0).powi(2);
    }
}

fn puff_thrusters(
    time: Res<Time>,
    landers: Query<(&Lander, &SmoothPose, &bevy_rapier3d::prelude::Velocity)>,
    mut clouds: Query<(&Cloud, &mut Particles)>,
    mut pending: Local<f32>,
) {
    let Ok((lander, smooth, velocity)) = landers.single() else {
        return;
    };
    if lander.turning.abs() < 0.12 {
        *pending = 0.0;
        return;
    }
    let Some((_, mut particles)) = clouds.iter_mut().find(|(cloud, _)| **cloud == Cloud::Glow)
    else {
        return;
    };

    *pending += time.delta_secs() * 150.0 * lander.turning.abs();
    let mut rng = rand::rng();
    while *pending >= 1.0 {
        *pending -= 1.0;
        // Turning left pushes the right side up and the left side down.
        let side = if rng.random::<bool>() { 1.0 } else { -1.0 };
        let exhaust = Vec3::NEG_Y * side * lander.turning.signum();
        let nozzle = THRUSTERS * Vec3::new(side, 1.0, 1.0) - Vec3::Y * STANDING_HEIGHT;
        let nozzle = nozzle + exhaust * 0.4;
        let spread = Vec3::new(
            rng.random_range(-0.16..0.16),
            0.0,
            rng.random_range(-0.16..0.16),
        );
        let jet = smooth.pose.rotation * (exhaust + spread) * rng.random_range(9.0..15.0);
        particles.emit(Particle {
            position: smooth.turned() * nozzle,
            velocity: velocity.linear + jet,
            life: rng.random_range(0.1..0.2),
            size: 0.06,
            growth: 2.2,
            color: LinearRgba::new(0.8, 0.85, 1.0, 0.14),
            streak: 0.03,
            age: 0.0,
        });
    }
}
