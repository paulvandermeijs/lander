//! # Cockpit
//!
//! The lit room behind the window of the cabin, with the pilot in it.

use bevy::prelude::*;

use crate::scene::{Finish, Finishes, Kit};

/// Middle of the window, above the footpads.
const WINDOW: Vec3 = Vec3::new(1.104, 4.964, 2.428);

/// How far the window is turned to the right.
const WINDOW_HEADING: f32 = 0.536;

/// Brightness of the lamp in lumen.
const LAMP: f32 = 700_000.0;

/// Adds the cockpit to the cabin, which has its middle at `cabin`. In the
/// cockpit the Z axis points out of the window.
pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    cabin: Vec3,
    meshes: &mut Assets<Mesh>,
    finishes: &Finishes,
) {
    let pose = Transform::from_translation(WINDOW - cabin)
        .with_rotation(Quat::from_rotation_y(WINDOW_HEADING));
    parent
        .spawn((Name::new("Cockpit"), pose, Visibility::default()))
        .with_children(|cockpit| {
            let mut kit = Kit::default();
            room(&mut kit);
            instruments(&mut kit);
            pilot(&mut kit);
            kit.spawn(cockpit, meshes, finishes);

            // Reaches no farther than the walls.
            cockpit.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.76, 0.48),
                    intensity: LAMP,
                    range: 2.2,
                    ..default()
                },
                Transform::from_xyz(-0.15, 0.4, -0.4),
            ));
        });
}

// Helper functions

fn slab(kit: &mut Kit, finish: Finish, center: Vec3, half: Vec3) {
    kit.rounded_box(finish, Transform::from_translation(center), half, 0.012);
}

fn room(kit: &mut Kit) {
    let white = Finish::White;
    slab(
        kit,
        white,
        Vec3::new(0.0, 0.0, -1.5),
        Vec3::new(0.9, 0.66, 0.03),
    );
    for x in [-0.87, 0.87] {
        slab(
            kit,
            white,
            Vec3::new(x, 0.0, -0.9),
            Vec3::new(0.03, 0.66, 0.6),
        );
    }
    slab(
        kit,
        white,
        Vec3::new(0.0, -0.63, -0.85),
        Vec3::new(0.87, 0.03, 0.65),
    );
    slab(
        kit,
        white,
        Vec3::new(0.0, 0.63, -1.0),
        Vec3::new(0.87, 0.03, 0.5),
    );
    slab(
        kit,
        Finish::LampWarm,
        Vec3::new(0.0, 0.59, -1.05),
        Vec3::new(0.5, 0.015, 0.12),
    );
}

/// Panels with lamps on the back and the right wall.
fn instruments(kit: &mut Kit) {
    let back = Transform::from_xyz(-0.2, 0.05, -1.47);
    let right = Transform::from_xyz(0.84, 0.12, -0.85)
        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
    for wall in [back, right] {
        let half = Vec3::new(0.34, 0.3, 0.03);
        kit.rounded_box(Finish::DarkPanel, wall, half, 0.012);
        let lamps = [
            (-0.2, 0.18, Finish::LampGreen),
            (-0.08, 0.18, Finish::LampAmber),
            (0.04, 0.18, Finish::LampGreen),
            (-0.2, 0.04, Finish::LampWhite),
            (0.18, 0.1, Finish::LampAmber),
        ];
        for (x, y, lamp) in lamps {
            kit.ball(lamp, wall * Vec3::new(x, y, 0.035), 0.016);
        }
    }
}

/// Head and shoulders in a space suit, facing the camera.
fn pilot(kit: &mut Kit) {
    let head = Vec3::new(0.27, -0.02, -0.56);
    let ahead = Quat::from_rotation_y(-WINDOW_HEADING) * Vec3::Z;
    kit.ball(Finish::White, head, 0.19);
    kit.ball(Finish::Glass, head + ahead * 0.065, 0.15);
    let collar = Transform::from_translation(head - Vec3::Y * 0.18);
    kit.hoop(Finish::Steel, collar, 0.13, 0.03);
    let shoulders = Transform::from_translation(head - Vec3::Y * 0.41)
        .with_rotation(Quat::from_rotation_y(-WINDOW_HEADING));
    kit.rounded_box(Finish::White, shoulders, Vec3::new(0.33, 0.2, 0.18), 0.17);
}
