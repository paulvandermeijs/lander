//! # Map
//!
//! A cross-section of the whole sector, with the base, the cargo that is still
//! waiting and the lander.

mod section;

use bevy::prelude::*;

use super::{
    INK, LINE,
    icons::{self, Icon, Icons},
    instrument::Cell,
    label,
    purpose::purpose,
    sheet::Ruled,
};
use crate::{
    cargo::Cargo,
    lander::{SmoothPose, tilt},
    mission::AppState,
    terrain::Terrain,
};

/// Share of the height that the ground may take. The rest is for flying.
const GROUND_SHARE: f32 = 0.5;

/// Room for the signs of the sites above the ground.
const SIGN_HEIGHT: f32 = 34.0;

/// Distance between sites below which there is no room for their names.
const NAME_WIDTH: f32 = 30.0;

/// Distance to the lander within which a sign makes room for it.
const CLEARANCE: f32 = 13.0;

/// The panel with the map.
#[derive(Component)]
struct Map;

/// Everything on the map that belongs to one drawing of the terrain.
#[derive(Component)]
struct Drawn;

#[derive(Component)]
struct Sign(usize);

/// The lander on the map.
#[derive(Component)]
struct Ship;

/// The line that marks where the lander is.
#[derive(Component)]
struct Position;

/// From metres in the world to units on the map.
#[derive(Component, Clone, Copy)]
struct Projection {
    size: Vec2,
    half_width: f32,
    lowest: f32,
    /// Units per metre of height.
    rise: f32,
}

impl Projection {
    fn new(terrain: &Terrain, size: Vec2) -> Self {
        let half_width = terrain.half_width;
        let (lowest, highest) = section::profile(terrain, half_width)
            .map(|point| point.y)
            .fold((f32::MAX, f32::MIN), |(low, high), y| {
                (low.min(y), high.max(y))
            });
        let lowest = lowest - (highest - lowest) * 0.2;
        let rise = size.y * GROUND_SHARE / (highest - lowest).max(1.0);
        Self {
            size,
            half_width,
            lowest,
            rise,
        }
    }

    fn place(&self, x: f32, y: f32) -> Vec2 {
        let across = (x + self.half_width) / (2.0 * self.half_width);
        Vec2::new(
            across * self.size.x,
            self.size.y - (y - self.lowest) * self.rise,
        )
    }
}

/// Keeps the map up to date while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (draw, update_signs, update_ship)
            .chain()
            .after(bevy::ui::UiSystems::PostLayout)
            .run_if(in_state(AppState::Playing)),
    );
}

