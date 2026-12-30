//! # Sheet
//!
//! The lines a drawing is made of: ruled tables, borders and crosses.

use bevy::prelude::*;

use super::{LINE, view::Window};

/// Which measures of a node are the thickness of a ruled line. Those never get
/// thinner than a pixel of the screen, however small the interface is.
#[derive(Component, Debug, Clone, Copy)]
pub enum Ruled {
    /// The gaps between the cells of a table.
    Gaps,
    /// The gaps, and the edge around the table.
    Table,
    Border,
    /// A line across, whose thickness is its height.
    Across,
    /// A line down, whose thickness is its width.
    Down,
}

/// The engine rounds a cell's place and its size apart from each other, which
/// closes some of the gaps in nested tables. Exact cells leave every line.
const EXACT: LayoutConfig = LayoutConfig {
    use_rounding: false,
};

/// A table or a part of one. The gaps between the cells show its background,
/// which makes them the ruled lines.
pub fn cells(direction: FlexDirection, node: Node) -> impl Bundle {
    (
        Ruled::Gaps,
        EXACT,
        Node {
            flex_direction: direction,
            ..node
        },
        BackgroundColor(LINE),
    )
}

/// A complete table, with a line around it.
pub fn table(direction: FlexDirection, node: Node) -> impl Bundle {
    (
        Ruled::Table,
        EXACT,
        Node {
            flex_direction: direction,
            ..node
        },
        BackgroundColor(LINE),
    )
}

/// A line around a node.
pub fn border() -> impl Bundle {
    (Ruled::Border, BorderColor::all(LINE))
}

/// Gives all ruled lines their thickness.
pub fn rule(window: Res<Window>, mut lines: Query<(Ref<Ruled>, &mut Node)>) {
    let thickness = px(window.rule);
    for (ruled, mut node) in &mut lines {
        if !window.is_changed() && !ruled.is_added() {
            continue;
        }
        match *ruled {
            Ruled::Gaps => {
                node.row_gap = thickness;
                node.column_gap = thickness;
            }
            Ruled::Table => {
                node.row_gap = thickness;
                node.column_gap = thickness;
                node.padding = UiRect::all(thickness);
            }
            Ruled::Border => node.border = UiRect::all(thickness),
            Ruled::Across => node.height = thickness,
            Ruled::Down => node.width = thickness,
        }
    }
}

/// A row that takes an equal share of the height of its table.
pub fn row() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        ..default()
    }
}

/// A cross from the glass plate in the lunar cameras.
pub fn cross(parent: &mut ChildSpawnerCommands, left: Val, top: Val, arm: f32) {
    let ink = BackgroundColor(LINE.with_alpha(0.75));
    for ruled in [Ruled::Across, Ruled::Down] {
        let (width, height) = match ruled {
            Ruled::Across => (arm * 2.0, 0.0),
            _ => (0.0, arm * 2.0),
        };
        parent.spawn((
            ruled,
            Node {
                position_type: PositionType::Absolute,
                left,
                top,
                width: px(width),
                height: px(height),
                margin: UiRect {
                    left: px(-width / 2.0),
                    top: px(-height / 2.0),
                    ..default()
                },
                ..default()
            },
            ink,
        ));
    }
}
