//! # Outpost
//!
//! Buildings at the base and the lamps around every landing site.

mod base;

use bevy::prelude::*;

use super::{Finish, Finishes, Kit, kit::BULB, props::Props};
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
    props: Res<Props>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for site in &terrain.sites {
        let mut kit = Kit::default();
        let lamps = landing_lamps(&mut kit, &terrain, site);
        let mut buildings = Vec::new();
        if site.kind == SiteKind::Base {
            base::beacon(&mut kit, &terrain, site);
            buildings = base::props(&terrain, site);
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
                for (prop, pose) in buildings {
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
