//! # Pickup points
//!
//! Some equipment behind the places where cargo waits. It only stands where
//! the ground is level, like everything else that people build.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use rand::{RngExt, SeedableRng, rngs::SmallRng, seq::SliceRandom};

use super::sunny;
use crate::{
    scene::props::{Prop, facing},
    sites::Site,
    terrain::Terrain,
};

/// Spots behind the landing area, with room for one object each.
const SPOTS: [Vec2; 6] = [
    Vec2::new(-5.8, -9.5),
    Vec2::new(6.2, -9.8),
    Vec2::new(-10.5, -10.0),
    Vec2::new(11.0, -9.0),
    Vec2::new(-1.2, -13.0),
    Vec2::new(13.0, -13.5),
];

/// Most objects at one site.
const MOST: usize = 3;

/// Half the size of the ground that an object needs.
const FOOTING: f32 = 2.2;

/// Largest difference in height under an object.
const UNEVEN: f32 = 0.3;

/// What stands at the cargo site with this `index`.
pub(super) fn props(terrain: &Terrain, site: &Site, index: usize) -> Vec<(Prop, Transform)> {
    let seed = u64::from(terrain.sector) * 101 + index as u64;
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut equipment = [(Prop::Tank, 3.4), (Prop::Locker, 4.4), (Prop::Solar, 4.6)];
    equipment.shuffle(&mut rng);
    let mut spots = SPOTS;
    spots.shuffle(&mut rng);
    let count = rng.random_range(1..=MOST);

    spots
        .into_iter()
        .map(|spot| Vec2::new(site.x + spot.x, spot.y))
        .filter(|spot| is_level(terrain, *spot))
        .zip(equipment)
        .take(count)
        .map(|(spot, (prop, size))| {
            let turn = match prop {
                Prop::Solar => sunny(terrain.sector),
                _ => rng.random_range(-0.5..0.5),
            };
            let place = Vec3::new(spot.x, lowest(terrain, spot), spot.y);
            (prop, facing(place, turn, size))
        })
        .collect()
}

// Helper functions

fn footing(terrain: &Terrain, spot: Vec2) -> impl Iterator<Item = f32> {
    let around = (0..4).map(|side| Vec2::from_angle(side as f32 * FRAC_PI_2 + 0.8) * FOOTING);
    std::iter::once(Vec2::ZERO)
        .chain(around)
        .map(move |offset| terrain.soil(spot.x + offset.x, spot.y + offset.y))
}

fn lowest(terrain: &Terrain, spot: Vec2) -> f32 {
    footing(terrain, spot).fold(f32::INFINITY, f32::min)
}

fn is_level(terrain: &Terrain, spot: Vec2) -> bool {
    let highest = footing(terrain, spot).fold(f32::NEG_INFINITY, f32::max);
    highest - lowest(terrain, spot) < UNEVEN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_stands_on_level_ground_behind_the_landing_area() {
        for sector in 1..8 {
            let terrain = Terrain::new(sector);

            for (index, site) in terrain.sites.iter().enumerate().skip(1) {
                for (_, pose) in props(&terrain, site, index) {
                    let place = pose.translation;
                    assert!(place.z < -7.0);
                    assert!(is_level(&terrain, place.xz()));
                }
            }
        }
    }

    #[test]
    fn most_sites_have_equipment() {
        let terrain = Terrain::new(4);
        let sites = terrain.sites.iter().enumerate().skip(1);

        let furnished = sites.filter(|(index, site)| !props(&terrain, site, *index).is_empty());

        assert!(furnished.count() * 2 > terrain.sites.len() - 1);
    }
}
