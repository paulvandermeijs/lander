//! # Sky
//!
//! The sun, the light reflected by the ground and the Earth. The sky itself
//! stays black: exposed for sunlit ground, no star is bright enough to show.

use bevy::{
    light::{
        CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight,
        NotShadowCaster, NotShadowReceiver,
    },
    prelude::*,
};

use super::{camera::FlightCamera, reflected_light::FilteredFrames, textures};
use crate::terrain::Terrain;

/// Sunlight on the Moon in lux; there is no air to weaken it.
const SUNLIGHT: f32 = 128_000.0;

/// Brightness of sunlit ground in cd/m², the source of all fill light.
const GROUND_LUMINANCE: f32 = 2_300.0;

/// Position of the Earth relative to the camera.
const EARTH_OFFSET: Vec3 = Vec3::new(-620.0, 330.0, -2600.0);

/// Radius of the Earth, a bit larger than life to give it presence.
const EARTH_RADIUS: f32 = 62.0;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct Earth;

/// Lights the scene, with a different sun in every sector.
pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::BLACK))
        .insert_resource(GlobalAmbientLight::NONE)
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .add_systems(Startup, (spawn_sun, spawn_earth))
        .add_systems(
            Update,
            aim_sun.run_if(resource_exists_and_changed::<Terrain>),
        )
        .add_systems(
            PostUpdate,
            move_earth_with_camera.before(TransformSystems::Propagate),
        );
}

/// Direction towards the sun. It is always low, for long shadows.
pub fn sun_direction(sector: u32) -> Vec3 {
    let direction = match (sector - 1) % 4 {
        0 => Vec3::new(0.78, 0.36, 0.52),
        1 => Vec3::new(-0.86, 0.33, -0.34),
        2 => Vec3::new(-0.7, 0.42, 0.6),
        _ => Vec3::new(0.62, 0.3, -0.62),
    };
    direction.normalize()
}

// Helper functions

fn spawn_sun(mut commands: Commands) {
    let cascades = CascadeShadowConfigBuilder {
        num_cascades: 4,
        minimum_distance: 1.0,
        first_cascade_far_bound: 55.0,
        maximum_distance: 650.0,
        overlap_proportion: 0.15,
    }
    .build();

    commands.spawn((
        Name::new("Sun"),
        Sun,
        DirectionalLight {
            color: Color::srgb(1.0, 0.985, 0.955),
            illuminance: SUNLIGHT,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.03,
            shadow_normal_bias: 1.2,
            ..default()
        },
        cascades,
        Transform::default(),
    ));
}

fn spawn_earth(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let texture = images.add(textures::earth());
    let mesh = Sphere::new(EARTH_RADIUS).mesh().uv(96, 64);
    commands.spawn((
        Name::new("Earth"),
        Earth,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            perceptual_roughness: 0.75,
            reflectance: 0.3,
            ..default()
        })),
        Transform::from_translation(EARTH_OFFSET).with_rotation(Quat::from_euler(
            EulerRot::ZYX,
            0.4,
            2.2,
            -1.2,
        )),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn aim_sun(
    mut commands: Commands,
    terrain: Res<Terrain>,
    mut suns: Query<&mut Transform, With<Sun>>,
    cameras: Query<Entity, With<FlightCamera>>,
    mut images: ResMut<Assets<Image>>,
    filtered: Res<FilteredFrames>,
) {
    let sun = sun_direction(terrain.sector);
    for mut transform in &mut suns {
        *transform = Transform::IDENTITY.looking_to(-sun, Vec3::Y);
    }

    let surroundings = images.add(textures::lunar_surroundings(sun));
    filtered.restart();
    for camera in &cameras {
        commands
            .entity(camera)
            .remove::<EnvironmentMapLight>()
            .insert(GeneratedEnvironmentMapLight {
                environment_map: surroundings.clone(),
                intensity: GROUND_LUMINANCE,
                ..default()
            });
    }
}

fn move_earth_with_camera(
    cameras: Query<&Transform, (With<FlightCamera>, Without<Earth>)>,
    mut earths: Query<&mut Transform, With<Earth>>,
) {
    let (Ok(camera), Ok(mut earth)) = (cameras.single(), earths.single_mut()) else {
        return;
    };
    earth.translation = camera.translation + EARTH_OFFSET;
}
