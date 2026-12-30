//! # Effects
//!
//! Short-lived things: exhaust, dust, wreckage and sound.

mod debris;
mod dust;
mod engine;
mod particles;
mod sound;
mod synth;

use bevy::prelude::*;

/// Adds all effects.
pub fn plugin(app: &mut App) {
    app.add_plugins((
        particles::plugin,
        engine::plugin,
        dust::plugin,
        debris::plugin,
        sound::plugin,
    ));
}
