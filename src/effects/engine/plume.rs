//! # Plume
//!
//! The exhaust below the engines of the lander, which share the thrust evenly.

use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};

use crate::{
    lander::{Lander, STANDING_HEIGHT},
    scene::{ENGINE_BELLS, LanderModel},
};

#[derive(Component)]
struct Plume {
    strength: f32,
    /// Shifts the flicker, so the engines don't pulse as one.
    phase: f32,
}

/// Attaches a plume to every engine bell and lets it follow the throttle.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, (attach, animate).chain());
}

/// Brightness of the exhaust around 1, at `clock` seconds.
pub(super) fn flicker(clock: f32, phase: f32) -> f32 {
    1.0 + 0.06 * (clock * 71.0 + phase).sin() + 0.04 * (clock * 113.0 + phase * 2.0).sin()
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

        for (index, bell) in ENGINE_BELLS.iter().enumerate() {
            // Just inside the bell, so no gap shows at the rim.
            let exit = *bell + Vec3::Y * (0.05 - STANDING_HEIGHT);
            let phase = index as f32 * 1.7;

            commands.entity(model).with_children(|parent| {
                for (mesh, strength) in layers() {
                    parent.spawn((
                        Plume { strength, phase },
                        Mesh3d(meshes.add(mesh)),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(exit).with_scale(Vec3::ZERO),
                        NotShadowCaster,
                    ));
                }
            });
        }
    }
}

/// A bright core inside a wide and faint sheath: without air the exhaust
/// spreads out and hardly glows.
fn layers() -> Vec<(Mesh, f32)> {
    let core = plume_mesh(0.28, 0.5, 3.4, LinearRgba::new(1.0, 0.72, 0.42, 0.55));
    let sheath = plume_mesh(0.62, 2.3, 7.5, LinearRgba::new(0.55, 0.45, 0.42, 0.11));
    vec![(core, 1.0), (sheath, 0.8)]
}

fn animate(time: Res<Time>, landers: Query<&Lander>, mut plumes: Query<(&Plume, &mut Transform)>) {
    let throttle = landers.single().map_or(0.0, |lander| lander.throttle);
    let clock = time.elapsed_secs();

    for (plume, mut transform) in &mut plumes {
        let flicker = flicker(clock, plume.phase);
        let length = throttle * flicker * plume.strength;
        let width = throttle.sqrt() * (2.0 - flicker);
        transform.scale = Vec3::new(width, length, width);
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
