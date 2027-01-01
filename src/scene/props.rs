//! # Props
//!
//! The buildings of the base and the crates. Their models were made in Tripo
//! and stand with their front along the X axis.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use bevy::{asset::embedded_asset, prelude::*};

use super::model_file::{self, ModelTextures};

/// Brightness of the lit windows.
const WINDOW_LIGHT: f32 = 2.2;

/// An object with a model of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Prop {
    Habitat,
    Hub,
    Corridor,
    Tanks,
    Tower,
    Container,
    Solar,
    Tank,
    Locker,
    Mast,
    Pallet,
    Case,
    Drum,
    Canister,
}

impl Prop {
    const ALL: [Self; 14] = [
        Self::Habitat,
        Self::Hub,
        Self::Corridor,
        Self::Tanks,
        Self::Tower,
        Self::Container,
        Self::Solar,
        Self::Tank,
        Self::Locker,
        Self::Mast,
        Self::Pallet,
        Self::Case,
        Self::Drum,
        Self::Canister,
    ];

    fn file(self) -> &'static str {
        match self {
            Self::Habitat => "embedded://lander/scene/props/habitat.glb",
            Self::Hub => "embedded://lander/scene/props/hub.glb",
            Self::Corridor => "embedded://lander/scene/props/corridor.glb",
            Self::Tanks => "embedded://lander/scene/props/tanks.glb",
            Self::Tower => "embedded://lander/scene/props/tower.glb",
            Self::Container => "embedded://lander/scene/props/container.glb",
            Self::Solar => "embedded://lander/scene/props/solar.glb",
            Self::Tank => "embedded://lander/scene/props/tank.glb",
            Self::Locker => "embedded://lander/scene/props/locker.glb",
            Self::Mast => "embedded://lander/scene/props/mast.glb",
            Self::Pallet => "embedded://lander/scene/props/pallet.glb",
            Self::Case => "embedded://lander/scene/props/case.glb",
            Self::Drum => "embedded://lander/scene/props/drum.glb",
            Self::Canister => "embedded://lander/scene/props/canister.glb",
        }
    }

    fn has_windows(self) -> bool {
        matches!(self, Self::Habitat | Self::Hub | Self::Corridor)
    }
}

/// The mesh and the material of every prop.
#[derive(Resource)]
pub struct Props(HashMap<Prop, (Handle<Mesh>, Handle<StandardMaterial>)>);

impl Props {
    /// Everything needed to show a prop at `pose`.
    pub fn show(&self, prop: Prop, pose: Transform) -> impl Bundle {
        let (mesh, material) = self.0[&prop].clone();
        (Mesh3d(mesh), MeshMaterial3d(material), pose)
    }
}

/// Loads the models before anything is built with them.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "props/habitat.glb");
    embedded_asset!(app, "props/hub.glb");
    embedded_asset!(app, "props/corridor.glb");
    embedded_asset!(app, "props/tanks.glb");
    embedded_asset!(app, "props/tower.glb");
    embedded_asset!(app, "props/container.glb");
    embedded_asset!(app, "props/solar.glb");
    embedded_asset!(app, "props/tank.glb");
    embedded_asset!(app, "props/locker.glb");
    embedded_asset!(app, "props/mast.glb");
    embedded_asset!(app, "props/pallet.glb");
    embedded_asset!(app, "props/case.glb");
    embedded_asset!(app, "props/drum.glb");
    embedded_asset!(app, "props/canister.glb");
    app.add_systems(PreStartup, load);
}

/// A pose with the front of the prop towards the viewer, turned to the right by
/// `turn`.
pub fn facing(position: Vec3, turn: f32, size: f32) -> Transform {
    Transform::from_translation(position)
        .with_rotation(Quat::from_rotation_y(turn - FRAC_PI_2))
        .with_scale(Vec3::splat(size))
}

// Helper functions

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut textures: ResMut<ModelTextures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let props = Prop::ALL.into_iter().map(|prop| {
        let material = if prop.has_windows() {
            let [glow, normals, colors, surface] =
                model_file::textures(&assets, prop.file(), &mut textures);
            StandardMaterial {
                emissive: LinearRgba::rgb(WINDOW_LIGHT, WINDOW_LIGHT, WINDOW_LIGHT),
                emissive_texture: Some(glow),
                ..model_file::painted([normals, colors, surface])
            }
        } else {
            model_file::painted(model_file::textures(&assets, prop.file(), &mut textures))
        };
        let mesh = model_file::mesh(&assets, prop.file(), 0);
        (prop, (mesh, materials.add(material)))
    });
    let props = Props(props.collect());
    commands.insert_resource(props);
}
