//! # Pen
//!
//! Draws smooth lines and filled outlines into an image. The interface uses
//! it for everything that isn't a plain rectangle.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{INK, LINE};

/// How to draw an outline.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// Width of the line in the units of the drawing.
    pub width: f32,
    pub opacity: f32,
    pub closed: bool,
    pub fill: Option<Color>,
}

impl Style {
    /// An open line.
    pub fn line(width: f32) -> Self {
        Self {
            width,
            opacity: 1.0,
            closed: false,
            fill: None,
        }
    }

    /// A closed outline that shows what is behind it.
    pub fn outline(width: f32) -> Self {
        Self {
            closed: true,
            ..Self::line(width)
        }
    }

    /// A closed outline that covers what is behind it with paper.
    pub fn solid(width: f32) -> Self {
        Self::outline(width).filled(INK)
    }

    pub fn faint(self) -> Self {
        Self {
            opacity: 0.55,
            ..self
        }
    }

    pub fn filled(self, color: Color) -> Self {
        Self {
            fill: Some(color),
            ..self
        }
    }
}

/// A transparent sheet to draw on.
pub struct Pen {
    size: UVec2,
    /// Pixels per unit of the drawing.
    scale: f32,
    /// Point of the drawing in the top left corner of the image.
    origin: Vec2,
    pixels: Vec<Vec4>,
}

impl Pen {
    /// A sheet that shows `area` of the drawing with `scale` pixels per unit.
    pub fn new(area: Rect, scale: f32) -> Self {
        let size = (area.size() * scale).ceil().as_uvec2().max(UVec2::ONE);
        // Transparent, yet in the colour of the lines, so their edges stay
        // bright when the image is scaled.
        let blank = channels(LINE).with_w(0.0);
        let pixels = vec![blank; (size.x * size.y) as usize];
        Self {
            size,
            scale,
            origin: area.min,
            pixels,
        }
    }

