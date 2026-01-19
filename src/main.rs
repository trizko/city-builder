mod buildings;
mod camera;
mod citizens;
mod population;
mod resources;
mod tech;
mod time;
mod ui;
mod world;

use bevy::prelude::*;

use buildings::BuildingsPlugin;
use camera::CameraPlugin;
use citizens::CitizensPlugin;
use population::PopulationPlugin;
use resources::ResourcesPlugin;
use tech::TechPlugin;
use time::TimePlugin;
use ui::UiPlugin;
use world::{MapGrid, WorldPlugin};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.05, 0.07, 0.1)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "City Builder Prototype".to_string(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            TimePlugin,
            WorldPlugin,
            ResourcesPlugin,
            TechPlugin,
            BuildingsPlugin,
            PopulationPlugin,
            CitizensPlugin,
            UiPlugin,
            CameraPlugin,
        ))
        .add_systems(Startup, setup_scene)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    grid: Res<MapGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    camera::setup_camera_scene(&mut commands, &grid, &mut meshes, &mut materials);
}
