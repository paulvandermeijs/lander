//! # Controls
//!
//! Translates keys into pilot commands. The rules only ever read
//! [`Controls`], so tests and the capture example can fly the lander as well.

use bevy::prelude::*;

use crate::mission::AppState;

/// What the pilot is asking the lander to do right now.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct Controls {
    /// Main engine command between 0 and 1.
    pub thrust: f32,
    /// Turn command between -1 (clockwise) and 1 (counterclockwise).
    pub turn: f32,
    /// Let the attitude control bring the lander upright.
    pub level: bool,
}

/// Reads the keyboard while the game is being played.
pub fn plugin(app: &mut App) {
    app.add_systems(
        PreUpdate,
        read_keyboard
            .after(bevy::input::InputSystems)
            .run_if(in_state(AppState::Playing)),
    );
}

// Helper functions

fn read_keyboard(keys: Res<ButtonInput<KeyCode>>, mut controls: ResMut<Controls>) {
    let thrust = keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space]);
    let left = keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]);
    let right = keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]);
    let level = keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]);

    *controls = Controls {
        thrust: f32::from(u8::from(thrust)),
        turn: f32::from(i8::from(left) - i8::from(right)),
        level,
    };
}
