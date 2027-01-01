//! # Commands
//!
//! The moves between the menus. Keys, the mouse and a touch screen all ask for
//! the same commands.

use bevy::prelude::*;

use super::{PauseScreen, spawn_pause_screen};
use crate::{mission::AppState, ui::Layout};

/// Something a menu can do. On a node it makes that node a button for it.
#[derive(Component, Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Starts a new game.
    Start,
    Pause,
    Continue,
    Options,
    /// Goes to the title screen, which ends the game.
    Home,
}

/// Carries out the commands of the menus.
pub fn plugin(app: &mut App) {
    app.add_message::<Command>()
        .add_systems(Update, (read_keys, obey).chain())
        .add_observer(read_click)
        .add_systems(OnExit(AppState::Playing), resume);
}

// Helper functions

fn read_keys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    time: Res<Time<Virtual>>,
    mut commands: MessageWriter<Command>,
) {
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    let pause = keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]);
    let quit = keys.just_pressed(KeyCode::KeyQ);
    let paused = time.is_paused();

    let command = match state.get() {
        AppState::Title | AppState::GameOver if enter => Command::Start,
        AppState::Title if keys.just_pressed(KeyCode::KeyO) => Command::Options,
        AppState::GameOver if quit => Command::Home,
        AppState::Playing if paused && quit => Command::Home,
        AppState::Playing if paused && pause => Command::Continue,
        AppState::Playing if pause => Command::Pause,
        _ => return,
    };
    commands.write(command);
}

/// Takes a click, or a tap on a touch screen, on a button or the text in it.
fn read_click(
    click: On<PointerClick>,
    buttons: Query<&Command>,
    mut commands: MessageWriter<Command>,
) {
    if let Ok(command) = buttons.get(click.entity) {
        commands.write(*command);
    }
}

fn obey(
    mut commands: Commands,
    mut requests: MessageReader<Command>,
    mut next_state: ResMut<NextState<AppState>>,
    mut time: ResMut<Time<Virtual>>,
    screens: Query<Entity, With<PauseScreen>>,
    layout: Res<Layout>,
) {
    for request in requests.read() {
        match request {
            Command::Start => next_state.set(AppState::Playing),
            Command::Options => next_state.set(AppState::Options),
            Command::Home => next_state.set(AppState::Title),
            Command::Pause => {
                time.pause();
                spawn_pause_screen(&mut commands, *layout);
            }
            Command::Continue => {
                time.unpause();
                for screen in &screens {
                    commands.entity(screen).despawn();
                }
            }
        }
    }
}

fn resume(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}
