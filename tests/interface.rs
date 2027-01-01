//! Plays the game with its interface, without a graphics card or a window.

use std::time::Duration;

use bevy::{
    input::{ButtonState, mouse::MouseButtonInput},
    prelude::*,
    render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuSettings},
    },
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowEvent},
    winit::WinitPlugin,
};
use lander::{
    GameplayPlugin,
    controls::Controls,
    mission::{AppState, MissionEvent},
    scene::camera,
    settings::Settings,
    ui::{self, Layout},
};

const FRAME: Duration = Duration::from_millis(50);

/// The game at the title screen, in a window of this size.
fn start(width: u32, height: u32, compact: bool) -> App {
    let window = WindowPlugin {
        primary_window: Some(Window {
            resolution: (width, height).into(),
            ..default()
        }),
        ..default()
    };
    let no_graphics_card = RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
            backends: None,
            ..default()
        })),
        ..default()
    };
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(window)
            .set(no_graphics_card)
            .disable::<WinitPlugin>(),
        GameplayPlugin,
        camera::plugin,
        ui::plugin,
    ))
    .insert_resource(Layout {
        compact,
        touch: compact,
    })
    .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.finish();
    app.cleanup();
    step(&mut app, 3);
    app
}

fn step(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.update();
    }
}

fn press(app: &mut App, key: KeyCode) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release_all();
    // The start of a frame forgets which keys are new, so skip past it.
    app.world_mut().commands().queue(move |world: &mut World| {
        world.resource_mut::<ButtonInput<KeyCode>>().press(key);
    });
    app.world_mut().flush();
    app.world_mut().run_schedule(Update);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    step(app, 3);
}

/// All text the player can read, from top to bottom of the hierarchy.
fn visible_text(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<(&Text, &InheritedVisibility)>();
    query
        .iter(app.world())
        .filter(|(text, visibility)| visibility.get() && !text.is_empty())
        .map(|(text, _)| text.0.clone())
        .collect()
}

fn shows(app: &mut App, wanted: &str) -> bool {
    visible_text(app).iter().any(|text| text == wanted)
}

#[test]
fn message_disappears_completely() {
    let mut app = start(1440, 810, false);
    press(&mut app, KeyCode::Enter);
    step(&mut app, 80);

    app.world_mut().write_message(MissionEvent::CargoLoaded);
    step(&mut app, 2);
    let during = shows(&mut app, "CARGO ON BOARD");
    step(&mut app, 80);
    let after = shows(&mut app, "CARGO ON BOARD");

    assert!(during);
    assert!(!after);
}

#[test]
fn h_key_leaves_only_the_values_for_landing() {
    let mut app = start(1440, 810, false);
    press(&mut app, KeyCode::Enter);
    let before = shows(&mut app, "SCORE") && shows(&mut app, "ALTITUDE");

    press(&mut app, KeyCode::KeyH);
    let has_score = shows(&mut app, "SCORE");
    let has_altitude = shows(&mut app, "ALTITUDE");
    press(&mut app, KeyCode::KeyH);

    assert!(before);
    assert!(!has_score);
    assert!(has_altitude);
    assert!(shows(&mut app, "SCORE"));
}

/// Where the middle of a text is on the screen.
fn place(app: &mut App, wanted: &str) -> Vec2 {
    let mut query = app.world_mut().query::<(&Text, &UiGlobalTransform)>();
    query
        .iter(app.world())
        .find(|(text, _)| text.0 == wanted)
        .map(|(_, transform)| transform.translation)
        .expect("text is on the screen")
}

#[test]
fn minimized_flight_data_is_a_square_next_to_the_fuel() {
    for (width, height, compact) in [(1440, 810, false), (390, 844, true), (844, 390, true)] {
        let mut app = start(width, height, compact);
        press(&mut app, KeyCode::Enter);
        assert!(shows(&mut app, "100%"));
        press(&mut app, KeyCode::KeyH);

        let top_left = place(&mut app, "ALTITUDE");
        let top_right = place(&mut app, "VERTICAL");
        let bottom_left = place(&mut app, "ATTITUDE");
        let bottom_right = place(&mut app, "LATERAL");
        let fuel = place(&mut app, "FUEL");

        assert!((top_left.y - top_right.y).abs() < 1.0);
        assert!((bottom_left.y - bottom_right.y).abs() < 1.0);
        assert!(bottom_left.y > top_left.y + 30.0);
        assert!(top_right.x > top_left.x + 60.0);
        assert!(fuel.x > top_right.x + 60.0);
        assert!(shows(&mut app, "100%"));
        assert!(!shows(&mut app, "HOLD"));
    }
}

