//! # Machinery
//!
//! Everything below the cabin: the golden tanks, the engines, the frame around
//! them and the forks that carry the cargo.

use bevy::prelude::*;

use super::{bar, draw_ring, points};
use crate::ui::pen::{Pen, Style, ellipse, round_rect};

pub fn draw(pen: &mut Pen) {
    draw_frame(pen);
    draw_small_engines(pen);
    draw_main_engine(pen);
    draw_tank(pen, -65.0);
    draw_tank(pen, 72.0);
    draw_column(pen);
    draw_forks(pen);
}

// Helper functions

fn draw_frame(pen: &mut Pen) {
    let core = points([
        (-128.0, 486.0),
        (128.0, 486.0),
        (128.0, 606.0),
        (98.0, 642.0),
        (92.0, 650.0),
        (-92.0, 650.0),
        (-98.0, 642.0),
        (-128.0, 606.0),
    ]);
    pen.draw(&core, Style::solid(1.3));
    pen.draw(&points([(-98.0, 642.0), (98.0, 642.0)]), Style::line(0.9));

    // A round tank that shows behind the left side of the frame.
    let tank = ellipse(Vec2::new(-138.0, 570.0), Vec2::new(23.0, 28.0), 0.0);
    pen.draw(&tank, Style::solid(1.1));
    let unit = round_rect(Rect::new(-170.0, 498.0, -130.0, 533.0), 4.0);
    pen.draw_mirrored(&unit, 0.0, Style::solid(1.2));
    let cover = round_rect(Rect::new(-163.0, 506.0, -146.0, 524.0), 3.0);
    pen.draw_mirrored(&cover, 0.0, Style::outline(0.9));

    let outer = bar((-172.0, 522.0), (-162.0, 600.0), 7.0);
    pen.draw_mirrored(&outer, 0.0, Style::solid(1.2));
    let inner = bar((-119.0, 488.0), (-129.0, 536.0), 6.0);
    pen.draw_mirrored(&inner, 0.0, Style::solid(1.2));
    let inner = bar((-129.0, 534.0), (-131.0, 600.0), 9.0);
    pen.draw_mirrored(&inner, 0.0, Style::solid(1.3));
}

fn draw_small_engines(pen: &mut Pen) {
    let nozzle = points([
        (-113.0, 618.0),
        (-105.0, 618.0),
        (-105.0, 628.0),
        (-100.0, 648.0),
        (-119.0, 648.0),
        (-113.0, 628.0),
    ]);
    pen.draw_mirrored(&nozzle, 0.0, Style::solid(1.3));
}

fn draw_main_engine(pen: &mut Pen) {
    let mouth = ellipse(Vec2::new(2.5, 682.0), Vec2::new(50.0, 3.5), 0.0);
    let mut bell = vec![Vec2::new(30.0, 618.0)];
    bell.extend(mouth.iter().take(mouth.len() / 2 + 1));
    bell.push(Vec2::new(-25.0, 618.0));
    pen.draw(&bell, Style::solid(1.8));
    pen.draw(&points([(-46.0, 678.0), (51.0, 678.0)]), Style::line(0.9));
    for (top, bottom) in [(-11.0, -22.0), (16.0, 27.0)] {
        pen.draw(
            &points([(top, 622.0), (bottom, 678.0)]),
            Style::line(0.8).faint(),
        );
    }
}

/// One of the two large tanks, with its middle at `x`.
fn draw_tank(pen: &mut Pen, x: f32) {
    const HALF_WIDTH: f32 = 55.0;
    for (top, bottom) in [(493.0, 502.0), (620.0, 630.0)] {
        let cap = Rect::new(x - 17.0, top, x + 17.0, bottom);
        pen.draw(&round_rect(cap, 1.0), Style::solid(1.2));
    }
    let valve = Rect::new(x - 8.5, 630.0, x + 8.5, 641.0);
    pen.draw(&round_rect(valve, 4.0), Style::solid(1.2));

    let shell = Rect::new(x - HALF_WIDTH, 497.0, x + HALF_WIDTH, 626.0);
    pen.draw(&round_rect(shell, 46.0), Style::solid(2.0));
    for y in [532.0, 561.0, 590.0] {
        let hoop = Rect::new(x - HALF_WIDTH - 1.0, y - 1.5, x + HALF_WIDTH + 1.0, y + 1.5);
        pen.draw(&round_rect(hoop, 1.0), Style::solid(0.9));
    }
}

/// The pipe between the tanks, with a small nozzle at its lower end.
fn draw_column(pen: &mut Pen) {
    let parts = [
        Rect::new(-0.5, 528.0, 12.5, 594.0),
        Rect::new(-3.5, 512.0, 15.5, 530.0),
        Rect::new(-7.0, 490.0, 19.0, 513.0),
        Rect::new(-4.0, 590.0, 16.0, 599.0),
    ];
    for part in parts {
        pen.draw(&round_rect(part, 1.5), Style::solid(1.3));
    }
    let nozzle = points([(1.0, 599.0), (11.0, 599.0), (17.0, 622.0), (-5.0, 622.0)]);
    pen.draw(&nozzle, Style::solid(1.4));
    draw_ring(pen, (12.0, 475.0), 10.0);
}

/// Seen from their ends, with the bar that joins them.
fn draw_forks(pen: &mut Pen) {
    let front = Rect::new(-95.5, 649.0, 95.5, 654.5);
    pen.draw(&round_rect(front, 2.7), Style::solid(1.4));
    for x in [-93.0, -50.0, 50.0, 93.0] {
        draw_ring(pen, (x, 651.7), 4.0);
    }
}
