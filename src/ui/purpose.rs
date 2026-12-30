//! # Purpose
//!
//! What there is to do at a site.

use bevy::prelude::*;

use super::icons::Icon;
use crate::cargo::{Cargo, CargoState, Grade};

/// Why a pilot would fly to a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Base,
    Pickup(Grade),
}

impl Purpose {
    pub fn icon(self) -> Icon {
        match self {
            Self::Base => Icon::Base,
            Self::Pickup(grade) => Icon::Cargo(grade),
        }
    }

    pub fn short_name(self) -> String {
        match self {
            Self::Base => "BASE".into(),
            Self::Pickup(grade) => grade.value().to_string(),
        }
    }

    pub fn name(self) -> String {
        match self {
            Self::Base => "BASE".into(),
            Self::Pickup(grade) => format!("CARGO {}", grade.value()),
        }
    }
}

/// The purpose of a site, or nothing when there is no reason to go.
pub fn purpose(site: usize, cargo: &Query<&Cargo>) -> Option<Purpose> {
    if site == 0 {
        return Some(Purpose::Base);
    }
    let waiting = cargo
        .iter()
        .find(|cargo| cargo.site == site && cargo.state == CargoState::Waiting)?;
    Some(Purpose::Pickup(waiting.grade))
}