#[test]
fn every_screen_works_in_every_shape() {
    for (width, height, compact) in [(1440, 810, false), (390, 844, true), (844, 390, true)] {
        let mut app = start(width, height, compact);
        assert!(shows(&mut app, "LANDER"));

        press(&mut app, KeyCode::Enter);
        app.world_mut().resource_mut::<Controls>().thrust = 1.0;
        step(&mut app, 60);
        assert!(shows(&mut app, "LANDERS"));
        assert!(
            visible_text(&mut app)
                .iter()
                .any(|text| text.starts_with("CARGO "))
        );

        press(&mut app, KeyCode::KeyP);
        assert!(shows(&mut app, "PAUSED"));
        press(&mut app, KeyCode::KeyP);
        assert!(!shows(&mut app, "PAUSED"));

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::GameOver);
        step(&mut app, 3);
        assert!(shows(&mut app, "MISSION OVER"));
        assert!(!shows(&mut app, "LANDERS"));
    }
}

/// Presses the mouse at the first place and releases it at the second.
fn drag(app: &mut App, from: Vec2, to: Vec2) {
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(app.world())
        .expect("a window");
    for (position, state) in [(from, ButtonState::Pressed), (to, ButtonState::Released)] {
        let moved = CursorMoved {
            window,
            position,
            delta: None,
        };
        app.world_mut()
            .write_message(WindowEvent::CursorMoved(moved));
        step(app, 1);
        let input = MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        };
        app.world_mut()
            .write_message(WindowEvent::MouseButtonInput(input));
        step(app, 1);
    }
    step(app, 3);
}

/// Clicks in the middle of the button with this text.
fn click(app: &mut App, wanted: &str) {
    let spot = place(app, wanted);
    drag(app, spot, spot);
}

fn settings(app: &App) -> Settings {
    *app.world().resource::<Settings>()
}

#[test]
fn options_are_changed_and_reset_with_the_keyboard() {
    let mut app = start(1440, 810, false);

    press(&mut app, KeyCode::KeyO);
    assert!(shows(&mut app, "ROTATION MOMENTUM"));
    press(&mut app, KeyCode::ArrowRight);
    press(&mut app, KeyCode::ArrowDown);
    press(&mut app, KeyCode::ArrowLeft);
    let changed = settings(&app);
    press(&mut app, KeyCode::ArrowDown);
    press(&mut app, KeyCode::Enter);
    let reset = settings(&app);
    press(&mut app, KeyCode::Escape);

    assert!(changed.momentum);
    assert_eq!(changed.gravity_percent, 90);
    assert_eq!(reset, Settings::default());
    assert!(shows(&mut app, "LANDER"));
}

#[test]
fn options_are_changed_and_reset_by_clicking() {
    for (width, height, compact) in [(1440, 810, false), (390, 844, true), (844, 390, true)] {
        let mut app = start(width, height, compact);
        let options = if compact {
            "OPTIONS"
        } else {
            "PRESS O FOR OPTIONS"
        };

        click(&mut app, options);
        click(&mut app, "ON");
        // The numbers of the scale are just below the places they name.
        let [lowest, highest] =
            ["50", "150"].map(|number| place(&mut app, number) - Vec2::Y * 16.0);
        drag(&mut app, highest, highest);
        let changed = settings(&app);
        drag(&mut app, highest, lowest.lerp(highest, 0.2));
        let dragged = settings(&app);
        click(&mut app, "RESET TO DEFAULTS");
        let reset = settings(&app);
        click(&mut app, "BACK");

        assert!(changed.momentum);
        assert_eq!(changed.gravity_percent, 150);
        assert_eq!(dragged.gravity_percent, 70);
        assert_eq!(reset, Settings::default());
        assert!(shows(&mut app, "LANDER"));
    }
}

#[test]
fn a_paused_game_can_be_ended_to_change_the_options() {
    let mut app = start(1440, 810, false);
    press(&mut app, KeyCode::Enter);

    press(&mut app, KeyCode::KeyQ);
    let ignored = shows(&mut app, "SCORE");
    press(&mut app, KeyCode::KeyP);
    press(&mut app, KeyCode::KeyQ);

    assert!(ignored);
    assert!(shows(&mut app, "PRESS O FOR OPTIONS"));
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
}
