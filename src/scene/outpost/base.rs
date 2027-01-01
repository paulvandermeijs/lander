//! # Base
//!
//! The domes, the round cabins and everything around them.

use bevy::prelude::*;

use crate::{
    cargo::{RACK_DEPTH, RACK_HEIGHT, RACK_SPACING, RACK_START},
    scene::{
        Finish, Kit,
        props::{Prop, facing},
    },
    sites::Site,
    terrain::Terrain,
};

/// Direction in which the solar arrays face, roughly towards the sun of the
/// first sector.
const SUNNY: f32 = 0.72;

const CABIN_SIZE: f32 = 6.4;

/// Middle of the docking collar of a cabin of size 1: its distance to the middle
/// of the cabin and its height.
const COLLAR: Vec2 = Vec2::new(0.5, 0.591);

/// Height of the axis of the tunnel at size 1.
const TUNNEL_AXIS: f32 = 0.136;
const TUNNEL_SIZE: f32 = 4.7;

const MAST_SIZE: f32 = 11.5;

/// Size of the pallets and the height of their deck at size 1.
const PALLET_SIZE: f32 = 1.86;
const PALLET_DECK: f32 = 0.17;

/// Where everything at the base stands.
pub(super) fn props(terrain: &Terrain, site: &Site) -> Vec<(Prop, Transform)> {
    let ground = |x: f32, z: f32| {
        let x = site.x + x;
        Vec3::new(x, terrain.height(x, z), z)
    };

    let dome = ground(11.7, -19.5);
    let near = ground(21.9, -19.5);
    let collar = near + Vec3::new(-COLLAR.x, COLLAR.y, 0.0) * CABIN_SIZE;
    // The tunnel starts inside the round wall of the dome.
    let wall = (dome + Vec3::X * 3.3).with_y(collar.y);

    let mut props = vec![
        (Prop::Dome, facing(dome, 0.0, 9.6)),
        (Prop::Dome, facing(ground(-9.6, -20.0), 0.35, 6.6)),
        (Prop::Cabin, facing(near, 0.0, CABIN_SIZE)),
        (Prop::Cabin, facing(ground(-2.2, -27.0), 0.15, CABIN_SIZE)),
        (Prop::Tunnel, tunnel(wall, collar)),
        (Prop::Tanks, facing(ground(-17.6, -16.5), 0.15, 6.3)),
        (Prop::Solar, facing(ground(-14.2, -25.0), SUNNY, 6.4)),
        (Prop::Solar, facing(ground(30.0, -21.0), SUNNY, 6.4)),
        (Prop::Mast, mast(terrain, site)),
    ];
    for index in 0..terrain.sites.len() - 1 {
        let place = ground(RACK_START + index as f32 * RACK_SPACING, RACK_DEPTH);
        let place = place.with_y(site.y + RACK_HEIGHT - PALLET_DECK * PALLET_SIZE);
        props.push((Prop::Pallet, facing(place, 0.0, PALLET_SIZE)));
    }
    props
}

/// A red light on top of the tower.
pub(super) fn beacon(kit: &mut Kit, terrain: &Terrain, site: &Site) {
    let top = mast(terrain, site) * Vec3::new(0.0, 0.885, 0.0);
    kit.ball(Finish::LampRed, top, 0.14);
}

// Helper functions

fn mast(terrain: &Terrain, site: &Site) -> Transform {
    let (x, z) = (site.x + 5.2, -21.5);
    let foot = Vec3::new(x, terrain.height(x, z), z);
    facing(foot, -0.5, MAST_SIZE)
}

/// A tunnel between two points, as long as the distance between them.
fn tunnel(from: Vec3, to: Vec3) -> Transform {
    let rotation = Quat::from_rotation_arc(Vec3::Z, (to - from).normalize());
    let axis = rotation * Vec3::Y * TUNNEL_AXIS * TUNNEL_SIZE;
    Transform::from_translation(from.midpoint(to) - axis)
        .with_rotation(rotation)
        .with_scale(Vec3::new(TUNNEL_SIZE, TUNNEL_SIZE, from.distance(to)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_reaches_from_end_to_end() {
        let (from, to) = (Vec3::new(1.0, 4.0, -2.0), Vec3::new(5.0, 4.5, -2.0));

        let pose = tunnel(from, to);

        let start = pose * Vec3::new(0.0, TUNNEL_AXIS, -0.5);
        let end = pose * Vec3::new(0.0, TUNNEL_AXIS, 0.5);
        assert!(start.distance(from) < 1e-4);
        assert!(end.distance(to) < 1e-4);
    }

    #[test]
    fn crates_stand_on_the_decks_of_the_pallets() {
        let terrain = Terrain::new(1);
        let site = terrain.sites[0];

        let props = props(&terrain, &site);

        let pallets = props.iter().filter(|(prop, _)| *prop == Prop::Pallet);
        for (_, pose) in pallets {
            let deck = pose.translation.y + PALLET_DECK * PALLET_SIZE;
            assert!((deck - site.y - RACK_HEIGHT).abs() < 1e-4);
        }
    }
}
