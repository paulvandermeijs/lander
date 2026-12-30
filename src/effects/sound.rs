//! # Sound
//!
//! Plays the engine while it runs and a signal for every mission event.

use bevy::{audio::Volume, prelude::*};

use super::synth;
use crate::{
    lander::{CrashReason, Lander, MAX_DESCENT_SPEED},
    mission::MissionEvent,
};

#[derive(Resource)]
struct Sounds {
    beep: Handle<AudioSource>,
    chime: Handle<AudioSource>,
    alarm: Handle<AudioSource>,
    thud: Handle<AudioSource>,
    explosion: Handle<AudioSource>,
}

/// A sound that never stops but follows the lander in volume.
#[derive(Component, Clone, Copy)]
enum Loop {
    Engine,
    Thrusters,
}

/// Prepares the sounds and plays them.
pub fn plugin(app: &mut App) {
    app.add_systems(Startup, prepare)
        .add_systems(Update, (play_events, follow_engines));
}

// Helper functions

fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |bytes: Vec<u8>| {
        sources.add(AudioSource {
            bytes: bytes.into(),
        })
    };

    for (kind, source) in [
        (Loop::Engine, add(synth::engine_loop())),
        (Loop::Thrusters, add(synth::thruster_loop())),
    ] {
        commands.spawn((
            kind,
            AudioPlayer(source),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
    commands.insert_resource(Sounds {
        beep: add(synth::radio_beep()),
        chime: add(synth::chime()),
        alarm: add(synth::alarm()),
        thud: add(synth::thud()),
        explosion: add(synth::explosion()),
    });
}

fn play_events(
    mut commands: Commands,
    mut events: MessageReader<MissionEvent>,
    sounds: Res<Sounds>,
) {
    for event in events.read() {
        let mut volume = 1.0;
        let sound = match event {
            MissionEvent::GroundContact { speed } => {
                volume = 0.4 + 0.6 * (speed / MAX_DESCENT_SPEED).min(1.0);
                &sounds.thud
            }
            // The thud already sounded when the legs met the ground.
            MissionEvent::TouchedDown { .. } => continue,
            MissionEvent::LiftedOff | MissionEvent::CargoLoaded => &sounds.beep,
            MissionEvent::SoftLanding(_)
            | MissionEvent::CargoDelivered(_)
            | MissionEvent::SectorCleared(_) => &sounds.chime,
            MissionEvent::FuelLow | MissionEvent::Crashed(CrashReason::Stranded) => &sounds.alarm,
            MissionEvent::Crashed(_) => &sounds.explosion,
        };
        commands.spawn((
            AudioPlayer(sound.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
        ));
    }
}

fn follow_engines(
    time: Res<Time>,
    virtual_time: Res<Time<Virtual>>,
    landers: Query<&Lander>,
    mut loops: Query<(&Loop, &mut AudioSink)>,
) {
    let lander = landers.single().ok().filter(|_| !virtual_time.is_paused());
    for (kind, mut sink) in &mut loops {
        let target = lander.map_or(0.0, |lander| match kind {
            Loop::Engine => lander.throttle * 0.8,
            Loop::Thrusters => lander.turning.abs().min(1.0) * 0.1,
        });
        let current = sink.volume().to_linear();
        // Time stands still during a pause, so fall silent at once.
        let blend = if virtual_time.is_paused() {
            1.0
        } else {
            1.0 - (-14.0 * time.delta_secs()).exp()
        };
        sink.set_volume(Volume::Linear(current.lerp(target, blend)));
    }
}