    /// Draws a line through `points`.
    pub fn draw(&mut self, points: &[Vec2], style: Style) {
        let mut points: Vec<Vec2> = points
            .iter()
            .map(|point| (*point - self.origin) * self.scale)
            .collect();
        let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
            return;
        };
        if style.closed && first != last {
            points.push(first);
        }
        if let Some(color) = style.fill {
            self.fill(&points, channels(color));
        }
        self.stroke(&points, style.width * self.scale / 2.0, style.opacity);
    }

    /// Draws `points` and their mirror image on the other side of `x`.
    pub fn draw_mirrored(&mut self, points: &[Vec2], x: f32, style: Style) {
        self.draw(points, style);
        let mirrored: Vec<Vec2> = points
            .iter()
            .map(|point| Vec2::new(2.0 * x - point.x, point.y))
            .collect();
        self.draw(&mirrored, style);
    }

    /// Draws a line of long and short dashes, the sign for a centre line.
    pub fn draw_center_line(&mut self, from: Vec2, to: Vec2, style: Style) {
        const DASHES: [(f32, f32); 2] = [(0.0, 16.0), (20.0, 23.0)];
        const PERIOD: f32 = 27.0;
        let length = from.distance(to);
        let direction = (to - from).normalize_or_zero();
        let mut start = 0.0;
        while start < length {
            for (begin, end) in DASHES {
                let begin = (start + begin).min(length);
                let end = (start + end).min(length);
                self.draw(&[from + direction * begin, from + direction * end], style);
            }
            start += PERIOD;
        }
    }

    /// Draws a measured distance: a line with a slim arrowhead at both ends.
    pub fn draw_dimension(&mut self, from: Vec2, to: Vec2, style: Style) {
        self.draw(&[from, to], style);
        let along = (to - from).normalize_or_zero();
        let across = along.perp() * 3.2;
        for (tip, back) in [(from, along * 11.0), (to, -along * 11.0)] {
            let head = [tip, tip + back + across, tip + back - across];
            self.draw(&head, Style::outline(0.4).filled(LINE));
        }
    }

    /// Makes a part of the sheet blank again.
    pub fn erase(&mut self, area: Rect) {
        let low = ((area.min - self.origin) * self.scale).max(Vec2::ZERO);
        let high = ((area.max - self.origin) * self.scale).min(self.size.as_vec2());
        for y in low.y as u32..high.y as u32 {
            for x in low.x as u32..high.x as u32 {
                self.pixels[(y * self.size.x + x) as usize].w = 0.0;
            }
        }
    }

    /// Turns the sheet into an image.
    pub fn finish(self) -> Image {
        let data = self
            .pixels
            .iter()
            .flat_map(|pixel| {
                pixel
                    .to_array()
                    .map(|channel| (channel * 255.0).round() as u8)
            })
            .collect();
        let size = Extent3d {
            width: self.size.x,
            height: self.size.y,
            depth_or_array_layers: 1,
        };
        Image::new(
            size,
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    }

    /// Fills everything that a horizontal line enters an odd number of times.
    fn fill(&mut self, outline: &[Vec2], color: Vec4) {
        for y in 0..self.size.y {
            let level = y as f32 + 0.5;
            let mut crossings: Vec<f32> = outline
                .windows(2)
                .filter(|edge| (edge[0].y <= level) != (edge[1].y <= level))
                .map(|edge| {
                    let share = (level - edge[0].y) / (edge[1].y - edge[0].y);
                    edge[0].x.lerp(edge[1].x, share)
                })
                .collect();
            crossings.sort_by(f32::total_cmp);
            for span in crossings.as_chunks::<2>().0 {
                let start = span[0].round().max(0.0) as u32;
                let end = (span[1].round().max(0.0) as u32).min(self.size.x);
                for x in start..end {
                    self.blend(UVec2::new(x, y), color);
                }
            }
        }
    }

    fn stroke(&mut self, points: &[Vec2], radius: f32, opacity: f32) {
        let reach = Vec2::splat(radius + 1.0);
        let limit = self.size.as_vec2();
        let low = points.iter().copied().fold(limit, Vec2::min) - reach;
        let high = points.iter().copied().fold(Vec2::ZERO, Vec2::max) + reach;
        let low = low.clamp(Vec2::ZERO, limit).as_uvec2();
        let high = high.ceil().clamp(Vec2::ZERO, limit).as_uvec2();
        let area = high.saturating_sub(low);
        if area.x == 0 || area.y == 0 {
            return;
        }

        // Collect the whole line first, so its joints don't count twice.
        let mut coverage = vec![0.0_f32; (area.x * area.y) as usize];
        for pair in points.windows(2) {
            let start = (pair[0].min(pair[1]) - reach).clamp(low.as_vec2(), high.as_vec2());
            let end = (pair[0].max(pair[1]) + reach).clamp(low.as_vec2(), high.as_vec2());
            for y in start.y as u32..end.y.ceil() as u32 {
                for x in start.x as u32..end.x.ceil() as u32 {
                    let spot = Vec2::new(x as f32, y as f32) + 0.5;
                    let share = radius + 0.5 - distance_to_segment(spot, pair[0], pair[1]);
                    let index = ((y - low.y) * area.x + x - low.x) as usize;
                    coverage[index] = coverage[index].max(share.clamp(0.0, 1.0));
                }
            }
        }

        // Lines thinner than a pixel fade instead of disappearing.
        let opacity = opacity * (radius * 2.0).min(1.0);
        let line = channels(LINE);
        for (index, share) in coverage.into_iter().enumerate() {
            let index = index as u32;
            let spot = low + UVec2::new(index % area.x, index / area.x);
            self.blend(spot, line.with_w(share * opacity));
        }
    }

    /// Puts a colour on top of a pixel.
    fn blend(&mut self, spot: UVec2, color: Vec4) {
        if color.w <= 0.0 {
            return;
        }
        let pixel = &mut self.pixels[(spot.y * self.size.x + spot.x) as usize];
        let below = pixel.w * (1.0 - color.w);
        let alpha = color.w + below;
        let mixed = (color.truncate() * color.w + pixel.truncate() * below) / alpha;
        *pixel = mixed.extend(alpha);
    }
}

