//! # Environment light
//!
//! Blurs the surroundings for diffuse light and rough reflections. The engine
//! does this with compute shaders, which WebGL 2 doesn't have.

use bevy::{
    asset::RenderAssetUsages,
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

use crate::scene::textures::{cube_direction, half_float};

/// Width of a face in the diffuse map, which has no detail at all.
const DIFFUSE_SIZE: usize = 8;

/// Width of a face in the copy that the blurred levels are made from.
const SOURCE_SIZE: usize = 16;

/// Below this alignment a texel hardly adds to a reflection.
const LEAST_WEIGHT: f32 = 1e-3;

/// The colours around a point as six square faces of linear light.
#[derive(Debug, Clone)]
pub struct Cube {
    size: usize,
    texels: Vec<Vec3>,
}

impl Cube {
    /// Reads the largest level of an `Rgba16Float` cube map.
    pub fn from_image(image: &Image) -> Option<Self> {
        let size = image.texture_descriptor.size.width as usize;
        let data = image.data.as_ref()?;
        let texels = data
            .as_chunks::<8>()
            .0
            .iter()
            .take(size * size * 6)
            .map(|texel| {
                let channel =
                    |index: usize| from_half(u16::from_le_bytes([texel[index], texel[index + 1]]));
                Vec3::new(channel(0), channel(2), channel(4))
            })
            .collect();
        Some(Self { size, texels })
    }

    /// The same colours with half the width and height.
    fn halved(&self) -> Self {
        let size = self.size / 2;
        let texels = (0..size * size * 6)
            .map(|index| {
                let (face, row, column) = locate(index, size);
                let corner = (face * self.size + row * 2) * self.size + column * 2;
                let sum = self.texels[corner]
                    + self.texels[corner + 1]
                    + self.texels[corner + self.size]
                    + self.texels[corner + self.size + 1];
                sum / 4.0
            })
            .collect();
        Self { size, texels }
    }

    /// Directions of all texels with the share of the sphere they cover.
    fn directions(size: usize) -> impl Iterator<Item = (Vec3, f32)> {
        (0..size * size * 6).map(move |index| {
            let (face, row, column) = locate(index, size);
            let coordinate = |place: usize| (place as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let direction = cube_direction(face, coordinate(column), coordinate(row));
            let share = direction.length_squared().powf(-1.5);
            (direction.normalize(), share)
        })
    }

    /// Averages the colours around every direction. `weight` gets the cosine
    /// of the angle to a texel.
    fn blurred(&self, size: usize, weight: impl Fn(f32) -> f32) -> Self {
        let source: Vec<(Vec3, f32, Vec3)> = Self::directions(self.size)
            .zip(&self.texels)
            .map(|((direction, share), color)| (direction, share, *color))
            .collect();
        let texels = Self::directions(size)
            .map(|(towards, _)| {
                let mut sum = Vec3::ZERO;
                let mut total = 0.0;
                for (direction, share, color) in &source {
                    let weight = weight(towards.dot(*direction)) * share;
                    if weight > 0.0 {
                        sum += *color * weight;
                        total += weight;
                    }
                }
                sum / total.max(f32::MIN_POSITIVE)
            })
            .collect();
        Self { size, texels }
    }
}

/// Light on a matt surface facing each direction.
pub fn diffuse(surroundings: &Cube) -> Cube {
    shrunk(surroundings).blurred(DIFFUSE_SIZE, |cosine| cosine.max(0.0))
}

/// Reflections from mirror-like to rough, each half the size of the previous.
pub fn specular(surroundings: &Cube) -> Vec<Cube> {
    let count = surroundings.size.ilog2() + 1;
    let source = shrunk(surroundings);
    let mut sharp = surroundings.clone();
    let mut levels = vec![sharp.clone()];
    for level in 1..count {
        sharp = sharp.halved();
        let roughness = level as f32 / (count - 1) as f32;
        let alpha = roughness * roughness;
        // The first levels blur less than the source copy can show.
        let blurred = if sharp.size > SOURCE_SIZE {
            sharp.clone()
        } else {
            source.blurred(sharp.size, |cosine| reflection_weight(cosine, alpha))
        };
        levels.push(blurred);
    }
    levels
}

/// Replaces the light that needs compute shaders by light filtered here.
pub fn filter(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    lights: Query<(Entity, &GeneratedEnvironmentMapLight), Without<EnvironmentMapLight>>,
) {
    for (entity, light) in &lights {
        let Some(surroundings) = images
            .get(&light.environment_map)
            .and_then(Cube::from_image)
        else {
            continue;
        };
        let diffuse_map = images.add(cube_image(&[diffuse(&surroundings)]));
        let specular_map = images.add(cube_image(&specular(&surroundings)));
        commands.entity(entity).insert(EnvironmentMapLight {
            diffuse_map,
            specular_map,
            intensity: light.intensity,
            rotation: light.rotation,
            affects_lightmapped_mesh_diffuse: light.affects_lightmapped_mesh_diffuse,
        });
    }
}

// Helper functions

fn locate(index: usize, size: usize) -> (usize, usize, usize) {
    (index / (size * size), index / size % size, index % size)
}

fn shrunk(cube: &Cube) -> Cube {
    let mut cube = cube.clone();
    while cube.size > SOURCE_SIZE {
        cube = cube.halved();
    }
    cube
}

/// How much light from an angle to the mirror direction ends up in a
/// reflection: the GGX distribution, seen straight on.
fn reflection_weight(cosine: f32, alpha: f32) -> f32 {
    if cosine <= 0.0 {
        return 0.0;
    }
    // Half vector between the view, which is the mirror direction, and the light.
    let half_squared = f32::midpoint(1.0, cosine);
    let spread = half_squared * (alpha * alpha - 1.0) + 1.0;
    let distribution = (alpha / spread).powi(2);
    let weight = distribution * cosine;
    if weight * alpha * alpha < LEAST_WEIGHT * LEAST_WEIGHT {
        0.0
    } else {
        weight
    }
}

/// Packs the levels of a cube map, face by face.
fn cube_image(levels: &[Cube]) -> Image {
    let mut data = Vec::new();
    for face in 0..6 {
        for level in levels {
            let area = level.size * level.size;
            for color in &level.texels[face * area..(face + 1) * area] {
                for channel in [color.x, color.y, color.z, 1.0] {
                    data.extend(half_float(channel).to_le_bytes());
                }
            }
        }
    }

    let size = levels[0].size as u32;
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

/// Converts a positive number from IEEE half precision.
fn from_half(bits: u16) -> f32 {
    let exponent = i32::from(bits >> 10 & 0x1F);
    if exponent == 0 {
        return 0.0;
    }
    let mantissa = f32::from(bits & 0x3FF) / 1024.0 + 1.0;
    mantissa * 2.0_f32.powi(exponent - 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(color: impl Fn(Vec3) -> f32) -> Cube {
        let texels = Cube::directions(32)
            .map(|(direction, _)| Vec3::splat(color(direction)))
            .collect();
        Cube { size: 32, texels }
    }

    #[test]
    fn half_precision_survives_a_round_trip() {
        for value in [0.0, 0.25, 1.0, 1.5, 900.0] {
            assert!((from_half(half_float(value)) - value).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn even_surroundings_stay_even() {
        let surroundings = cube(|_| 0.5);

        let mut results = specular(&surroundings);
        results.push(diffuse(&surroundings));

        for result in results {
            assert!(
                result
                    .texels
                    .iter()
                    .all(|color| (color.x - 0.5).abs() < 1e-3)
            );
        }
    }

    #[test]
    fn surfaces_facing_the_lit_ground_are_brighter() {
        let light = diffuse(&cube(|direction| if direction.y < 0.0 { 1.0 } else { 0.0 }));

        let area = DIFFUSE_SIZE * DIFFUSE_SIZE;
        let middle = area / 2 + DIFFUSE_SIZE / 2;
        let up = light.texels[2 * area + middle].x;
        let down = light.texels[3 * area + middle].x;
        assert!(down > 0.9);
        assert!(up < 0.1);
    }
}
