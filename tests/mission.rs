//! Plays complete missions without a window, with real physics.

use std::time::Duration;

use bevy::{
    app::{TaskPoolOptions, TaskPoolPlugin},
    prelude::*,
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
};
use bevy_rapier3d::prelude::Velocity;
use lander::{
    GameplayPlugin, autopilot,
    cargo::{Cargo, CargoState},
    controls::Controls,
    lander::{CrashReason, Lander, STANDING_HEIGHT, SmoothPose, SpawnLander, Suspension},
    mission::{AppState, Mission, MissionEvent, SectorStarted},
    settings::Settings,
    terrain::Terrain,
};

const FRAME: f32 = 1.0 / 60.0;

#[derive(Resource, Default)]
struct Log(Vec<MissionEvent>);

fn new_game() -> App {
    let mut app = App::new();
    app.add_plugins((
        // One thread per pool: small worlds spend more time waking threads than
        // working, and the tests already run side by side.
        MinimalPlugins.set(TaskPoolPlugin {
            task_pool_options: TaskPoolOptions::with_num_threads(1),
        }),
        TransformPlugin,
        AssetPlugin::default(),
        bevy::mesh::MeshPlugin,
        StatesPlugin,
        GameplayPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        FRAME,
    )))
    .init_resource::<Log>()
    .add_systems(
        PostUpdate,
        |mut events: MessageReader<MissionEvent>, mut log: ResMut<Log>| {
            log.0.extend(events.read().copied());
        },
    );
    app.finish();
    app.cleanup();
    app.update();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Playing);
    app.update();
    app.update();
    app
}

fn lander(app: &mut App) -> Option<(f32, Transform, Vec3, Option<usize>)> {
    let mut query = app.world_mut().query::<(&Lander, &Transform, &Velocity)>();
    let (lander, transform, velocity) = query.single(app.world()).ok()?;
    Some((
        lander.fuel,
        *transform,
        velocity.linear,
        lander.landed_site(),
    ))
}

/// Flies to a site until `done` holds, or fails after `seconds`.
fn fly_to(app: &mut App, site: usize, seconds: f32, mut done: impl FnMut(&mut App) -> bool) {
    let terrain = app.world().resource::<Terrain>().clone();
    let target = terrain.sites[site].x;
    let gravity = app.world().resource::<Settings>().gravity();

    for _ in 0..(seconds / FRAME) as usize {
        let mut query = app.world_mut().query::<(&Lander, &Transform, &Velocity)>();
        if let Ok((lander, transform, velocity)) = query.single(app.world()) {
            let controls = autopilot::fly(
                &terrain,
                lander,
                transform,
                velocity.linear,
                target,
                gravity,
            );
            app.insert_resource(controls);
        }
        app.update();
        if done(app) {
            return;
        }
    }
    let state = lander(app);
    let log = &app.world().resource::<Log>().0;
    panic!("didn't finish at site {site}: {state:?}, events {log:?}");
}

fn cargo_state(app: &mut App, site: usize) -> CargoState {
    let mut query = app.world_mut().query::<&Cargo>();
    query
        .iter(app.world())
        .find(|cargo| cargo.site == site)
        .expect("every cargo site has a crate")
        .state
}

/// Collects the crates one by one.
fn deliver_everything(app: &mut App) {
    let sites = app.world().resource::<Terrain>().sites.len();

    for site in 1..sites {
        fly_to(app, site, 200.0, |app| {
            matches!(cargo_state(app, site), CargoState::Aboard { .. })
        });
        fly_to(app, 0, 200.0, |app| {
            cargo_state(app, site) == CargoState::Delivered
        });
    }
}

#[test]
fn lander_starts_at_rest_on_the_base() {
    let mut app = new_game();

    for _ in 0..180 {
        app.update();
    }

    let (.., site) = lander(&mut app).expect("lander survives the start");
    assert_eq!(site, Some(0));
}

