//! Measures how long frames take, for finding out what slows the game down.
//!
//! ```sh
//! cargo run --release --example bench -- [place] [sector] [switches]
//! ```
//!
//! Places: `base`, `site` for the first pickup point and `high` for the view
//! from far above it. Switches, separated by commas, name what to measure
//! without: see [`Switch::ALL`]. All of them are measured by default, one at a
//! time. Keep the window in front: the system slows down hidden windows.

use std::time::Instant;

use bevy::{
    anti_alias::smaa::Smaa,
    light::{GeneratedEnvironmentMapLight, NotShadowCaster},
    post_process::bloom::Bloom,
    prelude::*,
    window::{PresentMode, PrimaryWindow},
    winit::{UpdateMode, WinitSettings},
};
use bevy_rapier3d::prelude::Velocity;
use lander::{
    GameplayPlugin, PresentationPlugin,
    lander::{Lander, STANDING_HEIGHT, SpawnLander},
    mission::{AppState, Mission, SectorStarted},
    scene::{
        FlightCamera, LanderModel,
        surface::{Regolith, smooth_soil},
    },
    terrain::Terrain,
};

/// Seconds for models to load and pipelines to compile.
const WARM_UP: f32 = 8.0;

/// Seconds after every change that don't count, and that do.
const SETTLE: f32 = 1.5;
const MEASURE: f32 = 3.0;

/// Something to leave out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Switch {
    Nothing,
    Lander,
    Sites,
    Rocks,
    Ground,
    Interface,
    Shadows,
    Multisampling,
    Smaa,
    Bloom,
    Surroundings,
    /// Shadows that the ground casts.
    GroundShadows,
    /// Half of the samples of the multisampling.
    Samples,
    /// Craters and grain in the soil.
    Relief,
    World,
}

impl Switch {
    const ALL: [(&str, Self); 15] = [
        ("nothing", Self::Nothing),
        ("lander", Self::Lander),
        ("sites", Self::Sites),
        ("rocks", Self::Rocks),
        ("ground", Self::Ground),
        ("interface", Self::Interface),
        ("shadows", Self::Shadows),
        ("msaa", Self::Multisampling),
        ("smaa", Self::Smaa),
        ("bloom", Self::Bloom),
        ("surroundings", Self::Surroundings),
        ("samples", Self::Samples),
        ("hills", Self::GroundShadows),
        ("relief", Self::Relief),
        ("world", Self::World),
    ];

    fn hides(self, name: &str) -> bool {
        match self {
            Self::Sites => name == "Site",
            Self::Rocks => name == "Rocks",
            Self::Ground => name == "Ground",
            Self::World => matches!(name, "Site" | "Rocks" | "Ground" | "Lander model"),
            _ => false,
        }
    }
}

#[derive(Resource)]
struct Bench {
    place: String,
    sector: u32,
    switches: Vec<(&'static str, Switch)>,
    current: usize,
    started: Instant,
    last: Instant,
    frames: Vec<f32>,
}

fn main() -> AppExit {
    let mut arguments = std::env::args().skip(1);
    let place = arguments.next().unwrap_or_else(|| "base".into());
    let sector = arguments.next().and_then(|sector| sector.parse().ok());
    let chosen = arguments.next();
    let switches = Switch::ALL
        .into_iter()
        .filter(|(name, _)| {
            let listed = |list: &String| list.split(',').any(|entry| entry == *name);
            chosen.as_ref().is_none_or(listed)
        })
        .collect();

    let window = Window {
        title: "Lander frame rate".into(),
        resolution: (1440, 810).into(),
        present_mode: PresentMode::AutoNoVsync,
        ..default()
    };
    let window = WindowPlugin {
        primary_window: Some(window),
        ..default()
    };
    App::new()
        .add_plugins((
            DefaultPlugins.set(window),
            GameplayPlugin,
            PresentationPlugin,
        ))
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        })
        .insert_resource(Bench {
            place,
            sector: sector.unwrap_or(1),
            switches,
            current: 0,
            started: Instant::now(),
            last: Instant::now(),
            frames: Vec::new(),
        })
        .add_systems(First, (start, hold, measure).chain())
        .run()
}

fn start(
    mut commands: Commands,
    bench: Res<Bench>,
    mut frame: Local<u32>,
    mut next_state: ResMut<NextState<AppState>>,
    mut mission: ResMut<Mission>,
    mut started: MessageWriter<SectorStarted>,
    mut spawn: MessageWriter<SpawnLander>,
) {
    *frame += 1;
    if *frame == 3 {
        next_state.set(AppState::Playing);
    }
    if *frame == 6 && bench.sector > 1 {
        mission.sector = bench.sector;
        commands.insert_resource(Terrain::new(bench.sector));
        started.write(SectorStarted);
        spawn.write(SpawnLander);
    }
}

