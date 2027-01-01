//! # Rocks
//!
//! Loose stones and boulders. They are scenery only, so everything near the
//! flight plane stays too small to matter for a landing.

use bevy::{mesh::VertexAttributeValues, prelude::*};
use noise::{NoiseFn, Perlin};
use rand::{RngExt, SeedableRng, rngs::SmallRng};

use super::surface::{Regolith, soil};
use crate::terrain::{SectorEntity, SectorSystems, Terrain};

const VARIANTS: u32 = 7;

/// Stones per metre of sector width.
const DENSITY: f32 = 9.0;

/// Largest stone on the strip where the lander can touch down.
const MAX_SIZE_IN_FLIGHT_STRIP: f32 = 0.16;

/// Scatters rocks whenever the terrain changes.
pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, scatter.in_set(SectorSystems::Build));
}

// Helper functions

fn scatter(
    mut commands: Commands,
    terrain: Res<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Regolith>>,
) {
    let mut rng = SmallRng::seed_from_u64(u64::from(terrain.sector) + 77);
    let variants: Vec<Handle<Mesh>> = (0..VARIANTS)
        .map(|variant| meshes.add(rock_mesh(variant)))
        .collect();
    let material = materials.add(soil(terrain.sector));

    let reach = terrain.half_width + 50.0;
    let count = (reach * 2.0 * DENSITY) as usize;
    let root = commands
        .spawn((
            Name::new("Rocks"),
            SectorEntity,
            Transform::default(),
            Visibility::default(),
        ))
        .id();

    for _ in 0..count {
        let x = rng.random_range(-reach..reach);
        let z = rng.random_range(-70.0..26.0_f32);
        let size = 0.07 / rng.random_range(0.03..1.0_f32).powf(0.95);
        let size = if z.abs() < 5.5 {
            size.min(MAX_SIZE_IN_FLIGHT_STRIP)
        } else if z > 0.0 {
            size.min(0.7)
        } else {
            size
        };
        let near_site = terrain.sites.iter().any(|site| {
            let around = (site.x - x).abs() < site.flat_radius() && z.abs() < 24.0;
            around || site.distance_to_yard(x, z) <= 0.0
        });
        let on_slab = terrain.sites.iter().any(|site| site.has_slab_at(x, z));
        if on_slab || (near_site && size > 0.12) {
            continue;
        }

        let ground = Vec3::new(x, terrain.height(x, z) - size * 0.22, z);
        let spin = Quat::from_euler(
            EulerRot::XYZ,
            rng.random_range(-0.3..0.3),
            rng.random_range(0.0..6.2),
            rng.random_range(-0.3..0.3),
        );
        let stretch = Vec3::new(
            rng.random_range(0.75..1.3),
            rng.random_range(0.5..0.95),
            rng.random_range(0.75..1.2),
        );
        let transform = Transform::from_translation(ground)
            .with_rotation(spin)
            .with_scale(stretch * size);
        let variant = rng.random_range(0..variants.len());
        commands.spawn((
            ChildOf(root),
            Mesh3d(variants[variant].clone()),
            MeshMaterial3d(material.clone()),
            transform,
        ));
    }
}

/// A sphere cut by random planes and roughened, about one metre in radius.
fn rock_mesh(seed: u32) -> Mesh {
    let mut rng = SmallRng::seed_from_u64(u64::from(seed) + 500);
    let noise = Perlin::new(seed + 9);
    let cuts: Vec<(Vec3, f32)> = (0..9)
        .map(|_| {
            let direction = Vec3::new(
                rng.random_range(-1.0..1.0),
                rng.random_range(-0.6..1.0),
                rng.random_range(-1.0..1.0),
            );
            (direction.normalize_or(Vec3::Y), rng.random_range(0.55..0.9))
        })
        .collect();

    let mut mesh = Sphere::new(1.0)
        .mesh()
        .ico(9)
        .unwrap_or_else(|_| Sphere::new(1.0).mesh().uv(24, 16));
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        return mesh;
    };
    for position in positions {
        let mut point = Vec3::from_array(*position);
        for &(direction, limit) in &cuts {
            let excess = point.dot(direction) - limit;
            if excess > 0.0 {
                point -= direction * excess * 0.92;
            }
        }
        let rough = |scale: f32| {
            let sample = point * scale;
            noise.get([
                f64::from(sample.x),
                f64::from(sample.y),
                f64::from(sample.z),
            ]) as f32
        };
        let bump = 1.0 + rough(1.9) * 0.16 + rough(5.3) * 0.06;
        *position = (point * bump).to_array();
    }
    mesh.compute_smooth_normals();
    mesh
}