/// Adds the map as a cell of a table.
pub fn spawn(parent: &mut ChildSpawnerCommands, cell: Cell) {
    parent.spawn((
        Map,
        Node {
            width: cell.width,
            flex_grow: cell.grow,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(INK),
    ));
}

// Helper functions

/// Draws the terrain when it is new or when the map changes size.
fn draw(
    mut commands: Commands,
    terrain: Res<Terrain>,
    icons: Res<Icons>,
    mut images: ResMut<Assets<Image>>,
    maps: Query<(Entity, &ComputedNode, Option<&Projection>), With<Map>>,
    drawn: Query<Entity, With<Drawn>>,
) {
    let Ok((map, node, projection)) = maps.single() else {
        return;
    };
    let size = node.size() * node.inverse_scale_factor();
    let is_current = projection.is_some_and(|current| current.size.distance(size) < 0.5);
    if size.min_element() < 1.0 || (is_current && !terrain.is_changed()) {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }

    let projection = Projection::new(&terrain, size);
    let detail = node.size().x / size.x;
    let picture = images.add(section::draw(&terrain, projection, detail));
    let spacing = projection.size.x / (2.0 * projection.half_width) * crate::sites::MIN_SPACING;
    commands
        .entity(map)
        .insert(projection)
        .with_children(|map| {
            map.spawn((Drawn, ImageNode::new(picture), whole()));
            for (index, site) in terrain.sites.iter().enumerate() {
                let spot = projection.place(site.x, site.y);
                sign(map, index, spot, spacing >= NAME_WIDTH);
            }
            map.spawn((
                Drawn,
                Position,
                Ruled::Down,
                Node {
                    position_type: PositionType::Absolute,
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(LINE.with_alpha(0.45)),
            ));
            map.spawn((
                Drawn,
                Ship,
                icons::node(icons.get(Icon::Lander)),
                UiTransform::default(),
            ));
        });
}

fn whole() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

fn sign(map: &mut ChildSpawnerCommands, site: usize, spot: Vec2, named: bool) {
    const WIDTH: f32 = 48.0;
    map.spawn((
        Drawn,
        Sign(site),
        Node {
            position_type: PositionType::Absolute,
            left: px(spot.x - WIDTH / 2.0),
            top: px(spot.y - SIGN_HEIGHT - 10.0),
            width: px(WIDTH),
            height: px(SIGN_HEIGHT + 8.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::End,
            ..default()
        },
        Visibility::Hidden,
    ))
    .with_children(|sign| {
        let name = if named { 12.0 } else { 0.0 };
        sign.spawn(label("", name, LINE));
        sign.spawn(icons::node(Handle::default()));
        sign.spawn((
            Ruled::Down,
            Node {
                height: px(9),
                ..default()
            },
            BackgroundColor(LINE),
        ));
    });
}

fn update_signs(
    icons: Res<Icons>,
    cargo: Query<&Cargo>,
    landers: Query<&SmoothPose>,
    maps: Query<&Projection, With<Map>>,
    terrain: Res<Terrain>,
    mut signs: Query<(&Sign, &Children, &mut Visibility)>,
    mut names: Query<&mut Text>,
    mut pictures: Query<&mut ImageNode>,
) {
    let Ok(projection) = maps.single() else {
        return;
    };
    let ship = landers.single().ok().map(|smooth| {
        let position = smooth.pose.translation;
        projection.place(position.x, position.y)
    });
    for (Sign(site), children, mut visibility) in &mut signs {
        let spot = terrain
            .sites
            .get(*site)
            .map(|site| projection.place(site.x, site.y));
        let (Some(purpose), Some(spot)) = (purpose(*site, &cargo), spot) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let covers_ship = ship.is_some_and(|ship| {
            (ship.x - spot.x).abs() < CLEARANCE && ship.y > spot.y - SIGN_HEIGHT - 20.0
        });
        visibility.set_if_neq(if covers_ship {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        for child in children {
            if let Ok(mut name) = names.get_mut(*child) {
                name.set_if_neq(Text::new(purpose.short_name()));
            }
            if let Ok(mut picture) = pictures.get_mut(*child) {
                let image = icons.get(purpose.icon());
                if picture.image != image {
                    picture.image = image;
                }
            }
        }
    }
}

fn update_ship(
    landers: Query<&SmoothPose>,
    maps: Query<&Projection, With<Map>>,
    mut ships: Query<(&mut Node, &mut UiTransform, &mut Visibility), With<Ship>>,
    mut positions: Query<(&mut Node, &mut Visibility), (With<Position>, Without<Ship>)>,
) {
    let (Ok(smooth), Ok(projection)) = (landers.single(), maps.single()) else {
        // Nothing to show between a crash and the next lander.
        for (.., mut visibility) in &mut ships {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for (_, mut visibility) in &mut positions {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let pose = smooth.pose;
    let spot = projection.place(pose.translation.x, pose.translation.y);
    let spot = spot.max(Vec2::splat(icons::SIZE / 2.0));
    for (mut node, mut transform, mut visibility) in &mut ships {
        visibility.set_if_neq(Visibility::Inherited);
        node.position_type = PositionType::Absolute;
        node.left = px(spot.x - icons::SIZE / 2.0);
        node.top = px(spot.y - icons::SIZE / 2.0);
        transform.rotation = Rot2::radians(-tilt(pose.rotation));
    }
    for (mut node, mut visibility) in &mut positions {
        visibility.set_if_neq(Visibility::Inherited);
        node.left = px(spot.x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_and_sites_fit_on_the_map() {
        let size = Vec2::new(400.0, 100.0);
        for sector in 1..8 {
            let terrain = Terrain::new(sector);
            let projection = Projection::new(&terrain, size);

            for site in &terrain.sites {
                let spot = projection.place(site.x, site.y);

                assert!((0.0..size.x).contains(&spot.x));
                assert!(spot.y >= size.y * (1.0 - GROUND_SHARE) - 1.0);
                assert!(spot.y < size.y);
            }
        }
    }
}
