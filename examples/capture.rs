//! Renders the game to image files, for checking how it looks.
//!
//! ```sh
//! cargo run --release --example capture -- <scene> <output folder> [width] [look]
//! ```
//!
//! Scenes: `title`, `options`, `base`, `flight`, `burn`, `landing`, `cargo`, `crash`, `over`, `paused`,
//! `outpost` and `overview` for the base, `pickup` for a cargo site and `crates` for delivered cargo up close,
//! optionally followed by a sector number, as in `flight:2`.
//!
//! The scenes `legs-soft`, `legs-hard` and `legs-lean` film a landing up close:
//! they save every frame, for a video of 30 frames per second, and print when
//! and how hard the feet meet the ground.
//!
//! The scene `approach` films a flight with a landing in every other frame, for a
//! video of 15 frames per second.
//!
//! Looks: `wide`, `minimized`, or `tall` and `low` for a phone held upright and
//! on its side. Add `-minimized` to the last two for the small instruments.

use std::{path::PathBuf, time::Duration};

use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use bevy_rapier3d::prelude::Velocity;
use lander::{
    GameplayPlugin, PresentationPlugin, autopilot,
    cargo::{Cargo, CargoState},
    controls::Controls,
    lander::{Lander, STANDING_HEIGHT, SpawnLander},
    mission::{AppState, Mission, MissionEvent, SectorStarted},
    scene::{FlightCamera, camera::FixedView},
    settings::Settings,
    terrain::Terrain,
    ui::{Layout, Minimized},
};

/// Frames for the renderer to compile its pipelines before anything counts.
const WARM_UP: u32 = 40;

#[derive(Resource)]
struct Script {
    scene: String,
    sector: u32,
    folder: PathBuf,
    frame: u32,
}

impl Script {
    fn picture(&self, frame: u32) -> PathBuf {
        let (scene, sector) = (&self.scene, self.sector);
        self.folder.join(format!("{scene}-{sector}-{frame:03}.png"))
    }
}

fn main() -> AppExit {
    let mut arguments = std::env::args().skip(1);
    let scene = arguments.next().unwrap_or_else(|| "flight".into());
    let folder = arguments.next().unwrap_or_else(|| "shots".into()).into();
    let (scene, sector) = match scene.split_once(':') {
        Some((scene, sector)) => (scene.to_string(), sector.parse().unwrap_or(1)),
        None => (scene, 1),
    };

    let width: u32 = arguments
        .next()
        .and_then(|width| width.parse().ok())
        .unwrap_or(1440);
    let look = arguments.next().unwrap_or_else(|| "wide".into());
    // The size the interface is laid out for.
    let nominal = match look.trim_end_matches("-minimized") {
        "tall" => Vec2::new(390.0, 844.0),
        "low" => Vec2::new(844.0, 390.0),
        _ => Vec2::new(1440.0, 810.0),
    };
    let scale = width as f32 / nominal.x;
    let height = (nominal.y * scale) as u32;
    let compact = nominal.x < 1000.0;
    let layout = Layout {
        compact,
        touch: compact,
    };

    let window = Window {
        resolution: (width, height).into(),
        ..default()
    };
    let window = WindowPlugin {
        primary_window: Some(window),
        ..default()
    };
    let mut app = App::new();
    if let Some(view) = fixed_view(&scene) {
        app.insert_resource(view);
    }
    app.add_plugins((
        DefaultPlugins.set(window),
        GameplayPlugin,
        PresentationPlugin,
    ))
    .insert_resource(UiScale(scale))
    .insert_resource(layout)
    .insert_resource(Minimized(look.ends_with("minimized")))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        33,
    )))
    .insert_resource(Script {
        scene,
        sector,
        folder,
        frame: 0,
    })
    .add_systems(First, (direct, skip_unseen_frames).chain())
    .add_systems(PreUpdate, pause.after(InputSystems))
    .add_systems(
        Update,
        (hide_instruments, stage_cargo, drop_on_legs, report_contacts),
    )
    .add_systems(FixedPreUpdate, fly)
    .run()
}

