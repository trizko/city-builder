mod buildings;
mod citizens;
mod population;
mod resources;
mod tech;
mod time;
mod ui;
mod world;

use bevy::prelude::*;

use buildings::BuildingsPlugin;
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
    let map_width = grid.width as f32 * grid.tile_size;
    let map_height = grid.height as f32 * grid.tile_size;
    let center = Vec3::new(map_width * 0.5 - grid.tile_size * 0.5, 0.0, map_height * 0.5 - grid.tile_size * 0.5);

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(map_width, map_height))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.1, 0.12),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_translation(center),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(12.0, 18.0, 8.0).looking_at(center, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(center.x + 12.0, 18.0, center.z + 18.0).looking_at(center, Vec3::Y),
    ));
}
