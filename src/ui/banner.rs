//! # Banner
//!
//! Short messages about what just happened.

use bevy::prelude::*;

use super::{CAUTION, DANGER, GOOD, TEXT, label};
use crate::mission::{AppState, MissionEvent};

/// Seconds a message stays on the screen.
const SHOW_SECONDS: f32 = 2.8;

#[derive(Component)]
struct Banner {
    remaining: f32,
    priority: u8,
}

/// Shows messages while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), spawn)
        .add_systems(
            Update,
            (announce, fade).chain().run_if(in_state(AppState::Playing)),
        );
}

// Helper functions

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                position_type: PositionType::Absolute,
                top: percent(21),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((
            Banner {
                remaining: 0.0,
                priority: 0,
            },
            label("", 24.0, TEXT),
            TextLayout::justify(Justify::Center),
        ));
}

fn announce(
    mut events: MessageReader<MissionEvent>,
    mut banners: Query<(&mut Banner, &mut Text, &mut TextColor)>,
) {
    let Ok((mut banner, mut text, mut color)) = banners.single_mut() else {
        return;
    };
    for event in events.read() {
        let Some((message, shade, priority)) = describe(event) else {
            continue;
        };
        if banner.remaining > 0.0 && priority < banner.priority {
            continue;
        }
        *text = Text::new(message);
        *color = TextColor(shade);
        banner.remaining = SHOW_SECONDS;
        banner.priority = priority;
    }
}

/// Message, colour and priority of an event worth showing.
fn describe(event: &MissionEvent) -> Option<(String, Color, u8)> {
    let message = match *event {
        MissionEvent::TouchedDown {
            site: Some(0),
            speed,
        } => (format!("BACK AT BASE\n{speed:.1} m/s"), TEXT, 1),
        MissionEvent::TouchedDown {
            site: Some(_),
            speed,
        } => (format!("TOUCHDOWN\n{speed:.1} m/s"), TEXT, 1),
        MissionEvent::TouchedDown { site: None, .. } => {
            ("TOUCHDOWN\nNo cargo within reach".into(), TEXT, 1)
        }
        MissionEvent::SoftLanding(bonus) => (format!("SOFT LANDING  +{bonus}"), GOOD, 2),
        MissionEvent::CargoLoaded => ("CARGO ON BOARD".into(), GOOD, 2),
        MissionEvent::CargoDelivered(value) => (format!("CARGO DELIVERED  +{value}"), GOOD, 3),
        MissionEvent::SectorCleared(bonus) => (format!("SECTOR CLEARED  +{bonus}"), GOOD, 5),
        MissionEvent::FuelLow => ("FUEL LOW".into(), CAUTION, 2),
        MissionEvent::Crashed(reason) => (format!("LANDER LOST\n{}", reason.describe()), DANGER, 4),
        MissionEvent::LiftedOff => return None,
    };
    Some(message)
}

fn fade(time: Res<Time>, mut banners: Query<(&mut Banner, &mut TextColor)>) {
    for (mut banner, mut color) in &mut banners {
        banner.remaining = (banner.remaining - time.delta_secs()).max(0.0);
        let alpha = (banner.remaining * 2.0).min(1.0);
        color.0.set_alpha(alpha);
    }
}
