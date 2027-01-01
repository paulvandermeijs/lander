//! # Soil table
//!
//! Random numbers for the pattern of the soil. Looking them up costs the
//! graphics chip far less than computing them for every pixel.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::textures::half_float;

/// Cells along a side, powers of two. `regolith.wesl` has the same numbers.
const HEIGHTS: i32 = 1024;
const PITS: i32 = 512;

/// Share of the cells that have a crater, for every kind of pattern.
const DENSITIES: [f32; 4] = [0.2, 0.28, 0.3, 0.45];

/// Radii from the middle of a crater to where its apron ends, with some margin.
const APRON: f32 = 1.92;

/// Places in the sequence of random numbers that don't overlap.
const PLACES: i32 = 17;
const KINDS: i32 = -91;

/// Textures with four numbers for every cell.
#[derive(Resource, Clone)]
pub struct SoilTables {
    /// Heights at the four corners of a cell.
    pub heights: Handle<Image>,
    /// Place of a crater within its cell and its radius.
    pub pits: Handle<Image>,
    /// Which neighbours have a crater that reaches a quarter of a cell, for every
    /// density.
    pub reaches: Handle<Image>,
}

/// Prepares the tables before the ground is built.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, create);
}

// Helper functions

fn create(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let heights = table(HEIGHTS, TextureFormat::Rgba16Float, |x, y| {
        let corners = [(0, 0), (1, 0), (0, 1), (1, 1)];
        corners.map(|(right, down)| half_float(random(x + right, y + down)[0]))
    });
    let pits = table(PITS, TextureFormat::Rgba16Float, |x, y| {
        let pit = Pit::of(x, y);
        [pit.place.x, pit.place.y, pit.radius, 0.0].map(half_float)
    });
    let reaches = table(PITS * 2, TextureFormat::Rgba16Uint, reaching);
    commands.insert_resource(SoilTables {
        heights: images.add(heights),
        pits: images.add(pits),
        reaches: images.add(reaches),
    });
}

/// The crater that a cell may have.
struct Pit {
    place: Vec2,
    radius: f32,
    /// The cell has a crater in patterns that are at least this dense.
    rarity: f32,
}

impl Pit {
    fn of(x: i32, y: i32) -> Self {
        let (x, y) = (wrapped(x, PITS), wrapped(y, PITS));
        let [rarity, size] = random(x + KINDS, y + KINDS);
        Self {
            place: random(x + PLACES, y + PLACES).into(),
            radius: 0.12 + 0.26 * size * size,
            rarity,
        }
    }
}

/// A bit for each of the nine cells around a quarter of a cell, set if its crater
/// reaches the quarter.
fn reaching(column: i32, row: i32) -> [u16; 4] {
    let (x, y) = (column.div_euclid(2), row.div_euclid(2));
    let corner = vec2(column.rem_euclid(2) as f32, row.rem_euclid(2) as f32) / 2.0;
    let quarter = Rect::from_corners(corner, corner + 0.5);

    let mut bits = [0; 4];
    for index in 0..9 {
        let (right, down) = (index % 3 - 1, index / 3 - 1);
        let pit = Pit::of(x + right, y + down);
        let middle = vec2(right as f32, down as f32) + pit.place;
        let nearest = middle.clamp(quarter.min, quarter.max);
        if middle.distance(nearest) > pit.radius * APRON {
            continue;
        }
        for (bits, density) in bits.iter_mut().zip(DENSITIES) {
            if pit.rarity <= density {
                *bits |= 1 << index;
            }
        }
    }
    bits
}

/// A table of which the entries count from the origin in both directions. The
/// negative cells are in the second half, where the shader finds them.
fn table(size: i32, format: TextureFormat, numbers: impl Fn(i32, i32) -> [u16; 4]) -> Image {
    let data = (0..size)
        .flat_map(|row| (0..size).map(move |column| (wrapped(column, size), wrapped(row, size))))
        .flat_map(|(x, y)| numbers(x, y))
        .flat_map(u16::to_le_bytes)
        .collect();
    let extent = Extent3d {
        width: size.unsigned_abs(),
        height: size.unsigned_abs(),
        depth_or_array_layers: 1,
    };
    Image::new(
        extent,
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The cell nearest to the origin with the same entry in a table.
fn wrapped(cell: i32, size: i32) -> i32 {
    (cell + size / 2).rem_euclid(size) - size / 2
}

/// Two random numbers from 0 to 1 that belong to a cell.
fn random(x: i32, y: i32) -> [f32; 2] {
    let column = x.cast_unsigned().wrapping_mul(1_597_334_677);
    let row = y.cast_unsigned().wrapping_mul(3_812_015_801);
    let first = (column ^ row).wrapping_mul(1_597_334_677);
    let mixed = (first ^ (first >> 15)).wrapping_mul(2_246_822_519);
    let second = (mixed ^ (mixed >> 13)).wrapping_mul(3_266_489_917);
    [first, second].map(|bits| (bits >> 8) as f32 / 16_777_216.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_wraps_around_at_negative_cells() {
        let image = table(8, TextureFormat::Rgba16Uint, |x, y| {
            [x, -x, y, -y].map(|cell| cell.max(0).unsigned_abs() as u16)
        });

        let data = image.data.unwrap();
        let entry = |column: usize| &data[column * 8..column * 8 + 4];
        assert_eq!(entry(1), [1, 0, 0, 0]);
        assert_eq!(entry(7), [0, 0, 1, 0]);
    }

    #[test]
    fn denser_patterns_keep_the_craters_of_sparser_ones() {
        for column in -40..40 {
            let bits = reaching(column, 3);
            assert!(bits.windows(2).all(|pair| pair[0] & pair[1] == pair[0]));
        }
    }

    #[test]
    fn a_crater_reaches_the_quarter_it_lies_in() {
        for cell in -20..20 {
            let pit = Pit::of(cell, 5);
            let quarter = (pit.place * 2.0).as_ivec2();
            let bits = reaching(cell * 2 + quarter.x, 10 + quarter.y);
            assert_eq!(bits[3] & 1 << 4 != 0, pit.rarity <= DENSITIES[3]);
        }
    }

    #[test]
    fn random_numbers_stay_below_one() {
        for cell in -50..50 {
            let numbers = random(cell, cell * 3);
            assert!(numbers.iter().all(|number| (0.0..1.0).contains(number)));
        }
    }
}
