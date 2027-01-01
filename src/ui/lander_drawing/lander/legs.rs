//! # Legs
//!
//! Two legs at the sides and one behind the engine. They stand on `y = 742`.

use bevy::prelude::*;

use super::{bar, draw_ring, points};
use crate::ui::pen::{Pen, Style, ellipse, round_rect};

/// The leg at the back, of which the engine hides all but the foot.
pub fn draw_back(pen: &mut Pen) {
    draw_foot(pen, -4.0);
    let piston = points([(-15.0, 660.0), (3.0, 660.0), (4.0, 702.0), (-14.0, 702.0)]);
    pen.draw(&piston, Style::solid(1.5));
}

pub fn draw_sides(pen: &mut Pen) {
    let lower = bar((-135.0, 609.0), (-210.0, 655.0), 9.0);
    let upper = bar((-154.0, 606.0), (-214.0, 651.0), 9.0);
    for strut in [upper, lower] {
        pen.draw_mirrored(&strut, 0.0, Style::solid(1.4));
    }
    for (x, y, radius) in [(-132.0, 607.0, 7.5), (-156.0, 604.0, 6.5)] {
        for x in [x, -x] {
            draw_ring(pen, (x, y), radius);
        }
    }

    for x in [-250.0, 250.0] {
        draw_foot(pen, x);
    }
    let piston = points([
        (-245.0, 664.0),
        (-229.0, 668.0),
        (-238.0, 703.0),
        (-256.0, 698.0),
    ]);
    pen.draw_mirrored(&piston, 0.0, Style::solid(1.5));
    let sleeve = points([
        (-226.0, 588.0),
        (-202.0, 595.0),
        (-224.0, 671.0),
        (-248.0, 664.0),
    ]);
    pen.draw_mirrored(&sleeve, 0.0, Style::solid(1.7));
    for x in [-214.0, 214.0] {
        draw_ring(pen, (x, 654.0), 6.0);
    }

    let hinge = points([
        (-191.0, 488.0),
        (-175.0, 492.0),
        (-175.0, 514.0),
        (-196.0, 508.0),
    ]);
    pen.draw_mirrored(&hinge, 0.0, Style::solid(1.5));
    let cylinder = points([
        (-198.0, 508.0),
        (-173.0, 516.0),
        (-201.0, 597.0),
        (-227.0, 589.0),
    ]);
    pen.draw_mirrored(&cylinder, 0.0, Style::solid(1.8));
    for (left, right) in [
        ((-200.0, 513.0), (-175.0, 521.0)),
        ((-225.5, 584.0), (-199.5, 592.0)),
    ] {
        pen.draw_mirrored(&points([left, right]), 0.0, Style::line(0.9));
    }
}

// Helper functions

/// A round pad with its joint, seen from the side.
fn draw_foot(pen: &mut Pen, x: f32) {
    const RADIUS: f32 = 46.5;
    let [low, high] = [-1.0, 1.0].map(|side| move |offset: f32| x + side * offset);
    let cover = [
        Vec2::new(low(RADIUS - 2.0), 726.0),
        Vec2::new(low(16.0), 719.5),
        Vec2::new(high(16.0), 719.5),
        Vec2::new(high(RADIUS - 2.0), 726.0),
    ];
    pen.draw(&cover, Style::solid(1.3));
    let pad = Rect::new(low(RADIUS), 725.5, high(RADIUS), 742.0);
    pen.draw(&round_rect(pad, 2.0), Style::solid(1.8));
    pen.draw(
        &[Vec2::new(pad.min.x, 737.0), Vec2::new(pad.max.x, 737.0)],
        Style::line(0.9),
    );

    let ankle = Rect::new(low(7.5), 698.0, high(7.5), 720.0);
    pen.draw(&round_rect(ankle, 1.0), Style::solid(1.4));
    for x in [low(10.0), high(10.0)] {
        let knuckle = ellipse(Vec2::new(x, 711.0), Vec2::new(4.0, 5.5), 0.0);
        pen.draw(&knuckle, Style::solid(1.2));
    }
}
