//! # Textures
//!
//! Images that are computed at startup, so the game ships without assets.

use std::f32::consts::{PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};
use rand::{RngExt, SeedableRng, rngs::SmallRng};

const FOIL_SIZE: usize = 1024;

/// How abruptly one facet of foil turns into the next.
const FOLD_SHARPNESS: f32 = 7.0;

/// A tileable normal map of taut foil: broad facets with softly rounded folds.
pub fn crumpled_foil(strength: f32) -> Image {
    let mut rng = SmallRng::seed_from_u64(1969);
    let layers = [(5, 1.0), (11, 0.4)].map(|(cells, weight)| {
        let facets = (0..cells * cells)
            .map(|_| {
                let center = Vec2::new(rng.random(), rng.random());
                let angle = rng.random_range(0.0..TAU);
                let slope = Vec2::from_angle(angle) * rng.random_range(0.15..1.0_f32);
                (center, slope * weight)
            })
            .collect();
        Facets { cells, facets }
    });

    let normals = (0..FOIL_SIZE * FOIL_SIZE)
        .map(|index| {
            let u = (index % FOIL_SIZE) as f32 / FOIL_SIZE as f32;
            let v = (index / FOIL_SIZE) as f32 / FOIL_SIZE as f32;
            let slope: Vec2 = layers.iter().map(|layer| layer.slope(u, v)).sum();
            (slope * strength).extend(1.0).normalize()
        })
        .collect();

    normal_map_with_mips(normals, FOIL_SIZE)
}

/// A soft round spot for particles.
pub fn soft_spot() -> Image {
    const SIZE: usize = 64;
    let data = (0..SIZE * SIZE)
        .flat_map(|index| {
            let x = (index % SIZE) as f32 + 0.5;
            let y = (index / SIZE) as f32 + 0.5;
            let half = SIZE as f32 / 2.0;
            let distance = Vec2::new(x - half, y - half).length() / half;
            let alpha = (1.0 - distance).clamp(0.0, 1.0).powi(2);
            [255, 255, 255, (alpha * 255.0) as u8]
        })
        .collect();
    image_2d(SIZE, SIZE, data, TextureFormat::Rgba8UnormSrgb)
}

