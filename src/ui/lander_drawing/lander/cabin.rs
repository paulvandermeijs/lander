//! # Cabin
//!
//! The white cabin with its window, the pods on its sides and the dish and the
//! antenna on its roof.

use bevy::prelude::*;

use super::{bar, draw_ring, points};
use crate::ui::pen::{Pen, Style, ellipse, round_rect};

pub fn draw(pen: &mut Pen) {
    draw_dish(pen);
    draw_antenna(pen);
    draw_hull(pen);
    draw_roof(pen);
    draw_door(pen);
    draw_front(pen);
    draw_window(pen);
    draw_left_pod(pen);
    draw_right_pod(pen);
}

// Helper functions

fn draw_dish(pen: &mut Pen) {
    pen.draw(&bar((-82.0, 232.0), (-69.0, 254.0), 4.0), Style::solid(1.2));
    pen.draw(&bar((-90.0, 236.0), (-90.0, 264.0), 5.0), Style::solid(1.3));
    let center = Vec2::new(-93.5, 218.5);
    pen.draw(
        &ellipse(center, Vec2::new(31.8, 20.3), -0.9),
        Style::solid(1.7),
    );
    pen.draw(
        &ellipse(center, Vec2::new(29.0, 17.8), -0.9),
        Style::outline(0.8),
    );
    let feed = points([(-91.0, 240.0), (-94.0, 220.0), (-101.0, 213.0)]);
    pen.draw(&feed, Style::line(1.4));
    draw_ring(pen, (-101.0, 213.0), 3.0);
}

fn draw_antenna(pen: &mut Pen) {
    for (top, bottom) in [(18.5, 7.0), (33.5, 45.0)] {
        pen.draw(&bar((top, 216.0), (bottom, 252.0), 3.5), Style::solid(1.2));
    }
    let mast = points([(20.0, 214.0), (32.0, 214.0), (35.0, 254.0), (17.0, 254.0)]);
    pen.draw(&mast, Style::solid(1.5));
    pen.draw(&points([(20.0, 221.0), (33.0, 221.0)]), Style::line(0.9));
    let funnel = points([(10.0, 208.0), (43.0, 208.0), (32.0, 215.0), (20.0, 215.0)]);
    pen.draw(&funnel, Style::solid(1.4));
    pen.draw(
        &points([(11.0, 187.0), (42.0, 187.0), (42.0, 204.0), (11.0, 204.0)]),
        Style::solid(1.6),
    );
    pen.draw(
        &round_rect(Rect::new(7.0, 204.0, 46.0, 208.5), 1.5),
        Style::solid(1.4),
    );
}

fn draw_hull(pen: &mut Pen) {
    let hull = points([
        (-83.0, 252.5),
        (108.0, 252.5),
        (117.0, 261.0),
        (142.0, 278.0),
        (160.0, 288.0),
        (160.0, 301.0),
        (170.0, 306.0),
        (179.0, 327.0),
        (201.0, 381.0),
        (201.0, 389.0),
        (145.0, 389.0),
        (145.0, 474.0),
        (133.0, 486.0),
        (47.0, 486.0),
        (21.0, 455.0),
        (8.0, 455.0),
        (-20.0, 485.0),
        (-120.0, 485.0),
        (-140.0, 462.0),
        (-140.0, 388.0),
        (-188.0, 388.0),
        (-188.0, 379.0),
        (-148.0, 305.0),
        (-140.0, 296.0),
        (-140.0, 287.0),
        (-120.0, 279.0),
        (-107.0, 275.0),
        (-87.0, 263.0),
    ]);
    pen.draw(&hull, Style::solid(2.2));
    // The sides, which slope away from the front.
    let seams = [
        points([(-73.0, 271.0), (-97.0, 293.0), (-117.0, 315.0)]),
        points([(-117.0, 315.0), (-140.0, 380.0), (-140.0, 388.0)]),
        points([(98.0, 262.0), (116.0, 290.0), (127.0, 321.0)]),
        points([(127.0, 321.0), (144.0, 383.0), (145.0, 389.0)]),
    ];
    for seam in seams {
        pen.draw(&seam, Style::line(1.5));
    }
    pen.draw(
        &points([(-188.0, 380.0), (-140.0, 380.0)]),
        Style::line(0.9),
    );
    pen.draw(&points([(144.0, 381.0), (201.0, 381.0)]), Style::line(0.9));
}

fn draw_roof(pen: &mut Pen) {
    for x in [-65.0, -23.0, 47.0, 91.0] {
        let hatch = Rect::new(x - 6.5, 254.0, x + 6.5, 258.5);
        pen.draw(&round_rect(hatch, 1.0), Style::outline(0.9));
    }
    pen.draw(&points([(-85.0, 262.0), (117.0, 261.0)]), Style::line(1.4));
    let left = points([
        (-82.0, 287.0),
        (-69.0, 270.0),
        (-30.0, 274.0),
        (-12.0, 271.0),
        (0.0, 264.0),
        (1.0, 287.0),
    ]);
    pen.draw(&left, Style::outline(1.1));
    let right = points([(7.0, 265.0), (95.0, 265.0), (109.0, 287.0), (7.0, 287.0)]);
    pen.draw(&right, Style::outline(1.1));
    for x in [39.0, 73.0] {
        pen.draw(
            &[Vec2::new(x, 265.0), Vec2::new(x, 287.0)],
            Style::line(0.8),
        );
    }

    let left = points([
        (-140.0, 287.0),
        (-104.0, 282.0),
        (-101.0, 288.0),
        (-140.0, 296.0),
    ]);
    pen.draw(&left, Style::solid(1.3));
    let right = points([
        (119.0, 284.0),
        (160.0, 290.0),
        (160.0, 301.0),
        (124.0, 291.0),
    ]);
    pen.draw(&right, Style::solid(1.3));
}

