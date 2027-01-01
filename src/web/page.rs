//! # Page
//!
//! The connection between the game and the web page it runs in.

use bevy::{
    anti_alias::smaa::Smaa,
    diagnostic::FrameCount,
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    window::PrimaryWindow,
};
use wasm_bindgen::prelude::*;

use super::environment;
use crate::{mission::AppState, ui::Layout};

/// Width and height the wide interface needs, in CSS pixels.
const WIDE: Vec2 = Vec2::new(1100.0, 620.0);

/// Width and height the compact interface needs, in CSS pixels.
const COMPACT: Vec2 = Vec2::new(385.0, 370.0);

/// Metres of shadow in WebGL 2, which only has a single cascade.
const SHADOW_DISTANCE: f32 = 220.0;

const MOBILE_SHADOW_MAP: usize = 2048;

/// Frames to prepare the renderer behind the loading screen.
const WARM_UP: u32 = 6;

#[wasm_bindgen]
extern "C" {
    /// Rendered size relative to the size on the page. The page lowers it
    /// when the device can't keep up.
    #[wasm_bindgen(js_name = landerScale)]
    fn render_scale() -> f32;

    /// Whether the screen is too small for the wide interface.
    #[wasm_bindgen(js_name = landerCompact)]
    fn is_compact() -> bool;

    /// Whether the page shows buttons to fly with.
    #[wasm_bindgen(js_name = landerTouch)]
    fn has_touch() -> bool;

    /// Tells the page which screen the player sees.
    #[wasm_bindgen(js_name = landerState)]
    fn report_state(state: &str);
}

/// Adapts the game to the browser.
pub struct WebPlugin;

impl Plugin for WebPlugin {
    fn build(&self, app: &mut App) {
        let compact = is_compact();
        let touch = has_touch();
        app.insert_resource(Layout { compact, touch });
        if touch {
            app.insert_resource(DirectionalLightShadowMap {
                size: MOBILE_SHADOW_MAP,
            })
            .add_systems(Startup, drop_second_smoothing);
        }
        app.add_systems(First, fit_interface)
            .add_systems(Update, limit_shadows)
            .add_systems(PostUpdate, environment::filter)
            .add_systems(Last, report);
    }
}

/// Lets the game fill the canvas of the page.
pub fn window(window: Window) -> Window {
    Window {
        canvas: Some("#game".into()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        resize_constraints: WindowResizeConstraints::default(),
        ..window
    }
}

// Helper functions

/// The pixels of a phone are small enough to do with multisampling alone.
fn drop_second_smoothing(mut commands: Commands, cameras: Query<Entity, With<Smaa>>) {
    for camera in &cameras {
        commands.entity(camera).remove::<Smaa>();
    }
}

fn limit_shadows(mut configs: Query<&mut CascadeShadowConfig, Added<CascadeShadowConfig>>) {
    for mut config in &mut configs {
        *config = CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 1.0,
            maximum_distance: SHADOW_DISTANCE,
            ..default()
        }
        .build();
    }
}

fn fit_interface(
    windows: Query<&Window, With<PrimaryWindow>>,
    layout: Res<Layout>,
    mut scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let render_scale = render_scale();
    let needed = if layout.compact { COMPACT } else { WIDE };
    let room = window.size() / render_scale / needed;
    let fitting = room.min_element().clamp(0.4, 1.0) * render_scale;
    if (scale.0 - fitting).abs() > 1e-3 {
        scale.0 = fitting;
    }
}

fn report(
    state: Res<State<AppState>>,
    time: Res<Time<Virtual>>,
    frames: Res<FrameCount>,
    mut last: Local<&'static str>,
) {
    if frames.0 < WARM_UP {
        return;
    }
    let current = match state.get() {
        AppState::Playing if time.is_paused() => "paused",
        AppState::Playing => "playing",
        AppState::Title => "title",
        AppState::Options => "options",
        AppState::GameOver => "over",
    };
    if *last != current {
        *last = current;
        report_state(current);
    }
}