/// The surroundings as reflected by the lander and as fill light in shadows:
/// black sky above sunlit regolith. `sun` points towards the sun.
pub fn lunar_surroundings(sun: Vec3) -> Image {
    const SIZE: usize = 128;
    let noise = Fbm::<Perlin>::new(11).set_octaves(4);
    let mut data = Vec::with_capacity(SIZE * SIZE * 6 * 8);
    for face in 0..6 {
        for row in 0..SIZE {
            for column in 0..SIZE {
                let u = (column as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
                let v = (row as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
                let direction = cube_direction(face, u, v).normalize();
                let color = surroundings_color(direction, sun, &noise);
                for channel in [color.x, color.y, color.z, 1.0] {
                    data.extend(half_float(channel).to_le_bytes());
                }
            }
        }
    }

    let size = Extent3d {
        width: SIZE as u32,
        height: SIZE as u32,
        depth_or_array_layers: 6,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::all(),
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

/// The Earth with oceans, continents, ice and clouds.
pub fn earth() -> Image {
    const WIDTH: usize = 1024;
    const HEIGHT: usize = 512;
    let land = Fbm::<Perlin>::new(1972).set_octaves(7);
    let clouds = Fbm::<Perlin>::new(1968).set_octaves(7);

    let data = (0..WIDTH * HEIGHT)
        .flat_map(|index| {
            let longitude = (index % WIDTH) as f32 / WIDTH as f32 * TAU;
            let latitude = (0.5 - (index / WIDTH) as f32 / HEIGHT as f32) * PI;
            let (sin, cos) = longitude.sin_cos();
            let point = Vec3::new(cos * latitude.cos(), latitude.sin(), sin * latitude.cos());
            let color = Color::from(earth_color(point, &land, &clouds)).to_srgba();
            let [red, green, blue, _] = color.to_u8_array();
            [red, green, blue, 255]
        })
        .collect();
    image_2d(WIDTH, HEIGHT, data, TextureFormat::Rgba8UnormSrgb)
}

/// Adds a full mip chain to a loaded image with four bytes per pixel, which
/// keeps it from flickering in the distance.
pub fn add_mips(image: &mut Image) {
    let Some(mut chain) = image.data.take() else {
        return;
    };
    let mut size = image.size();
    let mut start = 0;
    let mut levels = 1;
    while size.min_element() > 1 {
        let half = size / 2;
        let level = halved(&chain[start..], size.x as usize, half);
        start = chain.len();
        chain.extend(level);
        size = half;
        levels += 1;
    }
    image.data = Some(chain);
    image.texture_descriptor.mip_level_count = levels;
}

// Helper functions

/// Averages every two by two pixels of an image that is `width` pixels wide.
fn halved(pixels: &[u8], width: usize, half: UVec2) -> Vec<u8> {
    let [columns, rows] = half.to_array().map(|side| side as usize);
    let mut level = Vec::with_capacity(columns * rows * 4);
    for row in 0..rows {
        for column in 0..columns {
            let corner = (row * 2 * width + column * 2) * 4;
            for channel in corner..corner + 4 {
                let below = channel + width * 4;
                let sum = [channel, channel + 4, below, below + 4]
                    .map(|index| u16::from(pixels[index]))
                    .iter()
                    .sum::<u16>();
                level.push(((sum + 2) / 4) as u8);
            }
        }
    }
    level
}

struct Facets {
    cells: usize,
    facets: Vec<(Vec2, Vec2)>,
}

impl Facets {
    /// Slope at a point, wrapping around the edges. Neighbouring facets blend
    /// into each other, so the folds between them are round.
    fn slope(&self, u: f32, v: f32) -> Vec2 {
        let cells = self.cells as f32;
        let point = Vec2::new(u, v) * cells;
        let home = point.floor();
        let mut total = 0.0;
        let mut slope = Vec2::ZERO;
        for offset_x in -2_i8..=2 {
            for offset_y in -2_i8..=2 {
                let cell = home + Vec2::new(f32::from(offset_x), f32::from(offset_y));
                let column = cell.x.rem_euclid(cells) as usize % self.cells;
                let row = cell.y.rem_euclid(cells) as usize % self.cells;
                let (center, facet_slope) = self.facets[row * self.cells + column];
                let distance = (cell + center).distance_squared(point);
                let weight = (-FOLD_SHARPNESS * distance).exp();
                total += weight;
                slope += facet_slope * weight;
            }
        }
        slope / total.max(f32::MIN_POSITIVE)
    }
}

fn surroundings_color(direction: Vec3, sun: Vec3, noise: &Fbm<Perlin>) -> Vec3 {
    let ground = Vec3::new(1.0, 0.97, 0.92);
    let ridge =
        0.05 * noise.get([f64::from(direction.x) * 3.0, f64::from(direction.z) * 3.0]) as f32;
    let above = direction.y - 0.03 - ridge;
    if above > 0.0 {
        return Vec3::splat(0.004);
    }

    // Project onto the ground for patches of light and shadow.
    let spot = Vec2::new(direction.x, direction.z) / (0.12 - direction.y) * 2.0;
    let patches = noise.get([f64::from(spot.x), f64::from(spot.y)]) as f32;
    let patches = (0.75 + patches * 1.5).clamp(0.08, 1.4);
    // Regolith looks brightest when the sun is behind the viewer.
    let facing = direction.with_y(0.0).normalize_or_zero();
    let towards_sun = facing.dot(sun.with_y(0.0).normalize_or_zero());
    let phase = 0.75 - 0.45 * towards_sun;
    ground * patches * phase
}

fn earth_color(point: Vec3, land: &Fbm<Perlin>, clouds: &Fbm<Perlin>) -> LinearRgba {
    let sample = |noise: &Fbm<Perlin>, scale: f32, offset: f32| {
        let point = point * scale + offset;
        noise.get([f64::from(point.x), f64::from(point.y), f64::from(point.z)]) as f32
    };
    let ocean = Vec3::new(0.008, 0.03, 0.1);
    let forest = Vec3::new(0.05, 0.075, 0.025);
    let desert = Vec3::new(0.26, 0.16, 0.075);

    let elevation = sample(land, 1.5, 3.0);
    let dryness = (sample(land, 2.6, 20.0) + 0.5 - point.y.abs() * 0.5).clamp(0.0, 1.0);
    let mut color = if elevation > 0.03 {
        forest.lerp(desert, dryness)
    } else {
        ocean
    };
    if point.y.abs() + sample(land, 4.0, 7.0) * 0.12 > 0.88 {
        color = Vec3::splat(0.75);
    }

    // Stretch the clouds along the latitudes and swirl them a little.
    let swirl = sample(clouds, 1.8, 40.0) * 1.2;
    let sky = Vec3::new(point.x + swirl, point.y * 2.4, point.z - swirl) * 2.0;
    let cover = clouds.get([f64::from(sky.x), f64::from(sky.y), f64::from(sky.z)]) as f32;
    let cover = ((cover + 0.08) * 3.0).clamp(0.0, 1.0);
    let color = color.lerp(Vec3::splat(0.82), cover);
    LinearRgba::rgb(color.x, color.y, color.z)
}

pub(crate) fn cube_direction(face: usize, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    }
}

/// Converts a small positive number to IEEE half precision.
pub(crate) fn half_float(value: f32) -> u16 {
    let bits = value.max(0.0).to_bits();
    let exponent = (bits >> 23).cast_signed() - 112;
    if exponent <= 0 {
        return 0;
    }
    let mantissa = (bits >> 13) & 0x3FF;
    (((exponent.min(30).cast_unsigned()) << 10) | mantissa) as u16
}

fn image_2d(width: usize, height: usize, data: Vec<u8>, format: TextureFormat) -> Image {
    let size = Extent3d {
        width: width as u32,
        height: height as u32,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Packs normals with a full mip chain, which keeps distant foil from
/// flickering.
fn normal_map_with_mips(mut normals: Vec<Vec3>, size: usize) -> Image {
    let encode = |normals: &[Vec3]| -> Vec<u8> {
        normals
            .iter()
            .flat_map(|normal| {
                let [x, y, z] = (*normal * 127.5 + 127.5)
                    .to_array()
                    .map(|value| value as u8);
                [x, y, z, 255]
            })
            .collect()
    };

    let mut image = image_2d(size, size, encode(&normals), TextureFormat::Rgba8Unorm);
    let mut chain = encode(&normals);
    let mut levels = 1;
    let mut size = size;
    while size > 1 {
        let half = size / 2;
        normals = (0..half * half)
            .map(|index| {
                let corner = (index / half) * 2 * size + (index % half) * 2;
                let sum = normals[corner]
                    + normals[corner + 1]
                    + normals[corner + size]
                    + normals[corner + size + 1];
                sum.normalize_or(Vec3::Z)
            })
            .collect();
        chain.extend(encode(&normals));
        levels += 1;
        size = half;
    }

    image.data = Some(chain);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mips_average_the_pixels_down_to_one() {
        let data = [0, 100, 200, 100].map(|value| [value; 4]).concat();
        let mut image = image_2d(2, 2, data, TextureFormat::Rgba8Unorm);

        add_mips(&mut image);

        assert_eq!(image.texture_descriptor.mip_level_count, 2);
        assert_eq!(image.data.unwrap()[16..], [100; 4]);
    }

    #[test]
    fn half_float_matches_known_values() {
        assert_eq!(half_float(1.0), 0x3C00);
        assert_eq!(half_float(0.5), 0x3800);
        assert_eq!(half_float(0.0), 0);
    }
}
