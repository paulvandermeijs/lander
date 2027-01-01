//! # Terrain shape
//!
//! A height function over the whole landscape. The flight plane is `z = 0`;
//! the ground stays nearly constant across it, so what the player sees in
//! profile is what the lander collides with.

use bevy::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

use crate::sites::{self, Site};

/// Crater layers as cell size and depth relative to the crater radius.
const CRATER_LAYERS: [(f32, f32); 5] = [
    (120.0, 0.16),
    (44.0, 0.2),
    (17.0, 0.24),
    (7.0, 0.26),
    (3.2, 0.24),
];

/// Craters may leave their cell by this many radii before they are cut off.
const CRATER_REACH: f32 = 2.2;

/// Width of the slope between the yard of the base and the land around it.
const YARD_SLOPE: f32 = 13.0;

/// The landscape of one sector.
#[derive(Resource, Clone)]
pub struct Terrain {
    pub sector: u32,
    pub sites: Vec<Site>,
    pub half_width: f32,
    relief: f32,
    broad: Fbm<Perlin>,
    detail: Fbm<Perlin>,
}

impl Terrain {
    /// Creates the landscape of `sector`; the same sector always looks the same.
    pub fn new(sector: u32) -> Self {
        let broad = Fbm::<Perlin>::new(sector * 31 + 5).set_octaves(4);
        let detail = Fbm::<Perlin>::new(sector * 31 + 17).set_octaves(4);
        let mut terrain = Self {
            sector,
            sites: Vec::new(),
            half_width: sites::half_width(sector),
            relief: (9.0 + 4.0 * sector as f32).min(30.0),
            broad,
            detail,
        };

        let mut sites = sites::layout(sector);
        for site in &mut sites {
            site.y = terrain.profile(site.x);
        }
        terrain.sites = sites;

        terrain
    }

    /// Height of what the lander stands on at a point: the soil or the slab.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.sites
            .iter()
            .find(|site| site.has_slab_at(x, z))
            .map_or_else(|| self.soil(x, z), |site| site.y)
    }

    /// Height of the soil at a point.
    pub fn soil(&self, x: f32, z: f32) -> f32 {
        let natural = self.natural_height(x, z);

        self.sites.iter().fold(natural, |height, site| {
            let radius = site.flat_radius();
            let distance = Vec2::new(x - site.x, z * 0.8).length();
            let around = smoothstep(radius, radius * 1.9, distance);
            let yard = smoothstep(0.0, YARD_SLOPE, site.distance_to_yard(x, z));
            let levelled = 1.0 - around.min(yard);
            let ripple = 0.06 * sample(&self.detail, x / 2.5, z / 2.5);
            height.lerp(site.soil() + ripple, levelled)
        })
    }

    /// Normal of the soil at a point, measured over `step` metres.
    pub fn normal(&self, x: f32, z: f32, step: f32) -> Vec3 {
        let dx = self.soil(x + step, z) - self.soil(x - step, z);
        let dz = self.soil(x, z + step) - self.soil(x, z - step);
        Vec3::new(-dx, 2.0 * step, -dz).normalize()
    }

    /// The site a lander at `x` stands on, if any.
    pub fn site_at(&self, x: f32) -> Option<usize> {
        self.sites.iter().position(|site| site.contains(x))
    }

    fn natural_height(&self, x: f32, z: f32) -> f32 {
        let near = self.profile(x);
        let variation =
            2.4 * sample(&self.detail, x / 34.0, z / 34.0) * smoothstep(3.0, 18.0, z.abs());
        let near = near + variation - 0.12 * (z - 8.0).max(0.0);
        let near = near.lerp(self.plains(x, z), smoothstep(16.0, 90.0, -z));

        let craters: f32 = CRATER_LAYERS
            .iter()
            .enumerate()
            .map(|(layer, &(cell, depth))| {
                crater_layer(x, z, cell, depth, layer as u32 + self.sector * 16)
            })
            .sum();

        near + craters
    }

    /// Ground height along the flight plane, before craters and sites.
    fn profile(&self, x: f32) -> f32 {
        // A bell around the zero crossings of the noise gives scattered peaks
        // with rounded tops, worn down like everything on the Moon.
        let ridge = sample(&self.detail, x / 95.0, 7.7) * 4.5;
        let ridge = (-ridge * ridge).exp() * self.relief * 0.75;
        let bumps = sample(&self.detail, x / 26.0, 3.1) * 2.6;
        self.hills(x) + ridge + bumps
    }

    fn hills(&self, x: f32) -> f32 {
        sample(&self.broad, x / 120.0, 0.37) * self.relief * 1.7
    }

    /// The land behind the flight plane. It lies lower, so the lander stands
    /// out against the sky, and rises to worn mountains far away.
    fn plains(&self, x: f32, z: f32) -> f32 {
        let rolling = sample(&self.broad, x / 210.0, z / 210.0) * 13.0 - 11.0;
        let massif = (sample(&self.broad, x / 640.0 + 9.0, z / 640.0) + 0.15).max(0.0);
        let massif = massif * 210.0 * smoothstep(300.0, 1300.0, -z);
        self.hills(x) * 0.5 + rolling + massif
    }
}

