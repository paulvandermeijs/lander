//! # Interface
//!
//! The game as a technical drawing: white lines and lettering on ink, with a
//! window to the Moon. Instruments, site labels, messages and menus.

mod banner;
mod frame;
mod gauges;
mod hud;
mod icons;
mod instrument;
mod lander_drawing;
mod map;
mod markers;
mod menu;
mod pen;
mod purpose;
mod sheet;
mod view;

use bevy::prelude::*;

/// Dark blue paper.
const INK: Color = Color::srgb(0.027, 0.051, 0.11);
const LINE: Color = Color::srgb(0.945, 0.953, 0.965);
/// Captions and secondary lines.
const FAINT: Color = Color::srgba(0.945, 0.953, 0.965, 0.62);
/// The only colour in the drawing, for values that will cost a lander.
const ALARM: Color = Color::srgb(1.0, 0.416, 0.239);

/// How the interface adapts to the device.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Narrow instruments, most of them at the top of the screen.
    pub compact: bool,
    /// The player flies with buttons on the screen instead of a keyboard.
    pub touch: bool,
}

/// Whether the player has shrunk the drawing to the values needed to land.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Minimized(pub bool);

/// Adds the complete interface.
pub fn plugin(app: &mut App) {
    app.init_resource::<Layout>()
        .init_resource::<Minimized>()
        .add_plugins((
            icons::plugin,
            view::plugin,
            frame::plugin,
            hud::plugin,
            map::plugin,
            markers::plugin,
            banner::plugin,
            menu::plugin,
        ))
        .add_systems(PreStartup, load_lettering)
        .add_systems(PostUpdate, sheet::rule.before(bevy::ui::UiSystems::Layout));
}

// Helper functions

/// Makes the lettering of the drawing the default for all text.
fn load_lettering(mut fonts: ResMut<Assets<Font>>) {
    let font = Font::from_bytes(include_bytes!("../assets/fonts/lander-lettering.ttf").to_vec());
    if let Err(error) = fonts.insert(AssetId::default(), font) {
        warn!("Couldn't load the lettering: {error}");
    }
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
        TextLayout::no_wrap(),
    )
}
