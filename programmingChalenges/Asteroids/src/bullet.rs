use std::collections::hash_map::Keys;
use bevy::input::ButtonInput;
use bevy::input::keyboard::Key;
use bevy::math::Vec2;
use bevy::prelude::{Color, Commands, Component, Entity, EulerRot, Gizmos, Handle, KeyCode, Mesh, Mesh3d, MeshMaterial3d, Query, Res, ResMut, Resource, StandardMaterial, Time, Transform, With};
use crate::ship::{Ship, Velocity};

#[derive(Component)]
pub struct Bullet;

#[derive(Resource, Default)]
pub struct ShootCooldown(f32);
#[derive(Component)]
pub struct Lifetime(f32);
#[derive(Resource)]
pub struct BulletAssets {
    pub mesh: Handle<Mesh>,
    pub  material: Handle<StandardMaterial>,
}
pub fn handel_input_bullet(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    bullet_assets: Res<BulletAssets>,
    mut commands: Commands,
    mut cooldown: ResMut<ShootCooldown>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Ship>>,
) {
    let Ok((mut transform, mut vel)) = query.single_mut() else { return };

    // Tick cooldown down
    cooldown.0 -= time.delta_secs();

    if keys.pressed(KeyCode::Space) && cooldown.0 <= 0.0 {
        let angle = transform.rotation.to_euler(EulerRot::ZYX).0;
        let direction = Vec2::from_angle(angle);
        let bullet_speed = 40.0;

        commands.spawn((
            Bullet,
            Velocity(direction * bullet_speed + vel.0),
            Transform::from_translation(transform.translation),
            Lifetime(3.0),
            Mesh3d(bullet_assets.mesh.clone()),
            MeshMaterial3d(bullet_assets.material.clone()),
        ));

        cooldown.0 = 0.15; // seconds between shots
    }
}
pub fn despawn_bullets(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Lifetime)>,
){
    for (entity, mut lifetime) in query.iter_mut() {
        lifetime.0 -= time.delta_secs();
        if lifetime.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
fn draw_bullets(
    mut gizmos: Gizmos,
    query: Query<&Transform, With<Bullet>>,
) {
    for t in &query {
        gizmos.circle_2d(t.translation.truncate(), 3.0, Color::WHITE);
    }
}
