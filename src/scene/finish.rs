//! # Finish
//!
//! The materials shared by all man-made objects.

use std::collections::HashMap;

use bevy::prelude::*;

use super::textures;

/// How a surface looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Finish {
    /// Smooth, polished gold for round tanks.
    PolishedGold,
    /// Smooth gold that stays bright when it faces the black sky.
    SatinGold,
    /// Satin metal without creases, for frames and struts.
    Steel,
    /// Smooth metal for wires, seams and small fittings.
    Trim,
    Aluminium,
    Panel,
    /// Smooth white paint.
    White,
    DarkPanel,
    Nozzle,
    Glass,
    Orange,
    Solar,
    LampWhite,
    /// Lit cabin behind a window.
    LampWarm,
    LampAmber,
    LampRed,
    LampGreen,
}

impl Finish {
    const ALL: [Self; 17] = [
        Self::PolishedGold,
        Self::SatinGold,
        Self::Steel,
        Self::Trim,
        Self::Aluminium,
        Self::Panel,
        Self::White,
        Self::DarkPanel,
        Self::Nozzle,
        Self::Glass,
        Self::Orange,
        Self::Solar,
        Self::LampWhite,
        Self::LampWarm,
        Self::LampAmber,
        Self::LampRed,
        Self::LampGreen,
    ];

    /// Whether this is a lamp rather than a lit surface.
    pub fn glows(self) -> bool {
        self.lamp_color().is_some()
    }

    fn lamp_color(self) -> Option<LinearRgba> {
        match self {
            Self::LampWhite => Some(LinearRgba::rgb(9.0, 8.4, 7.4)),
            Self::LampWarm => Some(LinearRgba::rgb(3.4, 2.1, 0.85)),
            Self::LampAmber => Some(LinearRgba::rgb(14.0, 5.6, 0.7)),
            Self::LampRed => Some(LinearRgba::rgb(14.0, 0.8, 0.4)),
            Self::LampGreen => Some(LinearRgba::rgb(1.0, 10.0, 4.0)),
            _ => None,
        }
    }
}

/// Handles to the material of every finish.
#[derive(Resource)]
pub struct Finishes(HashMap<Finish, Handle<StandardMaterial>>);

impl Finishes {
    pub fn get(&self, finish: Finish) -> Handle<StandardMaterial> {
        self.0[&finish].clone()
    }
}

/// Prepares the materials before anything is built with them.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, create_finishes);
}

// Helper functions

fn create_finishes(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let creased = images.add(textures::crumpled_foil(0.035));
    let finishes = Finish::ALL
        .into_iter()
        .map(|finish| {
            let material = material(finish, &creased);
            (finish, materials.add(material))
        })
        .collect();
    commands.insert_resource(Finishes(finishes));
}

fn material(finish: Finish, creased: &Handle<Image>) -> StandardMaterial {
    if let Some(color) = finish.lamp_color() {
        return StandardMaterial {
            base_color: Color::LinearRgba(color),
            unlit: true,
            ..default()
        };
    }

    // Colour, metalness and roughness.
    let (color, metallic, perceptual_roughness) = match finish {
        Finish::PolishedGold => (Color::linear_rgb(1.0, 0.56, 0.14), 0.95, 0.21),
        Finish::SatinGold => (Color::linear_rgb(1.0, 0.56, 0.14), 0.78, 0.26),
        Finish::Steel => (Color::linear_rgb(0.5, 0.505, 0.52), 0.82, 0.36),
        Finish::Trim => (Color::linear_rgb(0.6, 0.6, 0.6), 0.6, 0.5),
        Finish::Aluminium => (Color::linear_rgb(0.62, 0.61, 0.58), 0.85, 0.42),
        Finish::Panel => (Color::linear_rgb(0.4, 0.388, 0.35), 0.25, 0.5),
        Finish::White => (Color::linear_rgb(0.5, 0.495, 0.48), 0.0, 0.42),
        Finish::DarkPanel => (Color::linear_rgb(0.085, 0.085, 0.092), 0.35, 0.46),
        Finish::Nozzle => (Color::linear_rgb(0.12, 0.11, 0.1), 0.8, 0.5),
        Finish::Glass => (Color::linear_rgb(0.015, 0.017, 0.02), 0.2, 0.08),
        Finish::Orange => (Color::linear_rgb(0.75, 0.16, 0.02), 0.0, 0.6),
        _ => (Color::linear_rgb(0.01, 0.014, 0.034), 0.4, 0.24),
    };
    let normal_map = match finish {
        Finish::Panel | Finish::DarkPanel | Finish::Aluminium => Some(creased.clone()),
        _ => None,
    };
    let thin_shell = matches!(finish, Finish::Nozzle | Finish::Solar);

    StandardMaterial {
        base_color: color,
        metallic,
        perceptual_roughness,
        normal_map_texture: normal_map,
        double_sided: thin_shell,
        cull_mode: (!thin_shell).then_some(bevy::render::render_resource::Face::Back),
        ..default()
    }
}
