//! # Banner
//!
//! Short messages about what just happened. They hang from the top edge of
//! the view, where the lander never is.

use bevy::prelude::*;

use super::{
    ALARM, FAINT, INK, LINE, Minimized, label, sheet,
    view::{COMPACT_ROW, Shape, Window},
};
use crate::mission::{AppState, MissionEvent};

/// Seconds a message stays on the screen.
const SHOW_SECONDS: f32 = 2.8;

const WIDE: f32 = 320.0;
const NARROW: f32 = 216.0;

#[derive(Component, Default)]
struct Banner {
    remaining: f32,
    priority: u8,
}

#[derive(Component)]
struct Title;

#[derive(Component)]
struct Detail;

/// What a message says and how much it matters.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Message {
    title: &'static str,
    detail: String,
    priority: u8,
    is_bad: bool,
}

impl Message {
    fn new(title: &'static str, detail: impl Into<String>, priority: u8) -> Self {
        Self {
            title,
            detail: detail.into(),
            priority,
            is_bad: false,
        }
    }
}

/// Shows messages while playing.
pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Playing), spawn)
        .add_systems(
            Update,
            (announce, expire, place)
                .chain()
                .run_if(in_state(AppState::Playing)),
        );
}

// Helper functions

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Banner::default(),
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                height: px(58),

                ..default()
            },
            BackgroundColor(INK),
            sheet::border(),
            Visibility::Hidden,
        ))
        .with_children(|banner| {
            banner.spawn((label("", 22.0, LINE), Title));
            banner.spawn((label("", 14.0, FAINT), Detail));
        });
}

fn announce(
    mut events: MessageReader<MissionEvent>,
    mut banners: Query<(&mut Banner, &mut BackgroundColor, &mut Visibility)>,
    mut titles: Query<(&mut Text, &mut TextColor), (With<Title>, Without<Detail>)>,
    mut details: Query<(&mut Text, &mut TextColor), With<Detail>>,
) {
    let Ok((mut banner, mut background, mut visibility)) = banners.single_mut() else {
        return;
    };
    let (Ok((mut title, mut title_color)), Ok((mut detail, mut detail_color))) =
        (titles.single_mut(), details.single_mut())
    else {
        return;
    };
    for event in events.read() {
        let Some(message) = describe(event) else {
            continue;
        };
        if banner.remaining > 0.0 && message.priority < banner.priority {
            continue;
        }
        *title = Text::new(message.title);
        *detail = Text::new(message.detail);
        let (paper, line, faint) = if message.is_bad {
            (ALARM, INK, INK)
        } else {
            (INK, LINE, FAINT)
        };
        *background = BackgroundColor(paper);
        *title_color = TextColor(line);
        *detail_color = TextColor(faint);
        *visibility = Visibility::Inherited;
        banner.remaining = SHOW_SECONDS;
        banner.priority = message.priority;
    }
}

/// The message about an event, if it is worth one.
fn describe(event: &MissionEvent) -> Option<Message> {
    let message = match *event {
        MissionEvent::TouchedDown {
            site: Some(0),
            speed,
        } => Message::new("BACK AT BASE", format!("{speed:.1} m/s"), 1),
        MissionEvent::TouchedDown {
            site: Some(_),
            speed,
        } => Message::new("TOUCHDOWN", format!("{speed:.1} m/s"), 1),
        MissionEvent::TouchedDown { site: None, .. } => {
            Message::new("TOUCHDOWN", "No cargo within reach", 1)
        }
        MissionEvent::SoftLanding(bonus) => Message::new("SOFT LANDING", format!("+{bonus}"), 2),
        MissionEvent::CargoLoaded => Message::new("CARGO ON BOARD", "Bring it back to base", 2),
        MissionEvent::CargoDelivered(value) => {
            Message::new("CARGO DELIVERED", format!("+{value}"), 3)
        }
        MissionEvent::SectorCleared(bonus) => {
            Message::new("SECTOR CLEARED", format!("+{bonus}"), 5)
        }
        MissionEvent::FuelLow => Message::new("FUEL LOW", "Refuel at base", 2),
        MissionEvent::Crashed(reason) => Message {
            is_bad: true,
            ..Message::new("LANDER LOST", reason.describe(), 4)
        },
        MissionEvent::GroundContact { .. } | MissionEvent::LiftedOff => return None,
    };
    Some(message)
}

/// Takes the whole message away at once, so nothing of it stays behind.
fn expire(time: Res<Time>, mut banners: Query<(&mut Banner, &mut Visibility)>) {
    for (mut banner, mut visibility) in &mut banners {
        banner.remaining = (banner.remaining - time.delta_secs()).max(0.0);
        if banner.remaining <= 0.0 {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

fn place(
    window: Res<Window>,
    minimized: Res<Minimized>,
    mut banners: Query<&mut Node, With<Banner>>,
) {
    let open = window.open;
    let below_corner = COMPACT_ROW * 2.0 + 14.0;
    let (left, top, width) = match window.shape {
        Shape::Wide => (open.center().x - WIDE / 2.0, open.min.y, WIDE),
        Shape::Tall => (open.center().x - NARROW / 2.0, open.min.y, NARROW),
        Shape::Low if minimized.0 => (8.0, 8.0, NARROW),
        Shape::Low => (8.0, below_corner, NARROW),
    };
    for mut node in &mut banners {
        node.left = px(left);
        node.top = px(top);
        node.width = px(width);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lander::CrashReason;

    #[test]
    fn crash_matters_more_than_a_touchdown() {
        let crash = describe(&MissionEvent::Crashed(CrashReason::TooFast));
        let touchdown = describe(&MissionEvent::TouchedDown {
            site: None,
            speed: 0.5,
        });

        assert!(crash.as_ref().is_some_and(|message| message.is_bad));
        assert!(crash.map(|message| message.priority) > touchdown.map(|message| message.priority));
    }

    #[test]
    fn lifting_off_needs_no_message() {
        assert_eq!(describe(&MissionEvent::LiftedOff), None);
    }
}