/// Scenes that are not seen through the eyes of the player.
fn fixed_view(scene: &str) -> Option<FixedView> {
    let (eye, target) = match scene {
        _ if scene.starts_with("legs") => (Vec3::new(3.6, 2.6, 17.5), Vec3::new(0.0, 3.6, 0.0)),
        "outpost" => (Vec3::new(-3.0, 7.5, 37.0), Vec3::new(3.6, 3.4, -10.0)),
        "overview" => (Vec3::new(0.0, 15.0, 46.0), Vec3::new(0.0, 2.5, -16.0)),
        "pickup" => (Vec3::new(-2.0, 5.5, 24.0), Vec3::new(0.0, 3.2, -6.0)),
        "crates" => (Vec3::new(13.3, 2.2, -0.6), Vec3::new(15.0, 0.75, -7.0)),
        _ => return None,
    };
    let site = usize::from(scene == "pickup");
    Some(FixedView { site, eye, target })
}

fn hide_instruments(
    fixed: Option<Res<FixedView>>,
    mut roots: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
) {
    if fixed.is_none() {
        return;
    }
    for mut visibility in &mut roots {
        *visibility = Visibility::Hidden;
    }
}

/// Presses the key for the pause screen.
fn pause(script: Res<Script>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if script.scene == "paused" && script.frame == WARM_UP {
        keys.press(KeyCode::KeyP);
    }
}

/// Puts two crates on the forks and the others on the rack.
fn stage_cargo(script: Res<Script>, mut cargo: Query<&mut Cargo>) {
    let aboard = match script.scene.as_str() {
        "outpost" | "overview" => 2,
        "crates" => 0,
        _ => return,
    };
    for (slot, mut cargo) in cargo.iter_mut().enumerate() {
        cargo.state = if slot < aboard {
            CargoState::Aboard { slot }
        } else {
            CargoState::Delivered
        };
    }
}

/// Lets go of the lander just above the base when the film starts.
fn drop_on_legs(
    script: Res<Script>,
    mut landers: Query<(&mut Transform, &mut Velocity), With<Lander>>,
) {
    let (lean, height, descent) = match script.scene.as_str() {
        "legs-soft" => (0.0, 0.5, 0.15),
        "legs-hard" => (0.0, 1.3, 1.6),
        "legs-lean" => (0.2, 1.7, 0.5),
        _ => return,
    };
    if script.frame != WARM_UP {
        return;
    }
    for (mut transform, mut velocity) in &mut landers {
        transform.translation.y += height;
        transform.rotation = Quat::from_rotation_z(lean);
        velocity.linear = Vec3::NEG_Y * descent;
    }
}

fn report_contacts(script: Res<Script>, mut events: MessageReader<MissionEvent>) {
    for event in events.read() {
        if let MissionEvent::GroundContact { speed } = event {
            println!("contact in frame {} at {speed:.2} m/s", script.frame);
        }
    }
}

/// A row of frames, of which every `step`th gets a picture.
const fn film<const LENGTH: usize>(step: u32) -> [u32; LENGTH] {
    let mut frames = [WARM_UP; LENGTH];
    let mut index = 1;
    while index < LENGTH {
        frames[index] = frames[index - 1] + step;
        index += 1;
    }
    frames
}

/// Frames worth a picture in every scene.
fn shots(scene: &str) -> &'static [u32] {
    const FILM: [u32; 110] = film(1);
    const APPROACH: [u32; 300] = film(2);
    match scene {
        _ if scene.starts_with("legs") => &FILM,
        "approach" => &APPROACH,
        "flight" => &[75],
        "landing" => &[68],
        // The engines as they start, then at full thrust.
        "burn" => &[53, 80],
        "cargo" => &[72, 150],
        "crash" => &[64, 85],
        _ => &[60],
    }
}

