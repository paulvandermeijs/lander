//! # Title
//!
//! The first sheet, with the drawing of the lander and the controls.

use bevy::prelude::*;

use super::{CONTROLS, Command, button, key_table};
use crate::{
    mission::AppState,
    ui::{
        INK, LINE, Layout, label,
        lander_drawing::LanderDrawing,
        sheet::{Ruled, border, table},
        view::{MARGIN, Shape, Window},
    },
};

/// Distance between the lines of the paper.
const GRID: f32 = 24.0;

/// Room for the name of the game and the controls next to the drawing.
const TITLE_WIDTH: f32 = 440.0;

/// The drawing on the title sheet, with its size in its own units.
#[derive(Component)]
struct Drawing(Vec2);

/// Text that grows and shrinks with the drawing.
#[derive(Component)]
struct DrawingText(f32);

/// Shows the title sheet.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Title), spawn)
        .add_systems(Update, fit_drawing.run_if(in_state(AppState::Title)));
}

// Helper functions

fn spawn(mut commands: Commands, layout: Res<Layout>, mut images: ResMut<Assets<Image>>) {
    let (inset, title) = if layout.compact {
        (12.0, 56.0)
    } else {
        (MARGIN, 96.0)
    };
    let drawing = LanderDrawing::new(!layout.compact);
    commands
        .spawn((
            DespawnOnExit(AppState::Title),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|parent| {
            paper(parent, inset);
            spawn_drawing(parent, drawing, &mut images);
            parent
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(inset + if layout.compact { 18.0 } else { 42.0 }),
                    top: px(inset + if layout.compact { 12.0 } else { 26.0 }),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|heading| {
                    let size = if layout.compact { 15.0 } else { 20.0 };
                    heading.spawn(label("LANDER", title, LINE));
                    heading.spawn(label("Land next to the cargo.", size, LINE));
                    heading.spawn(label("Bring it back to base.", size, LINE));
                });
            let corner = Node {
                position_type: PositionType::Absolute,
                left: px(inset),
                bottom: px(inset),
                width: if layout.touch { Val::Auto } else { px(420) },

                ..default()
            };
            parent
                .spawn(table(FlexDirection::Column, corner))
                .with_children(|panel| {
                    if layout.touch {
                        button(panel, Command::Start, "START", 20.0);
                        button(panel, Command::Options, "OPTIONS", 20.0);
                    } else {
                        button(panel, Command::Start, "PRESS ENTER TO START", 22.0);
                        button(panel, Command::Options, "PRESS O FOR OPTIONS", 22.0);
                        key_table(panel, &CONTROLS);
                    }
                });
        });
}

/// Faint lines all over the sheet and a border around it.
pub(super) fn paper(parent: &mut ChildSpawnerCommands, inset: f32) {
    const COLUMNS: u16 = 160;
    const ROWS: u16 = 90;
    let edge = Node {
        position_type: PositionType::Absolute,
        left: px(inset),
        right: px(inset),
        top: px(inset),
        bottom: px(inset),

        overflow: Overflow::clip(),
        ..default()
    };
    parent.spawn((edge, border())).with_children(|sheet| {
        let columns = (1..COLUMNS).map(|index| {
            let left = px(f32::from(index) * GRID);
            (Ruled::Down, left, px(0), px(0), percent(100))
        });
        let rows = (1..ROWS).map(|index| {
            let top = px(f32::from(index) * GRID);
            (Ruled::Across, px(0), top, percent(100), px(0))
        });
        for (ruled, left, top, width, height) in columns.chain(rows) {
            sheet.spawn((
                ruled,
                Node {
                    position_type: PositionType::Absolute,
                    left,
                    top,
                    width,
                    height,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.6, 0.7, 1.0, 0.018)),
            ));
        }
    });
}

fn spawn_drawing(
    parent: &mut ChildSpawnerCommands,
    drawing: LanderDrawing,
    images: &mut Assets<Image>,
) {
    let LanderDrawing {
        area,
        image,
        lettering,
    } = drawing;
    parent
        .spawn((
            Drawing(area.size()),
            ImageNode::new(images.add(image)),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
        ))
        .with_children(|sheet| {
            for line in lettering {
                // A box of no size at the spot, which the text sticks out of.
                let spot = (line.spot - area.min) / area.size() * 100.0;
                let anchor = Node {
                    position_type: PositionType::Absolute,
                    left: percent(spot.x),
                    top: percent(spot.y),
                    width: px(0),
                    height: px(0),
                    align_items: AlignItems::Center,
                    justify_content: if line.is_centered {
                        JustifyContent::Center
                    } else {
                        JustifyContent::Start
                    },
                    ..default()
                };
                let text = (
                    DrawingText(line.size),
                    label(line.text, line.size, line.color),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                );
                sheet.spawn(anchor).with_child(text);
            }
        });
}

/// Gives the drawing all the room that the rest of the title leaves.
fn fit_drawing(
    window: Res<Window>,
    mut drawings: Query<(&Drawing, &mut Node)>,
    mut texts: Query<(&DrawingText, &mut TextFont)>,
) {
    let screen = window.screen;
    let room = match window.shape {
        Shape::Wide => Rect::new(
            TITLE_WIDTH + MARGIN,
            MARGIN,
            screen.x - MARGIN * 1.5,
            screen.y - MARGIN,
        ),
        Shape::Tall => Rect::new(20.0, 150.0, screen.x - 20.0, screen.y - 70.0),
        Shape::Low => Rect::new(230.0, 16.0, screen.x - 16.0, screen.y - 16.0),
    };
    for (Drawing(size), mut node) in &mut drawings {
        let scale = (room.size() / *size).min_element().max(0.1);
        let corner = room.center() - *size * scale / 2.0;
        let (left, top) = (px(corner.x), px(corner.y));
        if node.left == left && node.top == top {
            continue;
        }
        node.left = left;
        node.top = top;
        node.width = px(size.x * scale);
        node.height = px(size.y * scale);
        for (DrawingText(size), mut font) in &mut texts {
            font.font_size = FontSize::Px((size * scale).max(11.0));
        }
    }
}
