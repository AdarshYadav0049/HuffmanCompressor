
use bevy::prelude::*;

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self,app: &mut App){
        app
            .insert_resource(Score(0))
            .insert_resource(GameTime(0.0))
        .add_systems(Update, tick_game_time);

    }
}

#[derive(Resource)]
pub struct Score(pub u32);

#[derive(Resource)]
pub struct GameTime(pub f32);

fn tick_game_time(
    time: Res<Time>,
    mut game_time: ResMut<GameTime>,
) {
    game_time.0 += time.delta_secs();
}