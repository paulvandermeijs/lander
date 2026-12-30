//! # Instruments
//!
//! Score at the top, flight data at the bottom. Values change colour before
//! they become a problem.

use bevy::prelude::*;
use bevy_rapier3d::prelude::Velocity;

use super::{CAUTION, DANGER, DIM, GOOD, Layout, TEXT, label};
use crate::{
    cargo::{CAPACITY, Cargo, CargoState},
    lander::{
        Lander, MAX_DESCENT_SPEED, MAX_DRIFT_SPEED, MAX_TILT, STANDING_HEIGHT, SmoothPose, tilt,
    },
    mission::{AppState, Mission},
    terrain::Terrain,
};

const FUEL_BAR_WIDTH: f32 = 190.0;

const COMPACT_FUEL_BAR_WIDTH: f32 = 100.0;

/// Height below which speeds are judged for landing.
const APPROACH_HEIGHT: f32 = 45.0;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Readout {
    Score,
    Sector,
    Landers,
    Remaining,
    Altitude,
    Descent,
    Drift,
    Attitude,
    Hold,
}

impl Readout {
    /// Whether this value comes from a lander in flight.
    fn is_flight_data(self) -> bool {
        matches!(
            self,
            Self::Altitude | Self::Descent | Self::Drift | Self::Attitude
        )
    }
}

#[derive(Component)]
struct FuelBar;

/// The row of flight data in the compact interface.
#[derive(Component)]
struct CompactFlightData;

/// Shows the instruments while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), spawn)
        .add_systems(
            Update,
            (
                update_mission,
                update_flight,
                update_fuel,
                place_compact_flight_data,
            )
                .run_if(in_state(AppState::Playing)),
        );
}

// Helper functions

fn spawn(mut commands: Commands, layout: Res<Layout>) {
    if layout.compact {
        spawn_compact(&mut commands);
    } else {
        spawn_wide(&mut commands);
    }
}

/// Leaves the bottom corners of the screen free for the thumbs of the player.
fn spawn_compact(commands: &mut Commands) {
    let row = || Node {
        position_type: PositionType::Absolute,
        top: px(10),
        left: px(16),
        right: px(16),
        justify_content: JustifyContent::SpaceBetween,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(12),
        row_gap: px(6),
        ..default()
    };

    commands
        .spawn((DespawnOnExit(AppState::Playing), row()))
        .with_children(|parent| {
            readout(parent, "SCORE", Readout::Score, 24.0, 0.0);
            readout(parent, "SECTOR", Readout::Sector, 24.0, 0.0);
            readout(parent, "TO COLLECT", Readout::Remaining, 24.0, 0.0);
            readout(parent, "LANDERS", Readout::Landers, 24.0, 0.0);
        });
    commands
        .spawn((DespawnOnExit(AppState::Playing), CompactFlightData, row()))
        .with_children(|parent| {
            readout(parent, "ALTITUDE", Readout::Altitude, 19.0, 100.0);
            readout(parent, "VERTICAL", Readout::Descent, 19.0, 100.0);
            readout(parent, "LATERAL", Readout::Drift, 19.0, 100.0);
            readout(parent, "ATTITUDE", Readout::Attitude, 19.0, 100.0);
            fuel_gauge(parent, COMPACT_FUEL_BAR_WIDTH);
            readout(parent, "HOLD", Readout::Hold, 19.0, 100.0);
        });
}

/// Keeps the flight data off the lander: below the score on a tall screen,
/// between the buttons on a wide one.
fn place_compact_flight_data(
    windows: Query<&Window>,
    mut rows: Query<&mut Node, With<CompactFlightData>>,
) {
    let (Ok(window), Ok(mut node)) = (windows.single(), rows.single_mut()) else {
        return;
    };
    let wide = window.width() > window.height();
    let (top, bottom, side) = if wide {
        (Val::Auto, px(14), percent(29))
    } else {
        (px(62), Val::Auto, px(16))
    };
    if node.bottom != bottom || node.top != top {
        node.top = top;
        node.bottom = bottom;
        node.left = side;
        node.right = side;
    }
}

fn spawn_wide(commands: &mut Commands) {
    let bar = |justify_content: JustifyContent| Node {
        position_type: PositionType::Absolute,
        left: px(28),
        right: px(28),
        justify_content,
        column_gap: px(38),
        ..default()
    };

    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                top: px(20),
                ..bar(JustifyContent::SpaceBetween)
            },
        ))
        .with_children(|parent| {
            readout(parent, "SCORE", Readout::Score, 30.0, 150.0);
            readout(parent, "SECTOR", Readout::Sector, 30.0, 90.0);
            readout(parent, "CARGO TO COLLECT", Readout::Remaining, 30.0, 150.0);
            readout(parent, "LANDERS", Readout::Landers, 30.0, 90.0);
        });

    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                bottom: px(22),
                align_items: AlignItems::End,
                ..bar(JustifyContent::Center)
            },
        ))
        .with_children(|parent| {
            readout(parent, "ALTITUDE", Readout::Altitude, 26.0, 105.0);
            readout(parent, "VERTICAL", Readout::Descent, 26.0, 125.0);
            readout(parent, "LATERAL", Readout::Drift, 26.0, 125.0);
            readout(parent, "ATTITUDE", Readout::Attitude, 26.0, 130.0);
            fuel_gauge(parent, FUEL_BAR_WIDTH);
            readout(parent, "HOLD", Readout::Hold, 26.0, 95.0);
        });
}

