//! # Frame
//!
//! The ink around the view. Its top edge measures the distance to the base,
//! its left edge the height above the ground below the lander.

use bevy::prelude::*;

use super::{
    FAINT, INK, LINE, Minimized,
    icons::{self, Icon, Icons},
    label, sheet,
    view::{LEFT_MARGIN, MARGIN, Projector, Shape, Window},
};
use crate::{
    lander::{STANDING_HEIGHT, SmoothPose},
    mission::AppState,
    terrain::Terrain,
};

/// Steps between two numbers on a scale, in metres.
const STEPS: [f32; 6] = [2.0, 5.0, 10.0, 20.0, 50.0, 100.0];

/// Smallest distance between two numbers on the scales.
const TOP_SPACING: f32 = 150.0;
const LEFT_SPACING: f32 = 110.0;

/// More than fit on any screen.
const TOP_TICKS: usize = 60;
const LEFT_TICKS: usize = 40;

/// Smallest distance from a number to the corners of the frame.
const CORNER: f32 = 14.0;

/// All of the frame, or only the crosses in the view.
#[derive(Component)]
struct Frame;

/// A mark on one of the scales.
#[derive(Component)]
struct Tick {
    edge: Edge,
    index: usize,
}

/// The arrow that follows the lander along a scale.
#[derive(Component)]
struct Pointer(Edge);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Left,
}

/// Shows the frame while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, spawn.run_if(in_state(AppState::Playing)))
        .add_systems(
            PostUpdate,
            (measure_distance, measure_height, point)
                .after(TransformSystems::Propagate)
                .run_if(in_state(AppState::Playing)),
        );
}

// Helper functions

fn spawn(
    mut commands: Commands,
    window: Res<Window>,
    minimized: Res<Minimized>,
    icons: Res<Icons>,
    frames: Query<Entity, With<Frame>>,
    mut shown: Local<Option<(Window, Minimized)>>,
) {
    let wanted = Some((*window, *minimized));
    if *shown == wanted && !frames.is_empty() {
        return;
    }
    *shown = wanted;
    for frame in &frames {
        commands.entity(frame).despawn();
    }

    let open = window.open;
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    commands
        .spawn((Frame, DespawnOnExit(AppState::Playing), whole))
        .with_children(|parent| {
            if !minimized.0 {
                for (x, y) in [(0.2, 0.28), (0.8, 0.28), (0.2, 0.6), (0.8, 0.6)] {
                    let spot = open.min + open.size() * Vec2::new(x, y);
                    sheet::cross(parent, px(spot.x), px(spot.y), 14.0);
                }
            }
            if window.shape == Shape::Wide && !minimized.0 {
                margins(parent, *window);
                scales(parent, &icons);
            }
        });
}

fn margins(parent: &mut ChildSpawnerCommands, window: Window) {
    let Window { screen, open, .. } = window;
    let bands = [
        Rect::new(0.0, 0.0, screen.x, open.min.y),
        Rect::new(0.0, open.max.y, screen.x, screen.y),
        Rect::new(0.0, open.min.y, open.min.x, open.max.y),
        Rect::new(open.max.x, open.min.y, screen.x, open.max.y),
    ];
    for band in bands {
        parent.spawn((area(band), BackgroundColor(INK)));
    }
    parent.spawn((area(open), sheet::border()));
}

fn area(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(rect.min.x),
        top: px(rect.min.y),
        width: px(rect.width()),
        height: px(rect.height()),
        ..default()
    }
}

fn scales(parent: &mut ChildSpawnerCommands, icons: &Icons) {
    let ticks = (0..TOP_TICKS)
        .map(|index| (Edge::Top, index))
        .chain((0..LEFT_TICKS).map(|index| (Edge::Left, index)));
    for (edge, index) in ticks {
        // A number stands next to its mark, on the outside of the frame.
        let number = match edge {
            Edge::Top => Node {
                position_type: PositionType::Absolute,
                left: px(5),
                bottom: px(1),
                ..default()
            },
            Edge::Left => Node {
                position_type: PositionType::Absolute,
                right: px(12),
                top: px(-7),
                ..default()
            },
        };
        parent
            .spawn((
                Tick { edge, index },
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                BackgroundColor(LINE),
                Visibility::Hidden,
            ))
            .with_child((label("", 11.5, FAINT), number));
    }
    for edge in [Edge::Top, Edge::Left] {
        let turn = match edge {
            Edge::Top => Rot2::FRAC_PI_2,
            Edge::Left => Rot2::IDENTITY,
        };
        parent.spawn((
            Pointer(edge),
            icons::node(icons.get(Icon::Arrow)),
            UiTransform::from_rotation(turn),
            Visibility::Hidden,
        ));
    }
}

/// One mark of a scale: its place along the edge and the number next to it.
#[derive(Debug, Clone, PartialEq)]
struct Mark {
    place: f32,
    number: Option<String>,
}

