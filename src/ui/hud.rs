//! # Instruments
//!
//! Tables with the flight data, next to the map of the terrain. There is a
//! layout for each shape of screen, and a small one that leaves the view open.

use bevy::prelude::*;

use super::{
    Minimized,
    gauges::{self, Gauges, Readout},
    instrument::{self, Cell},
    map,
    sheet::{cells, row, table},
    view::{COMPACT_ROW, LEFT_MARGIN, MARGIN, Shape, TABLE_HEIGHT, Window},
};
use crate::mission::AppState;

/// Free space on both sides of the table between the buttons on a phone.
const THUMBS: Val = Val::Percent(29.0);

/// A table with instruments.
#[derive(Component)]
struct Instruments;

/// Shows the instruments while playing.
pub fn plugin(app: &mut App) {
    app.init_resource::<Gauges>().add_systems(
        Update,
        (
            toggle,
            spawn,
            gauges::measure,
            instrument::show,
            instrument::fuel::show,
        )
            .chain()
            .run_if(in_state(AppState::Playing)),
    );
}

// Helper functions

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut minimized: ResMut<Minimized>) {
    if keys.just_pressed(KeyCode::KeyH) {
        minimized.0 = !minimized.0;
    }
}

/// Lays the instruments out again when the screen or the choice changes.
fn spawn(
    mut commands: Commands,
    window: Res<Window>,
    minimized: Res<Minimized>,
    tables: Query<Entity, With<Instruments>>,
    mut shown: Local<Option<(Shape, Minimized)>>,
) {
    let wanted = Some((window.shape, *minimized));
    if *shown == wanted && !tables.is_empty() {
        return;
    }
    *shown = wanted;
    for table in &tables {
        commands.entity(table).despawn();
    }
    match (window.shape, minimized.0) {
        (Shape::Wide, false) => spawn_wide(&mut commands),
        (Shape::Tall, false) => spawn_tall(&mut commands),
        (Shape::Low, false) => spawn_low(&mut commands),
        (shape, true) => spawn_minimized(&mut commands, shape),
    }
}

fn root<'a>(
    commands: &'a mut Commands,
    direction: FlexDirection,
    node: Node,
) -> EntityCommands<'a> {
    let node = Node {
        position_type: PositionType::Absolute,

        ..node
    };
    commands.spawn((
        Instruments,
        DespawnOnExit(AppState::Playing),
        GlobalZIndex(1),
        table(direction, node),
    ))
}

fn spawn_wide(commands: &mut Commands) {
    let node = Node {
        left: px(LEFT_MARGIN),
        right: px(MARGIN),
        bottom: px(MARGIN),
        height: px(TABLE_HEIGHT),
        ..default()
    };
    root(commands, FlexDirection::Row, node).with_children(|parent| {
        map::spawn(parent, Cell::flexible(1.0, 0.0));
        columns(parent, px(326), |rows| {
            rows[0].extend([
                (Readout::Altitude, Cell::fixed(156.0, 23.0)),
                (Readout::Descent, Cell::flexible(1.0, 23.0)),
            ]);
            rows[1].extend([
                (Readout::Attitude, Cell::fixed(156.0, 23.0)),
                (Readout::Drift, Cell::flexible(1.0, 23.0)),
            ]);
        });
        columns(parent, percent(18), |rows| {
            rows[0].push((Readout::Fuel, Cell::flexible(1.0, 23.0)));
            rows[1].extend([
                (Readout::Hold, Cell::flexible(2.0, 23.0)),
                (Readout::Landers, Cell::flexible(3.0, 23.0)),
            ]);
        });
        columns(parent, percent(24), |rows| {
            rows[0].push((Readout::Score, Cell::flexible(1.0, 25.0)));
            rows[1].extend([
                (Readout::Sector, Cell::flexible(1.0, 23.0)),
                (Readout::Remaining, Cell::flexible(1.0, 23.0)),
            ]);
        });
    });
}

type Rows = [Vec<(Readout, Cell)>; 2];

/// Two rows of instruments below each other.
fn columns(parent: &mut ChildSpawnerCommands, width: Val, fill: impl FnOnce(&mut Rows)) {
    let mut rows = Rows::default();
    fill(&mut rows);
    let node = Node { width, ..default() };
    parent
        .spawn(cells(FlexDirection::Column, node))
        .with_children(|column| {
            for readouts in rows {
                instruments(column, &readouts);
            }
        });
}

