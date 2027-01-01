//! # Scene
//!
//! Everything visible in the world: ground, sky, spacecraft and buildings.

pub mod camera;
mod cargo_model;
mod finish;
mod kit;
mod lander_model;
mod model_file;
mod outpost;
mod props;
mod reflected_light;
mod rocks;
mod sky;
mod soil_table;
pub mod surface;
pub mod textures;

pub use camera::FlightCamera;
pub use finish::{Finish, Finishes};
pub use kit::Kit;
pub use lander_model::{ENGINE_BELLS, LanderModel, ModelPart, THRUSTERS};

use bevy::prelude::*;

/// Builds and updates the visible world.
pub fn plugin(app: &mut App) {
    app.add_plugins((
        finish::plugin,
        model_file::plugin,
        props::plugin,
        camera::plugin,
        sky::plugin,
        reflected_light::plugin,
        soil_table::plugin,
        surface::plugin,
        rocks::plugin,
        lander_model::plugin,
        cargo_model::plugin,
        outpost::plugin,
    ));
}
