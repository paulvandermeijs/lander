//! # Lander
//!
//! The front view itself, without anything around it. The middle of the
//! lander is at `x = 0`.

use bevy::prelude::*;

use crate::ui::pen::{Pen, Style, ellipse, round_rect};

/// From back to front, so every part covers what is behind it.
pub fn draw(pen: &mut Pen) {
    draw_antenna(pen);
    draw_engines(pen);
    draw_tanks(pen);
    draw_cabin(pen);
    draw_thrusters(pen);
    draw_legs(pen);
}

// Helper functions

fn points<const N: usize>(points: [(f32, f32); N]) -> [Vec2; N] {
    points.map(Vec2::from)
}

fn draw_antenna(pen: &mut Pen) {
    pen.draw(&points([(56.0, 220.0), (112.0, 178.0)]), Style::line(1.6));
    let dish = ellipse(Vec2::new(122.0, 171.0), Vec2::new(36.0, 17.0), 0.45);
    pen.draw(&dish, Style::solid(1.7));
    pen.draw(&points([(122.0, 171.0), (136.0, 156.0)]), Style::line(1.2));
}

fn draw_engines(pen: &mut Pen) {
    for x in [-62.0, 0.0, 62.0] {
        let mouth = ellipse(Vec2::new(x, 655.0), Vec2::new(25.0, 6.0), 0.0);
        let mut nozzle = vec![Vec2::new(x + 10.0, 598.0)];
        nozzle.extend(mouth.iter().take(mouth.len() / 2 + 1));
        nozzle.push(Vec2::new(x - 10.0, 598.0));
        pen.draw(&nozzle, Style::solid(1.6));
    }
    let strut = points([(-178.0, 655.0), (-88.0, 598.0)]);
    pen.draw_mirrored(&strut, 0.0, Style::line(1.3));
    let brace = points([
        (-178.0, 655.0),
        (-60.0, 622.0),
        (60.0, 622.0),
        (178.0, 655.0),
    ]);
    pen.draw(&brace, Style::line(1.3));
    let base = points([
        (-110.0, 560.0),
        (-104.0, 590.0),
        (104.0, 590.0),
        (110.0, 560.0),
    ]);
    pen.draw(&base, Style::solid(1.6));
    pen.draw(&points([(-107.0, 575.0), (107.0, 575.0)]), Style::line(0.9));
}

fn draw_tanks(pen: &mut Pen) {
    for (x, width) in [(-114.0, 56.0), (114.0, 56.0), (-45.0, 72.0), (45.0, 72.0)] {
        let half = width / 2.0;
        let tank = round_rect(Rect::new(x - half, 358.0, x + half, 548.0), half);
        pen.draw(&tank, Style::solid(1.7));
        for y in [398.0, 502.0] {
            pen.draw(
                &[Vec2::new(x - half, y), Vec2::new(x + half, y)],
                Style::line(0.9),
            );
        }
    }
    let frame = Rect::new(-151.0, 340.0, 151.0, 555.0);
    pen.draw(&round_rect(frame, 46.0), Style::outline(2.4));
    pen.draw(&round_rect(frame.inflate(-6.0), 41.0), Style::outline(0.9));
    for y in [400.0, 455.0] {
        pen.draw(
            &[Vec2::new(-151.0, y), Vec2::new(151.0, y)],
            Style::line(1.3),
        );
    }
    pen.draw(&points([(0.0, 340.0), (0.0, 555.0)]), Style::line(1.3));
}

fn draw_cabin(pen: &mut Pen) {
    let truss = points([(-62.0, 340.0), (-30.0, 300.0), (-98.0, 340.0)]);
    pen.draw_mirrored(&truss, 0.0, Style::line(1.3));
    let truss = points([(-62.0, 340.0), (-75.0, 268.0)]);
    pen.draw_mirrored(&truss, 0.0, Style::line(1.3));
    let truss = points([(-30.0, 300.0), (0.0, 340.0)]);
    pen.draw_mirrored(&truss, 0.0, Style::line(1.3));

    pen.draw(
        &round_rect(Rect::new(-36.0, 166.0, 36.0, 190.0), 1.0),
        Style::solid(1.6),
    );
    pen.draw(&points([(-40.0, 166.0), (40.0, 166.0)]), Style::line(2.2));
    let cabin = ellipse(Vec2::new(0.0, 252.0), Vec2::new(77.0, 82.0), 0.0);
    pen.draw(&cabin, Style::solid(2.0));
    // The seam between the two halves of the cabin.
    let seam: Vec<Vec2> = ellipse(Vec2::new(0.0, 276.0), Vec2::new(74.0, 13.0), 0.0)
        .into_iter()
        .take(37)
        .collect();
    pen.draw(&seam, Style::line(0.9));

    let window = Vec2::new(10.0, 228.0);
    pen.draw(
        &ellipse(window, Vec2::splat(26.0), 0.0),
        Style::outline(1.7),
    );
    pen.draw(
        &ellipse(window, Vec2::splat(20.0), 0.0),
        Style::outline(0.9),
    );
    pen.draw(
        &ellipse(Vec2::new(-44.0, 230.0), Vec2::new(12.0, 15.0), 0.0),
        Style::outline(1.5),
    );
    let joint = ellipse(Vec2::new(-62.0, 345.0), Vec2::splat(11.0), 0.0);
    pen.draw_mirrored(&joint, 0.0, Style::solid(1.6));
}

fn draw_thrusters(pen: &mut Pen) {
    let arm = points([(-151.0, 344.0), (-165.0, 344.0)]);
    pen.draw_mirrored(&arm, 0.0, Style::line(1.6));
    let nozzles = [
        points([(-165.0, 344.0), (-173.0, 322.0), (-157.0, 322.0)]),
        points([(-165.0, 344.0), (-173.0, 366.0), (-157.0, 366.0)]),
        points([(-169.0, 338.0), (-189.0, 331.0), (-189.0, 345.0)]),
    ];
    for nozzle in nozzles {
        pen.draw_mirrored(&nozzle, 0.0, Style::solid(1.6));
    }
}

fn draw_legs(pen: &mut Pen) {
    let lower = points([
        (-186.0, 655.0),
        (-250.0, 730.0),
        (-244.0, 734.0),
        (-178.0, 664.0),
    ]);
    pen.draw_mirrored(&lower, 0.0, Style::solid(1.6));
    let upper = points([
        (-98.0, 556.0),
        (-180.0, 648.0),
        (-192.0, 662.0),
        (-178.0, 668.0),
        (-166.0, 656.0),
        (-84.0, 572.0),
    ]);
    pen.draw_mirrored(&upper, 0.0, Style::solid(1.6));
    let pad = ellipse(Vec2::new(-250.0, 735.0), Vec2::new(40.0, 7.0), 0.0);
    pen.draw_mirrored(&pad, 0.0, Style::solid(1.6));
}
