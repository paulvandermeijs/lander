//! # Cargo
//!
//! Crates wait at their sites, get hoisted on board after a landing and are
//! unloaded at the base for points.

use bevy::prelude::*;

use crate::{
    lander::{Lander, SmoothPose, Wreck},
    mission::{Mission, MissionEvent, SectorStarted, sector_bonus},
    terrain::Terrain,
};

/// Crates that fit in the lander.
pub const CAPACITY: usize = 2;

/// Seconds to hoist or lower a crate.
const TRANSFER_SECONDS: f32 = 1.8;

/// Share of the tank that is refilled per second at the base.
const REFUEL_RATE: f32 = 0.35;

/// How far a crate stands in front of the flight plane.
const CRATE_DEPTH: f32 = 6.2;

/// Height of the pallets for delivered crates above the ground of the base.
pub const RACK_HEIGHT: f32 = 0.32;

/// Distance from the middle of the base to the first crate on the rack.
pub const RACK_START: f32 = 12.6;

/// Room for each crate on the rack.
pub const RACK_SPACING: f32 = 1.9;

/// Position of the rack across the flight plane.
pub const RACK_DEPTH: f32 = -7.0;

/// How much a crate is worth and how heavy it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    Supplies,
    Instruments,
    Samples,
}

impl Grade {
    pub fn value(self) -> u32 {
        match self {
            Self::Supplies => 100,
            Self::Instruments => 250,
            Self::Samples => 500,
        }
    }

    /// Mass in kilograms.
    pub fn mass(self) -> f32 {
        match self {
            Self::Supplies => 350.0,
            Self::Instruments => 600.0,
            Self::Samples => 950.0,
        }
    }

    fn for_distance(distance: f32) -> Self {
        if distance < 90.0 {
            Self::Supplies
        } else if distance < 170.0 {
            Self::Instruments
        } else {
            Self::Samples
        }
    }
}

/// Where a crate is on its way to the base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CargoState {
    Waiting,
    Loading { slot: usize, progress: f32 },
    Aboard { slot: usize },
    Unloading { slot: usize, progress: f32 },
    Delivered,
}

/// A crate that has to go to the base.
#[derive(Component, Debug)]
pub struct Cargo {
    pub grade: Grade,
    pub site: usize,
    pub state: CargoState,
    home: Transform,
    rack: Transform,
}

impl Cargo {
    fn slot(&self) -> Option<usize> {
        match self.state {
            CargoState::Loading { slot, .. }
            | CargoState::Aboard { slot }
            | CargoState::Unloading { slot, .. } => Some(slot),
            CargoState::Waiting | CargoState::Delivered => None,
        }
    }
}

/// Moves the cargo through the mission.
pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            spawn_cargo,
            drop_after_crash,
            transfer_cargo,
            refuel,
            place_cargo,
        )
            .chain(),
    );
}

// Helper functions

fn spawn_cargo(
    mut commands: Commands,
    mut started: MessageReader<SectorStarted>,
    terrain: Res<Terrain>,
    previous: Query<Entity, With<Cargo>>,
) {
    if started.read().count() == 0 {
        return;
    }
    for entity in &previous {
        commands.entity(entity).despawn();
    }

    let base = terrain.sites[0];
    for (site, place) in terrain.sites.iter().enumerate().skip(1) {
        let grade = Grade::for_distance((place.x - base.x).abs());
        let ground = |x: f32, z: f32| Vec3::new(x, terrain.height(x, z), z);
        let home = Transform::from_translation(ground(place.x + 1.0, CRATE_DEPTH))
            .with_rotation(Quat::from_rotation_y(0.4 + site as f32));
        let shelf = site as f32 - 1.0;
        let rack = Vec3::new(
            base.x + RACK_START + shelf * RACK_SPACING,
            base.soil() + RACK_HEIGHT,
            RACK_DEPTH,
        );
        let rack =
            Transform::from_translation(rack).with_rotation(Quat::from_rotation_y(shelf * 0.13));
        commands.spawn((
            Name::new("Cargo"),
            Cargo {
                grade,
                site,
                state: CargoState::Waiting,
                home,
                rack,
            },
            home,
            Visibility::default(),
        ));
    }
}

fn drop_after_crash(mut wrecks: MessageReader<Wreck>, mut cargo: Query<&mut Cargo>) {
    if wrecks.read().count() == 0 {
        return;
    }
    for mut cargo in &mut cargo {
        if cargo.state != CargoState::Delivered {
            cargo.state = CargoState::Waiting;
        }
    }
}

