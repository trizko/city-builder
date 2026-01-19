mod buildings;
mod citizens;
mod population;
mod resources;
mod tech;
mod time;
mod ui;
mod world;

use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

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
        .add_systems(Update, (handle_camera_zoom, handle_edge_pan, sync_camera))
        .run();
}

#[derive(Resource)]
struct CameraRig {
    focus: Vec3,
    distance: f32,
    height: f32,
}

#[derive(Component)]
struct MainCamera;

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
        MainCamera,
    ));

    commands.insert_resource(CameraRig {
        focus: center,
        distance: 18.0,
        height: 18.0,
    });
}

fn handle_camera_zoom(
    mut scroll_events: MessageReader<MouseWheel>,
    mut rig: ResMut<CameraRig>,
) {
    let mut zoom_delta = 0.0f32;
    for event in scroll_events.read() {
        zoom_delta += event.y;
    }

    if zoom_delta.abs() < f32::EPSILON {
        return;
    }

    let zoom_factor = 1.0 - zoom_delta * 0.08;
    rig.distance = (rig.distance * zoom_factor).clamp(6.0, 48.0);
    rig.height = (rig.height * zoom_factor).clamp(6.0, 48.0);
}

fn handle_edge_pan(
    time: Res<Time>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut rig: ResMut<CameraRig>,
    camera_query: Query<&Transform, With<MainCamera>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };

    let edge = 24.0;
    let mut direction = Vec2::ZERO;

    if cursor.x <= edge {
        direction.x -= 1.0;
    } else if cursor.x >= window.width() - edge {
        direction.x += 1.0;
    }

    if cursor.y <= edge {
        direction.y -= 1.0;
    } else if cursor.y >= window.height() - edge {
        direction.y += 1.0;
    }

    if direction == Vec2::ZERO {
        return;
    }

    let speed = 8.0;
    let right = camera_transform.right();
    let forward = camera_transform.forward();
    let right_xz = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();
    let forward_xz = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    let movement = (right_xz * direction.x - forward_xz * direction.y)
        .normalize_or_zero()
        * speed
        * time.delta_secs();
    rig.focus += movement;
}

fn sync_camera(
    rig: Res<CameraRig>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    if !rig.is_changed() {
        return;
    }

    let Ok(mut transform) = cameras.single_mut() else {
        return;
    };
    let offset = Vec3::new(rig.distance, rig.height, rig.distance);
    transform.translation = rig.focus + offset;
    transform.look_at(rig.focus, Vec3::Y);
}
