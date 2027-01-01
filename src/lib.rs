//! # Lander
//!
//! A lunar cargo game in the spirit of Gravitar: fly a lander over rugged
//! terrain, set it down next to cargo and haul that cargo back to base.
//!
//! [`GameplayPlugin`] holds the rules and the physics and runs without a
//! window. [`PresentationPlugin`] adds rendering, sound, input and interface.

pub mod autopilot;
pub mod cargo;
pub mod controls;
pub mod effects;
pub mod lander;
pub mod mission;
pub mod scene;
pub mod settings;
pub mod sites;
pub mod terrain;
pub mod ui;
pub mod web;

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

/// Lunar surface gravity in m/s². The player can choose another, see
/// [`settings::Settings`].
pub const GRAVITY: f32 = 1.62;

/// Physics steps per second.
pub const PHYSICS_HZ: f32 = 120.0;

/// Rules and physics of the game, without anything visible or audible.
pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        let mut rapier_configuration = RapierConfiguration::new(1.0);
        rapier_configuration.gravity = Vec3::NEG_Y * GRAVITY;
        let initialization = RapierContextInitialization::InitializeDefaultRapierContext {
            integration_parameters: IntegrationParameters::default(),
            rapier_configuration,
            broad_phase_optimization_strategy: BroadPhaseOptimizationStrategy::default(),
        };
        let physics = RapierPhysicsPlugin::<NoUserData>::default()
            .with_custom_initialization(initialization)
            .in_fixed_schedule();

        app.insert_resource(Time::<Fixed>::from_hz(f64::from(PHYSICS_HZ)))
            .insert_resource(TimestepMode::Fixed {
                dt: 1.0 / PHYSICS_HZ,
                substeps: 1,
            })
            .add_plugins((
                physics,
                settings::plugin,
                mission::plugin,
                terrain::plugin,
                lander::plugin,
                cargo::plugin,
            ))
            .init_resource::<controls::Controls>();
    }
}

/// Everything the player sees, hears and touches.
pub struct PresentationPlugin;

impl Plugin for PresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((controls::plugin, scene::plugin, effects::plugin, ui::plugin));
    }
}
