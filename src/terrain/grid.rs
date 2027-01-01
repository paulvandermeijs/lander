//! # Terrain grid
//!
//! Samples the height function on a grid that is fine around the flight plane
//! and grows coarser towards the horizon, then cuts it into patches.

use bevy::prelude::*;

use super::Terrain;

/// Grid spacing around the flight plane in metres.
const FINE_STEP: f32 = 0.5;

/// Columns per patch, which keeps patches small enough to cull.
const PATCH_COLUMNS: usize = 64;

/// Half the depth of the strip the lander can collide with.
const COLLISION_DEPTH: f32 = 12.0;

/// A piece of ground as an indexed triangle mesh.
pub struct Patch {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

/// Patches for rendering, from the foreground to the horizon.
pub fn visible_patches(terrain: &Terrain) -> Vec<Patch> {
    let columns = graded_axis(
        -terrain.half_width - 60.0,
        terrain.half_width + 60.0,
        2600.0,
        2600.0,
        1.09,
    );
    let rows = graded_axis(-16.0, 18.0, 2600.0, 110.0, 1.05);
    build_patches(terrain, Terrain::soil, &columns, &rows)
}

/// Patches for physics, limited to a strip around the flight plane.
pub fn collision_patches(terrain: &Terrain) -> Vec<Patch> {
    let reach = terrain.half_width + 60.0;
    let columns = even_axis(-reach, reach);
    let rows = even_axis(-COLLISION_DEPTH, COLLISION_DEPTH);
    build_patches(terrain, Terrain::height, &columns, &rows)
}

// Helper functions

/// Which height of the terrain ends up in the grid.
type Level = fn(&Terrain, f32, f32) -> f32;

fn even_axis(start: f32, end: f32) -> Vec<f32> {
    let steps = ((end - start) / FINE_STEP).ceil() as usize;
    (0..=steps)
        .map(|step| start + step as f32 * FINE_STEP)
        .collect()
}

/// Even spacing between `start` and `end`, growing by `growth` per step for
/// `before` and `after` metres on either side.
fn graded_axis(start: f32, end: f32, before: f32, after: f32, growth: f32) -> Vec<f32> {
    let center = even_axis(start, end);
    let last = center[center.len() - 1];
    let mut axis: Vec<f32> = growing_steps(before, growth)
        .iter()
        .rev()
        .map(|distance| start - distance)
        .collect();
    axis.extend(center);
    axis.extend(
        growing_steps(after, growth)
            .iter()
            .map(|distance| last + distance),
    );
    axis
}

fn growing_steps(reach: f32, growth: f32) -> Vec<f32> {
    let mut step = FINE_STEP;
    let mut distance = 0.0;
    let mut steps = Vec::new();
    while distance < reach {
        step *= growth;
        distance += step;
        steps.push(distance);
    }
    steps
}

fn build_patches(terrain: &Terrain, level: Level, columns: &[f32], rows: &[f32]) -> Vec<Patch> {
    let starts: Vec<usize> = (0..columns.len() - 1).step_by(PATCH_COLUMNS).collect();
    // Browsers offer no threads.
    if cfg!(target_arch = "wasm32") {
        return starts
            .iter()
            .map(|&start| build_patch_from(terrain, level, columns, rows, start))
            .collect();
    }

    let workers = std::thread::available_parallelism().map_or(4, usize::from);
    let share = starts.len().div_ceil(workers);

    std::thread::scope(|scope| {
        let workers: Vec<_> = starts
            .chunks(share)
            .map(|starts| {
                scope.spawn(move || {
                    starts
                        .iter()
                        .map(|&start| build_patch_from(terrain, level, columns, rows, start))
                        .collect::<Vec<_>>()
                })
            })
            .collect();

        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("terrain worker doesn't panic"))
            .collect()
    })
}

fn build_patch_from(
    terrain: &Terrain,
    level: Level,
    columns: &[f32],
    rows: &[f32],
    start: usize,
) -> Patch {
    let end = (start + PATCH_COLUMNS + 1).min(columns.len());
    build_patch(terrain, level, &columns[start..end], rows)
}

fn build_patch(terrain: &Terrain, level: Level, columns: &[f32], rows: &[f32]) -> Patch {
    let mut positions = Vec::with_capacity(columns.len() * rows.len());
    let mut normals = Vec::with_capacity(columns.len() * rows.len());

    for (row, &z) in rows.iter().enumerate() {
        let spacing = (z - rows[row.saturating_sub(1)]).max(FINE_STEP);
        for &x in columns {
            positions.push(Vec3::new(x, level(terrain, x, z), z));
            normals.push(terrain.normal(x, z, spacing * 0.7));
        }
    }

    let width = columns.len() as u32;
    let triangles = (0..rows.len() as u32 - 1)
        .flat_map(|row| (0..width - 1).map(move |column| row * width + column))
        .flat_map(|corner| {
            [
                [corner, corner + width, corner + 1],
                [corner + 1, corner + width, corner + width + 1],
            ]
        })
        .collect();

    Patch {
        positions,
        normals,
        triangles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangles_face_upwards() {
        let terrain = Terrain::new(1);
        let patches = collision_patches(&terrain);

        for patch in &patches {
            for [a, b, c] in &patch.triangles {
                let [a, b, c] = [a, b, c].map(|index| patch.positions[*index as usize]);
                assert!((b - a).cross(c - a).y > 0.0);
            }
        }
    }

    #[test]
    fn graded_axis_only_ever_increases() {
        let axis = graded_axis(-5.0, 5.0, 100.0, 50.0, 1.1);

        assert!(axis.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
