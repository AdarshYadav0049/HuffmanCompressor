use bevy::prelude::*;
use crate::game::{Score, GameTime};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_hud)
            .add_systems(Update, update_hud);
    }
}

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct TimeText;

fn spawn_hud(mut commands: Commands) {
    commands.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(16.0)),
        ..default()
    })
        .with_children(|parent| {
            parent.spawn((
                ScoreText,
                Text::new("Score: 0"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                TimeText,
                Text::new("Time: 0s"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn update_hud(
    score: Res<Score>,
    game_time: Res<GameTime>,
    mut score_query: Query<&mut Text, (With<ScoreText>, Without<TimeText>)>,
    mut time_query: Query<&mut Text, (With<TimeText>, Without<ScoreText>)>,
) {
    if let Ok(mut text) = score_query.single_mut() {
        *text = Text::new(format!("Score: {}", score.0));
    }
    if let Ok(mut text) = time_query.single_mut() {
        let secs = game_time.0 as u32;
        *text = Text::new(format!("Time: {}:{:02}", secs / 60, secs % 60));
    }
}