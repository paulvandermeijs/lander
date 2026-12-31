//! # Asset
//!
//! The meshes and the materials from `lander.glb` and `cockpit.glb`, which are
//! part of the program.

use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_asset},
    gltf::{GltfAssetLabel, GltfLoaderSettings},
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::pieces::WINDOW;
use crate::scene::textures;

const FILE: &str = "embedded://lander/scene/lander_model/lander.glb";

const COCKPIT_FILE: &str = "embedded://lander/scene/lander_model/cockpit.glb";

/// Order of the textures in both files.
const NORMALS: usize = 0;
const COLORS: usize = 1;
const SURFACE: usize = 2;

/// Everything needed to draw the lander.
#[derive(Resource)]
pub(super) struct LanderAsset {
    material: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    cockpit: Handle<StandardMaterial>,
    textures: Vec<Handle<Image>>,
}

impl LanderAsset {
    pub(super) fn material_of(&self, piece: &str) -> Handle<StandardMaterial> {
        if piece == WINDOW {
            return self.glass.clone();
        }
        self.material.clone()
    }

    pub(super) fn cockpit(&self) -> Handle<StandardMaterial> {
        self.cockpit.clone()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "lander.glb");
    embedded_asset!(app, "cockpit.glb");
    app.add_systems(PreStartup, load)
        .add_systems(PreUpdate, smooth_textures);
}

/// The mesh of a part of the lander.
pub(super) fn mesh(assets: &AssetServer, index: usize) -> Handle<Mesh> {
    mesh_of(assets, FILE, index)
}

pub(super) fn cockpit_mesh(assets: &AssetServer) -> Handle<Mesh> {
    mesh_of(assets, COCKPIT_FILE, 0)
}

// Helper functions

fn mesh_of(assets: &AssetServer, file: &'static str, index: usize) -> Handle<Mesh> {
    let label = GltfAssetLabel::Primitive {
        mesh: index,
        primitive: 0,
    };
    assets.load(label.from_asset(file))
}

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let lander = textures_of(&assets, FILE);
    let cockpit = textures_of(&assets, COCKPIT_FILE);
    let material = StandardMaterial {
        occlusion_texture: Some(lander[SURFACE].clone()),
        ..painted(&lander)
    };
    let glass = StandardMaterial {
        base_color: Color::linear_rgba(0.02, 0.025, 0.03, 0.16),
        perceptual_roughness: 0.06,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };
    commands.insert_resource(LanderAsset {
        material: materials.add(material),
        glass: materials.add(glass),
        cockpit: materials.add(painted(&cockpit)),
        textures: [lander, cockpit].concat(),
    });
}

fn textures_of(assets: &AssetServer, file: &'static str) -> [Handle<Image>; 3] {
    [0, 1, 2].map(|index| {
        let path: AssetPath = GltfAssetLabel::Texture(index).from_asset(file);
        assets
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::RENDER_WORLD;
            })
            .load(path)
    })
}

/// A material that takes all its properties from the textures of one file.
fn painted(textures: &[Handle<Image>; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(textures[COLORS].clone()),
        normal_map_texture: Some(textures[NORMALS].clone()),
        metallic_roughness_texture: Some(textures[SURFACE].clone()),
        metallic: 1.0,
        perceptual_roughness: 1.0,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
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
