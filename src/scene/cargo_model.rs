//! # Cargo model
//!
//! A hard case, a drum and a round canister. The shape and the lamp on top show
//! how much the cargo is worth.

use bevy::prelude::*;

use super::{
    Finish, Finishes, Kit,
    props::{Prop, Props, facing},
};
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
    props: Res<Props>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (entity, cargo) in &new_cargo {
        let (prop, size, top) = shape(cargo.grade);
        let kit = beacon(Vec3::Y * top * size, lamp(cargo.grade));
        commands.entity(entity).with_children(|parent| {
            parent.spawn(props.show(prop, facing(Vec3::ZERO, 0.0, size)));
            kit.spawn(parent, &mut meshes, &finishes);
        });
    }
}

/// Every grade has its own shape, so its value shows from a distance. Returns
/// the model, its size and the height of its top at size 1.
fn shape(grade: Grade) -> (Prop, f32, f32) {
    match grade {
        Grade::Supplies => (Prop::Case, 1.06, 0.95),
        Grade::Instruments => (Prop::Drum, 1.02, 0.915),
        Grade::Samples => (Prop::Canister, 1.4, 0.42),
    }
}

/// The lamp on top, standing at `foot`.
fn beacon(foot: Vec3, lamp: Finish) -> Kit {
    let mut kit = Kit::default();
    let pose = Transform::from_translation(foot);
    kit.revolve(
        Finish::Steel,
        pose,
        &[(0.1, 0.0), (0.1, 0.05), (0.06, 0.07), (0.0, 0.07)],
        32,
    );
    kit.ball(lamp, foot + Vec3::Y * 0.12, 0.075);
    kit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_grade_has_its_own_shape_and_lamp() {
        let grades = [Grade::Supplies, Grade::Instruments, Grade::Samples];
        for grade in grades {
            let (prop, ..) = shape(grade);
            let kit = beacon(Vec3::ZERO, lamp(grade));
            for other in grades {
                assert_eq!(kit.uses(lamp(other)), grade == other);
                assert_eq!(shape(other).0 == prop, grade == other);
            }
        }
    }
}
