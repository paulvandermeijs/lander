//! # Settings
//!
//! What the player can change about the flight. The defaults are the game as
//! it is meant to be played, and the settings last until the game closes.

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::GRAVITY;

/// Gravity the player can choose from, in percent of that on the Moon. A full
/// lander with two heavy crates can still climb at the strongest.
pub const GRAVITY_LEVELS: [u16; 5] = [50, 75, 100, 125, 150];

/// Choices of the player, which hold for the next flight.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The lander keeps turning until the pilot turns it the other way.
    pub momentum: bool,
    /// One of `GRAVITY_LEVELS`.
    pub gravity_percent: u16,
}

impl Settings {
    /// Gravity in m/s².
    pub fn gravity(&self) -> f32 {
        GRAVITY * self.gravity_share()
    }

    /// Gravity relative to that on the Moon.
    pub fn gravity_share(&self) -> f32 {
        f32::from(self.gravity_percent) / 100.0
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            momentum: false,
            gravity_percent: 100,
        }
    }
}

/// Applies the settings to the physics.
pub fn plugin(app: &mut App) {
    app.init_resource::<Settings>()
        .add_systems(Update, apply_gravity.run_if(resource_changed::<Settings>));
}

// Helper functions

fn apply_gravity(settings: Res<Settings>, mut worlds: Query<&mut RapierConfiguration>) {
    for mut world in &mut worlds {
        world.gravity = Vec3::NEG_Y * settings.gravity();
    }
}
