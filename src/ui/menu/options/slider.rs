//! # Slider
//!
//! Sets the gravity on a ruled scale, like the one for the fuel. It works with
//! a click anywhere on the scale and by dragging.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    settings::{GRAVITY_RANGE, GRAVITY_STEP, Settings},
    ui::{
        FAINT, INK, LINE, label,
        sheet::{Ruled, border},
    },
};

/// Height of the outlined bar. All measures are those of the fuel scale.
const BAR_HEIGHT: f32 = 16.0;

/// Top of the ruler, which leaves a gap below the bar.
const RULER_TOP: f32 = BAR_HEIGHT + 4.0;

/// Height of the lines with a number, and of the others.
const LONG_LINE: f32 = 12.0;
const SHORT_LINE: f32 = 5.0;

/// Steps between the lines with a number.
const NUMBERED: u16 = 5;

/// The cell around the scale, which takes the clicks.
#[derive(Component)]
pub(super) struct Slider;

/// The bar with the ruler below it, as wide as the range.
#[derive(Component)]
pub(super) struct Scale;

/// The filled part of the bar.
#[derive(Component)]
pub(super) struct Bar;

/// The gravity in numbers.
#[derive(Component)]
pub(super) struct Reading;

/// A cell with the slider and the value it stands at.
pub(super) fn spawn(parent: &mut ChildSpawnerCommands) {
    let node = Node {
        flex_grow: 1.0,
        min_height: px(60),
        align_items: AlignItems::Center,
        column_gap: px(22),
        padding: UiRect::new(px(26), px(14), px(6), px(6)),
        ..default()
    };
    parent
        .spawn((Slider, node, BackgroundColor(INK)))
        .with_children(|cell| {
            let node = Node {
                flex_grow: 1.0,
                height: px(RULER_TOP + LONG_LINE),
                // Keeps the scale and the numbers below it in the middle.
                margin: UiRect::bottom(px(13)),
                ..default()
            };
            cell.spawn((Scale, node)).with_children(rule);
            let node = Node {
                width: px(56),
                justify_content: JustifyContent::End,
                ..default()
            };
            cell.spawn(node)
                .with_child((Reading, label("", 20.0, LINE)));
        });
}

/// Starts to listen to the pointer.
pub(super) fn plugin(app: &mut App) {
    app.add_observer(press).add_observer(drag);
}

/// Brings the bar and the number up to date.
pub(super) fn show(
    settings: Res<Settings>,
    mut bars: Query<&mut Node, With<Bar>>,
    mut readings: Query<&mut Text, With<Reading>>,
) {
    let gravity = settings.gravity_percent;
    for mut bar in &mut bars {
        bar.set_if_neq(bar_node(gravity));
    }
    for mut reading in &mut readings {
        reading.set_if_neq(Text::new(format!("{gravity}%")));
    }
}

// Helper functions

/// Draws the lines, the numbers and the bar.
fn rule(scale: &mut ChildSpawnerCommands) {
    let lowest = *GRAVITY_RANGE.start();
    scale.spawn((Bar, bar_node(lowest), BackgroundColor(LINE)));
    let outline = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: px(BAR_HEIGHT),
        ..default()
    };
    scale.spawn((outline, border()));
    for (index, gravity) in (0_u16..).zip(GRAVITY_RANGE.step_by(GRAVITY_STEP.into())) {
        let left = percent(share(gravity) * 100.0);
        let is_numbered = index % NUMBERED == 0;
        let is_last = gravity == *GRAVITY_RANGE.end();
        let height = if is_numbered { LONG_LINE } else { SHORT_LINE };
        let line = Node {
            position_type: PositionType::Absolute,
            left: if is_last { auto() } else { left },
            // The last line counts from the end, to line up with the outline.
            right: if is_last { px(0) } else { auto() },
            top: px(RULER_TOP),
            height: px(height),
            ..default()
        };
        scale.spawn((Ruled::Down, line, BackgroundColor(LINE)));
        if !is_numbered {
            continue;
        }
        // A box of no size below the line, which the number sticks out of.
        let spot = Node {
            position_type: PositionType::Absolute,
            left,
            bottom: px(-11),
            width: px(0),
            height: px(0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        scale
            .spawn(spot)
            .with_child(label(gravity.to_string(), 13.0, FAINT));
    }
}

fn bar_node(gravity: u16) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(share(gravity) * 100.0),
        height: px(BAR_HEIGHT),
        ..default()
    }
}

/// Place of a gravity on the scale, between 0 and 1.
fn share(gravity: u16) -> f32 {
    let (lowest, highest) = GRAVITY_RANGE.into_inner();
    f32::from(gravity - lowest) / f32::from(highest - lowest)
}

/// The step that is closest to a place on the scale.
fn gravity_at(share: f32) -> u16 {
    let (lowest, highest) = GRAVITY_RANGE.into_inner();
    let steps = f32::from((highest - lowest) / GRAVITY_STEP);
    let step = (share.clamp(0.0, 1.0) * steps).round() as u16;
    lowest + step * GRAVITY_STEP
}

fn press(
    press: On<PointerPress>,
    sliders: Query<(), With<Slider>>,
    scales: Query<(&ComputedNode, &UiGlobalTransform), With<Scale>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<Settings>,
) {
    if sliders.contains(press.entity) {
        slide(press.pointer.position, scales, windows, &mut settings);
    }
}

fn drag(
    drag: On<PointerDrag>,
    sliders: Query<(), With<Slider>>,
    scales: Query<(&ComputedNode, &UiGlobalTransform), With<Scale>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<Settings>,
) {
    if sliders.contains(drag.entity) {
        slide(drag.pointer.position, scales, windows, &mut settings);
    }
}

/// Moves the slider to a place in the window.
fn slide(
    position: Vec2,
    scales: Query<(&ComputedNode, &UiGlobalTransform), With<Scale>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: &mut Settings,
) {
    let (Ok((node, transform)), Ok(window)) = (scales.single(), windows.single()) else {
        return;
    };
    // The interface is laid out in pixels of the screen.
    let position = position * window.scale_factor();
    if let Some(place) = node.normalize_point(*transform, position) {
        settings.gravity_percent = gravity_at(place.x + 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_is_found_back_at_its_own_place() {
        for gravity in GRAVITY_RANGE.step_by(GRAVITY_STEP.into()) {
            assert_eq!(gravity_at(share(gravity)), gravity);
        }
    }

    #[test]
    fn slider_stops_at_the_ends_of_the_scale() {
        assert_eq!(gravity_at(-0.4), *GRAVITY_RANGE.start());
        assert_eq!(gravity_at(1.4), *GRAVITY_RANGE.end());
    }
}