/// Steps through the scene and takes a picture of the interesting frames.
fn direct(
    mut commands: Commands,
    mut script: ResMut<Script>,
    mut next_state: ResMut<NextState<AppState>>,
    mut mission: ResMut<Mission>,
    mut started: MessageWriter<SectorStarted>,
    mut spawn: MessageWriter<SpawnLander>,
    mut landers: Query<(&mut Transform, &mut Velocity), With<Lander>>,
    terrain: Option<Res<Terrain>>,
    mut exit: MessageWriter<AppExit>,
) {
    script.frame += 1;
    let frame = script.frame;
    let playing = !matches!(script.scene.as_str(), "title" | "options");
    if frame == 3 && playing {
        next_state.set(AppState::Playing);
    }
    if frame == 3 && script.scene == "options" {
        next_state.set(AppState::Options);
    }
    if frame == 6 && script.sector > 1 {
        mission.sector = script.sector;
        commands.insert_resource(Terrain::new(script.sector));
        started.write(SectorStarted);
        spawn.write(SpawnLander);
        // The old lander mustn't crash into the new ground.
        for (mut transform, _) in &mut landers {
            transform.translation.y += 1000.0;
        }
    }

    // Start closer to the action than the base.
    if frame == 12
        && matches!(
            script.scene.as_str(),
            "approach" | "flight" | "burn" | "landing" | "cargo" | "crash"
        )
    {
        let (Some(terrain), Ok((mut transform, mut velocity))) = (terrain, landers.single_mut())
        else {
            return;
        };
        let site = terrain.sites[1];
        let (offset, height, speed) = match script.scene.as_str() {
            "flight" => (-34.0, 26.0, Vec3::new(6.0, -0.5, 0.0)),
            "approach" => (-20.0, 15.0, Vec3::new(5.0, 0.0, 0.0)),
            "burn" => (0.0, 24.0, Vec3::NEG_Y),
            "landing" => (0.0, 11.0, Vec3::NEG_Y * 1.5),
            "cargo" => (0.0, 3.0, Vec3::NEG_Y),
            _ => (-9.0, 13.0, Vec3::new(5.0, -7.0, 0.0)),
        };
        transform.translation = Vec3::new(site.x + offset, site.y + STANDING_HEIGHT + height, 0.0);
        velocity.linear = speed;
    }
    if script.scene == "over" && frame == WARM_UP {
        next_state.set(AppState::GameOver);
    }

    let shots = shots(&script.scene);
    if shots.contains(&frame) {
        let path = script.picture(frame);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    // Pictures are written in the background.
    let done = shots
        .iter()
        .all(|shot| *shot < frame && script.picture(*shot).exists());
    if done && frame > shots[shots.len() - 1] + 40 {
        exit.write(AppExit::Success);
    }
}

/// Frames before the first picture that are drawn in full, so everything that
/// builds up over time has settled.
const LEAD_IN: u32 = 10;

/// Draws the world only at the start, to compile the pipelines, and around
/// the pictures. Without a graphics card a frame can take many seconds.
fn skip_unseen_frames(script: Res<Script>, mut cameras: Query<&mut Camera, With<FlightCamera>>) {
    let shots = shots(&script.scene);
    let filming = shots[0].saturating_sub(LEAD_IN)..=shots[shots.len() - 1] + 1;
    let seen = script.frame < 10 || filming.contains(&script.frame);
    if !seen && script.frame < shots[0] {
        // The pipelines compile in the background.
        std::thread::sleep(Duration::from_millis(300));
    }
    for mut camera in &mut cameras {
        camera.is_active = seen;
    }
}

/// Lets the autopilot fly every scene that isn't meant to end badly.
fn fly(
    script: Res<Script>,
    terrain: Option<Res<Terrain>>,
    landers: Query<(&Lander, &Transform, &Velocity)>,
    settings: Res<Settings>,
    mut controls: ResMut<Controls>,
) {
    let (Some(terrain), Ok((lander, transform, velocity))) = (terrain, landers.single()) else {
        return;
    };
    *controls = Controls::default();
    if script.scene == "burn" {
        controls.thrust = if script.frame >= 48 { 1.0 } else { 0.0 };
    }
    if script.frame > 12
        && matches!(
            script.scene.as_str(),
            "approach" | "flight" | "landing" | "cargo"
        )
    {
        let target = terrain.sites[1].x;
        *controls = autopilot::fly(
            &terrain,
            lander,
            transform,
            velocity.linear,
            target,
            settings.gravity(),
        );
    }
}
