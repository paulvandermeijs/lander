//! # Icons
//!
//! Small signs in the drawing. Each kind of cargo has the outline of its real
//! shape: a case, a drum or a canister.

use bevy::prelude::*;

use super::{
    LINE,
    pen::{Pen, Style, ellipse, round_rect},
};
use crate::cargo::Grade;

/// Width and height of an icon in the interface.
pub const SIZE: f32 = 16.0;

/// Pixels per unit, enough for the sharpest screens.
const DETAIL: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Base,
    Cargo(Grade),
    /// Points to the right.
    Arrow,
    /// The lander on the map, pointing up.
    Lander,
}

/// The drawn icons.
#[derive(Resource)]
pub struct Icons {
    base: Handle<Image>,
    case: Handle<Image>,
    drum: Handle<Image>,
    canister: Handle<Image>,
    arrow: Handle<Image>,
    lander: Handle<Image>,
}

impl Icons {
    pub fn get(&self, icon: Icon) -> Handle<Image> {
        let handle = match icon {
            Icon::Base => &self.base,
            Icon::Cargo(Grade::Supplies) => &self.case,
            Icon::Cargo(Grade::Instruments) => &self.drum,
            Icon::Cargo(Grade::Samples) => &self.canister,
            Icon::Arrow => &self.arrow,
            Icon::Lander => &self.lander,
        };
        handle.clone()
    }
}

/// Draws the icons before anything needs them.
pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, draw);
}

/// A node that shows an icon.
pub fn node(image: Handle<Image>) -> impl Bundle {
    (
        ImageNode::new(image),
        Node {
            width: px(SIZE),
            height: px(SIZE),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

// Helper functions

fn draw(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let outline = Style::outline(1.3);
    let mut icon = |sketch: &dyn Fn(&mut Pen)| {
        let mut pen = Pen::new(Rect::new(0.0, 0.0, SIZE, SIZE), DETAIL);
        sketch(&mut pen);
        images.add(pen.finish())
    };

    let icons = Icons {
        base: icon(&|pen| {
            let dome: Vec<Vec2> = ellipse(Vec2::new(8.0, 12.0), Vec2::new(7.0, 8.0), 0.0)
                .into_iter()
                .map(|point| point.min(Vec2::new(16.0, 12.0)))
                .collect();
            pen.draw(&dome, outline);
        }),
        case: icon(&|pen| pen.draw(&round_rect(Rect::new(2.0, 4.0, 14.0, 12.0), 0.5), outline)),
        drum: icon(&|pen| {
            let lid = ellipse(Vec2::new(8.0, 4.0), Vec2::new(5.0, 1.8), 0.0);
            let bottom = ellipse(Vec2::new(8.0, 12.0), Vec2::new(5.0, 1.8), 0.0);
            let half = bottom.len() / 2;
            let body: Vec<Vec2> = [Vec2::new(13.0, 4.0)]
                .into_iter()
                .chain(bottom.into_iter().take(half + 1))
                .chain([Vec2::new(3.0, 4.0)])
                .collect();
            pen.draw(&body, Style::line(1.3));
            pen.draw(&lid, outline);
        }),
        canister: icon(&|pen| {
            pen.draw(&round_rect(Rect::new(4.5, 2.0, 11.5, 14.0), 3.5), outline);
        }),
        arrow: icon(&|pen| {
            let head = [(13.0, 8.0), (3.0, 4.6), (3.0, 11.4)].map(Vec2::from);
            pen.draw(&head, Style::outline(0.3).filled(LINE));
        }),
        lander: icon(&|pen| {
            let hull = [(8.0, 1.0), (13.5, 14.0), (2.5, 14.0)].map(Vec2::from);
            pen.draw(&hull, Style::outline(0.3).filled(LINE));
        }),
    };
    commands.insert_resource(icons);
}
