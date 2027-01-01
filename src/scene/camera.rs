//! # Camera
//!
//! Follows the lander from the side, close to the ground like the
//! photographs of the time, and backs off as the lander climbs.

use bevy::{
    anti_alias::smaa::{Smaa, SmaaPreset},
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
    render::view::ColorGrading,
};

use crate::{
    lander::{Lander, SmoothPose, Wreck},
    mission::AppState,
    terrain::Terrain,
};

const FIELD_OF_VIEW: f32 = 0.56;

/// Width to height of the narrowest view. Taller screens see more sky and
/// ground instead of less to the sides.
const NARROWEST: f32 = 1.25;

const NEAREST: f32 = 27.0;
const FARTHEST: f32 = 105.0;

/// Room for the ascent stage and its antennas above the centre of mass.
const HEADROOM: f32 = 5.2;

/// Metres between the top and bottom instruments, per metre of distance.
const VISIBLE_SHARE: f32 = 0.34;

/// Metres from the middle of the screen to the top instruments, likewise.
const TOP_SHARE: f32 = 0.215;

/// Seconds of shaking after a crash.
const SHAKE_SECONDS: f32 = 0.9;

/// The camera the player looks through.
#[derive(Component, Default)]
pub struct FlightCamera {
    focus: Vec3,
    distance: f32,
    shake: f32,
    placed: bool,
}

/// Holds the camera still, for pictures of a site.
#[derive(Resource)]
pub struct FixedView {
    /// Index of the site that `eye` and `target` are relative to.
    pub site: usize,
    pub eye: Vec3,
    pub target: Vec3,
}

/// Spawns the camera and lets it follow the lander.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, spawn).add_systems(
        PostUpdate,
        (fit_narrow_screens, shake_on_crash, follow)
            .chain()
            .before(TransformSystems::Propagate),
    );
}

// Helper functions

fn spawn(mut commands: Commands) {
    let mut grading = ColorGrading::default();
    grading.global.post_saturation = 1.12;
    // Hard light and deep shadows, like slide film.
    grading.shadows.contrast = 1.12;
    grading.midtones.contrast = 1.22;
    grading.highlights.contrast = 1.08;

    commands.spawn((
        FlightCamera::default(),
        Camera3d::default(),
        Hdr,
        // Multisampling smooths geometry, but thin bright edges against the black
        // sky survive it. The second pass works on the final colours.
        Msaa::Sample4,
        Smaa {
            preset: SmaaPreset::Ultra,
        },
        Projection::from(PerspectiveProjection {
            fov: FIELD_OF_VIEW,
            near: 0.5,
            far: 6000.0,
            ..default()
        }),
        Exposure { ev100: 12.9 },
        Tonemapping::AgX,
        grading,
        Bloom {
            intensity: 0.09,
            ..Bloom::NATURAL
        },
        Vignette {
            intensity: 0.35,
            ..default()
        },
        Transform::default(),
    ));
}

fn shake_on_crash(mut wrecks: MessageReader<Wreck>, mut cameras: Query<&mut FlightCamera>) {
    if wrecks.read().count() == 0 {
        return;
    }
    for mut camera in &mut cameras {
        camera.shake = SHAKE_SECONDS;
    }
}

fn fit_narrow_screens(mut projections: Query<&mut Projection, With<FlightCamera>>) {
    for mut projection in &mut projections {
        let Projection::Perspective(perspective) = projection.as_ref() else {
            continue;
        };
        let widening = (NARROWEST / perspective.aspect_ratio).max(1.0);
        let fov = 2.0 * ((FIELD_OF_VIEW / 2.0).tan() * widening).atan();
        if (perspective.fov - fov).abs() > 1e-4
            && let Projection::Perspective(perspective) = projection.as_mut()
        {
            perspective.fov = fov;
        }
    }
}

fn follow(
    time: Res<Time>,
    fixed: Option<Res<FixedView>>,
    state: Res<State<AppState>>,
    terrain: Res<Terrain>,
    landers: Query<(&SmoothPose, &bevy_rapier3d::prelude::Velocity), With<Lander>>,
    mut cameras: Query<(&mut FlightCamera, &mut Transform, &Projection)>,
) {
    let delta = time.delta_secs();
    for (mut camera, mut transform, projection) in &mut cameras {
        if let Ok((smooth, velocity)) = landers.single() {
            let position = smooth.pose.translation;
            let ground = terrain.height(position.x, 0.0);
            let altitude = (position.y - ground).max(0.0);
            // The title needs room for text on the left, or above and below on
            // a tall screen.
            let tall =
                matches!(projection, Projection::Perspective(view) if view.aspect_ratio < 1.0);
            let (nearest, aside) = if *state.get() == AppState::Title {
                (23.0, if tall { 0.0 } else { -5.5 })
            } else {
                (NEAREST, 0.0)
            };
            // Fit the lander and the ground below it between the instruments
            // at the top and at the bottom.
            let span = (altitude + HEADROOM) / VISIBLE_SHARE;
            let distance = span.clamp(nearest, FARTHEST);

            // Look a little ahead.
            let ahead = (velocity.linear.x * 0.9).clamp(-14.0, 14.0);
            let height = position.y + HEADROOM - TOP_SHARE * distance;
            let focus = Vec3::new(position.x + ahead + aside, height, 0.0);

            let catch_up = if camera.placed {
                1.0 - (-3.2 * delta).exp()
            } else {
                1.0
            };
            camera.focus.y = camera.focus.y.lerp(focus.y, (catch_up * 1.6).min(1.0));
            camera.focus.x = camera.focus.x.lerp(focus.x, catch_up);
            camera.distance = camera.distance.lerp(distance, catch_up * 0.6);
            if !camera.placed {
                camera.distance = distance;
                camera.placed = true;
            }
        }

        let elevation = 1.6 + camera.distance * 0.035;
        let mut eye = camera.focus + Vec3::new(0.0, elevation, camera.distance);
        let floor = terrain.height(eye.x, eye.z) + 2.0;
        eye.y = eye.y.max(floor);

        camera.shake = (camera.shake - delta).max(0.0);
        let strength = (camera.shake / SHAKE_SECONDS).powi(2) * 0.7;
        let clock = time.elapsed_secs();
        let jolt = Vec3::new((clock * 47.0).sin(), (clock * 61.0).cos(), 0.0) * strength;

        *transform =
            Transform::from_translation(eye + jolt).looking_at(camera.focus + jolt * 0.4, Vec3::Y);

        if let Some(view) = &fixed {
            let site = terrain.sites[view.site];
            let origin = Vec3::new(site.x, site.y, 0.0);
            *transform = Transform::from_translation(origin + view.eye)
                .looking_at(origin + view.target, Vec3::Y);
        }
    }
}
