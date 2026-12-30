//! # Kit
//!
//! A small construction kit for procedural models. Shapes are collected per
//! finish, so a complete model needs only one mesh for each material.

mod round;

use std::{collections::BTreeMap, f32::consts::TAU};

use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};

use super::{Finish, Finishes};

/// Outline of a round bulb.
pub const BULB: [(f32, f32); 7] = [
    (0.05, 0.0),
    (0.085, 0.035),
    (0.1, 0.085),
    (0.09, 0.13),
    (0.065, 0.162),
    (0.035, 0.18),
    (0.0, 0.186),
];

/// Parts of one model, sorted by finish.
#[derive(Default)]
pub struct Kit {
    shapes: BTreeMap<Finish, Shape>,
}

#[derive(Default)]
struct Shape {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
}

impl Kit {
    /// A round bar or cone between two points.
    pub fn tube(&mut self, finish: Finish, from: Vec3, to: Vec3, radii: (f32, f32), sides: usize) {
        let axis = to - from;
        let length = axis.length();
        if length < 1e-5 {
            return;
        }
        let pose = Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis / length));
        self.lathe(finish, pose, &[(radii.0, 0.0), (radii.1, length)], sides);
    }

    /// A tube with flat ends.
    pub fn capped_tube(&mut self, finish: Finish, from: Vec3, to: Vec3, radius: f32, sides: usize) {
        let axis = to - from;
        let length = axis.length();
        let pose = Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis.normalize_or_zero()));
        let outline = [(0.0, 0.0), (radius, 0.0), (radius, length), (0.0, length)];
        self.lathe(finish, pose, &outline, sides);
    }

    /// Turns an outline of `(radius, height)` points around the local Y axis.
    /// An outline that runs upwards faces outwards.
    pub fn lathe(&mut self, finish: Finish, pose: Transform, outline: &[(f32, f32)], sides: usize) {
        let around = |side: usize| {
            let angle = side as f32 / sides as f32 * TAU;
            Vec3::new(angle.sin(), 0.0, angle.cos())
        };

        // One texture scale for the whole outline keeps the segments connected.
        let widest = outline.iter().map(|point| point.0).fold(0.0, f32::max);
        let arc = widest * TAU / sides as f32;
        let mut from = 0.0;

        for pair in outline.windows(2) {
            let [(low_radius, low), (high_radius, high)] = [pair[0], pair[1]];
            let to = from + Vec2::new(high - low, high_radius - low_radius).length();
            let slope = Vec2::new(high - low, low_radius - high_radius).normalize_or_zero();
            for side in 0..sides {
                let [left, right] = [around(side), around(side + 1)];
                let point = |spoke: Vec3, radius: f32, height: f32| {
                    pose * (spoke * radius + Vec3::Y * height)
                };
                let normal = |spoke: Vec3| pose.rotation * (spoke * slope.x + Vec3::Y * slope.y);
                let positions = [
                    point(left, low_radius, low),
                    point(right, low_radius, low),
                    point(right, high_radius, high),
                    point(left, high_radius, high),
                ];
                let normals = [normal(left), normal(right), normal(right), normal(left)];
                let [u, next_u] = [side as f32 * arc, (side + 1) as f32 * arc];
                let uvs = [
                    Vec2::new(u, from),
                    Vec2::new(next_u, from),
                    Vec2::new(next_u, to),
                    Vec2::new(u, to),
                ];

                let shape = self.shapes.entry(finish).or_default();
                for index in [0, 1, 2, 0, 2, 3] {
                    shape.positions.push(positions[index]);
                    shape.normals.push(normals[index]);
                    shape.uvs.push(uvs[index]);
                }
            }
            from = to;
        }
    }

    #[cfg(test)]
    pub fn uses(&self, finish: Finish) -> bool {
        self.shapes.contains_key(&finish)
    }

    /// Adds the finished model as children of `parent`.
    pub fn spawn(
        self,
        parent: &mut ChildSpawnerCommands,
        meshes: &mut Assets<Mesh>,
        finishes: &Finishes,
    ) {
        for (finish, shape) in self.shapes {
            let mesh = meshes.add(shape.into_mesh());
            let material = MeshMaterial3d(finishes.get(finish));
            let mut child = parent.spawn((Mesh3d(mesh), material));
            if finish.glows() {
                child.insert(NotShadowCaster);
            }
        }
    }
}

impl Shape {
    fn into_mesh(self) -> Mesh {
        let shape = self.without_empty_triangles();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shape.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, shape.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shape.uvs);

        // Without tangents a model only misses its normal map.
        mesh.clone().with_generated_tangents().unwrap_or(mesh)
    }

    /// Drops the triangles without a surface at the tips of round shapes.
    /// They are invisible, but take the tangents seconds to work out.
    fn without_empty_triangles(self) -> Self {
        let mut shape = Self::default();
        let corners = self.positions.as_chunks::<3>().0.iter();
        let normals = self.normals.as_chunks::<3>().0.iter();
        let uvs = self.uvs.as_chunks::<3>().0.iter();
        for ((corners, normals), uvs) in corners.zip(normals).zip(uvs) {
            let [a, b, c] = *corners;
            if a == b || b == c || c == a {
                continue;
            }
            shape.positions.extend(corners);
            shape.normals.extend(normals);
            shape.uvs.extend(uvs);
        }
        shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cones_lose_the_empty_triangles_at_their_tip() {
        let mut kit = Kit::default();
        let outline = [(1.0, 0.0), (0.0, 1.0)];

        kit.lathe(Finish::PolishedGold, Transform::IDENTITY, &outline, 12);

        let shape = kit.shapes.remove(&Finish::PolishedGold).unwrap();
        assert_eq!(shape.positions.len(), 12 * 6);
        assert_eq!(shape.without_empty_triangles().positions.len(), 12 * 3);
    }
}
