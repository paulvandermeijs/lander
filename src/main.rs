//! Desktop entry point of the game.

use bevy::prelude::*;
use lander::{GameplayPlugin, PresentationPlugin};

fn main() -> AppExit {
    let window = Window {
        title: "Lander".into(),
        resolution: (1440, 810).into(),
        resize_constraints: WindowResizeConstraints {
            min_width: 1100.0,
            min_height: 620.0,
            ..default()
        },
        ..default()
    };
    let window = WindowPlugin {
        primary_window: Some(window),
        ..default()
    };

    App::new()
        .add_plugins((
            DefaultPlugins.set(window),
            GameplayPlugin,
            PresentationPlugin,
        ))
        .run()
}
