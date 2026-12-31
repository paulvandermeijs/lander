//! # Dust
//!
//! Soil blown away by the exhaust. In a vacuum it doesn't billow: it shoots
//! outwards in flat sheets and falls back like any other projectile.

use std::f32::consts::TAU;

use bevy::prelude::*;
use rand::RngExt;

use super::particles::{Cloud, Particle, Particles};
use crate::{
    lander::{Lander, STANDING_HEIGHT, SmoothPose},
    scene::surface,
    terrain::Terrain,
};

/// Greatest height at which the exhaust still moves dust.
const REACH: f32 = 24.0;

/// Particles per second at full thrust right above the ground.
const RATE: f32 = 1_300.0;

/// Between the two engines, relative to the lander.
const NOZZLES: Vec3 = Vec3::new(0.03, 0.71 - STANDING_HEIGHT, 0.74);

/// Blows dust while the engine runs near the ground.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, blow_dust);
}

// Helper functions

fn blow_dust(
    time: Res<Time>,
    terrain: Res<Terrain>,
    landers: Query<(&Lander, &SmoothPose)>,
    mut clouds: Query<(&Cloud, &mut Particles)>,
    mut pending: Local<f32>,
) {
    let Ok((lander, smooth)) = landers.single() else {
        return;
    };
    let Some((_, mut particles)) = clouds.iter_mut().find(|(cloud, _)| **cloud == Cloud::Dust)
    else {
        return;
    };
    let exhaust = smooth.pose.rotation * Vec3::NEG_Y;
    let nozzle = smooth.turned() * NOZZLES;
    let Some(impact) = find_impact(&terrain, nozzle, exhaust) else {
        return;
    };

    let closeness = 1.0 - nozzle.distance(impact) / REACH;
    let strength = lander.throttle * closeness.max(0.0).powf(1.5);
    *pending += time.delta_secs() * RATE * strength;
    // Some of the momentum carries over when the exhaust hits at an angle.
    let slant = Vec3::new(exhaust.x, 0.0, exhaust.z);
    let normal = terrain.normal(impact.x, impact.z, 0.8);
    let sun = surface::soil_brightness(terrain.sector, normal);

    let mut rng = rand::rng();
    while *pending >= 1.0 {
        *pending -= 1.0;
        let angle = rng.random_range(0.0..TAU);
        let outward = Vec3::new(angle.cos(), 0.0, angle.sin());
        let along = (outward + slant * 0.9)
            .reject_from(normal)
            .normalize_or(outward);
        let speed = rng.random_range(7.0..24.0) * (0.35 + 0.65 * strength);
        let rise = rng.random_range(0.02..0.15_f32);
        let shade = sun * rng.random_range(0.9..1.3);
        particles.emit(Particle {
            position: impact + along * rng.random_range(0.3..1.6) + normal * 0.1,
            velocity: along * speed + normal * speed * rise,
            life: rng.random_range(0.5..1.5),
            size: rng.random_range(0.15..0.5),
            growth: rng.random_range(0.8..2.4),
            color: LinearRgba::new(shade, shade * 0.965, shade * 0.92, 0.3 + 0.35 * strength),
            streak: 0.09,
            age: 0.0,
        });
    }
}

/// Follows the exhaust until it meets the ground.
fn find_impact(terrain: &Terrain, start: Vec3, direction: Vec3) -> Option<Vec3> {
    let mut travelled = 0.0;
    while travelled < REACH {
        let point = start + direction * travelled;
        let clearance = point.y - terrain.height(point.x, point.z);
        if clearance < 0.15 {
            return Some(point);
        }
        travelled += (clearance * 0.6).max(0.15);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaust_only_hits_ground_within_reach() {
        let terrain = Terrain::new(1);
        let ground = terrain.height(10.0, 0.0);
        let near = Vec3::new(10.0, ground + 5.0, 0.0);
        let far = Vec3::new(10.0, ground + 90.0, 0.0);

        assert!(find_impact(&terrain, near, Vec3::NEG_Y).is_some());
        assert!(find_impact(&terrain, far, Vec3::NEG_Y).is_none());
    }
}