/// Smooth transition from 0 at `start` to 1 at `end`.
pub fn smoothstep(start: f32, end: f32, value: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// Helper functions

fn sample(noise: &Fbm<Perlin>, x: f32, y: f32) -> f32 {
    noise.get([f64::from(x), f64::from(y)]) as f32
}

/// Adds up the craters of one size, at most one per grid cell.
fn crater_layer(x: f32, z: f32, cell: f32, depth: f32, seed: u32) -> f32 {
    let home = Vec2::new((x / cell).floor(), (z / cell).floor());
    let mut height = 0.0;

    for offset_x in -1_i8..=1 {
        for offset_z in -1_i8..=1 {
            let corner = home + Vec2::new(f32::from(offset_x), f32::from(offset_z));
            let [u, v, size, presence] = hash(corner, seed);
            if presence > 0.6 {
                continue;
            }
            let center = (corner + Vec2::new(u, v)) * cell;
            let radius = cell * (0.1 + 0.2 * size * size);
            let distance = center.distance(Vec2::new(x, z)) / radius;
            height += crater(distance) * radius * depth * (0.5 + 0.5 * v);
        }
    }

    height
}

/// Cross-section of a crater: a bowl with a raised rim fading outwards.
fn crater(distance: f32) -> f32 {
    if distance > CRATER_REACH {
        return 0.0;
    }
    if distance > 1.0 {
        let fade = 1.0 - (distance - 1.0) / (CRATER_REACH - 1.0);
        return 0.28 * fade.powi(3);
    }

    let bowl = distance * distance;
    bowl - 1.0 + 0.28 * bowl * bowl
}

fn hash(cell: Vec2, seed: u32) -> [f32; 4] {
    let mut state = (cell.x as i32 as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((cell.y as i32 as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed.wrapping_mul(0xC2B2_AE3D));

    std::array::from_fn(|_| {
        state ^= state >> 15;
        state = state.wrapping_mul(0x2C1B_3C6D);
        state ^= state >> 12;
        state = state.wrapping_mul(0x297A_2D39);
        state ^= state >> 15;
        (state >> 8) as f32 / 16_777_216.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_are_level_enough_to_land_on() {
        for sector in 1..8 {
            let terrain = Terrain::new(sector);

            for site in &terrain.sites {
                let left = terrain.height(site.x - 4.0, 0.0);
                let right = terrain.height(site.x + 4.0, 0.0);
                assert!((left - right).abs() < 0.3, "sector {sector} at {}", site.x);
            }
        }
    }

    #[test]
    fn slab_is_flat_and_covers_the_soil() {
        for sector in 1..8 {
            let terrain = Terrain::new(sector);
            let base = terrain.sites[0];

            for (x, z) in [(0.0, 0.0), (-10.0, -4.0), (9.5, 5.0), (3.0, -8.9)] {
                let x = base.x + x;
                assert!((terrain.height(x, z) - base.y).abs() < f32::EPSILON);
                assert!(terrain.soil(x, z) < base.y - 0.05);
            }
        }
    }

    #[test]
    fn crater_has_a_floor_below_and_a_rim_above_the_surface() {
        assert!(crater(0.0) < -0.9);
        assert!(crater(1.0) > 0.2);
        assert!(crater(CRATER_REACH + 0.1).abs() < f32::EPSILON);
    }
}
