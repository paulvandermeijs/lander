//! # Asset
//!
//! The meshes and the materials from `lander.glb` and `cockpit.glb`.

use bevy::{asset::embedded_asset, prelude::*};

use super::pieces::WINDOW;
use crate::scene::model_file::{self, ModelTextures};

const FILE: &str = "embedded://lander/scene/lander_model/lander.glb";
const COCKPIT_FILE: &str = "embedded://lander/scene/lander_model/cockpit.glb";

/// Everything needed to draw the lander.
#[derive(Resource)]
pub(super) struct LanderAsset {
    material: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    cockpit: Handle<StandardMaterial>,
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
    app.add_systems(PreStartup, load);
}

/// The mesh of a part of the lander.
pub(super) fn mesh(assets: &AssetServer, index: usize) -> Handle<Mesh> {
    model_file::mesh(assets, FILE, index)
}

pub(super) fn cockpit_mesh(assets: &AssetServer) -> Handle<Mesh> {
    model_file::mesh(assets, COCKPIT_FILE, 0)
}

// Helper functions

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut textures: ResMut<ModelTextures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let [normals, colors, surface] = model_file::textures(&assets, FILE, &mut textures);
    let material = StandardMaterial {
        occlusion_texture: Some(surface.clone()),
        ..model_file::painted([normals, colors, surface])
    };
    let glass = StandardMaterial {
        base_color: Color::linear_rgba(0.02, 0.025, 0.03, 0.16),
        perceptual_roughness: 0.06,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };
    // The light of the cockpit is part of its colours, so that no light from
    // outside shines through the hull on it.
    let [colors] = model_file::textures(&assets, COCKPIT_FILE, &mut textures);
    let cockpit = StandardMaterial {
        base_color_texture: Some(colors),
        unlit: true,
        cull_mode: None,
        ..default()
    };
    commands.insert_resource(LanderAsset {
        material: materials.add(material),
        glass: materials.add(glass),
        cockpit: materials.add(cockpit),
    });
}