#[test]
fn ground_contact_is_reported_in_the_frame_the_legs_touch() {
    let mut app = new_game();
    fly_to(&mut app, 0, 20.0, |app| {
        lander(app).is_some_and(|(.., site)| site == Some(0))
    });
    app.insert_resource(Controls {
        thrust: 1.0,
        ..default()
    });
    for _ in 0..90 {
        app.update();
    }
    app.world_mut().resource_mut::<Log>().0.clear();

    fly_to(&mut app, 0, 60.0, |app| {
        let mut query = app.world_mut().query::<&Lander>();
        query.single(app.world()).is_ok_and(Lander::touches_ground)
    });

    // Once for each side, and on the flat slab both can land at once.
    let log = &app.world().resource::<Log>().0;
    let contact = |event: &MissionEvent| matches!(*event, MissionEvent::GroundContact { speed } if speed > 0.0);
    assert!(
        (1..=2).contains(&log.len()) && log.iter().all(contact),
        "events {log:?}"
    );
}

#[test]
fn a_landing_makes_contact_once_per_side_and_then_comes_to_rest() {
    let mut app = new_game();

    fly_to(&mut app, 1, 200.0, |app| {
        lander(app).is_some_and(|(.., site)| site == Some(1))
    });

    let log = &app.world().resource::<Log>().0;
    assert!(
        matches!(
            log[..],
            [
                MissionEvent::GroundContact { .. },
                MissionEvent::GroundContact { .. },
                MissionEvent::TouchedDown { site: Some(1), .. },
                ..
            ]
        ),
        "events {log:?}"
    );
}

#[test]
fn lander_turns_in_flight_and_faces_straight_ahead_when_it_lands() {
    let mut app = new_game();
    let mut farthest = 0.0_f32;
    let mut query = app.world_mut().query::<(&Lander, &SmoothPose)>();

    fly_to(&mut app, 1, 200.0, |app| {
        let Ok((lander, smooth)) = query.single(app.world()) else {
            return false;
        };
        farthest = farthest.max(smooth.heading.abs());
        farthest > 0.3 && lander.touches_ground()
    });

    let (_, smooth) = query.single(app.world()).expect("lander survives");
    assert!(smooth.heading.abs() < 0.02, "heading {}", smooth.heading);
}

/// Drops the lander from the base with the given lean and descent, and returns
/// the height of the hull and the compression of the legs in every frame.
fn drop_lander(app: &mut App, lean: f32, descent: f32) -> Vec<(f32, Vec3)> {
    let ground = app.world().resource::<Terrain>().sites[0].y;
    let mut query = app
        .world_mut()
        .query_filtered::<(&mut Transform, &mut Velocity), With<Lander>>();
    let (mut transform, mut velocity) = query
        .single_mut(app.world_mut())
        .expect("a lander on the base");
    transform.translation.y += 1.0;
    transform.rotation = Quat::from_rotation_z(lean);
    velocity.linear = Vec3::NEG_Y * descent;

    let mut query = app.world_mut().query::<(&Transform, &Suspension)>();
    (0..480)
        .map(|_| {
            app.update();
            let (transform, suspension) = query.single(app.world()).expect("lander survives");
            let height = transform.translation.y - ground - STANDING_HEIGHT;
            (height, suspension.compression)
        })
        .collect()
}

#[test]
fn legs_give_way_on_a_hard_landing_and_spring_back() {
    let mut app = new_game();

    let motion = drop_lander(&mut app, 0.0, 0.8);

    let deepest = motion.iter().map(|(height, _)| *height).fold(0.0, f32::min);
    let (rest, legs) = motion[motion.len() - 1];
    assert!(deepest < -0.15, "deepest {deepest}");
    assert!(rest.abs() < 0.05, "rests at {rest}");
    assert!(legs.min_element() > 0.15, "compressed by {legs}");
    let (.., site) = lander(&mut app).expect("lander survives");
    assert_eq!(site, Some(0));
}

