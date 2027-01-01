//! # Slider
//!
//! Sets the gravity on a ruled scale, like the one for the fuel. It works with
//! a click anywhere on the scale and by dragging.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    settings::{GRAVITY_RANGE, GRAVITY_STEP, Settings},
    ui::{FAINT, INK, LINE, label, sheet::Ruled},
};

/// Height of the long lines on the scale, and that of the bar.
const SCALE_HEIGHT: f32 = 20.0;
const BAR_HEIGHT: f32 = 11.0;

/// Width of the block at the end of the bar, which shows where to grab it.
const GRIP_WIDTH: f32 = 8.0;

/// Steps between the lines with a number.
const NUMBERED: u16 = 5;

/// The cell around the scale, which takes the clicks.
#[derive(Component)]
pub(super) struct Slider;

/// The ruled scale itself, as wide as the range.
#[derive(Component)]
pub(super) struct Scale;

/// The filled part of the scale.
#[derive(Component)]
pub(super) struct Bar;

/// The gravity in numbers.
#[derive(Component)]
pub(super) struct Reading;

/// A cell with the slider and the value it stands at.
pub(super) fn spawn(parent: &mut ChildSpawnerCommands) {
    let node = Node {
        flex_grow: 1.0,
        min_height: px(56),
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
                height: px(SCALE_HEIGHT),
                // Keeps the scale and the numbers below it in the middle.
                margin: UiRect::bottom(px(14)),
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
    scale
        .spawn((Bar, bar_node(lowest), BackgroundColor(LINE)))
        .with_child((
            Node {
                position_type: PositionType::Absolute,
                right: px(-GRIP_WIDTH / 2.0),
                bottom: px(0),
                width: px(GRIP_WIDTH),
                height: px(SCALE_HEIGHT),
                ..default()
            },
            BackgroundColor(LINE),
        ));
    let line = |ruled, left, width, height| {
        let node = Node {
            position_type: PositionType::Absolute,
            left,
            bottom: px(0),
            width,
            height: px(height),
            ..default()
        };
        (ruled, node, BackgroundColor(LINE))
    };
    scale.spawn(line(Ruled::Across, px(0), percent(100), 0.0));
    for (index, gravity) in (0_u16..).zip(GRAVITY_RANGE.step_by(GRAVITY_STEP.into())) {
        let left = percent(share(gravity) * 100.0);
        let is_numbered = index % NUMBERED == 0;
        let height = if is_numbered { SCALE_HEIGHT } else { 6.0 };
        scale.spawn(line(Ruled::Down, left, px(0), height));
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
        bottom: px(0),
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
