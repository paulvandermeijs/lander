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

/// Cells along a side, a power of two. `regolith.wesl` has the same number.
const SIZE: i32 = 1024;

/// Places in the sequence of random numbers that don't overlap.
const PLACES: i32 = 17;
const KINDS: i32 = -91;

/// Textures with four random numbers for every cell.
#[derive(Resource, Clone)]
pub struct SoilTables {
    /// Heights at the four corners of a cell.
    pub heights: Handle<Image>,
    /// Place of a crater within its cell, its rarity and its size.
    pub pits: Handle<Image>,
}

/// Prepares the tables before the ground is built.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, create);
}

// Helper functions

fn create(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let heights = table(|x, y| {
        let corners = [(0, 0), (1, 0), (0, 1), (1, 1)];
        corners.map(|(right, down)| random(x + right, y + down)[0])
    });
    let pits = table(|x, y| {
        let [across, along] = random(x + PLACES, y + PLACES);
        let [rarity, size] = random(x + KINDS, y + KINDS);
        [across, along, rarity, size]
    });
    commands.insert_resource(SoilTables {
        heights: images.add(heights),
        pits: images.add(pits),
    });
}

/// A table of which the entries count from the origin in both directions. The
/// negative cells are in the second half, where the shader finds them.
fn table(numbers: impl Fn(i32, i32) -> [f32; 4]) -> Image {
    let cell = |index: i32| (index + SIZE / 2) % SIZE - SIZE / 2;
    let data = (0..SIZE)
        .flat_map(|row| (0..SIZE).map(move |column| (cell(column), cell(row))))
        .flat_map(|(x, y)| numbers(x, y))
        .flat_map(|number| half_float(number).to_le_bytes())
        .collect();
    let size = Extent3d {
        width: SIZE.unsigned_abs(),
        height: SIZE.unsigned_abs(),
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    )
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
        let image = table(|x, y| [x.max(0) as f32, (-x).max(0) as f32, y.max(0) as f32, 0.0]);

        let data = image.data.unwrap();
        let entry = |column: usize| &data[column * 8..column * 8 + 4];
        assert_eq!(entry(1), [0x00, 0x3C, 0, 0]);
        assert_eq!(entry(1023), [0, 0, 0x00, 0x3C]);
    }

    #[test]
    fn random_numbers_stay_below_one() {
        for cell in -50..50 {
            let numbers = random(cell, cell * 3);
            assert!(numbers.iter().all(|number| (0.0..1.0).contains(number)));
        }
    }
}