#[test]
fn a_leaning_lander_makes_contact_with_one_side_after_the_other() {
    let mut app = new_game();

    let motion = drop_lander(&mut app, 0.15, 0.5);

    let contacts = &app.world().resource::<Log>().0;
    let contacts = contacts
        .iter()
        .filter(|event| matches!(event, MissionEvent::GroundContact { .. }));
    assert_eq!(contacts.count(), 2);
    // The leg on the left is the second one.
    let uneven = motion
        .iter()
        .any(|(_, legs)| legs.y > 0.1 && legs.x < 0.001);
    assert!(uneven);
}

#[test]
fn delivering_all_cargo_clears_the_sector_and_starts_the_next() {
    let mut app = new_game();
    deliver_everything(&mut app);
    // The points are awarded in the frame after the delivery.
    app.update();

    // At least three crates of 100 points and the bonus for the sector.
    let score = app.world().resource::<Mission>().score;
    assert!(score >= 800, "score is {score}");
    app.insert_resource(Controls::default());
    for _ in 0..400 {
        app.update();
    }
    assert_eq!(app.world().resource::<Mission>().sector, 2);
    assert_eq!(app.world().resource::<Terrain>().sector, 2);
}

#[test]
fn a_large_sector_can_be_cleared_with_the_fuel_on_board() {
    let mut app = new_game();
    app.world_mut().resource_mut::<Mission>().sector = 5;
    app.insert_resource(Terrain::new(5));
    app.world_mut().write_message(SectorStarted);
    app.world_mut().write_message(SpawnLander);
    app.update();
    app.update();

    deliver_everything(&mut app);

    assert_eq!(app.world().resource::<Mission>().landers, 3);
}

#[test]
fn falling_from_height_costs_a_lander_and_brings_a_new_one() {
    let mut app = new_game();
    app.insert_resource(Controls {
        thrust: 1.0,
        ..default()
    });
    for _ in 0..300 {
        app.update();
    }

    app.insert_resource(Controls::default());
    for _ in 0..1_800 {
        app.update();
        if app.world().resource::<Mission>().landers < 3 {
            break;
        }
    }

    let log = &app.world().resource::<Log>().0;
    assert!(log.contains(&MissionEvent::Crashed(CrashReason::TooFast)));
    assert_eq!(app.world().resource::<Mission>().landers, 2);
    for _ in 0..400 {
        app.update();
    }
    assert!(lander(&mut app).is_some());
}

/// Lets the lander fly high above the base without gravity getting in the way,
/// turns it for a moment and lets go. Returns its spin after another second.
fn spin_after_letting_go(momentum: bool) -> f32 {
    let mut app = new_game();
    app.world_mut().resource_mut::<Settings>().momentum = momentum;
    let mut query = app
        .world_mut()
        .query_filtered::<(&mut Transform, &Velocity), With<Lander>>();
    let (mut transform, _) = query.single_mut(app.world_mut()).expect("a lander");
    transform.translation.y += 60.0;

    app.insert_resource(Controls {
        turn: 1.0,
        ..default()
    });
    for _ in 0..20 {
        app.update();
    }
    app.insert_resource(Controls::default());
    for _ in 0..60 {
        app.update();
    }

    let (_, velocity) = query.single_mut(app.world_mut()).expect("a lander");
    velocity.angular.z
}

#[test]
fn lander_stops_turning_by_itself_unless_it_keeps_its_momentum() {
    let stopped = spin_after_letting_go(false);
    let turning = spin_after_letting_go(true);

    assert!(stopped.abs() < 0.01, "spin {stopped}");
    assert!(turning > 0.3, "spin {turning}");
}

#[test]
fn cargo_can_be_delivered_with_momentum_in_every_gravity() {
    for gravity_percent in [50, 150] {
        let mut app = new_game();
        app.insert_resource(Settings {
            momentum: true,
            gravity_percent,
        });

        fly_to(&mut app, 1, 200.0, |app| {
            matches!(cargo_state(app, 1), CargoState::Aboard { .. })
        });
        fly_to(&mut app, 0, 200.0, |app| {
            cargo_state(app, 1) == CargoState::Delivered
        });
    }
}
