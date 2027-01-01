//! # Reflected light
//!
//! The engine blurs the surroundings for reflections on every frame. They only
//! change with the sector, so a few frames are enough.

use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

use bevy::{
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight},
    pbr::generate::{GeneratorPipelines, RenderEnvironmentMap},
    prelude::*,
    render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache},
};

/// Blurred frames after which the result is certain to be there. Rendering runs
/// a frame behind, so the first ones may still show the previous sector.
const ENOUGH: u32 = 5;

/// Number of frames in which the current surroundings were blurred.
#[derive(Resource, Clone, Default)]
pub struct FilteredFrames(Arc<AtomicU32>);

impl FilteredFrames {
    /// Starts counting again, for new surroundings.
    pub fn restart(&self) {
        self.0.store(0, Ordering::Relaxed);
    }
}

/// Stops the blurring once it has done its work.
pub fn plugin(app: &mut App) {
    let filtered = FilteredFrames::default();
    app.insert_resource(filtered.clone())
        .add_systems(Update, keep_result);

    if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
        render_app
            .insert_resource(filtered)
            .add_systems(Render, count.in_set(RenderSystems::Cleanup));
    }
}

// Helper functions

/// Counts the frames in which all steps could run. They are skipped as long as
/// their pipelines compile.
fn count(
    surroundings: Query<(), With<RenderEnvironmentMap>>,
    pipelines: Option<Res<GeneratorPipelines>>,
    cache: Res<PipelineCache>,
    filtered: Res<FilteredFrames>,
) {
    let Some(pipelines) = pipelines else {
        return;
    };
    let ready = [
        pipelines.copy,
        pipelines.downsample_first,
        pipelines.downsample_second,
        pipelines.radiance,
        pipelines.irradiance,
    ]
    .into_iter()
    .all(|pipeline| cache.get_compute_pipeline(pipeline).is_some());
    if ready && !surroundings.is_empty() {
        filtered.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn keep_result(
    mut commands: Commands,
    filtered: Res<FilteredFrames>,
    cameras: Query<
        Entity,
        (
            With<GeneratedEnvironmentMapLight>,
            With<EnvironmentMapLight>,
        ),
    >,
) {
    if filtered.0.load(Ordering::Relaxed) < ENOUGH {
        return;
    }
    for camera in &cameras {
        commands
            .entity(camera)
            .remove::<GeneratedEnvironmentMapLight>();
    }
}
