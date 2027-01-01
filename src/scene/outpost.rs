//! # Outpost
//!
//! Buildings at the base and the lamps around every landing site.

mod base;
mod pickup;
mod slab;

use bevy::prelude::*;

use slab::Slab;

use super::{Finish, Finishes, Kit, kit::BULB, props::Props, sky};
use crate::{
    sites::{SITE_RADIUS, SLAB_BACK, SLAB_CORNER, SLAB_FRONT, SLAB_HALF_WIDTH, Site, SiteKind},
    terrain::{SectorEntity, SectorSystems, Terrain},
};

/// Builds the sites whenever another sector starts.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, slab::prepare)
        .add_systems(PreUpdate, build.in_set(SectorSystems::Build));
}

// Helper functions

/// How far solar arrays turn towards the sun. They stand with their back to the
/// mountains, so they never turn away from the viewer.
fn sunny(sector: u32) -> f32 {
    let sun = sky::sun_direction(sector);
    sun.x.atan2(sun.z).clamp(-1.0, 1.0)
}

fn build(
    mut commands: Commands,
    terrain: Res<Terrain>,
    finishes: Res<Finishes>,
    props: Res<Props>,
    slab: Res<Slab>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (index, site) in terrain.sites.iter().enumerate() {
        let mut kit = Kit::default();
        let lamps = landing_lamps(&mut kit, &terrain, site);
        let objects = match site.kind {
            SiteKind::Base => base::props(&terrain, site),
            SiteKind::Cargo => pickup::props(&terrain, site, index),
        };
        base::beacons(&mut kit, &objects);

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
                if site.kind == SiteKind::Base {
                    parent.spawn(slab.show(site));
                }
                for (prop, pose) in objects {
                    parent.spawn(props.show(prop, pose));
                }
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
    // On the slab they stand where its corners are cut off.
    let (reach, front, back, last) = match site.kind {
        SiteKind::Base => (
            SLAB_HALF_WIDTH - 0.35,
            SLAB_FRONT - SLAB_CORNER,
            SLAB_BACK + SLAB_CORNER,
            SLAB_BACK + 0.35,
        ),
        SiteKind::Cargo => (SITE_RADIUS - 1.0, 3.4, -5.5, -6.5),
    };

    let mut lights = Vec::new();
    for (x, z) in [
        (-reach, front),
        (reach, front),
        (-reach, back),
        (reach, back),
        (0.0, last),
    ] {
        let x = site.x + x;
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
