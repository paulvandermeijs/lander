//! # Lander
//!
//! The front view itself, without anything around it. It follows the model in
//! `src/scene/lander_model/lander.glb`, seen from the front without
//! perspective. The middle of the lander is at `x = 0`.

mod cabin;
mod legs;
mod machinery;
mod markings;

use bevy::prelude::*;

use crate::ui::pen::{Pen, Style, ellipse};

/// From back to front, so every part covers what is behind it.
pub fn draw(pen: &mut Pen) {
    legs::draw_back(pen);
    machinery::draw(pen);
    legs::draw_sides(pen);
    cabin::draw(pen);
    markings::draw(pen);
}

// Helper functions

fn points<const N: usize>(points: [(f32, f32); N]) -> [Vec2; N] {
    points.map(Vec2::from)
}

/// The outline of a straight bar that is `width` wide at both ends.
fn bar(from: (f32, f32), to: (f32, f32), width: f32) -> [Vec2; 4] {
    let [from, to] = points([from, to]);
    let side = (to - from).normalize_or_zero().perp() * width / 2.0;
    [from + side, to + side, to - side, from - side]
}

/// Two circles in each other: a thruster, a lamp or a bolt.
fn draw_ring(pen: &mut Pen, center: (f32, f32), radius: f32) {
    let center = Vec2::from(center);
    pen.draw(
        &ellipse(center, Vec2::splat(radius), 0.0),
        Style::solid(1.4),
    );
    pen.draw(
        &ellipse(center, Vec2::splat(radius * 0.5), 0.0),
        Style::outline(0.9),
    );
}
