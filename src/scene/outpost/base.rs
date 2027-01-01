//! # Base
//!
//! The habitats on their scaffolding and everything around them.

mod plan;

use bevy::prelude::*;

use super::sunny;
use crate::{
    cargo::{RACK_DEPTH, RACK_HEIGHT, RACK_SPACING, RACK_START},
    scene::{
        Finish, Kit,
        props::{Prop, facing},
    },
    sites::Site,
    terrain::Terrain,
};

/// Height of the axis of the corridor and its width, at size 1.
const CORRIDOR_AXIS: f32 = 0.305;
const CORRIDOR_WIDTH: f32 = 0.24;

/// Height of the axis of a corridor above the ground.
const CORRIDOR_HEIGHT: f32 = 4.9;

/// Size of the pallets and the height of their deck at size 1.
const PALLET_SIZE: f32 = 1.86;
const PALLET_DECK: f32 = 0.17;

/// Where everything at the base stands.
pub(super) fn props(terrain: &Terrain, site: &Site) -> Vec<(Prop, Transform)> {
    let ground = |place: Vec2| {
        let x = site.x + place.x;
        Vec3::new(x, terrain.soil(x, place.y), place.y)
    };
    let sector = terrain.sector;

    let buildings = plan::buildings(sector).map(|(prop, place, turn)| {
        let turn = if prop == Prop::Solar {
            sunny(sector)
        } else {
            turn
        };
        (prop, facing(ground(place), turn, plan::size(prop)))
    });
    let corridors = plan::corridors(sector).map(|(start, end)| {
        let pose = corridor_between(ground(start), ground(end), CORRIDOR_HEIGHT);
        (Prop::Corridor, pose)
    });
    let pallets = (0..terrain.sites.len() - 1).map(|index| {
        let place = Vec3::new(
            site.x + RACK_START + index as f32 * RACK_SPACING,
            site.soil() + RACK_HEIGHT - PALLET_DECK * PALLET_SIZE,
            RACK_DEPTH,
        );
        (Prop::Pallet, facing(place, 0.0, PALLET_SIZE))
    });
    buildings.chain(corridors).chain(pallets).collect()
}

/// A red light on top of every mast.
pub(super) fn beacons(kit: &mut Kit, props: &[(Prop, Transform)]) {
    for (_, mast) in props.iter().filter(|(prop, _)| *prop == Prop::Mast) {
        kit.ball(Finish::LampRed, *mast * Vec3::new(0.0, 0.885, 0.0), 0.14);
    }
}

// Helper functions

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
            assert!((deck - site.soil() - RACK_HEIGHT).abs() < 1e-4);
        }
    }
}
