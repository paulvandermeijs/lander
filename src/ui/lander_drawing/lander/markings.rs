//! # Markings
//!
//! The name and the sign on the cabin. The letters are lines in the drawing,
//! not text, so they stay on the cabin at every size.

use bevy::prelude::*;

use crate::ui::pen::{Pen, Style, ellipse};

/// Width of a letter and of the distance to the next, for a height of 1.
const LETTER_WIDTH: f32 = 0.62;
const LETTER_STEP: f32 = 1.0;

/// Each text with its middle and the height of its letters.
const TEXTS: [(&str, Vec2, f32); 3] = [
    ("LUNAR", Vec2::new(-74.0, 383.0), 7.0),
    ("HORIZONS", Vec2::new(-74.0, 395.0), 7.0),
    ("LH-1", Vec2::new(101.0, 414.0), 11.0),
];

pub fn draw(pen: &mut Pen) {
    draw_rising_moon(pen);
    for (text, middle, height) in TEXTS {
        write(pen, text, middle, height);
    }
}

// Helper functions

fn draw_rising_moon(pen: &mut Pen) {
    const CENTER: Vec2 = Vec2::new(-74.0, 372.0);
    let circle = ellipse(CENTER, Vec2::new(16.0, 13.0), 0.0);
    // The upper half, because `y` points down.
    pen.draw(&circle[circle.len() / 2..], Style::line(1.3));
    for side in [-1.0, 1.0] {
        let horizon = [16.0, 24.0].map(|x| CENTER + Vec2::X * x * side);
        pen.draw(&horizon, Style::line(1.1));
    }
    pen.draw(
        &ellipse(CENTER - Vec2::Y * 2.0, Vec2::splat(1.5), 0.0),
        Style::outline(1.0),
    );
}

/// Writes `text` around `middle`, with letters of `height`.
fn write(pen: &mut Pen, text: &str, middle: Vec2, height: f32) {
    let steps = text.chars().count().saturating_sub(1) as f32;
    let width = (steps * LETTER_STEP + LETTER_WIDTH) * height;
    let mut corner = middle - Vec2::new(width, height) / 2.0;
    for letter in text.chars() {
        let line =
            strokes(letter).map(|point| corner + point * Vec2::new(LETTER_WIDTH, 1.0) * height);
        pen.draw(&line.collect::<Vec<_>>(), Style::line(1.1));
        corner.x += LETTER_STEP * height;
    }
}

/// The path of the pen for a letter in a square of 1 by 1, drawn in one go.
fn strokes(letter: char) -> impl Iterator<Item = Vec2> {
    let path: &[(f32, f32)] = match letter {
        'L' => &[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
        'U' => &[
            (0.0, 0.0),
            (0.0, 0.8),
            (0.3, 1.0),
            (0.7, 1.0),
            (1.0, 0.8),
            (1.0, 0.0),
        ],
        'N' => &[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)],
        'A' => &[
            (0.0, 1.0),
            (0.2, 0.6),
            (0.8, 0.6),
            (0.2, 0.6),
            (0.5, 0.0),
            (1.0, 1.0),
        ],
        'R' => &[
            (0.0, 1.0),
            (0.0, 0.0),
            (0.8, 0.0),
            (1.0, 0.25),
            (0.8, 0.5),
            (0.0, 0.5),
            (0.5, 0.5),
            (1.0, 1.0),
        ],
        'H' => &[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.0, 0.5),
            (1.0, 0.5),
            (1.0, 0.0),
            (1.0, 1.0),
        ],
        'O' => &[
            (0.3, 0.0),
            (0.7, 0.0),
            (1.0, 0.25),
            (1.0, 0.75),
            (0.7, 1.0),
            (0.3, 1.0),
            (0.0, 0.75),
            (0.0, 0.25),
            (0.3, 0.0),
        ],
        'I' => &[(0.5, 0.0), (0.5, 1.0)],
        'Z' => &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
        'S' => &[
            (1.0, 0.1),
            (0.7, 0.0),
            (0.2, 0.0),
            (0.0, 0.25),
            (0.2, 0.5),
            (0.8, 0.5),
            (1.0, 0.75),
            (0.8, 1.0),
            (0.2, 1.0),
            (0.0, 0.9),
        ],
        '-' => &[(0.1, 0.5), (0.9, 0.5)],
        '1' => &[(0.2, 0.2), (0.5, 0.0), (0.5, 1.0)],
        _ => &[],
    };
    path.iter().copied().map(Vec2::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_on_the_cabin_has_a_shape() {
        for letter in TEXTS.iter().flat_map(|(text, ..)| text.chars()) {
            assert!(strokes(letter).count() > 1, "{letter}");
        }
    }
}