fn readout(parent: &mut ChildSpawnerCommands, title: &str, kind: Readout, size: f32, width: f32) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            min_width: px(width),
            ..default()
        })
        .with_children(|column| {
            column.spawn(label(title, 12.0, DIM));
            column.spawn((label("", size, TEXT), kind));
        });
}

fn fuel_gauge(parent: &mut ChildSpawnerCommands, width: f32) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(11),
            padding: UiRect::bottom(px(9)),
            ..default()
        })
        .with_children(|column| {
            column.spawn(label("FUEL", 12.0, DIM));
            column
                .spawn((
                    Node {
                        width: px(width),
                        height: px(10),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_child((
                    FuelBar,
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                ));
        });
}

fn update_mission(
    mission: Res<Mission>,
    cargo: Query<&Cargo>,
    mut readouts: Query<(&Readout, &mut Text)>,
) {
    let waiting = cargo
        .iter()
        .filter(|cargo| cargo.state == CargoState::Waiting)
        .count();
    let aboard = cargo
        .iter()
        .filter(|cargo| {
            matches!(
                cargo.state,
                CargoState::Aboard { .. } | CargoState::Unloading { .. }
            )
        })
        .count();

    for (kind, mut text) in &mut readouts {
        let value = match kind {
            Readout::Score => format!("{:05}", mission.score),
            Readout::Sector => mission.sector.to_string(),
            Readout::Landers => mission.landers.to_string(),
            Readout::Remaining => waiting.to_string(),
            Readout::Hold => format!("{aboard} / {CAPACITY}"),
            _ => continue,
        };
        text.set_if_neq(Text::new(value));
    }
}

fn update_flight(
    terrain: Res<Terrain>,
    landers: Query<(&Lander, &SmoothPose, &Velocity)>,
    mut readouts: Query<(&Readout, &mut Text, &mut TextColor)>,
) {
    let Ok((lander, smooth, velocity)) = landers.single() else {
        for (kind, mut text, mut color) in &mut readouts {
            if kind.is_flight_data() {
                text.set_if_neq(Text::new("--"));
                color.set_if_neq(TextColor(DIM));
            }
        }
        return;
    };
    let position = smooth.pose.translation;
    let ground = terrain.height(position.x, 0.0);
    let altitude = (position.y - ground - STANDING_HEIGHT).max(0.0);
    let approaching = altitude < APPROACH_HEIGHT && !lander.is_landed();
    let grade = |value: f32, limit: f32| {
        if approaching {
            grade(value, limit)
        } else {
            TEXT
        }
    };

    let lean = tilt(smooth.pose.rotation);
    let speed = velocity.linear;
    for (kind, mut text, mut color) in &mut readouts {
        let (value, shade) = match kind {
            Readout::Altitude => (format!("{altitude:.0} m"), TEXT),
            Readout::Descent => {
                let shade = grade((-speed.y).max(0.0), MAX_DESCENT_SPEED);
                (format!("{:+.1} m/s", without_sign_of_zero(speed.y)), shade)
            }
            Readout::Drift => {
                let shade = grade(speed.x.abs(), MAX_DRIFT_SPEED);
                (format!("{:+.1} m/s", without_sign_of_zero(speed.x)), shade)
            }
            Readout::Attitude => {
                let degrees = without_sign_of_zero(-lean.to_degrees().round());
                (format!("{degrees:+.0} deg"), grade(lean.abs(), MAX_TILT))
            }
            _ => continue,
        };
        text.set_if_neq(Text::new(value));
        color.set_if_neq(TextColor(shade));
    }
}

fn update_fuel(
    landers: Query<&Lander>,
    mut bars: Query<(&mut Node, &mut BackgroundColor), With<FuelBar>>,
) {
    let Ok(lander) = landers.single() else {
        return;
    };
    for (mut node, mut color) in &mut bars {
        node.width = percent(lander.fuel * 100.0);
        *color = BackgroundColor(if lander.fuel < 0.1 {
            DANGER
        } else if lander.fuel < 0.2 {
            CAUTION
        } else {
            TEXT
        });
    }
}

/// Colour for a value that is safe up to `limit`.
fn grade(value: f32, limit: f32) -> Color {
    if value > limit {
        DANGER
    } else if value > limit * 0.75 {
        CAUTION
    } else {
        GOOD
    }
}

/// Keeps the display from flickering between `+0.0` and `-0.0`.
fn without_sign_of_zero(value: f32) -> f32 {
    if value.abs() < 0.05 { 0.0 } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_warns_before_the_limit() {
        assert_eq!(grade(1.0, 2.8), GOOD);
        assert_eq!(grade(2.5, 2.8), CAUTION);
        assert_eq!(grade(3.0, 2.8), DANGER);
    }
}
