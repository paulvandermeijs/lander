//! # Sites
//!
//! Places where the lander can touch down: the base and the cargo sites.

use bevy::math::Vec2;
use rand::{RngExt, SeedableRng, rngs::SmallRng};

/// Distance from the centre within which a touchdown counts for a site.
pub const SITE_RADIUS: f32 = 9.0;

/// Smallest distance between two sites.
pub const MIN_SPACING: f32 = 58.0;

/// Half the width of the concrete slab at the base.
pub const SLAB_HALF_WIDTH: f32 = 10.5;

/// Edges of the slab behind and in front of the flight plane.
pub const SLAB_BACK: f32 = -9.0;
pub const SLAB_FRONT: f32 = 7.0;

/// How much is cut off at the corners of the slab.
pub const SLAB_CORNER: f32 = 2.8;

/// Height of the slab above the soil around it.
pub const SLAB_RISE: f32 = 0.18;

/// Front and back of the levelled yard for the buildings of the base.
const YARD: (f32, f32) = (-12.0, -42.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteKind {
    Base,
    Cargo,
}

/// A flat spot in the terrain, centred on the flight plane.
#[derive(Debug, Clone, Copy)]
pub struct Site {
    pub kind: SiteKind,
    pub x: f32,
    /// Level of the landing area, filled in by the terrain.
    pub y: f32,
    /// Half the width of the yard behind the landing area, zero without one.
    pub yard: f32,
}

impl Site {
    /// Whether a lander at `x` stands on this site.
    pub fn contains(&self, x: f32) -> bool {
        (x - self.x).abs() <= SITE_RADIUS
    }

    /// Level of the soil, which is below the slab at the base.
    pub fn soil(&self) -> f32 {
        match self.kind {
            SiteKind::Base => self.y - SLAB_RISE,
            SiteKind::Cargo => self.y,
        }
    }

    /// Whether a point lies on the slab, which only the base has.
    pub fn has_slab_at(&self, x: f32, z: f32) -> bool {
        let aside = SLAB_HALF_WIDTH - (x - self.x).abs();
        let inside = (z - SLAB_BACK).min(SLAB_FRONT - z);
        self.kind == SiteKind::Base
            && aside >= 0.0
            && inside >= 0.0
            && aside + inside >= SLAB_CORNER
    }

    /// Distance from a point to the yard, zero inside. Counts more on the
    /// side of the flight plane, where the land keeps its shape.
    pub fn distance_to_yard(&self, x: f32, z: f32) -> f32 {
        if self.yard <= 0.0 {
            return f32::INFINITY;
        }
        let aside = ((x - self.x).abs() - self.yard).max(0.0);
        let (front, back) = YARD;
        let across = ((z - front) * 1.2).max(back - z).max(0.0);
        Vec2::new(aside, across).length()
    }

    /// Radius of the levelled ground around the landing area.
    pub fn flat_radius(&self) -> f32 {
        match self.kind {
            SiteKind::Base => 22.0,
            SiteKind::Cargo => 10.0,
        }
    }
}

/// Half the width of the playable area of a sector.
pub fn half_width(sector: u32) -> f32 {
    (150.0 + 35.0 * sector as f32).min(330.0)
}

/// Number of cargo sites in a sector.
pub fn cargo_count(sector: u32) -> usize {
    (2 + sector as usize).min(7)
}

/// Half the width of the yard of the base, which grows along with the base.
pub fn yard_half_width(sector: u32) -> f32 {
    match sector {
        0 | 1 => 27.0,
        2 | 3 => 36.0,
        _ => 43.0,
    }
}

/// Lays out a sector. The base always comes first and lies near the middle.
pub fn layout(sector: u32) -> Vec<Site> {
    let mut rng = SmallRng::seed_from_u64(0xA11 + u64::from(sector) * 7919);
    let half_width = half_width(sector) - 20.0;
    let count = cargo_count(sector) + 1;

    // Spread the sites over the room that is left after the spacing, so any
    // combination of random numbers gives a valid layout.
    let slack = half_width * 2.0 - MIN_SPACING * (count - 1) as f32;
    let mut places: Vec<f32> = (0..count).map(|_| rng.random_range(0.0..slack)).collect();
    places.sort_by(f32::total_cmp);
    let mut places: Vec<f32> = places
        .into_iter()
        .enumerate()
        .map(|(index, place)| place + MIN_SPACING * index as f32 - half_width)
        .collect();
    places.sort_by(|a, b| a.abs().total_cmp(&b.abs()));

    places
        .into_iter()
        .enumerate()
        .map(|(index, x)| {
            let kind = if index == 0 {
                SiteKind::Base
            } else {
                SiteKind::Cargo
            };
            let yard = match kind {
                SiteKind::Base => yard_half_width(sector),
                SiteKind::Cargo => 0.0,
            };
            Site {
                kind,
                x,
                y: 0.0,
                yard,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_starts_with_the_base_and_holds_every_cargo_site() {
        for sector in 1..20 {
            let sites = layout(sector);

            assert_eq!(sites[0].kind, SiteKind::Base);
            assert_eq!(sites.len(), cargo_count(sector) + 1);
        }
    }

    #[test]
    fn sites_keep_their_distance_and_stay_inside_the_sector() {
        for sector in 1..40 {
            let mut places: Vec<f32> = layout(sector).iter().map(|site| site.x).collect();
            places.sort_by(f32::total_cmp);

            assert!(
                places
                    .windows(2)
                    .all(|pair| pair[1] - pair[0] > MIN_SPACING - 0.1)
            );
            assert!(places.iter().all(|x| x.abs() < half_width(sector)));
        }
    }

    #[test]
    fn layout_is_the_same_every_time() {
        let first: Vec<f32> = layout(3).iter().map(|site| site.x).collect();
        let second: Vec<f32> = layout(3).iter().map(|site| site.x).collect();

        assert_eq!(first, second);
    }
}
