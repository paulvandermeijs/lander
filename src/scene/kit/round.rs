//! # Round shapes
//!
//! Tanks, bent pipes and other turned shapes, shaded smoothly along their outline.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::{Finish, Kit};

/// Bends in an outline with a smaller cosine than this keep a crisp edge.
const CREASE: f32 = 0.8;

impl Kit {
    /// Like `lathe`, but gentle bends in the outline are shaded round.
    pub fn revolve(
        &mut self,
        finish: Finish,
        pose: Transform,
        outline: &[(f32, f32)],
        sides: usize,
    ) {
        let slopes = slopes(outline);
        let widest = outline.iter().map(|point| point.0).fold(0.0, f32::max);
        let arc = widest * TAU / sides as f32;
        let mut from = 0.0;
        for (index, pair) in outline.windows(2).enumerate() {
            let [low, high] = [pair[0], pair[1]].map(Vec2::from);
            let to = from + low.distance(high);
            for side in 0..sides {
                let corner = |offset: usize, point: Vec2, slope: Vec2, along: f32| {
                    let spoke = spoke((side + offset) as f32 / sides as f32 * TAU);
                    let position = pose * (spoke * point.x + Vec3::Y * point.y);
                    let normal = pose.rotation * (spoke * slope.x + Vec3::Y * slope.y);
                    let uv = Vec2::new((side + offset) as f32 * arc, along);
                    (position, normal, uv)
                };
                let [start, end] = slopes[index];
                self.quad(
                    finish,
                    [
                        corner(0, low, start, from),
                        corner(1, low, start, from),
                        corner(1, high, end, to),
                        corner(0, high, end, to),
                    ],
                );
            }
            from = to;
        }
    }

    /// A tank with round ends around the local Y axis. `half` is half of the
    /// total length; a `half` below `radius` gives a flattened tank.
    pub fn tank(&mut self, finish: Finish, pose: Transform, radius: f32, half: f32) {
        let cap = radius.min(half);
        let mut outline = arc((radius, cap), cap - half, -FRAC_PI_2, 0.0);
        let upper = arc((radius, cap), half - cap, 0.0, FRAC_PI_2);
        let skip = usize::from(half <= radius);
        outline.extend(upper.into_iter().skip(skip));
        self.revolve(finish, pose, &outline, 48);
    }

    /// The upper half of a flattened ball, standing on the local origin.
    pub fn dome(&mut self, finish: Finish, pose: Transform, radius: f32, height: f32) {
        self.revolve(
            finish,
            pose,
            &arc((radius, height), 0.0, 0.0, FRAC_PI_2),
            72,
        );
    }

    /// A box with rounded edges and corners.
    pub fn rounded_box(&mut self, finish: Finish, pose: Transform, half: Vec3, radius: f32) {
        const STEPS: usize = 6;
        let core = half - Vec3::splat(radius);
        // Grid lines along one axis: dense in the bends, none on the flat.
        let lines = |half: f32| -> Vec<f32> {
            let bend = (0..=STEPS).map(|step| {
                let angle = step as f32 / STEPS as f32 * FRAC_PI_2 / 2.0;
                half - radius + angle.tan() * radius
            });
            let bend: Vec<f32> = bend.collect();
            let mirrored = bend.iter().rev().map(|line| -line);
            mirrored.chain(bend.iter().copied()).collect()
        };
        for normal in [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::Z,
            Vec3::NEG_Z,
        ] {
            let right = normal.any_orthonormal_vector().abs();
            let up = normal.cross(right);
            let columns = lines((half * right).element_sum().abs());
            let rows = lines((half * up).element_sum().abs());
            let corner = |u: f32, v: f32| {
                let point = normal * half + right * u + up * v;
                let inner = point.clamp(-core, core);
                let outward = (point - inner).normalize_or(normal);
                let position = pose * (inner + outward * radius);
                (position, pose.rotation * outward, Vec2::new(u, v))
            };
            for row in rows.windows(2) {
                for column in columns.windows(2) {
                    self.quad(
                        finish,
                        [
                            corner(column[0], row[0]),
                            corner(column[1], row[0]),
                            corner(column[1], row[1]),
                            corner(column[0], row[1]),
                        ],
                    );
                }
            }
        }
    }

    pub fn ball(&mut self, finish: Finish, center: Vec3, radius: f32) {
        self.tank(finish, Transform::from_translation(center), radius, radius);
    }