fn measure_distance(
    window: Res<Window>,
    terrain: Res<Terrain>,
    projector: Projector,
    landers: Query<&SmoothPose>,
    mut ticks: Query<(&Tick, &mut Node, &mut Visibility, &Children)>,
    mut numbers: Query<&mut Text>,
) {
    let Ok(smooth) = landers.single() else {
        return;
    };
    let position = smooth.pose.translation.with_z(0.0);
    let base = terrain.sites[0].x;
    // All points at the same height are equally far apart on the screen.
    let (Some(from), Some(to)) = (
        projector.place(position),
        projector.place(position + Vec3::X * 10.0),
    ) else {
        return;
    };
    let density = (to.x - from.x) / 10.0;
    let step = step(density, TOP_SPACING);
    let origin = from.x + (base - position.x) * density;
    let open = window.open;
    let first = ((open.min.x - origin) / density / step * 2.0).ceil();

    set(&mut ticks, &mut numbers, Edge::Top, *window, |index| {
        let half_steps = first + index as f32;
        let number =
            (half_steps % 2.0 == 0.0).then(|| format!("{:.0}", half_steps.abs() * step / 2.0));
        Some(Mark {
            place: origin + half_steps * step / 2.0 * density,
            number,
        })
    });
}

fn measure_height(
    window: Res<Window>,
    terrain: Res<Terrain>,
    projector: Projector,
    landers: Query<&SmoothPose>,
    mut ticks: Query<(&Tick, &mut Node, &mut Visibility, &Children)>,
    mut numbers: Query<&mut Text>,
) {
    let Ok(smooth) = landers.single() else {
        return;
    };
    let x = smooth.pose.translation.x;
    let ground = terrain.height(x, 0.0);
    let place = |height: f32| Some(projector.place(Vec3::new(x, ground + height, 0.0))?.y);
    let (Some(from), Some(to)) = (place(0.0), place(10.0)) else {
        return;
    };
    let step = step((from - to) / 10.0, LEFT_SPACING);

    set(&mut ticks, &mut numbers, Edge::Left, *window, |index| {
        let height = index as f32 * step / 2.0;
        let number = (index % 2 == 0).then(|| format!("{height:.0}"));
        Some(Mark {
            place: place(height)?,
            number,
        })
    });
}

/// Metres between the numbers on a scale with `density` units per metre.
fn step(density: f32, spacing: f32) -> f32 {
    STEPS
        .into_iter()
        .find(|step| step * density >= spacing)
        .unwrap_or(STEPS[STEPS.len() - 1])
}

/// Moves the marks of one scale to their places and hides the others.
fn set(
    ticks: &mut Query<(&Tick, &mut Node, &mut Visibility, &Children)>,
    numbers: &mut Query<&mut Text>,
    edge: Edge,
    window: Window,
    mark: impl Fn(usize) -> Option<Mark>,
) {
    let Window { open, rule, .. } = window;
    let (start, end) = match edge {
        Edge::Top => (open.min.x, open.max.x),
        Edge::Left => (open.min.y, open.max.y),
    };
    for (tick, mut node, mut visibility, children) in ticks.iter_mut() {
        if tick.edge != edge {
            continue;
        }
        let mark = mark(tick.index).filter(|mark| mark.place > start && mark.place < end);
        let Some(Mark { place, number }) = mark else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let length = if number.is_some() { 9.0 } else { 5.0 };
        match edge {
            Edge::Top => {
                node.left = px(place);
                node.top = px(MARGIN - length);
                node.width = px(rule);
                node.height = px(length);
            }
            Edge::Left => {
                node.left = px(LEFT_MARGIN - length);
                node.top = px(place);
                node.width = px(length);
                node.height = px(rule);
            }
        }
        let has_room = place > start + CORNER && place < end - CORNER * 2.0;
        let number = number.filter(|_| has_room).unwrap_or_default();
        for child in children {
            if let Ok(mut text) = numbers.get_mut(*child) {
                text.set_if_neq(Text::new(number.clone()));
            }
        }
    }
}

/// Lets the arrows on the scales follow the lander.
fn point(
    window: Res<Window>,
    projector: Projector,
    landers: Query<&SmoothPose>,
    mut pointers: Query<(&Pointer, &mut Node, &mut Visibility)>,
) {
    let place = landers.single().ok().and_then(|smooth| {
        let center = smooth.pose.translation;
        let feet = center - Vec3::Y * STANDING_HEIGHT;
        Some(Vec2::new(
            projector.place(center)?.x,
            projector.place(feet)?.y,
        ))
    });
    let Rect { min, max } = window.open;
    for (Pointer(edge), mut node, mut visibility) in &mut pointers {
        let Some(place) = place else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let place = place.clamp(min, max);
        let corner = match edge {
            Edge::Top => Vec2::new(place.x, min.y - 5.0),
            Edge::Left => Vec2::new(min.x - 5.0, place.y),
        };
        let corner = corner - icons::SIZE / 2.0;
        node.position_type = PositionType::Absolute;
        node.left = px(corner.x);
        node.top = px(corner.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_their_distance_at_any_zoom() {
        for density in [4.0, 9.0, 16.5, 30.0, 60.0] {
            assert!(step(density, TOP_SPACING) * density >= TOP_SPACING);
        }
    }

    #[test]
    fn far_view_falls_back_to_the_largest_step() {
        assert!((step(0.1, TOP_SPACING) - 100.0).abs() < f32::EPSILON);
    }
}