fn transfer_cargo(
    time: Res<Time>,
    mission: Res<Mission>,
    mut landers: Query<&mut Lander>,
    mut cargo: Query<&mut Cargo>,
    mut events: MessageWriter<MissionEvent>,
) {
    let Ok(mut lander) = landers.single_mut() else {
        return;
    };
    let site = lander.landed_site();
    let step = time.delta_secs() / TRANSFER_SECONDS;

    let mut busy = false;
    let mut delivered = false;
    for mut cargo in &mut cargo {
        let next = advance(cargo.state, cargo.site, site, step);
        if next == cargo.state {
            continue;
        }
        match next {
            CargoState::Aboard { .. } if matches!(cargo.state, CargoState::Loading { .. }) => {
                events.write(MissionEvent::CargoLoaded);
            }
            CargoState::Delivered => {
                events.write(MissionEvent::CargoDelivered(cargo.grade.value()));
                delivered = true;
            }
            CargoState::Loading { .. } | CargoState::Unloading { .. } => busy = true,
            _ => {}
        }
        cargo.state = next;
    }

    if !busy {
        start_transfer(site, &mut cargo);
    }
    lander.payload = cargo
        .iter()
        .filter(|cargo| cargo.slot().is_some())
        .map(|cargo| cargo.grade.mass())
        .sum();

    let all_delivered = cargo
        .iter()
        .all(|cargo| cargo.state == CargoState::Delivered);
    if delivered && all_delivered {
        events.write(MissionEvent::SectorCleared(sector_bonus(mission.sector)));
    }
}

/// Continues a running transfer, or cancels it when the lander has left.
fn advance(state: CargoState, home: usize, landed: Option<usize>, step: f32) -> CargoState {
    match state {
        CargoState::Loading { slot, progress } => {
            if landed != Some(home) {
                return CargoState::Waiting;
            }
            let progress = progress + step;
            if progress >= 1.0 {
                return CargoState::Aboard { slot };
            }
            CargoState::Loading { slot, progress }
        }
        CargoState::Unloading { slot, progress } => {
            if landed != Some(0) {
                return CargoState::Aboard { slot };
            }
            let progress = progress + step;
            if progress >= 1.0 {
                return CargoState::Delivered;
            }
            CargoState::Unloading { slot, progress }
        }
        other => other,
    }
}

/// Starts moving the next crate when the lander stands in the right place.
fn start_transfer(landed: Option<usize>, cargo: &mut Query<&mut Cargo>) {
    let Some(landed) = landed else {
        return;
    };

    if landed == 0 {
        for mut cargo in cargo.iter_mut() {
            if let CargoState::Aboard { slot } = cargo.state {
                cargo.state = CargoState::Unloading {
                    slot,
                    progress: 0.0,
                };
                return;
            }
        }
        return;
    }

    let free = (0..CAPACITY).find(|slot| cargo.iter().all(|cargo| cargo.slot() != Some(*slot)));
    let Some(slot) = free else {
        return;
    };
    for mut cargo in cargo.iter_mut() {
        if cargo.site == landed && cargo.state == CargoState::Waiting {
            cargo.state = CargoState::Loading {
                slot,
                progress: 0.0,
            };
            return;
        }
    }
}

fn refuel(time: Res<Time>, mut landers: Query<&mut Lander>) {
    for mut lander in &mut landers {
        if lander.landed_site() == Some(0) && lander.fuel < 1.0 {
            lander.fuel = (lander.fuel + REFUEL_RATE * time.delta_secs()).min(1.0);
        }
    }
}

/// Puts every crate where its state says it is.
fn place_cargo(landers: Query<&SmoothPose>, mut cargo: Query<(&Cargo, &mut Transform)>) {
    let pose = landers.single().ok().map(SmoothPose::turned);
    for (cargo, mut transform) in &mut cargo {
        let bay = |slot: usize| pose.map_or(cargo.home, |pose| pose * bay_offset(slot));
        *transform = match cargo.state {
            CargoState::Waiting => cargo.home,
            CargoState::Delivered => cargo.rack,
            CargoState::Aboard { slot } => bay(slot),
            CargoState::Loading { slot, progress } => hoist(cargo.home, bay(slot), progress),
            CargoState::Unloading { slot, progress } => hoist(bay(slot), cargo.rack, progress),
        };
    }
}

/// Position of a cargo slot on the forks in front of the tanks.
fn bay_offset(slot: usize) -> Transform {
    let side = if slot == 0 { -0.88 } else { 0.88 };
    Transform::from_xyz(side, -1.44, 3.6).with_scale(Vec3::splat(0.92))
}

/// A crate swinging from one place to another in a low arc.
fn hoist(from: Transform, to: Transform, progress: f32) -> Transform {
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let mut transform = from;
    transform.translation = from.translation.lerp(to.translation, eased);
    transform.translation.y += (eased * std::f32::consts::PI).sin() * 1.1;
    transform.rotation = from.rotation.slerp(to.rotation, eased);
    transform.scale = from.scale.lerp(to.scale, eased);
    transform
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loading_is_cancelled_when_the_lander_leaves() {
        let loading = CargoState::Loading {
            slot: 0,
            progress: 0.5,
        };

        assert_eq!(advance(loading, 2, None, 0.1), CargoState::Waiting);
    }

    #[test]
    fn unloading_ends_with_a_delivery() {
        let unloading = CargoState::Unloading {
            slot: 1,
            progress: 0.95,
        };

        assert_eq!(advance(unloading, 2, Some(0), 0.1), CargoState::Delivered);
    }

    #[test]
    fn farther_cargo_is_worth_more() {
        let near = Grade::for_distance(60.0).value();
        let far = Grade::for_distance(250.0).value();

        assert!(far > near);
    }
}