/// Keeps the lander in its place, so that every measurement sees the same.
fn hold(
    bench: Res<Bench>,
    terrain: Option<Res<Terrain>>,
    mut landers: Query<(&mut Transform, &mut Velocity), With<Lander>>,
) {
    let height = match bench.place.as_str() {
        "site" => 3.0,
        "high" => 60.0,
        _ => return,
    };
    let (Some(terrain), Ok((mut transform, mut velocity))) = (terrain, landers.single_mut()) else {
        return;
    };
    let site = terrain.sites[1];
    transform.translation = Vec3::new(site.x, site.y + STANDING_HEIGHT + height, 0.0);
    velocity.linear = Vec3::ZERO;
}

fn measure(
    mut commands: Commands,
    mut bench: ResMut<Bench>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    let frame = now.duration_since(bench.last).as_secs_f32() * 1000.0;
    bench.last = now;

    let elapsed = now.duration_since(bench.started).as_secs_f32();
    let quiet = if bench.current == 0 { WARM_UP } else { SETTLE };
    if elapsed > quiet {
        bench.frames.push(frame);
    }
    if elapsed < quiet + MEASURE {
        return;
    }

    let Some(&(name, _)) = bench.switches.get(bench.current) else {
        exit.write(AppExit::Success);
        return;
    };
    bench.frames.sort_by(f32::total_cmp);
    let share = |part: f32| bench.frames[((bench.frames.len() - 1) as f32 * part) as usize];
    let mean = bench.frames.iter().sum::<f32>() / bench.frames.len() as f32;
    println!(
        "{} sector {} {}x{} without {name:<12} mean {mean:6.2} ms  median {:6.2}  p95 {:6.2}  {:4.0} fps",
        bench.place,
        bench.sector,
        window.physical_width(),
        window.physical_height(),
        share(0.5),
        share(0.95),
        1000.0 / mean,
    );

    bench.frames.clear();
    bench.current += 1;
    bench.started = now;
    let Some(&(_, next)) = bench.switches.get(bench.current) else {
        exit.write(AppExit::Success);
        return;
    };
    commands.queue(move |world: &mut World| apply(world, next));
}

/// Leaves out `switch` and brings back everything else.
fn apply(world: &mut World, switch: Switch) {
    let mut named = world.query_filtered::<(&Name, &mut Visibility), Without<Node>>();
    for (name, mut visibility) in named.iter_mut(world) {
        if matches!(name.as_str(), "Site" | "Rocks" | "Ground") {
            *visibility = shown(!switch.hides(name));
        }
    }
    let mut landers = world.query_filtered::<&mut Visibility, With<LanderModel>>();
    for mut visibility in landers.iter_mut(world) {
        *visibility = shown(!matches!(switch, Switch::Lander | Switch::World));
    }
    let mut interface = world.query_filtered::<&mut Visibility, (With<Node>, Without<ChildOf>)>();
    for mut visibility in interface.iter_mut(world) {
        *visibility = shown(switch != Switch::Interface);
    }
    let mut suns = world.query::<&mut DirectionalLight>();
    for mut sun in suns.iter_mut(world) {
        sun.shadow_maps_enabled = switch != Switch::Shadows;
    }

    let mut cameras = world.query_filtered::<Entity, With<FlightCamera>>();
    let Ok(camera) = cameras.single(world) else {
        return;
    };
    let mut camera = world.entity_mut(camera);
    camera.insert(match switch {
        Switch::Multisampling => Msaa::Off,
        Switch::Samples => Msaa::Sample2,
        _ => Msaa::Sample4,
    });
    // These come last, so they don't need to come back. Their shares add up.
    match switch {
        Switch::Smaa => drop(camera.remove::<Smaa>()),
        Switch::Bloom => drop(camera.remove::<Bloom>()),
        Switch::Surroundings => drop(camera.remove::<GeneratedEnvironmentMapLight>()),
        Switch::GroundShadows | Switch::Relief => change_ground(world, switch),
        _ => {}
    }
}

fn change_ground(world: &mut World, switch: Switch) {
    let mut named = world.query::<(Entity, &Name)>();
    let ground: Vec<Entity> = named
        .iter(world)
        .filter(|(_, name)| name.as_str() == "Ground")
        .map(|(entity, _)| entity)
        .collect();
    let plain = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(smooth_soil());
    for entity in ground {
        let mut patch = world.entity_mut(entity);
        if switch == Switch::Relief {
            patch
                .remove::<(MeshMaterial3d<Regolith>, NotShadowCaster)>()
                .insert(MeshMaterial3d(plain.clone()));
        } else {
            patch.insert(NotShadowCaster);
        }
    }
}

fn shown(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}
