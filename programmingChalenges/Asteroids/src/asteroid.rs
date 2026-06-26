use bevy::prelude::*;
use rand::Rng;
use crate::{Velocity, Ship};
use crate::bullet::Bullet;
use bevy::hierarchy::DespawnRecursiveExt;

pub struct AsteroidPlugin;

impl Plugin for AsteroidPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(AsteroidSpawnTimer(Timer::from_seconds(3.0, TimerMode::Repeating)))
            .add_systems(Startup, spawn_initial_asteroids)
            .add_systems(Update, spawn_asteroids);
    }
}

#[derive(Component)]
pub struct Asteroid;

#[derive(Resource)]
struct AsteroidSpawnTimer(Timer);

fn spawn_initial_asteroids(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut rng = rand::rng();

    for _ in 0..8 {
        let x = rng.random_range(-500.0..500.0);
        let y = rng.random_range(-500.0..500.0);
        let vx = rng.random_range(-50.0..50.0);
        let vy = rng.random_range(-50.0..50.0);
        let scale = rng.random_range(1.0..3.0);

        spawn_asteroid(&mut commands, &asset_server, x, y, Vec2::new(vx, vy), scale);
    }
}

fn spawn_asteroids(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut timer: ResMut<AsteroidSpawnTimer>,
    ship_query: Query<&Transform, With<Ship>>,
    asteroids: Query<(), With<Asteroid>>,
) {
    
    if asteroids.iter().count() >= min(50,) { return; }
    if !timer.0.tick(time.delta()).just_finished() { return; }

    let Ok(ship) = ship_query.single() else { return };
    let mut rng = rand::rng();

    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let distance = rng.random_range(60.0..90.0);
    let offset = Vec2::from_angle(angle) * distance;

    let x = ship.translation.x + offset.x;
    let y = ship.translation.y + offset.y;

    let toward_ship = Vec2::new(
        ship.translation.x - x,
        ship.translation.y - y,
    ).normalize();

    let speed = rng.random_range(30.0..80.0);
    let spread = Vec2::from_angle(rng.random_range(-0.5..0.5));
    let vel = toward_ship * speed + spread * 20.0;
    let scale = rng.random_range(1.0..1.6);

    spawn_asteroid(&mut commands, &asset_server, x, y, vel, scale*0.0001);
}
use crate::game::Score;

pub fn bullet_asteroid_collision(
    mut commands: Commands,
    bullet_query: Query<(Entity, &Transform), With<Bullet>>,
    asteroid_query: Query<(Entity, &Transform), With<Asteroid>>,
    mut score: ResMut<Score>,
) {
    for (bullet_entity, bullet_t) in &bullet_query {
        for (asteroid_entity, asteroid_t) in &asteroid_query {
            let dist = bullet_t.translation.distance(asteroid_t.translation);
            if dist < 30.0 { // tune this threshold to match your model size
                commands.entity(bullet_entity).despawn();
                commands.entity(asteroid_entity).despawn();
                score.0 += 100;
            }
        }
    }
}

fn spawn_asteroid(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    x: f32,
    y: f32,
    vel: Vec2,
    scale: f32,
) {
    println!("Spawning Asteroid at {} {}",x ,y);
    commands.spawn((
        Asteroid,
        Velocity(vel),
        Transform::from_xyz(x, y, 0.0),
    ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(asset_server.load("asteroid.glb#Scene0")),
                Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_scale(Vec3::splat(scale*0.1)),
            ));
        });
}