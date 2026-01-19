use bevy::prelude::*;

use crate::population::CityStats;
use crate::resources::CityResources;
use crate::tech::TechTree;
use crate::time::GameTime;
use crate::world::Cursor;

#[derive(Component)]
pub struct HudText;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui)
            .add_systems(Update, update_hud);
    }
}

fn setup_ui(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Text::new(""),
        TextFont::from_font_size(18.0),
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(Justify::Left),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        HudText,
    ));
}

fn update_hud(
    resources: Res<CityResources>,
    stats: Res<CityStats>,
    tech_tree: Res<TechTree>,
    game_time: Res<GameTime>,
    cursor: Res<Cursor>,
    mut text_query: Query<&mut Text, With<HudText>>,
) {
    let hours = game_time.time_of_day.floor() as i32;
    let minutes = ((game_time.time_of_day.fract()) * 60.0).floor() as i32;
    let time_label = format!("{:02}:{:02}", hours, minutes);
    let tech_status = tech_tree
        .current_research()
        .map(|(_, progress, total)| format!("Research: {:.1}/{:.1}s", progress, total))
        .unwrap_or_else(|| "Research: idle".to_string());

    let Ok(mut text) = text_query.single_mut() else {
        return;
    };

    text.0 = format!(
        "Resources: {}\nPopulation: {:.1} (Housing: {}, Jobs: {}, Employed: {:.1})\n{}\nTime: {} (x{:.1})\nCursor: ({}, {})\nControls: WASD/Arrows move cursor | 1 House | 2 Farm | 3 Power | 4 Road | Space pause | +/- speed",
        resources.store.to_lines(),
        stats.population,
        stats.housing_capacity,
        stats.jobs_capacity,
        stats.employed,
        tech_status,
        time_label,
        game_time.speed,
        cursor.pos.x,
        cursor.pos.y,
    );
}
