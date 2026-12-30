//! # Menus
//!
//! Title, pause and end of the game. The title is a sheet with the drawing of
//! the lander; the others are tables on top of the view.

mod title;

use bevy::prelude::*;

use super::{
    FAINT, INK, LINE, Layout, label,
    sheet::{cells, cross, table},
};
use crate::mission::{AppState, Mission};

const CONTROLS: [(&str, &str); 5] = [
    ("UP / W / SPACE", "Main engine"),
    ("LEFT RIGHT / A D", "Turn"),
    ("DOWN / S", "Level out"),
    ("H", "Minimize instruments"),
    ("ESC / P", "Pause"),
];

#[derive(Component)]
struct PauseScreen;

/// Shows the menus and handles the keys that move between them.
pub fn plugin(app: &mut App) {
    app.add_plugins(title::plugin)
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
            GlobalZIndex(2),
            centered(),
            BackgroundColor(INK.with_alpha(0.6)),
        ))
        .with_children(|parent| {
            panel(parent, 420.0).with_children(|panel| {
                heading(panel, "PAUSED", 34.0);
                if layout.touch {
                    line(panel, "TAP TO CONTINUE", 18.0, LINE);
                } else {
                    controls(panel);
                }
            });
        });
}

fn spawn_game_over(mut commands: Commands, mission: Res<Mission>, layout: Res<Layout>) {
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
            centered(),
            BackgroundColor(INK.with_alpha(0.35)),
        ))
        .with_children(|parent| {
            for (x, y) in [(20, 25), (80, 25), (20, 75), (80, 75)] {
                cross(parent, percent(x), percent(y), 14.0);
            }
            panel(parent, 360.0).with_children(|panel| {
                heading(panel, "MISSION OVER", 34.0);
                pair(panel, "SCORE", &format!("{score:05}"), 26.0);
                pair(panel, "BEST", &format!("{best:05}"), 26.0);
                line(panel, hint, 18.0, LINE);
            });
        });
}

fn centered() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// A table in the middle of the screen.
fn panel<'a>(parent: &'a mut ChildSpawnerCommands, width: f32) -> EntityCommands<'a> {
    let node = Node {
        width: px(width),
        max_width: percent(92),

        ..default()
    };
    parent.spawn(table(FlexDirection::Column, node))
}

fn cell() -> Node {
    Node {
        padding: UiRect::axes(px(18), px(8)),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn heading(panel: &mut ChildSpawnerCommands, text: &str, size: f32) {
    let node = Node {
        justify_content: JustifyContent::Center,
        ..cell()
    };
    panel
        .spawn((node, BackgroundColor(INK)))
        .with_child(label(text, size, LINE));
}

fn line(panel: &mut ChildSpawnerCommands, text: &str, size: f32, color: Color) {
    panel
        .spawn((cell(), BackgroundColor(INK)))
        .with_child(label(text, size, color));
}

/// A row with a name and its value.
fn pair(panel: &mut ChildSpawnerCommands, name: &str, value: &str, size: f32) {
    let node = Node {
        justify_content: JustifyContent::SpaceBetween,
        ..cell()
    };
    panel
        .spawn((node, BackgroundColor(INK)))
        .with_children(|row| {
            row.spawn(label(name, 15.0, FAINT));
            row.spawn(label(value, size, LINE));
        });
}

fn controls(panel: &mut ChildSpawnerCommands) {
    for (keys, action) in CONTROLS {
        panel
            .spawn(cells(FlexDirection::Row, Node::default()))
            .with_children(|row| {
                let texts = [(keys, px(190), 0.0), (action, px(0), 1.0)];
                for (text, width, grow) in texts {
                    let node = Node {
                        width,
                        flex_grow: grow,
                        padding: UiRect::axes(px(18), px(6)),
                        ..cell()
                    };
                    row.spawn((node, BackgroundColor(INK)))
                        .with_child(label(text, 15.0, LINE));
                }
            });
    }
}
