use bevy::input::ButtonInput;
use bevy::math::{EulerRot, Vec2};
use bevy::prelude::{Commands, Component, KeyCode, Query, Res, ResMut, Time, Transform, With};
use crate::bullet::{Bullet};

#[derive(Component)]
pub struct Ship;

#[derive(Component)]
pub struct Velocity(pub Vec2);

pub fn handle_input_ship(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Ship>>,
) {
    let Ok((mut transform, mut vel)) = query.single_mut() else { return };
    if keys.pressed(KeyCode::ArrowLeft)  { transform.rotate_z(0.05); }
    if keys.pressed(KeyCode::ArrowRight) { transform.rotate_z(-0.05); }
    if keys.pressed(KeyCode::ArrowUp) {
        let angle = transform.rotation.to_euler(EulerRot::ZYX).0;
        vel.0 += Vec2::from_angle(angle) * 80.0 * time.delta_secs();
        println!("ship at {:?}", transform.translation);
    }
    vel.0 *= 0.99;
}

 pub fn apply_velocity(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    for (mut t, vel) in &mut query {
        t.translation.x += vel.0.x * time.delta_secs();
        t.translation.y += vel.0.y * time.delta_secs();
    }
}