fn instruments(parent: &mut ChildSpawnerCommands, readouts: &[(Readout, Cell)]) {
    parent
        .spawn(cells(FlexDirection::Row, row()))
        .with_children(|line| {
            for (readout, cell) in readouts {
                instrument::spawn(line, *readout, *cell);
            }
        });
}

/// Only the values for landing: the flight data in a square, in the same places
/// as in the large table, and the fuel next to it.
fn spawn_minimized(commands: &mut Commands, shape: Shape) {
    const WIDTH: f32 = 460.0;
    let corner = Node {
        top: px(8),
        right: px(8),
        height: px(COMPACT_ROW * 2.0),
        ..default()
    };
    let (node, size) = match shape {
        Shape::Wide => {
            let node = Node {
                left: percent(50),
                bottom: px(14),
                width: px(WIDTH),
                height: px(TABLE_HEIGHT),
                margin: UiRect::left(px(-WIDTH / 2.0)),
                ..default()
            };
            (node, 23.0)
        }
        Shape::Tall => {
            let node = Node {
                left: px(8),
                ..corner
            };
            (node, 19.0)
        }
        Shape::Low => {
            let node = Node {
                width: px(370),
                ..corner
            };
            (node, 19.0)
        }
    };
    let cell = Cell::flexible(1.0, size);
    root(commands, FlexDirection::Row, node).with_children(|parent| {
        columns(parent, percent(70), |rows| {
            rows[0].extend([(Readout::Altitude, cell), (Readout::Descent, cell)]);
            rows[1].extend([(Readout::Attitude, cell), (Readout::Drift, cell)]);
        });
        instrument::spawn(parent, Readout::Fuel, cell.tall());
    });
}

fn spawn_tall(commands: &mut Commands) {
    let cell = |grow| Cell::flexible(grow, 19.0);
    let node = Node {
        top: px(8),
        left: px(8),
        right: px(8),
        height: px(COMPACT_ROW * 4.0),
        ..default()
    };
    root(commands, FlexDirection::Column, node).with_children(|parent| {
        let top = [
            (Readout::Score, cell(1.2)),
            (Readout::Sector, cell(0.9)),
            (Readout::Remaining, cell(1.0)),
            (Readout::Landers, cell(1.2)),
        ];
        instruments(parent, &top);
        let flight = [
            (Readout::Altitude, cell(0.9)),
            (Readout::Descent, cell(1.1)),
            (Readout::Drift, cell(1.1)),
            (Readout::Attitude, cell(0.9)),
        ];
        instruments(parent, &flight);
        let bottom = Node {
            flex_grow: 2.0,
            ..row()
        };
        parent
            .spawn(cells(FlexDirection::Row, bottom))
            .with_children(|line| {
                map::spawn(line, Cell::flexible(1.3, 0.0));
                let side = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                };
                line.spawn(cells(FlexDirection::Column, side))
                    .with_children(|side| {
                        instruments(side, &[(Readout::Fuel, cell(1.0))]);
                        instruments(side, &[(Readout::Hold, cell(1.0))]);
                    });
            });
    });
}

/// Leaves the bottom corners of the screen free for the thumbs of the player.
fn spawn_low(commands: &mut Commands) {
    let cell = Cell::flexible(1.0, 19.0);
    let corner = Node {
        top: px(8),
        height: px(COMPACT_ROW * 2.0),
        ..default()
    };
    let left = Node {
        left: px(8),
        width: px(216),
        ..corner.clone()
    };
    root(commands, FlexDirection::Column, left).with_children(|parent| {
        instruments(parent, &[(Readout::Score, cell), (Readout::Sector, cell)]);
        instruments(
            parent,
            &[(Readout::Remaining, cell), (Readout::Landers, cell)],
        );
    });
    let right = Node {
        right: px(8),
        width: px(180),
        ..corner
    };
    root(commands, FlexDirection::Column, right).with_children(|parent| {
        instruments(parent, &[(Readout::Fuel, cell)]);
        instruments(parent, &[(Readout::Hold, cell), (Readout::Attitude, cell)]);
    });
    let cell = Cell::flexible(1.0, 16.0);
    let middle = Node {
        left: THUMBS,
        right: THUMBS,
        bottom: px(8),
        height: px(COMPACT_ROW),
        ..default()
    };
    root(commands, FlexDirection::Column, middle).with_children(|parent| {
        let flight = [
            (Readout::Altitude, cell),
            (Readout::Descent, cell),
            (Readout::Drift, cell),
        ];
        instruments(parent, &flight);
    });
}
