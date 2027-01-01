//! # Fuel scale
//!
//! Shows how full the tank is, as a bar along a ruler. It lies down in a low
//! cell and stands up in a tall one.

use bevy::prelude::*;

use crate::ui::{
    INK, LINE,
    gauges::{Gauges, Readout},
    sheet::{Ruled, border},
};

/// Parts of the ruler.
const PARTS: u8 = 10;

/// Thickness of the bar.
const BAR: f32 = 16.0;

/// Distance from the far side of the bar to the ruler.
const RULER: f32 = 20.0;

/// Thickness of the whole scale, with the longest marks.
const SCALE: f32 = 32.0;

/// Space between the scale and the edge of its cell.
const SPACE: f32 = 10.0;

/// The part of the scale that is filled.
#[derive(Component)]
pub enum Bar {
    /// Gets shorter from the right.
    Lying,
    /// Empties from the top.
    Upright,
}

/// The outline of the scale.
#[derive(Component)]
pub struct Outline;

/// A line of the ruler.
#[derive(Component)]
pub struct Mark;

/// A scale on the right of a tall cell, with the ruler next to it.
pub fn spawn_upright(parent: &mut ChildSpawnerCommands) {
    let scale = Node {
        top: px(SPACE),
        bottom: px(SPACE),
        right: px(SPACE),
        width: px(SCALE),
        ..absolute()
    };
    let outline = Node {
        width: px(BAR),
        height: percent(100),
        ..default()
    };
    let filling = Node {
        bottom: px(0),
        width: percent(100),
        ..absolute()
    };
    parent.spawn(scale).with_children(|scale| {
        scale.spawn((Outline, outline, border())).with_child((
            Bar::Upright,
            filling,
            BackgroundColor(LINE),
        ));
        for part in 0..=PARTS {
            let (top, bottom) = place(PARTS - part);
            let mark = Node {
                left: px(RULER),
                top,
                bottom,
                width: px(length(part)),
                ..absolute()
            };
            scale.spawn((Mark, Ruled::Across, mark, BackgroundColor(LINE)));
        }
    });
}

/// The same scale on its side, with the ruler below it. It leaves `left` units
/// free for the value.
pub fn spawn_lying(parent: &mut ChildSpawnerCommands, left: f32) {
    let scale = Node {
        top: percent(50),
        left: px(left),
        right: px(SPACE),
        height: px(SCALE),
        margin: UiRect::top(px(-SCALE / 2.0)),
        ..absolute()
    };
    let outline = Node {
        width: percent(100),
        height: px(BAR),
        ..default()
    };
    let filling = Node {
        left: px(0),
        height: percent(100),
        ..absolute()
    };
    parent.spawn(scale).with_children(|scale| {
        scale.spawn((Outline, outline, border())).with_child((
            Bar::Lying,
            filling,
            BackgroundColor(LINE),
        ));
        for part in 0..=PARTS {
            let (left, right) = place(part);
            let mark = Node {
                left,
                right,
                top: px(RULER),
                height: px(length(part)),
                ..absolute()
            };
            scale.spawn((Mark, Ruled::Down, mark, BackgroundColor(LINE)));
        }
    });
}

/// Brings the scales up to date, in a colour that stays readable on the alarm.
pub fn show(
    gauges: Res<Gauges>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor)>,
    mut outlines: Query<&mut BorderColor, With<Outline>>,
    mut marks: Query<&mut BackgroundColor, (With<Mark>, Without<Bar>)>,
) {
    let shade = if gauges.is_alarming(Readout::Fuel) {
        INK
    } else {
        LINE
    };
    for (bar, mut node, mut color) in &mut bars {
        let level = percent(gauges.fuel * 100.0);
        match bar {
            Bar::Lying => node.width = level,
            Bar::Upright => node.height = level,
        }
        color.set_if_neq(BackgroundColor(shade));
    }
    for mut color in &mut outlines {
        color.set_if_neq(BorderColor::all(shade));
    }
    for mut color in &mut marks {
        color.set_if_neq(BackgroundColor(shade));
    }
}

// Helper functions

fn absolute() -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..default()
    }
}

/// Distances from the start and the end of the ruler. The last mark counts from
/// the end, so it lines up with the outline.
fn place(part: u8) -> (Val, Val) {
    if part == PARTS {
        (auto(), px(0))
    } else {
        (percent(f32::from(part) * 100.0 / f32::from(PARTS)), auto())
    }
}

fn length(part: u8) -> f32 {
    if part.is_multiple_of(5) {
        SCALE - RULER
    } else {
        5.0
    }
}
