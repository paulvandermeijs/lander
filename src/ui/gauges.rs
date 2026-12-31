//! # Gauges
//!
//! The values behind the instruments, and which of them call for attention.

use bevy::prelude::*;
use bevy_rapier3d::prelude::Velocity;

use crate::{
    cargo::{CAPACITY, Cargo, CargoState},
    lander::{
        EXTENSION, Lander, MAX_DESCENT_SPEED, MAX_DRIFT_SPEED, MAX_TILT, STANDING_HEIGHT,
        SmoothPose, tilt,
    },
    mission::Mission,
    terrain::Terrain,
};

/// Height below which speeds are judged for landing.
const APPROACH_HEIGHT: f32 = 45.0;

/// Share of fuel below which the gauge calls for attention.
const LOW_FUEL: f32 = 0.2;

/// One of the instruments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    Score,
    Sector,
    Landers,
    Remaining,
    Altitude,
    Descent,
    Drift,
    Attitude,
    Fuel,
    Hold,
}

impl Readout {
    pub fn caption(self) -> &'static str {
        match self {
            Self::Score => "SCORE",
            Self::Sector => "SECTOR",
            Self::Landers => "LANDERS",
            Self::Remaining => "TO COLLECT",
            Self::Altitude => "ALTITUDE",
            Self::Descent => "VERTICAL",
            Self::Drift => "LATERAL",
            Self::Attitude => "ATTITUDE",
            Self::Fuel => "FUEL",
            Self::Hold => "HOLD",
        }
    }

    /// The most that a landing survives.
    pub fn limit(self) -> Option<String> {
        match self {
            Self::Descent => Some(format!("MAX {MAX_DESCENT_SPEED}")),
            Self::Drift => Some(format!("MAX {MAX_DRIFT_SPEED}")),
            Self::Attitude => Some(format!("MAX {:.0}", MAX_TILT.to_degrees())),
            _ => None,
        }
    }
}

/// The current state of all instruments.
#[derive(Resource, Debug, Default, Clone)]
pub struct Gauges {
    score: u32,
    sector: u32,
    landers: usize,
    remaining: usize,
    aboard: usize,
    /// Share of the tank that is left.
    pub fuel: f32,
    flight: Option<Flight>,
}

#[derive(Debug, Clone, Copy)]
struct Flight {
    altitude: f32,
    climb: f32,
    drift: f32,
    /// Tilt in radians, positive when leaning to the left.
    lean: f32,
    /// Close enough to the ground for the limits to matter.
    approaching: bool,
}

impl Gauges {
    pub fn text(&self, readout: Readout) -> String {
        let measured = |value: &dyn Fn(Flight) -> String| match self.flight {
            Some(flight) => value(flight),
            None => "--".into(),
        };
        match readout {
            Readout::Score => format!("{:05}", self.score),
            Readout::Sector => self.sector.to_string(),
            Readout::Landers => self.landers.to_string(),
            Readout::Remaining => self.remaining.to_string(),
            Readout::Hold => format!("{} / {CAPACITY}", self.aboard),
            Readout::Fuel => format!("{:.0}%", self.fuel * 100.0),
            Readout::Altitude => measured(&|flight| format!("{:.0} m", flight.altitude)),
            Readout::Descent => {
                measured(&|flight| format!("{:+.1} m/s", without_sign_of_zero(flight.climb)))
            }
            Readout::Drift => {
                measured(&|flight| format!("{:+.1} m/s", without_sign_of_zero(flight.drift)))
            }
            Readout::Attitude => measured(&|flight| {
                let degrees = without_sign_of_zero(-flight.lean.to_degrees().round());
                format!("{degrees:+.0}°")
            }),
        }
    }

    /// Number of boxes to fill in for a value that is shown as boxes.
    pub fn count(&self, readout: Readout) -> usize {
        match readout {
            Readout::Landers => self.landers,
            Readout::Hold => self.aboard,
            _ => 0,
        }
    }

    /// Whether the value would cost the lander.
    pub fn is_alarming(&self, readout: Readout) -> bool {
        if readout == Readout::Fuel {
            return self.fuel < LOW_FUEL;
        }
        let Some(flight) = self.flight.filter(|flight| flight.approaching) else {
            return false;
        };
        match readout {
            Readout::Descent => -flight.climb > MAX_DESCENT_SPEED,
            Readout::Drift => flight.drift.abs() > MAX_DRIFT_SPEED,
            Readout::Attitude => flight.lean.abs() > MAX_TILT,
            _ => false,
        }
    }
}

/// Reads all instruments.
pub fn measure(
    mission: Res<Mission>,
    terrain: Res<Terrain>,
    cargo: Query<&Cargo>,
    landers: Query<(&Lander, &SmoothPose, &Velocity)>,
    mut gauges: ResMut<Gauges>,
) {
    let count = |matches: fn(&CargoState) -> bool| {
        cargo.iter().filter(|cargo| matches(&cargo.state)).count()
    };
    let remaining = count(|state| *state == CargoState::Waiting);
    let aboard = count(|state| {
        matches!(
            state,
            CargoState::Aboard { .. } | CargoState::Unloading { .. }
        )
    });
    let lander = landers.single().ok();
    let fuel = lander.map_or(gauges.fuel, |(lander, ..)| lander.fuel);
    let flight = lander.map(|(lander, smooth, velocity)| {
        let position = smooth.pose.translation;
        let ground = terrain.height(position.x, 0.0);
        let altitude = (position.y - ground - STANDING_HEIGHT - EXTENSION).max(0.0);
        Flight {
            altitude,
            climb: velocity.linear.y,
            drift: velocity.linear.x,
            lean: tilt(smooth.pose.rotation),
            approaching: altitude < APPROACH_HEIGHT && !lander.is_landed(),
        }
    });

    *gauges = Gauges {
        score: mission.score,
        sector: mission.sector,
        landers: mission.landers as usize,
        remaining,
        aboard,
        fuel,
        flight,
    };
}

// Helper functions

/// Keeps the display from flickering between `+0.0` and `-0.0`.
fn without_sign_of_zero(value: f32) -> f32 {
    if value.abs() < 0.05 { 0.0 } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descending_at(speed: f32, approaching: bool) -> Gauges {
        Gauges {
            fuel: 1.0,
            flight: Some(Flight {
                altitude: 12.4,
                climb: -speed,
                drift: -0.01,
                lean: 0.35,
                approaching,
            }),
            ..default()
        }
    }

    #[test]
    fn speed_over_the_limit_alarms_only_near_the_ground() {
        assert!(!descending_at(2.7, true).is_alarming(Readout::Descent));
        assert!(descending_at(2.9, true).is_alarming(Readout::Descent));
        assert!(!descending_at(2.9, false).is_alarming(Readout::Descent));
    }

    #[test]
    fn low_fuel_alarms_at_any_height() {
        let gauges = Gauges {
            fuel: 0.1,
            ..descending_at(0.0, false)
        };

        assert!(gauges.is_alarming(Readout::Fuel));
        assert_eq!(gauges.text(Readout::Fuel), "10%");
    }

    #[test]
    fn flight_data_reads_like_an_instrument() {
        let gauges = descending_at(1.64, true);

        assert_eq!(gauges.text(Readout::Altitude), "12 m");
        assert_eq!(gauges.text(Readout::Descent), "-1.6 m/s");
        assert_eq!(gauges.text(Readout::Drift), "+0.0 m/s");
        assert_eq!(gauges.text(Readout::Attitude), "-20°");
    }

    #[test]
    fn flight_data_is_blank_without_a_lander() {
        assert_eq!(Gauges::default().text(Readout::Altitude), "--");
    }
}
