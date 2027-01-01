//! # Options
//!
//! The sheet with the settings. Every setting is a row with its choices, of
//! which the current one is filled in, or with a slider.

mod rows;
mod slider;

use bevy::{picking::hover::Hovered, prelude::*};

use super::{Command, key_table, title::paper};
use crate::{
    mission::AppState,
    settings::Settings,
    ui::{INK, LINE, Layout, label, sheet::table, view::MARGIN},
};

const KEYS: [(&str, &str); 3] = [
    ("UP DOWN", "Select"),
    ("LEFT RIGHT / ENTER", "Change"),
    ("ESC", "Back"),
];

/// Ink with a little of the line colour, for the button under the mouse.
const HOVERED: Color = Color::srgb(0.12, 0.15, 0.22);

/// The rows of the sheet, from top to bottom.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Momentum,
    Gravity,
    Reset,
    Back,
}

const ROWS: [Row; 4] = [Row::Momentum, Row::Gravity, Row::Reset, Row::Back];

impl Row {
    /// The row that is `steps` further down, starting again at the top.
    fn next(self, steps: usize) -> Self {
        ROWS[(self as usize + steps) % ROWS.len()]
    }
}

/// The row that the keys work on.
#[derive(Resource)]
struct Selected(Row);

/// What a button on the sheet does.
#[derive(Component, Debug, Clone, Copy)]
#[require(Hovered)]
enum Choice {
    Momentum(bool),
    Reset,
}

impl Choice {
    fn apply(self, settings: &mut Settings) {
        match self {
            Self::Momentum(momentum) => settings.momentum = momentum,
            Self::Reset => *settings = Settings::default(),
        }
    }

    /// Whether the settings are what this choice makes of them.
    fn is_current(self, settings: Settings) -> bool {
        match self {
            Self::Momentum(momentum) => settings.momentum == momentum,
            Self::Reset => false,
        }
    }
}

/// The part of a choice that is filled in, with an edge of paper around it.
#[derive(Component)]
struct Surface;

/// Shows the options sheet.
pub fn plugin(app: &mut App) {
    app.add_plugins(slider::plugin)
        .insert_resource(Selected(Row::Momentum))
        .add_systems(OnEnter(AppState::Options), spawn)
        .add_systems(
            Update,
            (read_keys, show_choices, slider::show, show_selected)
                .chain()
                .run_if(in_state(AppState::Options)),
        )
        .add_observer(read_click);
}

// Helper functions

fn spawn(mut commands: Commands, layout: Res<Layout>, mut selected: ResMut<Selected>) {
    selected.0 = Row::Momentum;
    let (inset, title, left, top) = if layout.compact {
        (12.0, 32.0, 12.0, 8.0)
    } else {
        (MARGIN, 96.0, 42.0, 26.0)
    };
    let sheet = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        overflow: Overflow::clip(),
        ..default()
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Options),
            sheet,
            BackgroundColor(INK),
        ))
        .with_children(|parent| {
            paper(parent, inset);
            let column = Node {
                position_type: PositionType::Absolute,
                left: px(inset + left),
                right: px(inset + left),
                top: px(inset + top),
                flex_direction: FlexDirection::Column,
                row_gap: px(if layout.compact { 8.0 } else { 28.0 }),
                ..default()
            };
            parent.spawn(column).with_children(|column| {
                column.spawn(label("OPTIONS", title, LINE));
                let node = Node {
                    width: percent(100),
                    max_width: px(980),
                    ..default()
                };
                column
                    .spawn(table(FlexDirection::Column, node))
                    .with_children(|rows| rows::spawn(rows, *layout));
            });
            if !layout.touch {
                let corner = Node {
                    position_type: PositionType::Absolute,
                    left: px(inset),
                    bottom: px(inset),
                    width: px(420),
                    ..default()
                };
                parent
                    .spawn(table(FlexDirection::Column, corner))
                    .with_children(|panel| key_table(panel, &KEYS));
            }
        });
}

fn read_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut selected: ResMut<Selected>,
    mut settings: ResMut<Settings>,
    mut commands: MessageWriter<Command>,
) {
    let pressed = |codes: &[KeyCode]| keys.any_just_pressed(codes.iter().copied());
    let enter = pressed(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
    let left = pressed(&[KeyCode::ArrowLeft, KeyCode::KeyA]);
    let right = pressed(&[KeyCode::ArrowRight, KeyCode::KeyD]);

    if pressed(&[KeyCode::Escape]) || enter && selected.0 == Row::Back {
        commands.write(Command::Home);
        return;
    }
    if pressed(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
        selected.0 = selected.0.next(ROWS.len() - 1);
    }
    if pressed(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
        selected.0 = selected.0.next(1);
    }
    match selected.0 {
        Row::Momentum if enter || left || right => settings.momentum = !settings.momentum,
        Row::Gravity if left || right => settings.step_gravity(right),
        Row::Reset if enter => Choice::Reset.apply(&mut settings),
        _ => {}
    }
}

fn read_click(click: On<PointerClick>, buttons: Query<&Choice>, mut settings: ResMut<Settings>) {
    if let Ok(choice) = buttons.get(click.entity) {
        choice.apply(&mut settings);
    }
}

/// Fills in the current choices.
fn show_choices(
    settings: Res<Settings>,
    buttons: Query<(&Hovered, &Choice)>,
    mut surfaces: Query<(&ChildOf, &mut BackgroundColor, &Children), With<Surface>>,
    mut texts: Query<&mut TextColor>,
) {
    for (button, mut background, children) in &mut surfaces {
        let Ok((hovered, choice)) = buttons.get(button.parent()) else {
            continue;
        };
        let (paper, ink) = if choice.is_current(*settings) {
            (LINE, INK)
        } else if hovered.get() {
            (HOVERED, LINE)
        } else {
            (INK, LINE)
        };
        background.set_if_neq(BackgroundColor(paper));
        for child in children {
            if let Ok(mut color) = texts.get_mut(*child) {
                color.set_if_neq(TextColor(ink));
            }
        }
    }
}

/// Marks the selected row, which only matters to someone with a keyboard.
fn show_selected(
    selected: Res<Selected>,
    layout: Res<Layout>,
    mut markers: Query<(&Row, &mut Visibility)>,
) {
    for (row, mut visibility) in &mut markers {
        let wanted = if *row == selected.0 && !layout.touch {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_brings_back_every_default() {
        let mut settings = Settings {
            momentum: true,
            gravity_percent: 50,
        };

        Choice::Reset.apply(&mut settings);

        assert_eq!(settings, Settings::default());
    }
}
