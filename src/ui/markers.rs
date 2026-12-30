//! # Site labels
//!
//! Labels that point to cargo and to the base, also when they are out of view.

use bevy::prelude::*;

use super::{
    INK, LINE,
    icons::{self, Icon, Icons},
    label,
    purpose::purpose,
    sheet::{self, Ruled},
    view::{Projector, Shape, Window},
};
use crate::{
    cargo::Cargo, lander::SmoothPose, mission::AppState, sites::SITE_RADIUS, terrain::Terrain,
};

const SIZE: Vec2 = Vec2::new(122.0, 44.0);

/// Height above a site at which its label hangs, in metres.
const LABEL_HEIGHT: f32 = 9.0;

/// Height above a site where the line from its label ends, in metres.
const LEADER_HEIGHT: f32 = 2.5;

/// Label of a site, and the parts of it that change.
#[derive(Component)]
struct Marker {
    site: usize,
    rows: [Entity; 2],
    icon: Entity,
    name: Entity,
    arrow: Entity,
    distance: Entity,
    leader: Entity,
}

/// Side of the view behind which a site lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// Shows the labels while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (respawn, place, describe)
            .chain()
            .after(TransformSystems::Propagate)
            .run_if(in_state(AppState::Playing)),
    );
}

// Helper functions

fn respawn(
    mut commands: Commands,
    terrain: Res<Terrain>,
    icons: Res<Icons>,
    markers: Query<Entity, With<Marker>>,
) {
    if markers.iter().count() == terrain.sites.len() {
        return;
    }
    for entity in &markers {
        commands.entity(entity).despawn();
    }
    for site in 0..terrain.sites.len() {
        spawn(&mut commands, &icons, site);
    }
}

fn spawn(commands: &mut Commands, icons: &Icons, site: usize) {
    let row = || Node {
        column_gap: px(6),
        align_items: AlignItems::Center,
        ..default()
    };
    let icon = commands.spawn(icons::node(Handle::default())).id();
    let name = commands.spawn(label("", 13.0, LINE)).id();
    let arrow = commands
        .spawn((
            icons::node(icons.get(Icon::Arrow)),
            UiTransform::default(),
            Visibility::Hidden,
        ))
        .id();
    let distance = commands.spawn(label("", 14.0, LINE)).id();
    let top = commands.spawn(row()).add_children(&[icon, name]).id();
    let bottom = commands.spawn(row()).add_children(&[arrow, distance]).id();
    let leader = commands
        .spawn((
            Ruled::Down,
            Node {
                position_type: PositionType::Absolute,
                left: px(SIZE.x / 2.0 - 1.0),
                top: px(SIZE.y - 1.0),

                ..default()
            },
            BackgroundColor(LINE),
        ))
        .id();

    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Marker {
                site,
                rows: [top, bottom],
                icon,
                name,
                arrow,
                distance,
                leader,
            },
            Node {
                position_type: PositionType::Absolute,
                width: px(SIZE.x),
                height: px(SIZE.y),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px(8)),

                ..default()
            },
            BackgroundColor(INK),
            sheet::border(),
            Visibility::Hidden,
        ))
        .add_children(&[top, bottom, leader]);
}

