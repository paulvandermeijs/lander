//! # Plan
//!
//! Which building joins the base in which sector. What the cargo of one sector
//! has paid for is still there in the next.

use std::ops::RangeInclusive;

use bevy::prelude::*;

use crate::scene::props::Prop;

/// From this sector on the base doesn't grow any further.
#[cfg(test)]
pub const COMPLETE: u32 = 8;

const FOREVER: u32 = u32::MAX;

/// Every building: the sectors it stands in, its place relative to the middle
/// of the landing area and how far it is turned.
const BUILDINGS: [(RangeInclusive<u32>, Prop, Vec2, f32); 15] = [
    (1..=FOREVER, Prop::Habitat, Vec2::new(-10.0, -23.0), 0.6),
    (1..=FOREVER, Prop::Mast, Vec2::new(2.0, -30.0), -0.5),
    (1..=FOREVER, Prop::Solar, Vec2::new(-22.0, -31.0), 0.0),
    // Makes room for the hub.
    (1..=2, Prop::Tank, Vec2::new(9.0, -14.0), -0.3),
    (1..=2, Prop::Locker, Vec2::new(14.5, -15.5), 0.25),
    (2..=FOREVER, Prop::Tanks, Vec2::new(-24.0, -19.0), -0.55),
    (2..=FOREVER, Prop::Solar, Vec2::new(-31.0, -38.0), 0.0),
    (3..=FOREVER, Prop::Hub, Vec2::new(13.5, -24.0), 0.0),
    (4..=FOREVER, Prop::Container, Vec2::new(-36.5, -18.0), 0.25),
    (5..=FOREVER, Prop::Tower, Vec2::new(25.5, -35.0), 0.2),
    (5..=FOREVER, Prop::Solar, Vec2::new(-40.0, -38.0), 0.0),
    (6..=FOREVER, Prop::Habitat, Vec2::new(36.0, -25.0), 0.6),
    (7..=FOREVER, Prop::Tower, Vec2::new(33.5, -38.0), 0.5),
    (8..=FOREVER, Prop::Tanks, Vec2::new(-34.0, -29.0), -0.55),
    (8..=FOREVER, Prop::Tank, Vec2::new(25.5, -17.0), 0.3),
];

/// Corridors with the first sector they stand in. Both ends are inside the hulls
/// and the side with the lit windows is on the right going from start to end.
const CORRIDORS: [(u32, Vec2, Vec2); 2] = [
    (3, Vec2::new(8.9, -24.0), Vec2::new(-6.3, -23.5)),
    (6, Vec2::new(32.4, -25.0), Vec2::new(18.1, -24.5)),
];

/// The buildings of a sector.
pub fn buildings(sector: u32) -> impl Iterator<Item = (Prop, Vec2, f32)> {
    BUILDINGS
        .into_iter()
        .filter(move |(sectors, ..)| sectors.contains(&sector))
        .map(|(_, prop, place, turn)| (prop, place, turn))
}

/// The start and the end of the corridors of a sector.
pub fn corridors(sector: u32) -> impl Iterator<Item = (Vec2, Vec2)> {
    CORRIDORS
        .into_iter()
        .filter(move |(since, ..)| *since <= sector)
        .map(|(_, start, end)| (start, end))
}

/// Size of a model that gives its doors and railings the height people need.
pub fn size(prop: Prop) -> f32 {
    match prop {
        Prop::Habitat => 16.0,
        Prop::Hub => 15.5,
        Prop::Tanks => 10.0,
        Prop::Tower => 18.5,
        Prop::Container => 10.5,
        Prop::Mast => 12.5,
        Prop::Solar => 8.5,
        Prop::Tank => 3.4,
        Prop::Locker => 4.4,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sites::yard_half_width;

    /// Radius of the ground that a building takes.
    fn reach(prop: Prop) -> f32 {
        let share = match prop {
            Prop::Tower | Prop::Mast => 0.18,
            Prop::Solar => 0.42,
            _ => 0.49,
        };
        size(prop) * share
    }

    #[test]
    fn base_grows_until_it_is_complete() {
        // Small things make room for larger ones, so the size counts.
        let volume = |sector| -> f32 {
            let volumes = buildings(sector).map(|(prop, ..)| size(prop).powi(3));
            volumes.sum()
        };

        for sector in 1..COMPLETE {
            assert!(volume(sector) < volume(sector + 1), "sector {sector}");
        }
    }

    #[test]
    fn buildings_stay_clear_of_each_other() {
        for sector in 1..=COMPLETE {
            let buildings: Vec<_> = buildings(sector).collect();
            for (index, (prop, place, _)) in buildings.iter().enumerate() {
                for (other, spot, _) in &buildings[index + 1..] {
                    let room = place.distance(*spot) - reach(*prop) - reach(*other);
                    assert!(room > -1.5, "{prop:?} {other:?} {room}");
                }
            }
        }
    }

    #[test]
    fn buildings_stay_inside_the_yard() {
        for sector in 1..=COMPLETE {
            for (prop, place, _) in buildings(sector) {
                let side = place.x.abs() + reach(prop);
                assert!(side < yard_half_width(sector) + 2.0, "{sector} {prop:?}");
            }
        }
    }
}
