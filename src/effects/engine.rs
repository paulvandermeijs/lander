//! # Engine
//!
//! Exhaust plume, engine glow, attitude thrusters and the landing light.

use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};
use rand::RngExt;

use super::particles::{Cloud, Particle, Particles};
use crate::{
    lander::{Lander, STANDING_HEIGHT, SmoothPose},
    scene::{LanderModel, THRUSTERS},
    terrain::Terrain,
};

/// Exit of the main engine relative to the lander.
const NOZZLE: Vec3 = Vec3::new(0.0, -2.05, 0.0);

#[derive(Component)]
struct Plume {
    strength: f32,
}

#[derive(Component)]
struct EngineGlow;

#[derive(Component)]
struct LandingLight;

/// Attaches the engine effects to every new lander model.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (attach, animate, dim_landing_light, puff_thrusters).chain(),
    );
}

// Helper functions

fn attach(
    mut commands: Commands,
    models: Query<Entity, Added<LanderModel>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for model in &models {
        let material = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        // A bright core inside a wide and faint sheath: without air the
        // exhaust spreads out and hardly glows.
        let core = plume_mesh(0.28, 0.5, 3.4, LinearRgba::new(1.0, 0.72, 0.42, 0.9));
        let sheath = plume_mesh(0.62, 2.3, 7.5, LinearRgba::new(0.55, 0.45, 0.42, 0.16));

        commands.entity(model).with_children(|parent| {
            for (mesh, strength) in [(core, 1.0), (sheath, 0.8)] {
                parent.spawn((
                    Plume { strength },
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(NOZZLE).with_scale(Vec3::ZERO),
                    NotShadowCaster,
                ));
            }
            parent.spawn((
                EngineGlow,
                PointLight {
                    color: Color::srgb(1.0, 0.74, 0.46),
                    intensity: 0.0,
                    range: 45.0,
                    radius: 0.3,
                    ..default()
                },
                Transform::from_translation(NOZZLE - Vec3::Y * 0.6),
            ));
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
                Transform::from_xyz(0.0, -0.6, 2.7)
                    .looking_to(Vec3::new(0.0, -1.0, -0.22), Vec3::X),
            ));
        });
    }
}

fn animate(
    time: Res<Time>,
    landers: Query<&Lander>,
    mut plumes: Query<(&Plume, &mut Transform)>,
    mut glows: Query<&mut PointLight, With<EngineGlow>>,
) {
    let throttle = landers.single().map_or(0.0, |lander| lander.throttle);
    let clock = time.elapsed_secs();
    let flicker = 1.0 + 0.06 * (clock * 71.0).sin() + 0.04 * (clock * 113.0).sin();

    for (plume, mut transform) in &mut plumes {
        let length = throttle * flicker * plume.strength;
        let width = throttle.sqrt() * (2.0 - flicker);
        transform.scale = Vec3::new(width, length, width);
    }
    for mut light in &mut glows {
        light.intensity = 26_000_000.0 * throttle * flicker;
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
        let depth = if rng.random::<bool>() { 1.0 } else { -1.0 };
        let nozzle = THRUSTERS * Vec3::new(side, 1.0, depth) - Vec3::Y * STANDING_HEIGHT;
        let nozzle = nozzle + exhaust * 0.4;
        let spread = Vec3::new(
            rng.random_range(-0.16..0.16),
            0.0,
            rng.random_range(-0.16..0.16),
        );
        let jet = smooth.pose.rotation * (exhaust + spread) * rng.random_range(9.0..15.0);
        particles.emit(Particle {
            position: smooth.pose * nozzle,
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

/// A cone below the nozzle that fades towards its end and its rim.
fn plume_mesh(start: f32, end: f32, length: f32, color: LinearRgba) -> Mesh {
    const SIDES: usize = 28;
    const RINGS: usize = 10;
    const SHELLS: usize = 5;

    let mut positions = Vec::new();
    let mut colors = Vec::new();
    // Nested shells add up in the middle, which gives a soft rim.
    for shell in 1..=SHELLS {
        let scale = shell as f32 / SHELLS as f32;
        let vertex = |ring: usize, side: usize| {
            let t = ring as f32 / RINGS as f32;
            let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
            let radius = (start + (end - start) * t.powf(0.8)) * scale;
            let point = Vec3::new(angle.sin() * radius, -t * length, angle.cos() * radius);
            let alpha = color.alpha * (1.0 - t).powf(2.2) / SHELLS as f32;
            (point, color.with_alpha(alpha).to_f32_array())
        };
        for ring in 0..RINGS {
            for side in 0..SIDES {
                let corners = [
                    vertex(ring, side),
                    vertex(ring + 1, side),
                    vertex(ring + 1, side + 1),
                    vertex(ring, side + 1),
                ];
                for index in [0, 1, 2, 0, 2, 3] {
                    positions.push(corners[index].0);
                    colors.push(corners[index].1);
                }
            }
        }
    }

    let normals = vec![Vec3::Y; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}
