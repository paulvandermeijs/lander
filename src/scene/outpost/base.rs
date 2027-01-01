//! # Base
//!
//! The habitats on their scaffolding and everything around them.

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

/// Height of the axis of the corridor and its width, at size 1.
const CORRIDOR_AXIS: f32 = 0.305;
const CORRIDOR_WIDTH: f32 = 0.24;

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

    // Both ends of the corridor are inside the hulls.
    let habitat = ground(-9.5, -21.0);
    let hub = ground(12.5, -22.0);
    let corridor = (hub - Vec3::X * 4.2, habitat + Vec3::new(3.0, 0.0, -0.5));

    let mut props = vec![
        (Prop::Habitat, facing(habitat, 0.6, 12.5)),
        (Prop::Hub, facing(hub, 0.0, 15.0)),
        (
            Prop::Corridor,
            corridor_between(corridor.0, corridor.1, 4.1),
        ),
        (Prop::Tanks, facing(ground(-19.3, -17.5), -0.55, 7.4)),
        (Prop::Tower, facing(ground(21.5, -31.0), 0.2, 15.5)),
        (Prop::Container, facing(ground(25.0, -16.0), -0.25, 8.4)),
        (Prop::Solar, facing(ground(-17.5, -29.0), SUNNY, 8.0)),
        (Prop::Solar, facing(ground(32.5, -25.0), SUNNY, 8.0)),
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
    let (x, z) = (site.x + 1.5, -27.0);
    let foot = Vec3::new(x, terrain.height(x, z), z);
    facing(foot, -0.5, MAST_SIZE)
}

/// A corridor between two points on the ground, with its axis `height` above
/// the first one.
fn corridor_between(from: Vec3, to: Vec3, height: f32) -> Transform {
    let along = (to - from).with_y(0.0);
    let rise = height / CORRIDOR_AXIS;
    let width = height * 0.65 / CORRIDOR_WIDTH;
    Transform::from_translation(from.midpoint(to).with_y(from.y))
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, along.normalize()))
        .with_scale(Vec3::new(width, rise, along.length()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corridor_reaches_from_end_to_end() {
        let (from, to) = (Vec3::new(1.0, 4.0, -2.0), Vec3::new(9.0, 4.5, -3.0));

        let pose = corridor_between(from, to, 3.0);

        let start = pose * Vec3::new(0.0, CORRIDOR_AXIS, -0.5);
        let end = pose * Vec3::new(0.0, CORRIDOR_AXIS, 0.5);
        assert!(start.distance(from + Vec3::Y * 3.0) < 1e-4);
        assert!(end.distance(to.with_y(from.y) + Vec3::Y * 3.0) < 1e-4);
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