/// Puts every label at its site, or at the edge of the view nearest to it.
fn place(
    window: Res<Window>,
    terrain: Res<Terrain>,
    projector: Projector,
    landers: Query<&SmoothPose>,
    cargo: Query<&Cargo>,
    mut markers: Query<(&Marker, &mut Node, &mut Visibility)>,
    mut parts: Query<&mut Node, Without<Marker>>,
    mut arrows: Query<(&mut UiTransform, &mut Visibility), Without<Marker>>,
) {
    let Ok(smooth) = landers.single() else {
        for (.., mut visibility) in &mut markers {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let open = window.open;
    let first_row = first_row(*window);
    // Labels at the edges form a column, so they never cover each other.
    let mut left_rows = 0.0;
    let mut right_rows = 0.0;

    for (marker, mut node, mut visibility) in &mut markers {
        let offset = terrain
            .sites
            .get(marker.site)
            .map(|site| site.x - smooth.pose.translation.x)
            // Close by, the lamps say enough and the label would be in the way.
            .filter(|offset| offset.abs() >= SITE_RADIUS + 4.0)
            .filter(|_| purpose(marker.site, &cargo).is_some());
        let spots = offset.and_then(|_| {
            let site = terrain.sites[marker.site];
            let at = |height| projector.place(Vec3::new(site.x, site.y + height, 0.0));
            Some((at(LABEL_HEIGHT)?, at(LEADER_HEIGHT)?))
        });
        let Some((spot, foot)) = spots else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);

        let side = side(spot.x, open);
        let corner = match side {
            Some(Side::Left) => {
                left_rows += 1.0;
                Vec2::new(
                    open.min.x,
                    first_row + (left_rows - 1.0) * (SIZE.y - window.rule),
                )
            }
            Some(Side::Right) => {
                right_rows += 1.0;
                Vec2::new(
                    open.max.x - SIZE.x,
                    first_row + (right_rows - 1.0) * (SIZE.y - window.rule),
                )
            }
            None => Vec2::new(
                spot.x - SIZE.x / 2.0,
                (spot.y - SIZE.y).clamp(open.min.y + 64.0, open.max.y - 80.0),
            ),
        };
        node.left = px(corner.x);
        node.top = px(corner.y);

        // The label points outwards from the edge.
        let direction = if side == Some(Side::Right) {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        };
        for row in marker.rows {
            if let Ok(mut row) = parts.get_mut(row) {
                row.flex_direction = direction;
            }
        }
        if let Ok(mut leader) = parts.get_mut(marker.leader) {
            let length = if side.is_none() {
                (foot.y - corner.y - SIZE.y).max(0.0)
            } else {
                0.0
            };
            leader.height = px(length);
        }
        if let Ok((mut transform, mut visibility)) = arrows.get_mut(marker.arrow) {
            transform.rotation = match side {
                Some(Side::Left) => Rot2::PI,
                _ => Rot2::IDENTITY,
            };
            visibility.set_if_neq(if side.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

fn describe(
    icons: Res<Icons>,
    terrain: Res<Terrain>,
    landers: Query<&SmoothPose>,
    cargo: Query<&Cargo>,
    markers: Query<&Marker>,
    mut texts: Query<&mut Text>,
    mut pictures: Query<&mut ImageNode>,
) {
    let Ok(smooth) = landers.single() else {
        return;
    };
    for marker in &markers {
        let site = terrain.sites.get(marker.site);
        let (Some(purpose), Some(site)) = (purpose(marker.site, &cargo), site) else {
            continue;
        };
        if let Ok(mut name) = texts.get_mut(marker.name) {
            name.set_if_neq(Text::new(purpose.name()));
        }
        if let Ok(mut distance) = texts.get_mut(marker.distance) {
            let metres = (site.x - smooth.pose.translation.x).abs();
            distance.set_if_neq(Text::new(format!("{metres:.0} m")));
        }
        if let Ok(mut picture) = pictures.get_mut(marker.icon) {
            let image = icons.get(purpose.icon());
            if picture.image != image {
                picture.image = image;
            }
        }
    }
}

/// Side of the view where the label of a site at `x` has to wait.
fn side(x: f32, open: Rect) -> Option<Side> {
    if x < open.min.x + SIZE.x / 2.0 {
        Some(Side::Left)
    } else if x > open.max.x - SIZE.x / 2.0 {
        Some(Side::Right)
    } else {
        None
    }
}

/// Top of the first label at the edge, below the messages.
fn first_row(window: Window) -> f32 {
    match window.shape {
        Shape::Wide => window.screen.y * 0.31,
        Shape::Tall => window.open.min.y + 68.0,
        Shape::Low => 172.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_outside_the_view_gets_a_side() {
        let open = Rect::new(36.0, 24.0, 1416.0, 682.0);

        assert_eq!(side(-300.0, open), Some(Side::Left));
        assert_eq!(side(700.0, open), None);
        assert_eq!(side(1400.0, open), Some(Side::Right));
    }
}
