//! # Lander drawing
//!
//! The front view of the lander on the title sheet, with its dimensions and
//! notes about the limits of a landing.

mod lander;

use bevy::prelude::*;

use super::{
    FAINT, LINE,
    pen::{Pen, Style, ellipse},
};
use crate::{
    cargo::CAPACITY,
    lander::{MAX_DESCENT_SPEED, MAX_DRIFT_SPEED, MAX_TILT, PAD_OFFSET},
};

/// The complete drawing, in its own units.
const WITH_NOTES: Rect = Rect {
    min: Vec2::new(-460.0, 90.0),
    max: Vec2::new(410.0, 815.0),
};

/// Only the lander and its dimensions.
const WITHOUT_NOTES: Rect = Rect {
    min: Vec2::new(-330.0, 90.0),
    max: Vec2::new(410.0, 815.0),
};

/// Pixels per unit in the image.
const DETAIL: f32 = 2.0;

/// Units per metre, from the distance between the footpads.
const UNITS_PER_METRE: f32 = 250.0 / PAD_OFFSET;

const GROUND: f32 = 742.0;
const TOP: f32 = 164.0;

/// Places of the dimension lines.
const HEIGHT_LINE: f32 = 357.0;
const WIDTH_LINE: f32 = GROUND + 45.0;

/// Left end of the notes and the length of the line below them.
const NOTE_START: f32 = -450.0;
const NOTE_LENGTH: f32 = 215.0;

/// A line of text in the drawing.
pub struct Lettering {
    pub text: String,
    /// Middle of the text, or its left end when it isn't centred.
    pub spot: Vec2,
    pub size: f32,
    pub color: Color,
    pub is_centered: bool,
}

/// The drawing: an image and the text on top of it.
pub struct LanderDrawing {
    pub area: Rect,
    pub image: Image,
    pub lettering: Vec<Lettering>,
}

struct Note {
    /// Height of the line below the title.
    line: f32,
    /// What the note is about.
    target: Vec2,
    title: String,
    detail: String,
}

impl LanderDrawing {
    pub fn new(has_notes: bool) -> Self {
        let area = if has_notes { WITH_NOTES } else { WITHOUT_NOTES };
        let mut pen = Pen::new(area, DETAIL);
        draw_ground(&mut pen);
        lander::draw(&mut pen);
        pen.draw_center_line(
            Vec2::new(0.0, 118.0),
            Vec2::new(0.0, WIDTH_LINE - 16.0),
            Style::line(1.0).faint(),
        );

        let mut lettering = draw_dimensions(&mut pen);
        if has_notes {
            for note in notes() {
                lettering.extend(draw_note(&mut pen, note));
            }
        }
        Self {
            area,
            image: pen.finish(),
            lettering,
        }
    }
}

// Helper functions

fn notes() -> [Note; 3] {
    let tilt = MAX_TILT.to_degrees();
    [
        Note {
            line: 325.0,
            target: Vec2::new(-63.0, 206.0),
            title: format!("MAX TILT {tilt:.0}°"),
            detail: "Land upright".into(),
        },
        Note {
            line: 452.0,
            target: Vec2::new(-114.0, 440.0),
            title: format!("ROOM FOR {CAPACITY} CRATES"),
            detail: "Bring them back to base".into(),
        },
        Note {
            line: 580.0,
            target: Vec2::new(-217.0, 690.0),
            title: format!("MAX {MAX_DESCENT_SPEED} m/s DOWN"),
            detail: format!("MAX {MAX_DRIFT_SPEED} m/s SIDEWAYS"),
        },
    ]
}

fn draw_note(pen: &mut Pen, note: Note) -> [Lettering; 2] {
    let Note {
        line,
        target,
        title,
        detail,
    } = note;
    let start = Vec2::new(NOTE_START, line);
    let end = Vec2::new(NOTE_START + NOTE_LENGTH, line);
    pen.draw(&[start, end, target], Style::line(1.2));
    pen.draw(
        &ellipse(target, Vec2::splat(3.0), 0.0),
        Style::outline(0.5).filled(LINE),
    );

    let text = |text, below: f32, size, color| Lettering {
        text,
        spot: start + Vec2::Y * below,
        size,
        color,
        is_centered: false,
    };
    [
        text(title, -13.0, 16.0, LINE),
        text(detail, 14.0, 13.5, FAINT),
    ]
}

fn draw_dimensions(pen: &mut Pen) -> Vec<Lettering> {
    const GAP: f32 = 17.0;
    let thin = Style::line(1.0).faint();
    let line = Style::line(1.2);
    let half = UNITS_PER_METRE * PAD_OFFSET;
    let height = TOP.midpoint(GROUND);

    pen.draw(
        &[Vec2::new(46.0, TOP), Vec2::new(HEIGHT_LINE + 8.0, TOP)],
        thin,
    );
    for x in [-half, half] {
        pen.draw(
            &[Vec2::new(x, GROUND + 7.0), Vec2::new(x, WIDTH_LINE + 8.0)],
            thin,
        );
    }
    // The value stands in a gap in the line.
    let [top, bottom] = [TOP, GROUND].map(|y| Vec2::new(HEIGHT_LINE, y));
    pen.draw_dimension(top, bottom, line);
    pen.erase(Rect::from_center_half_size(
        Vec2::new(HEIGHT_LINE, height),
        Vec2::splat(GAP),
    ));
    let [left, right] = [-half, half].map(|x| Vec2::new(x, WIDTH_LINE));
    pen.draw_dimension(left, right, line);
    pen.erase(Rect::from_center_half_size(
        Vec2::new(0.0, WIDTH_LINE),
        Vec2::new(GAP * 2.0, GAP),
    ));

    let value = |metres: f32, spot| Lettering {
        text: format!("{metres:.1} m"),
        spot,
        size: 17.0,
        color: LINE,
        is_centered: true,
    };
    vec![
        value(
            (GROUND - TOP) / UNITS_PER_METRE,
            Vec2::new(HEIGHT_LINE, height),
        ),
        value(PAD_OFFSET * 2.0, Vec2::new(0.0, WIDTH_LINE)),
    ]
}

fn draw_ground(pen: &mut Pen) {
    const HALF_WIDTH: f32 = 325.0;
    const HATCHES: u8 = 40;
    pen.draw(
        &[
            Vec2::new(-HALF_WIDTH, GROUND),
            Vec2::new(HALF_WIDTH + 70.0, GROUND),
        ],
        Style::line(1.8),
    );
    for hatch in 1..=HATCHES {
        let share = f32::from(hatch) / f32::from(HATCHES);
        let from = Vec2::new(-HALF_WIDTH + share * (HALF_WIDTH * 2.0 + 70.0), GROUND);
        pen.draw(
            &[from, from + Vec2::new(-9.0, 9.0)],
            Style::line(0.9).faint(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lettering_stays_inside_the_drawing() {
        for has_notes in [true, false] {
            let drawing = LanderDrawing::new(has_notes);

            assert!(!drawing.lettering.is_empty());
            assert!(
                drawing
                    .lettering
                    .iter()
                    .all(|line| drawing.area.contains(line.spot))
            );
        }
    }
}
