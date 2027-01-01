//! # Rows
//!
//! The table on the options sheet.

use bevy::prelude::*;

use super::{Choice, Row};
use crate::{
    settings::GRAVITY_LEVELS,
    ui::{
        FAINT, INK, LINE, Layout, label,
        menu::{cell, command::Command},
        sheet::cells,
    },
};

/// Width of the cells with the choices of a setting.
const CHOICES_WIDTH: f32 = 400.0;

/// Fills the table with the settings and the buttons below them.
pub(super) fn spawn(rows: &mut ChildSpawnerCommands, layout: Layout) {
    let momentum = [("OFF", false), ("ON", true)]
        .map(|(name, momentum)| (name.to_string(), Choice::Momentum(momentum)));
    setting(
        rows,
        layout,
        Row::Momentum,
        ["ROTATION MOMENTUM", "Keep turning until you push back."],
        &momentum,
    );
    let gravity = GRAVITY_LEVELS.map(|percent| (format!("{percent}%"), Choice::Gravity(percent)));
    setting(
        rows,
        layout,
        Row::Gravity,
        ["GRAVITY", "100% is the gravity of the real Moon."],
        &gravity,
    );
    action(rows, Row::Reset, "RESET TO DEFAULTS", Choice::Reset);
    action(rows, Row::Back, "BACK", Command::Home);
}

// Helper functions

/// A row with the name of a setting and its choices, or two rows on a phone.
fn setting(
    rows: &mut ChildSpawnerCommands,
    layout: Layout,
    row: Row,
    [name, hint]: [&str; 2],
    choices: &[(String, Choice)],
) {
    let direction = if layout.compact {
        FlexDirection::Column
    } else {
        FlexDirection::Row
    };
    rows.spawn(cells(direction, Node::default()))
        .with_children(|line| {
            let node = Node {
                flex_grow: 1.0,
                column_gap: px(14),
                padding: UiRect::axes(px(18), px(if layout.compact { 5.0 } else { 12.0 })),
                ..cell()
            };
            line.spawn((node, BackgroundColor(INK)))
                .with_children(|cell| {
                    marker(cell, row);
                    let texts = Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2),
                        ..default()
                    };
                    cell.spawn(texts).with_children(|texts| {
                        texts.spawn(label(name, 20.0, LINE));
                        texts.spawn(label(hint, 15.0, FAINT));
                    });
                });
            let node = Node {
                width: if layout.compact {
                    percent(100)
                } else {
                    px(CHOICES_WIDTH)
                },
                flex_shrink: 0.0,
                ..default()
            };
            line.spawn(cells(FlexDirection::Row, node))
                .with_children(|line| {
                    for (text, choice) in choices {
                        let node = Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            min_height: px(40),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        };
                        line.spawn((*choice, node, BackgroundColor(INK)))
                            .with_child(label(text.as_str(), 20.0, LINE));
                    }
                });
        });
}

/// A row that is a single button.
fn action(rows: &mut ChildSpawnerCommands, row: Row, text: &str, button: impl Bundle) {
    let node = Node {
        column_gap: px(14),
        min_height: px(42),
        ..cell()
    };
    rows.spawn((button, node, BackgroundColor(INK)))
        .with_children(|cell| {
            marker(cell, row);
            cell.spawn(label(text, 20.0, LINE));
        });
}

/// A square in front of the selected row.
fn marker(parent: &mut ChildSpawnerCommands, row: Row) {
    let node = Node {
        width: px(10),
        height: px(10),
        flex_shrink: 0.0,
        ..default()
    };
    parent.spawn((row, node, BackgroundColor(LINE)));
}
