//! # Cockpit
//!
//! The softly lit cockpit behind the window of the cabin.

use bevy::prelude::*;

use super::asset::{self, LanderAsset};

/// Middle of the window, above the footpads.
const WINDOW: Vec3 = Vec3::new(1.104, 4.964, 2.428);

/// How far the window is turned to the right.
const WINDOW_HEADING: f32 = 0.536;

/// Place of the cockpit behind the window, with its open side to the camera.
const PLACE: Vec3 = Vec3::new(0.12, -1.24, -0.72);
const HEADING: f32 = -1.885;
const SCALE: f32 = 1.9;

/// Adds the cockpit to the cabin, which has its middle at `cabin`. Around the
/// cockpit the Z axis points out of the window.
pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    cabin: Vec3,
    asset: &LanderAsset,
    assets: &AssetServer,
) {
    let pose = Transform::from_translation(WINDOW - cabin)
        .with_rotation(Quat::from_rotation_y(WINDOW_HEADING));
    parent
        .spawn((Name::new("Cockpit"), pose, Visibility::default()))
        .with_children(|cockpit| {
            cockpit.spawn((
                Mesh3d(asset::cockpit_mesh(assets)),
                MeshMaterial3d(asset.cockpit()),
                Transform::from_translation(PLACE)
                    .with_rotation(Quat::from_rotation_y(HEADING))
                    .with_scale(Vec3::splat(SCALE)),
            ));
        });
}
