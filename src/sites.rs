//! # Sites
//!
//! Places where the lander can touch down: the base and the cargo sites.

use rand::{RngExt, SeedableRng, rngs::SmallRng};

/// Distance from the centre within which a touchdown counts for a site.
pub const SITE_RADIUS: f32 = 9.0;

/// Smallest distance between two sites.
pub const MIN_SPACING: f32 = 58.0;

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
    /// Ground level, filled in by the terrain.
    pub y: f32,
}

impl Site {
    /// Whether a lander at `x` stands on this site.
    pub fn contains(&self, x: f32) -> bool {
        (x - self.x).abs() <= SITE_RADIUS
    }

    /// Radius of the levelled ground, wider at the base for its buildings.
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
            Site { kind, x, y: 0.0 }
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