    /// A rounded hoop around the local Y axis.
    pub fn hoop(&mut self, finish: Finish, pose: Transform, radius: f32, thickness: f32) {
        let outline: Vec<_> = (0..=10)
            .map(|step| {
                let angle = step as f32 / 10.0 * TAU - FRAC_PI_2 * 2.0;
                (radius + angle.cos() * thickness, angle.sin() * thickness)
            })
            .collect();
        self.revolve(finish, pose, &outline, 64);
    }

    /// A pipe through all points, with round joints.
    pub fn pipe(&mut self, finish: Finish, points: &[Vec3], radius: f32) {
        for pair in points.windows(2) {
            self.tube(finish, pair[0], pair[1], (radius, radius), 12);
        }
        for joint in points {
            let pose = Transform::from_translation(*joint);
            let outline: Vec<_> = (0..=6)
                .map(|step| {
                    let angle = step as f32 / 6.0 * FRAC_PI_2 * 2.0 - FRAC_PI_2;
                    (angle.cos().max(0.0) * radius, angle.sin() * radius)
                })
                .collect();
            self.revolve(finish, pose, &outline, 12);
        }
    }

    fn quad(&mut self, finish: Finish, corners: [(Vec3, Vec3, Vec2); 4]) {
        let shape = self.shapes.entry(finish).or_default();
        for index in [0, 1, 2, 0, 2, 3] {
            let (position, normal, uv) = corners[index];
            shape.positions.push(position);
            shape.normals.push(normal);
            shape.uvs.push(uv);
        }
    }
}

// Helper functions

/// Part of an ellipse as an outline of `(radius, height)` points, for domes.
fn arc((radius, rise): (f32, f32), height: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    const STEPS: usize = 14;
    (0..=STEPS)
        .map(|step| {
            let angle = from + (to - from) * step as f32 / STEPS as f32;
            (angle.cos().max(0.0) * radius, height + angle.sin() * rise)
        })
        .collect()
}

fn spoke(angle: f32) -> Vec3 {
    Vec3::new(angle.sin(), 0.0, angle.cos())
}

/// Outward direction at the start and end of every segment.
fn slopes(outline: &[(f32, f32)]) -> Vec<[Vec2; 2]> {
    let flat: Vec<Vec2> = outline
        .windows(2)
        .map(|pair| Vec2::new(pair[1].1 - pair[0].1, pair[0].0 - pair[1].0).normalize_or_zero())
        .collect();
    let blend = |own: Vec2, other: Option<&Vec2>| match other {
        Some(other) if own.dot(*other) > CREASE => (own + *other).normalize_or(own),
        _ => own,
    };
    (0..flat.len())
        .map(|index| {
            let before = index.checked_sub(1).and_then(|index| flat.get(index));
            [
                blend(flat[index], before),
                blend(flat[index], flat.get(index + 1)),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gentle_bends_share_a_normal_and_sharp_ones_do_not() {
        let gentle = slopes(&[(1.0, 0.0), (1.0, 1.0), (0.9, 2.0)]);
        assert_eq!(gentle[0][1], gentle[1][0]);

        let sharp = slopes(&[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        assert_eq!(sharp[0][1], Vec2::X);
        assert_eq!(sharp[1][0], Vec2::Y);
    }

    #[test]
    fn tank_stays_within_its_size_and_faces_outwards() {
        let mut kit = Kit::default();
        kit.tank(Finish::Steel, Transform::IDENTITY, 0.5, 1.2);
        let shape = &kit.shapes[&Finish::Steel];
        for (position, normal) in shape.positions.iter().zip(&shape.normals) {
            assert!(position.y.abs() < 1.201);
            assert!(position.with_y(0.0).length() < 0.501);
            assert!(position.dot(*normal) > 0.0);
        }
    }

    #[test]
    fn rounded_box_keeps_its_size_and_faces_outwards() {
        let half = Vec3::new(0.6, 0.3, 0.5);
        let mut kit = Kit::default();
        kit.rounded_box(Finish::White, Transform::IDENTITY, half, 0.05);
        let shape = &kit.shapes[&Finish::White];

        let reach = shape
            .positions
            .iter()
            .fold(Vec3::ZERO, |reach, position| reach.max(position.abs()));
        assert!(reach.distance(half) < 1e-4);
        for (corners, normals) in shape.positions.chunks(3).zip(shape.normals.chunks(3)) {
            let face = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            assert!(face.dot(normals[0]) > -1e-6);
            assert!(corners[0].dot(normals[0]) > 0.0);
        }
    }
}