/// Points on an ellipse, turned by `angle` radians.
pub fn ellipse(center: Vec2, radii: Vec2, angle: f32) -> Vec<Vec2> {
    const STEPS: u8 = 72;
    (0..STEPS)
        .map(|step| {
            let around = f32::from(step) / f32::from(STEPS) * TAU;
            let point = Vec2::from_angle(around) * radii;
            center + Vec2::from_angle(angle).rotate(point)
        })
        .collect()
}

/// Points around a rectangle with round corners.
pub fn round_rect(area: Rect, radius: f32) -> Vec<Vec2> {
    const STEPS: u8 = 12;
    let inner = area.inflate(-radius);
    let corners = [
        inner.max,
        Vec2::new(inner.min.x, inner.max.y),
        inner.min,
        Vec2::new(inner.max.x, inner.min.y),
    ];
    corners
        .into_iter()
        .zip(0_u8..)
        .flat_map(|(corner, quarter)| {
            (0..=STEPS).map(move |step| {
                let turn = f32::from(quarter) + f32::from(step) / f32::from(STEPS);
                corner + Vec2::from_angle(turn * TAU / 4.0) * radius
            })
        })
        .collect()
}

// Helper functions

fn channels(color: Color) -> Vec4 {
    color.to_srgba().to_vec4()
}

fn distance_to_segment(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let line = to - from;
    let share = (point - from).dot(line) / line.length_squared().max(f32::EPSILON);
    point.distance(from + line * share.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> Pen {
        Pen::new(Rect::new(0.0, 0.0, 20.0, 20.0), 1.0)
    }

    fn opacity(pen: &Pen, x: u32, y: u32) -> f32 {
        pen.pixels[(y * pen.size.x + x) as usize].w
    }

    #[test]
    fn line_covers_only_its_own_width() {
        let mut pen = sheet();

        pen.draw(
            &[Vec2::new(2.0, 10.0), Vec2::new(18.0, 10.0)],
            Style::line(2.0),
        );

        assert!(opacity(&pen, 10, 10) > 0.99);
        assert!(opacity(&pen, 10, 13) < 0.01);
    }

    #[test]
    fn solid_outline_hides_what_is_behind_it() {
        let mut pen = sheet();
        let square = round_rect(Rect::new(4.0, 4.0, 16.0, 16.0), 2.0);

        pen.draw(
            &[Vec2::new(0.0, 10.0), Vec2::new(20.0, 10.0)],
            Style::line(2.0),
        );
        pen.draw(&square, Style::solid(1.0));

        let center = pen.pixels[(10 * pen.size.x + 10) as usize];
        assert!((center - channels(INK)).length() < 0.01);
        assert!(opacity(&pen, 0, 0) < 0.01);
    }

    #[test]
    fn drawing_outside_the_sheet_is_cut_off() {
        let mut pen = sheet();

        pen.draw(
            &ellipse(Vec2::ZERO, Vec2::splat(40.0), 0.0),
            Style::solid(3.0),
        );
        pen.draw(&[Vec2::splat(-9.0), Vec2::splat(-5.0)], Style::line(1.0));

        assert!(opacity(&pen, 10, 10) > 0.99);
    }

    #[test]
    fn erased_part_is_blank() {
        let mut pen = sheet();
        pen.draw(
            &[Vec2::new(0.0, 10.0), Vec2::new(20.0, 10.0)],
            Style::line(2.0),
        );

        pen.erase(Rect::new(5.0, 5.0, 15.0, 15.0));

        assert!(opacity(&pen, 10, 10) < 0.01);
        assert!(opacity(&pen, 2, 10) > 0.9);
    }

    #[test]
    fn mirrored_line_appears_on_both_sides() {
        let mut pen = sheet();

        pen.draw_mirrored(
            &[Vec2::new(4.0, 2.0), Vec2::new(4.0, 18.0)],
            10.0,
            Style::line(2.0),
        );

        assert!(opacity(&pen, 4, 10) > 0.9);
        assert!(opacity(&pen, 15, 10) > 0.9);
        assert!(opacity(&pen, 10, 10) < 0.01);
    }
}
