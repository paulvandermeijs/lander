//! # Model file
//!
//! Meshes and materials from the `.glb` files that are part of the program. The
//! scripts in `tools/models` make these files.

use bevy::{
    asset::{AssetPath, RenderAssetUsages},
    gltf::{GltfAssetLabel, GltfLoaderSettings},
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::textures;

/// Textures that need smaller versions of themselves.
#[derive(Resource, Default)]
pub struct ModelTextures(Vec<Handle<Image>>);

/// Prepares the textures of all models once they are loaded.
pub fn plugin(app: &mut App) {
    app.init_resource::<ModelTextures>()
        .add_systems(PreUpdate, smooth_textures);
}

/// One of the meshes in a file.
pub fn mesh(assets: &AssetServer, file: &'static str, index: usize) -> Handle<Mesh> {
    let label = GltfAssetLabel::Primitive {
        mesh: index,
        primitive: 0,
    };
    assets.load(label.from_asset(file))
}

/// The first textures in a file, in the order in which it lists them.
pub fn textures<const COUNT: usize>(
    assets: &AssetServer,
    file: &'static str,
    all: &mut ModelTextures,
) -> [Handle<Image>; COUNT] {
    let textures = std::array::from_fn(|index| {
        let path: AssetPath = GltfAssetLabel::Texture(index).from_asset(file);
        assets
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::RENDER_WORLD;
            })
            .load(path)
    });
    all.0.extend_from_slice(&textures);
    textures
}

/// A material that takes all its properties from textures.
pub fn painted([normals, colors, surface]: [Handle<Image>; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(colors),
        normal_map_texture: Some(normals),
        metallic_roughness_texture: Some(surface),
        metallic: 1.0,
        perceptual_roughness: 1.0,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

// Helper functions

/// Adds smaller versions to the textures once they are loaded. Without them the
/// models sparkle from a distance.
fn smooth_textures(
    models: Res<ModelTextures>,
    mut events: MessageReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = *event else {
            continue;
        };
        if !models.0.iter().any(|texture| texture.id() == id) {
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
