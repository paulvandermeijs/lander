//! # Interface
//!
//! Instruments, site markers, messages and menus.

mod banner;
mod hud;
mod markers;
mod menu;

use bevy::prelude::*;

const TEXT: Color = Color::srgb(0.93, 0.92, 0.88);
const DIM: Color = Color::srgba(0.93, 0.92, 0.88, 0.5);
const GOOD: Color = Color::srgb(0.55, 0.95, 0.68);
const CAUTION: Color = Color::srgb(1.0, 0.72, 0.28);
const DANGER: Color = Color::srgb(1.0, 0.36, 0.28);

/// Adds the complete interface.
pub fn plugin(app: &mut App) {
    app.add_plugins((hud::plugin, markers::plugin, banner::plugin, menu::plugin));
}

/// A line of text in the house style.
fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::splat(1.5),
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
    )
}
