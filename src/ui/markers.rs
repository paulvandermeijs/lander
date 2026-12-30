//! # Site markers
//!
//! Labels that point to cargo and to the base, also when they are out of view.

use bevy::prelude::*;

use super::{CAUTION, DANGER, GOOD, TEXT, label};
use crate::{
    cargo::{Cargo, CargoState, Grade},
    lander::SmoothPose,
    mission::AppState,
    scene::FlightCamera,
    sites::SITE_RADIUS,
    terrain::Terrain,
};

/// Space between a marker and the edge of the screen.
const MARGIN: f32 = 74.0;

const WIDTH: f32 = 120.0;

const ROW_HEIGHT: f32 = 46.0;

/// Marker of the site with this index.
#[derive(Component)]
struct Marker(usize);

/// Shows the markers while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (respawn, update)
            .chain()
            .after(TransformSystems::Propagate)
            .run_if(in_state(AppState::Playing)),
    );
}

// Helper functions

fn respawn(mut commands: Commands, terrain: Res<Terrain>, markers: Query<Entity, With<Marker>>) {
    if markers.iter().count() == terrain.sites.len() {
        return;
    }
    for entity in &markers {
        commands.entity(entity).despawn();
    }
    for site in 0..terrain.sites.len() {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Marker(site),
            label("", 13.0, TEXT),
            TextLayout::justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                width: px(WIDTH),
                ..default()
            },
            Visibility::Hidden,
        ));
    }
}

fn update(
    terrain: Res<Terrain>,
    scale: Res<UiScale>,
    landers: Query<&SmoothPose>,
    cargo: Query<&Cargo>,
    cameras: Query<(&Camera, &Transform), With<FlightCamera>>,
    mut markers: Query<(
        &Marker,
        &mut Node,
        &mut Text,
        &mut TextColor,
        &mut Visibility,
    )>,
) {
    let (Ok(smooth), Ok((camera, transform))) = (landers.single(), cameras.single()) else {
        for (.., mut visibility) in &mut markers {
            *visibility = Visibility::Hidden;
        }
        return;
    };
    let Some(screen) = camera.logical_viewport_size() else {
        return;
    };
    // Nodes are placed in interface units, which may be scaled.
    let screen = screen / scale.0;
    let camera_pose = GlobalTransform::from(*transform);
    // Markers at the edges form a column, so they never cover each other.
    let mut left_rows = 0.0;
    let mut right_rows = 0.0;

    for (marker, mut node, mut text, mut color, mut visibility) in &mut markers {
        let Some((title, shade)) = describe(marker.0, &cargo) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let Some(site) = terrain.sites.get(marker.0) else {
            continue;
        };

        let offset = site.x - smooth.pose.translation.x;
        // Close by, the lamps say enough and the label would be in the way.
        if offset.abs() < SITE_RADIUS + 4.0 {
            *visibility = Visibility::Hidden;
            continue;
        }

        let anchor = Vec3::new(site.x, site.y + 9.0, 0.0);
        let Ok(spot) = camera.world_to_viewport(&camera_pose, anchor) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let spot = spot / scale.0;
        let beyond_left = spot.x < MARGIN;
        let beyond_right = spot.x > screen.x - MARGIN;
        let distance = offset.abs();
        let value = if beyond_left {
            format!("{title}\n< {distance:.0} m")
        } else if beyond_right {
            format!("{title}\n{distance:.0} m >")
        } else {
            format!("{title}\n{distance:.0} m\nv")
        };

        let x = spot.x.clamp(MARGIN, screen.x - MARGIN);
        let y = if beyond_left {
            left_rows += 1.0;
            screen.y * 0.3 + left_rows * ROW_HEIGHT
        } else if beyond_right {
            right_rows += 1.0;
            screen.y * 0.3 + right_rows * ROW_HEIGHT
        } else {
            spot.y.clamp(150.0, screen.y - 190.0)
        };
        node.left = px(x - WIDTH / 2.0);
        node.top = px(y - 44.0);
        text.set_if_neq(Text::new(value));
        color.set_if_neq(TextColor(shade));
        *visibility = Visibility::Inherited;
    }
}

/// Text and colour of a marker, or nothing when there is no reason to go.
fn describe(site: usize, cargo: &Query<&Cargo>) -> Option<(String, Color)> {
    if site == 0 {
        return Some(("BASE".into(), GOOD));
    }

    let waiting = cargo
        .iter()
        .find(|cargo| cargo.site == site && cargo.state == CargoState::Waiting)?;
    let shade = match waiting.grade {
        Grade::Supplies => TEXT,
        Grade::Instruments => CAUTION,
        Grade::Samples => DANGER,
    };
    Some((format!("CARGO {}", waiting.grade.value()), shade))
}
