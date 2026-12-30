//! # Menus
//!
//! Title, pause and end of the game. The title and the end carry the crosses
//! of the camera plate that mark every Apollo photograph.

use bevy::prelude::*;

use super::{DIM, Layout, TEXT, label};
use crate::mission::{AppState, Mission};

const CONTROLS: [(&str, &str); 4] = [
    ("UP / W / SPACE", "Main engine"),
    ("LEFT RIGHT / A D", "Turn"),
    ("DOWN / S", "Level out"),
    ("ESC / P", "Pause"),
];

#[derive(Component)]
struct PauseScreen;

/// Shows the menus and handles the keys that move between them.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Title), spawn_title)
        .add_systems(OnEnter(AppState::GameOver), spawn_game_over)
        .add_systems(
            Update,
            (
                start.run_if(not(in_state(AppState::Playing))),
                toggle_pause.run_if(in_state(AppState::Playing)),
            ),
        );
}

// Helper functions

fn start(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<AppState>>) {
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        next_state.set(AppState::Playing);
    }
}

fn toggle_pause(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut time: ResMut<Time<Virtual>>,
    screens: Query<Entity, With<PauseScreen>>,
    layout: Res<Layout>,
) {
    if !keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]) {
        return;
    }
    if time.is_paused() {
        time.unpause();
        for screen in &screens {
            commands.entity(screen).despawn();
        }
        return;
    }

    time.pause();
    commands
        .spawn((
            PauseScreen,
            DespawnOnExit(AppState::Playing),
            full_screen(JustifyContent::Center),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ))
        .with_children(|parent| {
            parent.spawn(label("PAUSED", 44.0, TEXT));
            if layout.touch {
                parent.spawn(label("TAP TO CONTINUE", 18.0, TEXT));
            } else {
                controls(parent);
            }
        });
}

fn spawn_title(mut commands: Commands, layout: Res<Layout>) {
    let (padding, title) = if layout.compact {
        (24, 64.0)
    } else {
        (56, 84.0)
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Title),
            Node {
                padding: UiRect::all(px(padding)),
                align_items: AlignItems::Start,
                ..full_screen(JustifyContent::SpaceBetween)
            },
        ))
        .with_children(|parent| {
            fiducials(parent);
            parent.spawn(column()).with_children(|heading| {
                heading.spawn(label("LANDER", title, TEXT));
                heading.spawn(label(
                    "Land next to the cargo. Bring it back to base.",
                    18.0,
                    TEXT,
                ));
            });
            parent.spawn(column()).with_children(|footer| {
                if layout.touch {
                    footer.spawn(label("TAP TO START", 20.0, TEXT));
                } else {
                    footer.spawn(label("PRESS ENTER TO START", 20.0, TEXT));
                    controls(footer);
                }
            });
        });
}

fn spawn_game_over(mut commands: Commands, mission: Res<Mission>, layout: Res<Layout>) {
    let title = if layout.compact { 40.0 } else { 56.0 };
    let hint = if layout.touch {
        "TAP TO FLY AGAIN"
    } else {
        "PRESS ENTER TO FLY AGAIN"
    };
    let score = mission.score;
    let best = mission.best;
    commands
        .spawn((
            DespawnOnExit(AppState::GameOver),
            full_screen(JustifyContent::Center),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)),
        ))
        .with_children(|parent| {
            fiducials(parent);
            parent.spawn(label("MISSION OVER", title, TEXT));
            parent.spawn(label(format!("SCORE {score:05}"), 30.0, TEXT));
            parent.spawn(label(format!("BEST {best:05}"), 18.0, DIM));
            parent.spawn(label(hint, 20.0, TEXT));
        });
}

fn full_screen(justify_content: JustifyContent) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content,
        row_gap: px(12),
        ..default()
    }
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(10),
        ..default()
    }
}

fn controls(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            margin: UiRect::top(px(16)),
            ..default()
        })
        .with_children(|table| {
            for (keys, action) in CONTROLS {
                table
                    .spawn(Node {
                        column_gap: px(18),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            label(keys, 14.0, DIM),
                            Node {
                                width: px(170),
                                ..default()
                            },
                        ));
                        row.spawn(label(action, 14.0, TEXT));
                    });
            }
        });
}

/// The grid of small crosses from the glass plate in the lunar cameras.
fn fiducials(parent: &mut ChildSpawnerCommands) {
    const ARM: f32 = 11.0;
    let ink = BackgroundColor(Color::srgba(0.75, 0.74, 0.7, 0.4));
    for column in 1..=5_u8 {
        for row in 1..=3_u8 {
            let left = percent(f32::from(column) * 100.0 / 6.0);
            let top = percent(f32::from(row) * 25.0);
            for (width, height) in [(ARM * 2.0, 1.0), (1.0, ARM * 2.0)] {
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left,
                        top,
                        width: px(width),
                        height: px(height),
                        margin: UiRect {
                            left: px(-width / 2.0),
                            top: px(-height / 2.0),
                            ..default()
                        },
                        ..default()
                    },
                    ink,
                ));
            }
        }
    }
}
