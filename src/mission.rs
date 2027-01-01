//! # Mission
//!
//! Score, remaining landers and the progression through the sectors.

use bevy::prelude::*;

use crate::{
    lander::{CrashReason, SpawnLander},
    terrain::Terrain,
};

/// Landers available at the start of a game.
const STARTING_LANDERS: u32 = 3;

/// Upper limit for landers earned by clearing sectors.
const MAX_LANDERS: u32 = 5;

/// Points for clearing a sector, multiplied by its number.
const SECTOR_BONUS: u32 = 500;

/// Points for a gentle touchdown on a site that wasn't visited before.
const SOFT_LANDING_BONUS: u32 = 50;

/// Seconds between losing a lander and the next one, or the end of the game.
const RECOVERY_SECONDS: f32 = 4.0;

/// Seconds to enjoy a cleared sector before the next one starts.
const TRANSFER_SECONDS: f32 = 5.0;

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Title,
    /// The page with the settings, which belongs to the title screen.
    Options,
    Playing,
    GameOver,
}

/// Progress of the current game.
#[derive(Resource, Debug, Default)]
pub struct Mission {
    pub score: u32,
    pub best: u32,
    pub sector: u32,
    pub landers: u32,
    visited: Vec<usize>,
    recovery: Option<f32>,
    transfer: Option<f32>,
}

/// Something worth telling the player about.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub enum MissionEvent {
    /// The feet on one side met the ground, coming down at `speed`.
    GroundContact {
        speed: f32,
    },
    /// The lander came to rest.
    TouchedDown {
        site: Option<usize>,
        speed: f32,
    },
    SoftLanding(u32),
    LiftedOff,
    Crashed(CrashReason),
    CargoLoaded,
    CargoDelivered(u32),
    SectorCleared(u32),
    FuelLow,
}

/// Sent when a sector starts from scratch, also when it is played again.
#[derive(Message)]
pub struct SectorStarted;

/// Systems that move the game along. A new sector needs its lander in the same
/// frame, or the old one is still there when the ground changes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MissionRules;

/// Runs the course of the game from the title screen onwards.
pub fn plugin(app: &mut App) {
    app.init_state::<AppState>()
        .init_resource::<Mission>()
        .add_message::<MissionEvent>()
        .add_message::<SectorStarted>()
        .add_systems(Startup, prepare_first_sector)
        .add_systems(OnEnter(AppState::Playing), start_game)
        // A game that the player ends leaves no lander in flight behind.
        .add_systems(
            OnTransition {
                exited: AppState::Playing,
                entered: AppState::Title,
            },
            start_game,
        )
        .add_systems(
            Update,
            (award_events, recover_lander, transfer_to_next_sector)
                .chain()
                .in_set(MissionRules)
                .run_if(in_state(AppState::Playing)),
        );
}

/// Points for clearing `sector`.
pub fn sector_bonus(sector: u32) -> u32 {
    SECTOR_BONUS * sector
}

// Helper functions

fn prepare_first_sector(
    mut commands: Commands,
    mut mission: ResMut<Mission>,
    mut started: MessageWriter<SectorStarted>,
    mut spawn: MessageWriter<SpawnLander>,
) {
    mission.sector = 1;
    commands.insert_resource(Terrain::new(1));
    started.write(SectorStarted);
    spawn.write(SpawnLander);
}

fn start_game(
    mut mission: ResMut<Mission>,
    mut terrain: ResMut<Terrain>,
    mut started: MessageWriter<SectorStarted>,
    mut spawn: MessageWriter<SpawnLander>,
) {
    *mission = Mission {
        best: mission.best,
        sector: 1,
        landers: STARTING_LANDERS,
        ..default()
    };
    if terrain.sector != 1 {
        *terrain = Terrain::new(1);
    }
    started.write(SectorStarted);
    spawn.write(SpawnLander);
}

fn award_events(
    mut mission: ResMut<Mission>,
    mut events: ParamSet<(MessageReader<MissionEvent>, MessageWriter<MissionEvent>)>,
) {
    let received: Vec<MissionEvent> = events.p0().read().copied().collect();

    for event in received {
        match event {
            MissionEvent::TouchedDown {
                site: Some(site),
                speed,
            } => {
                let first_visit = !mission.visited.contains(&site);
                // The base is where every flight starts, so it earns nothing.
                if site == 0 || !first_visit {
                    continue;
                }
                mission.visited.push(site);
                if speed < 1.0 {
                    mission.score += SOFT_LANDING_BONUS;
                    events
                        .p1()
                        .write(MissionEvent::SoftLanding(SOFT_LANDING_BONUS));
                }
            }
            MissionEvent::CargoDelivered(value) => mission.score += value,
            MissionEvent::SectorCleared(bonus) => {
                mission.score += bonus;
                mission.transfer = Some(TRANSFER_SECONDS);
            }
            MissionEvent::Crashed(_) => {
                mission.landers = mission.landers.saturating_sub(1);
                mission.recovery = Some(RECOVERY_SECONDS);
            }
            _ => {}
        }
    }

    mission.best = mission.best.max(mission.score);
}

fn recover_lander(
    time: Res<Time>,
    mut mission: ResMut<Mission>,
    mut spawn: MessageWriter<SpawnLander>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !count_down(&mut mission.recovery, time.delta_secs()) {
        return;
    }

    if mission.landers == 0 {
        next_state.set(AppState::GameOver);
    } else {
        spawn.write(SpawnLander);
    }
}

fn transfer_to_next_sector(
    time: Res<Time>,
    mut mission: ResMut<Mission>,
    mut terrain: ResMut<Terrain>,
    mut started: MessageWriter<SectorStarted>,
    mut spawn: MessageWriter<SpawnLander>,
) {
    if !count_down(&mut mission.transfer, time.delta_secs()) {
        return;
    }

    mission.sector += 1;
    mission.landers = (mission.landers + 1).min(MAX_LANDERS);
    mission.visited.clear();
    mission.recovery = None;
    *terrain = Terrain::new(mission.sector);
    started.write(SectorStarted);
    spawn.write(SpawnLander);
}

/// Advances an optional countdown and reports the moment it ends.
fn count_down(timer: &mut Option<f32>, delta: f32) -> bool {
    let Some(remaining) = timer else {
        return false;
    };
    *remaining -= delta;
    if *remaining > 0.0 {
        return false;
    }
    *timer = None;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_down_fires_once() {
        let mut timer = Some(0.5);

        assert!(!count_down(&mut timer, 0.3));
        assert!(count_down(&mut timer, 0.3));
        assert!(!count_down(&mut timer, 0.3));
    }
}
