//! # View
//!
//! Where the world is on the screen, and which part of the screen the drawing
//! leaves open for it.

use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::{Layout, Minimized};
use crate::scene::FlightCamera;

/// Width of the ink around the wide drawing.
pub const MARGIN: f32 = 24.0;

/// The left margin also holds the scale for the height.
pub const LEFT_MARGIN: f32 = 36.0;

/// Height of the instrument table below the wide drawing.
pub const TABLE_HEIGHT: f32 = 104.0;

/// Height of one row in the tables of a small screen.
pub const COMPACT_ROW: f32 = 46.0;

/// Keeps a line that starts halfway a pixel from being rounded away.
const ROUNDING: f32 = 1.001;

/// Shape of the screen and the interface on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A window on a computer.
    Wide,
    /// A phone held upright.
    Tall,
    /// A phone on its side.
    Low,
}

/// The part of the screen that shows the world, in interface units.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub shape: Shape,
    pub screen: Vec2,
    pub open: Rect,
    /// Thickness of a ruled line, a whole number of pixels on the screen.
    pub rule: f32,
}

impl Window {
    fn new(screen: Vec2, density: f32, layout: Layout, minimized: Minimized) -> Self {
        let rule = density.round().max(1.0) * ROUNDING / density;
        let shape = if !layout.compact {
            Shape::Wide
        } else if screen.x > screen.y {
            Shape::Low
        } else {
            Shape::Tall
        };
        let mut open = Rect::from_corners(Vec2::ZERO, screen);
        match (shape, minimized.0) {
            (Shape::Wide, false) => {
                open.min = Vec2::new(LEFT_MARGIN, MARGIN);
                open.max -= Vec2::new(MARGIN, MARGIN + TABLE_HEIGHT);
            }
            (Shape::Tall, false) => open.min.y = COMPACT_ROW * 4.0 + 16.0,
            (Shape::Tall, true) => open.min.y = COMPACT_ROW * 2.0 + 8.0,
            (Shape::Wide, true) | (Shape::Low, _) => {}
        }

        Self {
            shape,
            screen,
            open,
            rule,
        }
    }
}

impl Default for Window {
    fn default() -> Self {
        Self::new(
            Vec2::new(1440.0, 810.0),
            1.0,
            Layout::default(),
            Minimized::default(),
        )
    }
}

/// Finds points of the world on the screen, in interface units.
#[derive(SystemParam)]
pub struct Projector<'w, 's> {
    scale: Res<'w, UiScale>,
    cameras: Query<'w, 's, (&'static Camera, &'static Transform), With<FlightCamera>>,
}

impl Projector<'_, '_> {
    pub fn place(&self, point: Vec3) -> Option<Vec2> {
        let (camera, transform) = self.cameras.single().ok()?;
        let spot = camera
            .world_to_viewport(&GlobalTransform::from(*transform), point)
            .ok()?;
        Some(spot / self.scale.0)
    }
}

/// Keeps track of the open part of the screen.
pub fn plugin(app: &mut App) {
    app.init_resource::<Window>()
        .add_systems(PreUpdate, measure);
}

// Helper functions

fn measure(
    windows: Query<&bevy::window::Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    layout: Res<Layout>,
    minimized: Res<Minimized>,
    mut view: ResMut<Window>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let screen = window.size() / scale.0;
    let density = window.scale_factor() * scale.0;
    view.set_if_neq(Window::new(screen, density, *layout, *minimized));
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPACT: Layout = Layout {
        compact: true,
        touch: true,
    };

    #[test]
    fn minimizing_opens_the_whole_screen() {
        let screen = Vec2::new(1440.0, 810.0);

        let full = Window::new(screen, 1.0, Layout::default(), Minimized(false));
        let minimized = Window::new(screen, 1.0, Layout::default(), Minimized(true));

        assert!(full.open.height() < screen.y - TABLE_HEIGHT);
        assert_eq!(minimized.open.size(), screen);
    }

    #[test]
    fn ruled_lines_are_whole_pixels_wherever_they_start() {
        for density in [0.4, 0.74, 0.8, 1.0, 1.3, 2.0] {
            let screen = Vec2::new(1440.0, 810.0);
            let window = Window::new(screen, density, Layout::default(), Minimized(false));

            let pixels = window.rule * density;
            let start = 29.5_f32;
            let drawn = (start + pixels).round() - start.round();

            assert!(drawn >= 1.0);
            assert!((pixels - pixels.round()).abs() < 0.01);
        }
    }

    #[test]
    fn shape_follows_the_way_a_phone_is_held() {
        let upright = Window::new(Vec2::new(390.0, 844.0), 1.0, COMPACT, Minimized(false));
        let sideways = Window::new(Vec2::new(844.0, 390.0), 1.0, COMPACT, Minimized(false));

        assert_eq!(upright.shape, Shape::Tall);
        assert_eq!(sideways.shape, Shape::Low);
    }
}
