//! # Section
//!
//! The ground of a sector, cut open along the flight plane.

use bevy::prelude::*;

use super::Projection;
use crate::{
    terrain::Terrain,
    ui::pen::{Pen, Style},
};

/// Points along the ground from one end of the sector to the other.
pub fn profile(terrain: &Terrain, half_width: f32) -> impl Iterator<Item = Vec2> {
    const STEPS: u16 = 320;
    (0..=STEPS).map(move |step| {
        let x = (f32::from(step) / f32::from(STEPS) * 2.0 - 1.0) * half_width;
        Vec2::new(x, terrain.height(x, 0.0))
    })
}

/// The ground, hatched like solid matter in a technical drawing.
pub fn draw(terrain: &Terrain, projection: Projection, detail: f32) -> Image {
    const HATCH: f32 = 7.0;
    let size = projection.size;
    let mut pen = Pen::new(Rect::from_corners(Vec2::ZERO, size), detail);
    let ground: Vec<Vec2> = profile(terrain, projection.half_width)
        .map(|point| projection.place(point.x, point.y))
        .collect();

    let mut start = -size.y;
    while start < size.x {
        // From the bottom to the right, until the line leaves the ground.
        let line: Vec<Vec2> = (0..=size.y as u16)
            .map(|step| Vec2::new(start + f32::from(step), size.y - f32::from(step)))
            .collect();
        for pair in line.windows(2).filter(|pair| is_below(&ground, pair[1])) {
            pen.draw(pair, Style::line(0.8).faint());
        }
        start += HATCH;
    }
    pen.draw(&ground, Style::line(1.5));
    pen.finish()
}

// Helper functions

fn is_below(ground: &[Vec2], point: Vec2) -> bool {
    let next = ground.partition_point(|spot| spot.x < point.x);
    let (Some(from), Some(to)) = (next.checked_sub(1).map(|at| ground[at]), ground.get(next))
    else {
        return false;
    };
    let share = (point.x - from.x) / (to.x - from.x);
    point.y > from.y.lerp(to.y, share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_is_below_the_ground_only_under_its_line() {
        let ground = [Vec2::new(0.0, 10.0), Vec2::new(10.0, 20.0)];

        assert!(is_below(&ground, Vec2::new(5.0, 16.0)));
        assert!(!is_below(&ground, Vec2::new(5.0, 14.0)));
        assert!(!is_below(&ground, Vec2::new(12.0, 90.0)));
    }
}
