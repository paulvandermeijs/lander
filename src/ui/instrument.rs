//! # Instrument
//!
//! Cells of a table that show a value, as text, as a scale or as boxes.

pub mod fuel;

use bevy::prelude::*;

use super::{
    ALARM, FAINT, INK, LINE,
    gauges::{Gauges, Readout},
    label,
    sheet::border,
};
use crate::cargo::CAPACITY;

/// Boxes to show for a full set of landers, before any is won.
const LANDER_BOXES: usize = 3;

/// Most landers a player can have.
const MOST_LANDERS: usize = 5;

/// Text that shows a value.
#[derive(Component)]
pub struct Value(Readout);

/// Text that names a value, or says something about it.
#[derive(Component)]
pub struct Caption(Readout);

/// Background of a value.
#[derive(Component)]
pub struct Plate(Readout);

/// One of the boxes of a value that is counted.
#[derive(Component)]
pub struct CountBox {
    readout: Readout,
    index: usize,
}

/// Measures of a cell in a table.
#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub width: Val,
    /// Share of the room that is left over in the row.
    pub grow: f32,
    /// Size of the value.
    pub size: f32,
    /// Spans more than one row, which leaves room for an upright scale.
    pub is_tall: bool,
}

impl Cell {
    pub fn fixed(width: f32, size: f32) -> Self {
        Self {
            width: px(width),
            grow: 0.0,
            size,
            is_tall: false,
        }
    }

    pub fn flexible(grow: f32, size: f32) -> Self {
        Self {
            width: px(0),
            grow,
            size,
            is_tall: false,
        }
    }

    pub fn tall(self) -> Self {
        Self {
            is_tall: true,
            ..self
        }
    }
}

/// A cell of a table with an instrument in it.
pub fn spawn(parent: &mut ChildSpawnerCommands, readout: Readout, cell: Cell) {
    let caption = if cell.size > 22.0 { 12.5 } else { 11.5 };
    parent
        .spawn((
            Plate(readout),
            Node {
                width: cell.width,
                flex_grow: cell.grow,
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(if cell.size < 17.0 { 7.0 } else { 9.0 }), px(4)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|plate| {
            plate
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|line| {
                    line.spawn((label(readout.caption(), caption, FAINT), Caption(readout)));
                    if let Some(limit) = readout.limit().filter(|_| cell.size > 22.0) {
                        line.spawn((label(limit, caption, FAINT), Caption(readout)));
                    }
                });
            match readout {
                Readout::Fuel => {
                    plate.spawn((label("", cell.size, LINE), Value(readout)));
                    if cell.is_tall {
                        fuel::spawn_upright(plate);
                    } else {
                        fuel::spawn_lying(plate, if cell.size > 22.0 { 80.0 } else { 68.0 });
                    }
                }
                Readout::Landers => count_boxes(plate, readout, MOST_LANDERS),
                Readout::Hold => count_boxes(plate, readout, CAPACITY),
                _ => {
                    plate.spawn((label("", cell.size, LINE), Value(readout)));
                }
            }
        });
}

/// Brings all instruments up to date.
pub fn show(
    gauges: Res<Gauges>,
    mut values: Query<(&Value, &mut Text, &mut TextColor), Without<Caption>>,
    mut captions: Query<(&Caption, &mut TextColor), Without<Value>>,
    mut plates: Query<(&Plate, &mut BackgroundColor), Without<CountBox>>,
    mut boxes: Query<(&CountBox, &mut Node, &mut BackgroundColor)>,
) {
    for (Value(readout), mut text, mut color) in &mut values {
        text.set_if_neq(Text::new(gauges.text(*readout)));
        let shade = if gauges.is_alarming(*readout) {
            INK
        } else {
            LINE
        };
        color.set_if_neq(TextColor(shade));
    }
    for (Caption(readout), mut color) in &mut captions {
        let shade = if gauges.is_alarming(*readout) {
            INK
        } else {
            FAINT
        };
        color.set_if_neq(TextColor(shade));
    }
    for (Plate(readout), mut color) in &mut plates {
        let shade = if gauges.is_alarming(*readout) {
            ALARM
        } else {
            INK
        };
        color.set_if_neq(BackgroundColor(shade));
    }
    for (place, mut node, mut color) in &mut boxes {
        let count = gauges.count(place.readout);
        let shade = if place.index < count {
            LINE
        } else {
            Color::NONE
        };
        color.set_if_neq(BackgroundColor(shade));
        let spare = place.readout == Readout::Landers && place.index >= LANDER_BOXES.max(count);
        let display = if spare { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
    }
}

// Helper functions

fn count_boxes(parent: &mut ChildSpawnerCommands, readout: Readout, most: usize) {
    parent
        .spawn(Node {
            column_gap: px(6),
            margin: UiRect::top(px(4)),
            ..default()
        })
        .with_children(|row| {
            for index in 0..most {
                row.spawn((
                    CountBox { readout, index },
                    Node {
                        width: px(15),
                        height: px(15),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    border(),
                    BackgroundColor(Color::NONE),
                ));
            }
        });
}
