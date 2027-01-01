//! # Slab
//!
//! The concrete landing area of the base.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use crate::{
    scene::textures,
    sites::{SLAB_BACK, SLAB_CORNER, SLAB_FRONT, SLAB_HALF_WIDTH, SLAB_RISE, Site},
};

/// Pixels per metre of the painted surface.
const RESOLUTION: f32 = 48.0;

/// How far the slab reaches below the soil.
const FOUNDATION: f32 = 0.3;

/// Width of the worn edge.
const BEVEL: f32 = 0.05;

/// Size of the panels the concrete was poured in.
const PANEL: f32 = 3.5;

/// Distance of the painted line from the edge, and its width.
const LINE_INSET: f32 = 0.7;
const LINE_WIDTH: f32 = 0.2;

/// The mesh and the material of the slab.
#[derive(Resource)]
pub(super) struct Slab(Handle<Mesh>, Handle<StandardMaterial>);

impl Slab {
    /// Everything needed to show the slab of `site`.
    pub fn show(&self, site: &Site) -> impl Bundle {
        (
            Mesh3d(self.0.clone()),
            MeshMaterial3d(self.1.clone()),
            Transform::from_xyz(site.x, site.y, 0.0),
            // Low sunlight would draw stripes of its own shadow on it.
            NotShadowCaster,
        )
    }
}

/// Pours the slab before anything is built.
pub(super) fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let material = StandardMaterial {
        base_color_texture: Some(images.add(surface())),
        perceptual_roughness: 0.88,
        reflectance: 0.25,
        ..default()
    };
    commands.insert_resource(Slab(meshes.add(mesh()), materials.add(material)));
}

// Helper functions

/// Outline of the slab, made smaller by `inset`, as seen from above.
fn outline(inset: f32) -> [Vec2; 8] {
    let side = SLAB_HALF_WIDTH - inset;
    let (back, front) = (SLAB_BACK + inset, SLAB_FRONT - inset);
    // Keeps the slanted edges parallel.
    let corner = SLAB_CORNER - inset * (2.0 - std::f32::consts::SQRT_2);
    [
        Vec2::new(-side, front - corner),
        Vec2::new(-side + corner, front),
        Vec2::new(side - corner, front),
        Vec2::new(side, front - corner),
        Vec2::new(side, back + corner),
        Vec2::new(side - corner, back),
        Vec2::new(-side + corner, back),
        Vec2::new(-side, back + corner),
    ]
}

fn mesh() -> Mesh {
    let rings = [
        outline(0.0).map(|point| point.extend(-SLAB_RISE - FOUNDATION)),
        outline(0.0).map(|point| point.extend(-BEVEL)),
        outline(BEVEL).map(|point| point.extend(0.0)),
    ];
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();

    for pair in rings.windows(2) {
        for side in 0..8 {
            let next = (side + 1) % 8;
            let corners = [pair[0][side], pair[0][next], pair[1][next], pair[1][side]];
            let corners = corners.map(|point| Vec3::new(point.x, point.z, point.y));
            let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let first = positions.len() as u32;
            positions.extend(corners);
            normals.extend([normal.normalize(); 4]);
            triangles.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
    let first = positions.len() as u32;
    positions.extend(rings[2].map(|point| Vec3::new(point.x, point.z, point.y)));
    normals.extend([Vec3::Y; 8]);
    triangles.extend((1..7).flat_map(|side| [first, first + side, first + side + 1]));

    let depth = SLAB_FRONT - SLAB_BACK;
    let uvs: Vec<Vec2> = positions
        .iter()
        .map(|point| {
            let u = point.x / (2.0 * SLAB_HALF_WIDTH) + 0.5;
            Vec2::new(u, (point.z - SLAB_BACK) / depth)
        })
        .collect();

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(triangles))
}

/// Dusty concrete with joints between the panels and a line along the edge.
fn surface() -> Image {
    let width = (2.0 * SLAB_HALF_WIDTH * RESOLUTION) as u32;
    let height = ((SLAB_FRONT - SLAB_BACK) * RESOLUTION) as u32;
    let stains = Fbm::<Perlin>::new(1970).set_octaves(5);

    let data = (0..width * height)
        .flat_map(|index| {
            let pixel = Vec2::new((index % width) as f32, (index / width) as f32);
            let point = (pixel + 0.5) / RESOLUTION + Vec2::new(-SLAB_HALF_WIDTH, SLAB_BACK);
            let shade = shade(point, &stains);
            let color = LinearRgba::rgb(shade, shade * 0.985, shade * 0.96);
            let [red, green, blue, _] = Color::from(color).to_srgba().to_u8_array();
            [red, green, blue, 255]
        })
        .collect();

    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    textures::add_mips(&mut image);
    image
}

/// Brightness of the concrete at a point of the slab.
fn shade(point: Vec2, stains: &Fbm<Perlin>) -> f32 {
    let noise = |scale: f32, layer: f32| {
        let at = point / scale;
        stains.get([f64::from(at.x), f64::from(at.y), f64::from(layer)]) as f32
    };

    // No two panels are poured the same.
    let panel = (point / PANEL).floor();
    let batch = (panel.x * 12.99 + panel.y * 78.23).sin() * 0.008;
    let mut shade = 0.078 + batch + 0.05 * noise(5.0, 0.5) + 0.03 * noise(0.5, 3.5);

    // Dust collects along the edge and is blown away in the middle.
    let edge = distance_to_edge(point);
    let dust = (1.0 - edge / 1.6).max(0.0) * (0.5 + 1.2 * noise(1.1, 7.5)).clamp(0.0, 1.0);
    shade = shade.lerp(0.13, dust);
    let scorch = (1.0 - point.length() / 3.4).max(0.0) * (0.7 + noise(0.9, 9.5));
    shade *= 1.0 - 0.45 * scorch.clamp(0.0, 1.0);

    let line = 1.0 - ((edge - LINE_INSET).abs() / (LINE_WIDTH / 2.0) - 0.9).clamp(0.0, 0.1) * 10.0;
    let worn = (0.85 + 1.1 * noise(0.35, 5.5)).clamp(0.25, 1.0);
    shade = shade.lerp(0.42, line * worn);

    let joint = (point / PANEL - (point / PANEL).round()).abs() * PANEL;
    if joint.min_element() < 0.03 {
        shade *= 0.35;
    }
    shade.max(0.01)
}

fn distance_to_edge(point: Vec2) -> f32 {
    let aside = SLAB_HALF_WIDTH - point.x.abs();
    let inside = (point.y - SLAB_BACK).min(SLAB_FRONT - point.y);
    let slanted = (aside + inside - SLAB_CORNER) * std::f32::consts::FRAC_1_SQRT_2;
    aside.min(inside).min(slanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_lies_level_with_the_landing_area() {
        let mesh = mesh();

        let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
        let positions = positions.and_then(|values| values.as_float3());
        let heights = positions.expect("positions").iter().map(|point| point[1]);
        assert!(heights.fold(f32::MIN, f32::max).abs() < 1e-5);
    }

    #[test]
    fn insets_keep_their_distance_from_every_edge() {
        for point in outline(LINE_INSET) {
            assert!((distance_to_edge(point) - LINE_INSET).abs() < 1e-3);
        }
    }
}
