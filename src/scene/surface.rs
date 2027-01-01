//! # Surface
//!
//! The visible ground and the material of lunar soil.

use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{sky, soil_table::SoilTables};
use crate::terrain::{SectorEntity, SectorSystems, Terrain, grid};

/// Standard material with procedural soil detail on top.
pub type Regolith = ExtendedMaterial<StandardMaterial, SoilDetail>;

/// Settings of the soil shader.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct SoilDetail {
    /// Direction towards the sun, with the strength of the relief in `w`.
    #[uniform(100)]
    sun: Vec4,
    #[texture(101, sample_type = "float", filterable = false)]
    heights: Handle<Image>,
    #[texture(102, sample_type = "float", filterable = false)]
    pits: Handle<Image>,
    #[texture(103, sample_type = "u_int")]
    reaches: Handle<Image>,
}

impl MaterialExtension for SoilDetail {
    fn fragment_shader() -> ShaderRef {
        "embedded://lander/scene/regolith.wesl".into()
    }
}

/// Replaces the ground whenever the terrain changes.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "regolith.wesl");
    app.add_plugins(MaterialPlugin::<Regolith>::default())
        .add_systems(PreUpdate, build.in_set(SectorSystems::Build));
}

/// The soil as lit by the sun of `sector`.
pub fn soil(sector: u32, tables: &SoilTables) -> Regolith {
    Regolith {
        base: smooth_soil(),
        extension: SoilDetail {
            sun: sky::sun_direction(sector).extend(1.0),
            heights: tables.heights.clone(),
            pits: tables.pits.clone(),
            reaches: tables.reaches.clone(),
        },
    }
}

/// The soil without its relief.
pub fn smooth_soil() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgb(0.122, 0.117, 0.111),
        perceptual_roughness: 0.97,
        reflectance: 0.12,
        ..default()
    }
}

/// Display brightness of airborne soil above ground with this `normal`.
/// Particles aren't lit by the renderer, so they need a matching shade.
pub fn soil_brightness(sector: u32, normal: Vec3) -> f32 {
    let facing = sky::sun_direction(sector).dot(normal).max(0.0);
    0.16 + 0.75 * facing.sqrt()
}

// Helper functions

fn build(
    mut commands: Commands,
    terrain: Res<Terrain>,
    tables: Res<SoilTables>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Regolith>>,
) {
    let material = materials.add(soil(terrain.sector, &tables));
    for patch in grid::visible_patches(&terrain) {
        let indices = patch.triangles.into_iter().flatten().collect();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, patch.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, patch.normals)
        .with_inserted_indices(Indices::U32(indices));

        commands.spawn((
            Name::new("Ground"),
            SectorEntity,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
        ));
    }
}
