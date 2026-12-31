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
    thump: Handle<AudioSource>,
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
        thump: add(synth::thump()),
        explosion: add(synth::explosion()),
    });
}

fn play_events(
    mut commands: Commands,
    mut events: MessageReader<MissionEvent>,
    sounds: Res<Sounds>,
) {
    for event in events.read() {
        let mut playback = PlaybackSettings::DESPAWN;
        let sound = match event {
            MissionEvent::GroundContact { speed } => {
                let (volume, pitch) = thump_settings(*speed);
                playback = playback
                    .with_volume(Volume::Linear(volume))
                    .with_speed(pitch);
                &sounds.thump
            }
            // The thump already sounded when the legs met the ground.
            MissionEvent::TouchedDown { .. } => continue,
            MissionEvent::LiftedOff | MissionEvent::CargoLoaded => &sounds.beep,
            MissionEvent::SoftLanding(_)
            | MissionEvent::CargoDelivered(_)
            | MissionEvent::SectorCleared(_) => &sounds.chime,
            MissionEvent::FuelLow | MissionEvent::Crashed(CrashReason::Stranded) => &sounds.alarm,
            MissionEvent::Crashed(_) => &sounds.explosion,
        };
        commands.spawn((AudioPlayer(sound.clone()), playback));
    }
}

/// Volume and playback speed for feet that come down at `speed`. A soft
/// touchdown is much quieter and a little deeper than a hard one. Both sides
/// often land at once, so together they add up to full volume.
fn thump_settings(speed: f32) -> (f32, f32) {
    let force = (speed / MAX_DESCENT_SPEED).clamp(0.0, 1.0);
    (0.04 + 0.5 * force, 0.85 + 0.25 * force)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_touchdown_is_far_quieter_than_a_hard_one() {
        let (soft, _) = thump_settings(0.5);
        let (hard, _) = thump_settings(MAX_DESCENT_SPEED);

        assert!(hard > soft * 4.0);
        assert!(soft > 0.0);
    }
}
