use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy)]
pub struct GameTime {
    pub time_of_day: f32,
    pub day_length_seconds: f32,
    pub speed: f32,
    pub paused: bool,
}

pub struct TimePlugin;

impl Plugin for TimePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameTime {
            time_of_day: 6.0,
            day_length_seconds: 90.0,
            speed: 1.0,
            paused: false,
        })
        .add_systems(Update, (tick_time, handle_speed_controls));
    }
}

fn handle_speed_controls(input: Res<ButtonInput<KeyCode>>, mut game_time: ResMut<GameTime>) {
    if input.just_pressed(KeyCode::Space) {
        game_time.paused = !game_time.paused;
    }

    if input.just_pressed(KeyCode::Equal) || input.just_pressed(KeyCode::NumpadEqual) {
        game_time.speed = (game_time.speed * 2.0).min(8.0);
    }

    if input.just_pressed(KeyCode::Minus) || input.just_pressed(KeyCode::NumpadSubtract) {
        game_time.speed = (game_time.speed * 0.5).max(0.25);
    }
}

fn tick_time(time: Res<Time>, mut game_time: ResMut<GameTime>) {
    if game_time.paused {
        return;
    }

    let day_rate = 24.0 / game_time.day_length_seconds;
    game_time.time_of_day += time.delta_secs() * day_rate * game_time.speed;
    if game_time.time_of_day >= 24.0 {
        game_time.time_of_day -= 24.0;
    }
}