/// The large panel left of the middle.
fn draw_door(pen: &mut Pen) {
    let panel = points([
        (-85.0, 291.0),
        (-9.0, 291.0),
        (1.0, 301.0),
        (9.0, 322.0),
        (17.0, 382.0),
        (17.0, 444.0),
        (13.0, 448.0),
        (-136.0, 448.0),
        (-136.0, 381.0),
        (-113.0, 317.0),
        (-101.0, 304.0),
    ]);
    pen.draw(&panel, Style::outline(1.5));
    let inset = points([
        (-94.0, 320.0),
        (-34.0, 320.0),
        (-34.0, 448.0),
        (-112.0, 448.0),
        (-112.0, 384.0),
    ]);
    pen.draw(&inset, Style::outline(0.9));
    draw_ring(pen, (-127.0, 463.0), 6.0);
}

/// Everything right of the middle, except for the window.
fn draw_front(pen: &mut Pen) {
    let seam = points([
        (4.0, 262.0),
        (4.0, 290.0),
        (13.0, 320.0),
        (21.0, 383.0),
        (21.0, 455.0),
    ]);
    pen.draw(&seam, Style::line(1.5));
    pen.draw(&points([(4.0, 290.0), (116.0, 290.0)]), Style::line(1.4));
    pen.draw(&points([(21.0, 383.0), (144.0, 383.0)]), Style::line(1.1));
    pen.draw(&points([(21.0, 451.0), (145.0, 451.0)]), Style::line(0.9));
    pen.draw(&points([(59.0, 383.0), (59.0, 486.0)]), Style::line(0.9));
    draw_ring(pen, (22.0, 307.0), 6.0);
    draw_thrusters(pen, Rect::new(34.0, 389.0, 52.0, 447.0), 6.0);
}

fn draw_window(pen: &mut Pen) {
    const MIDDLE: Vec2 = Vec2::new(90.0, 341.0);
    let frame = points([
        (55.0, 306.5),
        (110.0, 306.5),
        (120.0, 315.0),
        (133.0, 366.0),
        (126.0, 375.5),
        (68.0, 375.5),
        (58.0, 367.0),
        (47.5, 316.0),
    ]);
    pen.draw(&frame, Style::solid(1.8));
    let glass = frame.map(|corner| MIDDLE.lerp(corner, 0.88));
    pen.draw(&glass, Style::outline(1.1));
    // The sign for glass.
    for (from, to) in [
        ((74.0, 345.0), (94.0, 322.0)),
        ((84.0, 352.0), (110.0, 322.0)),
    ] {
        pen.draw(&points([from, to]), Style::line(0.9));
    }
}

/// Three attitude thrusters above each other on a panel.
fn draw_thrusters(pen: &mut Pen, panel: Rect, radius: f32) {
    pen.draw(&round_rect(panel, 2.0), Style::solid(1.2));
    let middle = panel.center();
    let distance = panel.height() * 0.3;
    for y in [middle.y - distance, middle.y, middle.y + distance] {
        draw_ring(pen, (middle.x, y), radius);
    }
}

fn draw_left_pod(pen: &mut Pen) {
    let pod = points([
        (-195.0, 393.0),
        (-157.0, 390.0),
        (-143.0, 406.0),
        (-143.0, 477.0),
        (-151.0, 494.0),
        (-177.0, 493.0),
        (-199.0, 483.0),
        (-200.0, 406.0),
    ]);
    pen.draw(&pod, Style::solid(1.9));
    let edge = points([
        (-200.0, 406.0),
        (-159.0, 406.0),
        (-159.0, 482.0),
        (-199.0, 482.0),
    ]);
    pen.draw(&edge, Style::line(0.9));
    pen.draw(
        &points([(-157.0, 390.0), (-159.0, 406.0)]),
        Style::line(0.9),
    );
    pen.draw(
        &points([(-159.0, 482.0), (-151.0, 494.0)]),
        Style::line(0.9),
    );

    for top in [419.0, 444.0] {
        let vent = Rect::new(-189.0, top, -169.0, top + 23.0);
        pen.draw(&round_rect(vent, 1.5), Style::outline(1.2));
        for slat in 1_u8..6 {
            let y = top + f32::from(slat) * 23.0 / 6.0;
            pen.draw(
                &[Vec2::new(vent.min.x, y), Vec2::new(vent.max.x, y)],
                Style::line(0.7).faint(),
            );
        }
    }
}

fn draw_right_pod(pen: &mut Pen) {
    let pod = points([
        (154.0, 391.0),
        (202.0, 389.0),
        (210.0, 406.0),
        (209.0, 478.0),
        (195.0, 494.0),
        (160.0, 495.0),
        (146.0, 478.0),
        (147.0, 406.0),
    ]);
    pen.draw(&pod, Style::solid(1.9));
    let edge = points([
        (210.0, 406.0),
        (166.0, 406.0),
        (166.0, 479.0),
        (209.0, 479.0),
    ]);
    pen.draw(&edge, Style::line(0.9));
    pen.draw(&points([(154.0, 391.0), (166.0, 406.0)]), Style::line(0.9));
    pen.draw(&points([(166.0, 479.0), (160.0, 495.0)]), Style::line(0.9));
    draw_thrusters(pen, Rect::new(180.0, 422.0, 196.0, 470.0), 5.0);
}
