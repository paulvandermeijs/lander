//! # Particles
//!
//! Soft sprites on ballistic paths. All sprites of a kind share one mesh that
//! is rebuilt every frame, which is cheap for the few hundred needed here.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    scene::{FlightCamera, textures},
    settings::Settings,
    terrain::Terrain,
};

/// Older particles make way when a cloud grows beyond this.
const MAX_PARTICLES: usize = 3000;

/// One sprite.
#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub life: f32,
    pub size: f32,
    /// Growth in metres per second.
    pub growth: f32,
    pub color: LinearRgba,
    /// Length of the streak behind the particle in seconds of travel.
    pub streak: f32,
    /// Age in seconds, zero for a new particle.
    pub age: f32,
}

/// How the sprites of a cloud blend with what is behind them.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Cloud {
    /// Covers the background, for dust.
    Dust,
    /// Adds light, for sparks and exhaust.
    Glow,
}

/// All live particles of a cloud.
#[derive(Component, Default)]
pub struct Particles(Vec<Particle>);

impl Particles {
    pub fn emit(&mut self, particle: Particle) {
        if self.0.len() >= MAX_PARTICLES {
            self.0.swap_remove(0);
        }
        self.0.push(particle);
    }
}

/// Moves and draws the particles.
pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_clouds)
        .add_systems(PostUpdate, (advance, draw).chain());
}

// Helper functions

fn spawn_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let sprite = images.add(textures::soft_spot());
    for (cloud, alpha_mode) in [
        (Cloud::Dust, AlphaMode::Blend),
        (Cloud::Glow, AlphaMode::Add),
    ] {
        commands.spawn((
            Name::new("Particles"),
            cloud,
            Particles::default(),
            Mesh3d(meshes.add(sprite_mesh(&[], Vec3::ZERO))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(sprite.clone()),
                alpha_mode,
                unlit: true,
                cull_mode: None,
                ..default()
            })),
            NoFrustumCulling,
            NotShadowCaster,
        ));
    }
}

fn advance(
    time: Res<Time>,
    terrain: Res<Terrain>,
    settings: Res<Settings>,
    mut clouds: Query<&mut Particles>,
) {
    let delta = time.delta_secs();
    let gravity = settings.gravity();
    for mut particles in &mut clouds {
        particles.0.retain_mut(|particle| {
            particle.age += delta;
            particle.velocity.y -= gravity * delta;
            particle.position += particle.velocity * delta;
            particle.size += particle.growth * delta;

            let floor = terrain.height(particle.position.x, particle.position.z) + 0.05;
            if particle.position.y < floor {
                particle.position.y = floor;
                particle.velocity.y = particle.velocity.y.abs() * 0.2;
            }
            particle.age < particle.life
        });
    }
}

fn draw(
    clouds: Query<(&Particles, &Mesh3d)>,
    cameras: Query<&Transform, With<FlightCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    for (particles, mesh) in &clouds {
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
            continue;
        };
        *mesh = sprite_mesh(&particles.0, camera.translation);
    }
}

fn sprite_mesh(particles: &[Particle], eye: Vec3) -> Mesh {
    let mut positions = Vec::with_capacity(particles.len() * 4 + 4);
    let mut colors = Vec::with_capacity(particles.len() * 4 + 4);
    let mut uvs = Vec::with_capacity(particles.len() * 4 + 4);
    let mut indices = Vec::with_capacity(particles.len() * 6 + 3);

    for particle in particles {
        let view = (eye - particle.position).normalize_or(Vec3::Z);
        let travel = particle.velocity * particle.streak;
        let across_view = travel - view * travel.dot(view);
        let along = across_view.normalize_or(view.cross(Vec3::X).normalize_or(Vec3::Y));
        let side = view.cross(along);
        let length = along * (particle.size + across_view.length() * 0.5);
        let width = side * particle.size;
        let center = particle.position - across_view * 0.5;

        // Fade in quickly and out slowly.
        let progress = particle.age / particle.life;
        let fade = (progress * 8.0).min(1.0) * (1.0 - progress).powf(1.4);
        let color = particle.color.with_alpha(particle.color.alpha * fade);

        let first = positions.len() as u32;
        positions.extend([
            center - width - length,
            center + width - length,
            center + width + length,
            center - width + length,
        ]);
        uvs.extend([
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ]);
        colors.extend([color.to_f32_array(); 4]);
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    // An empty mesh can't be uploaded, so there is always one invisible sprite.
    if positions.is_empty() {
        positions.extend([Vec3::ZERO; 3]);
        uvs.extend([Vec2::ZERO; 3]);
        colors.extend([[0.0; 4]; 3]);
        indices.extend([0, 1, 2]);
    }

    let normals = vec![Vec3::Y; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}
