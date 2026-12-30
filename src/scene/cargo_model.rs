//! # Cargo model
//!
//! A hard case, a drum and a round canister. The shape and the lamp on top show
//! how much the cargo is worth.

mod canister;
mod case;
mod drum;

use bevy::prelude::*;

use super::{Finish, Finishes, Kit};
use crate::cargo::{Cargo, Grade};

/// Builds the model for every new crate.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, build);
}

/// Lamp that marks crates of this grade.
pub fn lamp(grade: Grade) -> Finish {
    match grade {
        Grade::Supplies => Finish::LampWhite,
        Grade::Instruments => Finish::LampAmber,
        Grade::Samples => Finish::LampRed,
    }
}

// Helper functions

fn build(
    mut commands: Commands,
    new_cargo: Query<(Entity, &Cargo), Added<Cargo>>,
    finishes: Res<Finishes>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (entity, cargo) in &new_cargo {
        let kit = crate_kit(cargo.grade);
        commands
            .entity(entity)
            .with_children(|parent| kit.spawn(parent, &mut meshes, &finishes));
    }
}

/// Every grade has its own shape, so its value shows from a distance.
fn crate_kit(grade: Grade) -> Kit {
    let mut kit = Kit::default();
    let top = match grade {
        Grade::Supplies => case::build(&mut kit),
        Grade::Instruments => drum::build(&mut kit),
        Grade::Samples => canister::build(&mut kit),
    };
    beacon(&mut kit, top, lamp(grade));
    kit
}

/// The lamp on top, standing at `foot`.
fn beacon(kit: &mut Kit, foot: Vec3, lamp: Finish) {
    let pose = Transform::from_translation(foot);
    kit.revolve(
        Finish::Steel,
        pose,
        &[(0.1, 0.0), (0.1, 0.05), (0.06, 0.07), (0.0, 0.07)],
        32,
    );
    kit.ball(lamp, foot + Vec3::Y * 0.12, 0.075);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_grade_has_its_own_lamp() {
        let grades = [Grade::Supplies, Grade::Instruments, Grade::Samples];
        for grade in grades {
            let kit = crate_kit(grade);
            for other in grades {
                assert_eq!(kit.uses(lamp(other)), grade == other);
            }
        }
    }
}
