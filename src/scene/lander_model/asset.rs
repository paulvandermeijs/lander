//! # Asset
//!
//! The meshes and the material from `lander.glb`, which is part of the program.

use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_asset},
    gltf::{GltfAssetLabel, GltfLoaderSettings},
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::pieces::WINDOW;
use crate::scene::textures;

const FILE: &str = "embedded://lander/scene/lander_model/lander.glb";

/// Order of the textures in the file.
const NORMALS: usize = 0;
const COLORS: usize = 1;
const SURFACE: usize = 2;

/// Everything needed to draw the lander.
#[derive(Resource)]
pub(super) struct LanderAsset {
    material: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    textures: [Handle<Image>; 3],
}

impl LanderAsset {
    pub(super) fn material_of(&self, piece: &str) -> Handle<StandardMaterial> {
        if piece == WINDOW {
            return self.glass.clone();
        }
        self.material.clone()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "lander.glb");
    app.add_systems(PreStartup, load)
        .add_systems(PreUpdate, smooth_textures);
}

/// The mesh of a part of the lander.
pub(super) fn mesh(assets: &AssetServer, index: usize) -> Handle<Mesh> {
    let label = GltfAssetLabel::Primitive {
        mesh: index,
        primitive: 0,
    };
    assets.load(label.from_asset(FILE))
}

// Helper functions

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let texture = |index: usize| -> Handle<Image> {
        let path: AssetPath = GltfAssetLabel::Texture(index).from_asset(FILE);
        assets
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::RENDER_WORLD;
            })
            .load(path)
    };
    let [normals, colors, surface] = [NORMALS, COLORS, SURFACE].map(texture);
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(colors.clone()),
        normal_map_texture: Some(normals.clone()),
        metallic_roughness_texture: Some(surface.clone()),
        occlusion_texture: Some(surface.clone()),
        metallic: 1.0,
        perceptual_roughness: 1.0,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.02, 0.025, 0.03, 0.16),
        perceptual_roughness: 0.06,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.insert_resource(LanderAsset {
        material,
        glass,
        textures: [normals, colors, surface],
    });
}

/// Adds smaller versions to the textures once they are loaded. Without them the
/// lander sparkles from a distance.
fn smooth_textures(
    lander: Res<LanderAsset>,
    mut events: MessageReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = *event else {
            continue;
        };
        if !lander.textures.iter().any(|texture| texture.id() == id) {
            continue;
        }
        let Some(mut image) = images.get_mut(id) else {
            continue;
        };
        textures::add_mips(&mut image);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 8,
            ..default()
        });
        image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    }
}
