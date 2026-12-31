//! # Debris
//!
//! Breaks the lander model into rigid bodies when it crashes.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rand::RngExt;

use super::particles::{Cloud, Particle, Particles};
use crate::{
    lander::{CrashReason, SpawnLander, Wreck},
    scene::{LanderModel, ModelPart, surface},
    terrain::Terrain,
};

/// A piece of a crashed lander.
#[derive(Component)]
struct Debris;

/// Fades after an explosion, with the remaining seconds.
#[derive(Component)]
struct Flash(f32);

const FLASH_SECONDS: f32 = 0.7;
const FLASH_INTENSITY: f32 = 260_000_000.0;

/// Scatters wreckage on a crash and clears it for the next lander.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (clear_debris, break_apart, fade_flash).chain());
}

// Helper functions

fn clear_debris(
    mut commands: Commands,
    mut spawns: MessageReader<SpawnLander>,
    debris: Query<Entity, With<Debris>>,
) {
    if spawns.read().count() == 0 {
        return;
    }
    for entity in &debris {
        commands.entity(entity).despawn();
    }
}

fn break_apart(
    mut commands: Commands,
    mut wrecks: MessageReader<Wreck>,
    models: Query<(Entity, &Transform), With<LanderModel>>,
    parts: Query<(Entity, &ModelPart, &Transform)>,
    terrain: Res<Terrain>,
    mut clouds: Query<(&Cloud, &mut Particles)>,
) {
    for wreck in wrecks.read() {
        // A stranded lander stays where it is until the next one arrives.
        if wreck.reason == CrashReason::Stranded {
            continue;
        }

        // The model can be turned, which the body never is.
        let rotation = models
            .single()
            .map_or(wreck.pose.rotation, |(_, model)| model.rotation);
        let model_pose = wreck.pose.with_rotation(rotation);
        let mut rng = rand::rng();
        for (entity, part, offset) in &parts {
            let pose = model_pose * *offset;
            let arm = pose.translation - wreck.pose.translation;
            let kick = Vec3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(0.3..1.6),
                rng.random_range(-0.9..0.9),
            );
            let bounced = Vec3::new(wreck.velocity.x * 0.7, wreck.velocity.y.abs() * 0.25, 0.0);
            let linear = bounced
                + Vec3::Z.cross(arm) * wreck.spin
                + arm.normalize_or_zero() * rng.random_range(1.0..3.5)
                + kick * 1.8;
            let angular = Vec3::from_array(std::array::from_fn(|_| rng.random_range(-3.0..3.0)));
            let half = part.half_extents;
            commands.entity(entity).remove::<ChildOf>().insert((
                Debris,
                pose,
                RigidBody::Dynamic,
                Collider::cuboid(half.x, half.y, half.z),
                ColliderMassProperties::Density(60.0),
                Friction::coefficient(0.8),
                Restitution::coefficient(0.25),
                Velocity { linear, angular },
                Damping {
                    linear_damping: 0.0,
                    angular_damping: 0.25,
                },
            ));
        }
        for (model, _) in &models {
            commands.entity(model).despawn();
        }

        commands.spawn((
            Flash(FLASH_SECONDS),
            PointLight {
                color: Color::srgb(1.0, 0.7, 0.42),
                intensity: FLASH_INTENSITY,
                range: 120.0,
                ..default()
            },
            Transform::from_translation(wreck.pose.translation + Vec3::Z * 4.0),
        ));
        for (cloud, mut particles) in &mut clouds {
            match cloud {
                Cloud::Dust => throw_dust(&mut particles, wreck, &terrain),
                Cloud::Glow => throw_sparks(&mut particles, wreck),
            }
        }
    }
}

fn throw_dust(particles: &mut Particles, wreck: &Wreck, terrain: &Terrain) {
    let center = wreck.pose.translation;
    let ground = terrain.height(center.x, 0.0);
    let origin = Vec3::new(center.x, ground + 0.4, 0.0);
    let shade = surface::soil_brightness(terrain.sector, Vec3::Y);

    let mut rng = rand::rng();
    for _ in 0..420 {
        let angle = rng.random_range(0.0..TAU);
        let speed = rng.random_range(1.5..15.0);
        let rise = rng.random_range(0.08..0.85);
        let velocity = Vec3::new(angle.cos(), rise, angle.sin()) * speed;
        let shade = shade * rng.random_range(0.8..1.25);
        particles.emit(Particle {
            position: origin + velocity * 0.08,
            velocity,
            life: rng.random_range(1.2..4.2),
            size: rng.random_range(0.2..0.9),
            growth: rng.random_range(0.3..0.9),
            color: LinearRgba::new(shade, shade * 0.965, shade * 0.92, 0.5),
            streak: 0.06,
            age: 0.0,
        });
    }
}

fn throw_sparks(particles: &mut Particles, wreck: &Wreck) {
    let mut rng = rand::rng();
    for _ in 0..240 {
        let direction = Vec3::new(
            rng.random_range(-1.0..1.0),
            rng.random_range(-0.2..1.2),
            rng.random_range(-1.0..1.0),
        );
        particles.emit(Particle {
            position: wreck.pose.translation,
            velocity: direction * rng.random_range(3.0..22.0) + wreck.velocity * 0.4,
            life: rng.random_range(0.4..2.4),
            size: rng.random_range(0.03..0.09),
            growth: 0.0,
            color: LinearRgba::new(6.0, 2.6, 0.7, 1.0),
            streak: 0.05,
            age: 0.0,
        });
    }
    for _ in 0..26 {
        let direction = Vec3::from_array(std::array::from_fn(|_| rng.random_range(-1.0..1.0)));
        particles.emit(Particle {
            position: wreck.pose.translation + direction,
            velocity: direction * 7.0,
            life: rng.random_range(0.25..0.7),
            size: rng.random_range(0.8..1.8),
            growth: 6.0,
            color: LinearRgba::new(2.2, 0.95, 0.35, 0.35),
            streak: 0.0,
            age: 0.0,
        });
    }
}

fn fade_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut Flash, &mut PointLight)>,
) {
    for (entity, mut flash, mut light) in &mut flashes {
        flash.0 -= time.delta_secs();
        if flash.0 <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        light.intensity = FLASH_INTENSITY * (flash.0 / FLASH_SECONDS).powi(2);
    }
}
