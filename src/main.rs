//! Entry point of the game, on the desktop and in the browser.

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
    #[cfg(target_arch = "wasm32")]
    let window = lander::web::window(window);
    let window = WindowPlugin {
        primary_window: Some(window),
        ..default()
    };

    App::new()
        .add_plugins((
            DefaultPlugins.set(window),
            GameplayPlugin,
            PresentationPlugin,
            #[cfg(target_arch = "wasm32")]
            lander::web::WebPlugin,
        ))
        .run()
}
