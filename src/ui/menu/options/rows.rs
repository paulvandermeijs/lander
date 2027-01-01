//! # Rows
//!
//! The table on the options sheet.

use bevy::prelude::*;

use super::{Choice, Row, Surface, slider};
use crate::ui::{
    FAINT, INK, LINE, Layout, label,
    menu::{cell, command::Command},
    sheet::cells,
};

/// Width of the cells with the input of a setting.
const INPUT_WIDTH: f32 = 400.0;

/// Fills the table with the settings and the buttons below them.
pub(super) fn spawn(rows: &mut ChildSpawnerCommands, layout: Layout) {
    setting(
        rows,
        layout,
        Row::Momentum,
        ["ROTATION MOMENTUM", "Keep turning until you push back."],
        |line| {
            choice(line, "OFF", Choice::Momentum(false));
            choice(line, "ON", Choice::Momentum(true));
        },
    );
    setting(
        rows,
        layout,
        Row::Gravity,
        ["GRAVITY", "100% is the gravity of the real Moon."],
        slider::spawn,
    );
    action(rows, Row::Reset, "RESET TO DEFAULTS", Choice::Reset);
    action(rows, Row::Back, "BACK", Command::Home);
}

// Helper functions

/// A row with the name of a setting and its input, or two rows on a phone.
fn setting(
    rows: &mut ChildSpawnerCommands,
    layout: Layout,
    row: Row,
    [name, hint]: [&str; 2],
    input: impl FnOnce(&mut ChildSpawnerCommands),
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
                    px(INPUT_WIDTH)
                },
                flex_shrink: 0.0,
                ..default()
            };
            line.spawn(cells(FlexDirection::Row, node))
                .with_children(input);
        });
}

/// A choice, with room between its surface and the lines of the table.
fn choice(line: &mut ChildSpawnerCommands, text: &str, choice: Choice) {
    let node = Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(44),
        padding: UiRect::all(px(5)),
        ..default()
    };
    let surface = Node {
        flex_grow: 1.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    line.spawn((choice, node, BackgroundColor(INK)))
        .with_children(|cell| {
            cell.spawn((Surface, surface, BackgroundColor(INK)))
                .with_child(label(text, 20.0, LINE));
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
