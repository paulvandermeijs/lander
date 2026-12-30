//! # Outpost
//!
//! Buildings at the base and the lamps around every landing site.

mod cabins;
mod domes;
mod shared;
mod supplies;

use bevy::prelude::*;

use super::{Finish, Finishes, Kit, kit::BULB};
use crate::{
    sites::{SITE_RADIUS, Site, SiteKind},
    terrain::{SectorEntity, SectorSystems, Terrain},
};

/// Builds the sites whenever another sector starts.
pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, build.in_set(SectorSystems::Build));
}

// Helper functions

fn build(
    mut commands: Commands,
    terrain: Res<Terrain>,
    finishes: Res<Finishes>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for site in &terrain.sites {
        let mut kit = Kit::default();
        let lamps = landing_lamps(&mut kit, &terrain, site);
        if site.kind == SiteKind::Base {
            habitat(&mut kit, &terrain, site);
        }

        let color = match site.kind {
            SiteKind::Base => Color::srgb(0.45, 1.0, 0.68),
            SiteKind::Cargo => Color::srgb(1.0, 0.62, 0.25),
        };
        commands
            .spawn((
                Name::new("Site"),
                SectorEntity,
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                kit.spawn(parent, &mut meshes, &finishes);
                for lamp in lamps {
                    parent.spawn((
                        PointLight {
                            color,
                            intensity: 160_000.0,
                            range: 14.0,
                            radius: 0.1,
                            ..default()
                        },
                        Transform::from_translation(lamp + Vec3::Y * 0.35),
                    ));
                }
            });
    }
}

/// Posts at the corners of the landing area. Returns where they shine.
fn landing_lamps(kit: &mut Kit, terrain: &Terrain, site: &Site) -> Vec<Vec3> {
    let glow = match site.kind {
        SiteKind::Base => Finish::LampGreen,
        SiteKind::Cargo => Finish::LampAmber,
    };
    let reach = SITE_RADIUS - 1.0;

    let mut lights = Vec::new();
    for (x, z) in [
        (-1.0, 3.4),
        (1.0, 3.4),
        (-1.0, -5.5),
        (1.0, -5.5),
        (0.0, -6.5),
    ] {
        let x = site.x + x * reach;
        let foot = Vec3::new(x, terrain.height(x, z), z);
        let post = Transform::from_translation(foot);
        kit.lathe(
            Finish::DarkPanel,
            post,
            &[(0.2, 0.0), (0.16, 0.08), (0.05, 0.1)],
            24,
        );
        kit.tube(
            Finish::Aluminium,
            foot,
            foot + Vec3::Y * 0.5,
            (0.04, 0.03),
            16,
        );
        let bulb = Transform::from_translation(foot + Vec3::Y * 0.5);
        kit.lathe(glow, bulb, &BULB, 20);
        lights.push(foot + Vec3::Y * 0.5);
    }
    lights.truncate(4);
    lights
}

/// Domes and round cabins on the right, tanks and solar arrays on the left.
fn habitat(kit: &mut Kit, terrain: &Terrain, site: &Site) {
    let ground = |x: f32, z: f32| {
        let x = site.x + x;
        Vec3::new(x, terrain.height(x, z), z)
    };

    let main = ground(11.7, -19.5);
    let cabin = ground(20.4, -18.8).with_y(main.y + 3.8);
    // The tunnel takes the place of the last window.
    domes::dome(kit, main, (4.5, 4.3), -2..=1);
    domes::airlock(kit, main + Vec3::new(-1.4, 1.35, 0.0), 6.3);
    domes::dome(kit, ground(-9.6, -20.0), (3.1, 2.9), -1..=1);
    cabins::cabin(kit, &ground, cabin, 2.6);
    cabins::cabin(kit, &ground, cabin + Vec3::new(7.8, 0.0, 0.6), 2.2);
    // The tunnels run on inside the round walls, so no end stays open.
    let door = cabin - Vec3::Y * 0.6;
    shared::tunnel(kit, door.with_x(main.x), door, 0.85);
    shared::tunnel(kit, door, door + Vec3::X * 7.8, 0.85);

    supplies::tanks(kit, &ground);
    for (x, z) in [(-14.2, -25.0), (-26.0, -19.0)] {
        supplies::solar_disc(kit, ground(x, z));
    }
    shared::mast(kit, ground(5.2, -21.5), 11.0);
    shared::rack(kit, &ground, terrain.sites.len() - 1);
}
