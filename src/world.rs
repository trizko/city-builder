use bevy::prelude::*;
use std::collections::{HashSet, VecDeque};

#[derive(Resource)]
pub struct MapGrid {
    pub width: i32,
    pub height: i32,
    pub tile_size: f32,
    occupied: HashSet<TilePos>,
    roads: HashSet<TilePos>,
}

impl MapGrid {
    pub fn new(width: i32, height: i32, tile_size: f32) -> Self {
        Self {
            width,
            height,
            tile_size,
            occupied: HashSet::new(),
            roads: HashSet::new(),
        }
    }

    pub fn in_bounds(&self, pos: TilePos) -> bool {
        pos.x >= 0 && pos.y >= 0 && pos.x < self.width && pos.y < self.height
    }

    pub fn is_free(&self, pos: TilePos) -> bool {
        self.in_bounds(pos) && !self.occupied.contains(&pos)
    }

    pub fn is_walkable(&self, pos: TilePos) -> bool {
        self.in_bounds(pos) && (!self.occupied.contains(&pos) || self.roads.contains(&pos))
    }

    pub fn is_area_free(&self, origin: TilePos, size: IVec2) -> bool {
        (0..size.x).all(|dx| {
            (0..size.y).all(|dy| {
                let pos = TilePos::new(origin.x + dx, origin.y + dy);
                self.is_free(pos)
            })
        })
    }

    pub fn occupy(&mut self, tiles: impl IntoIterator<Item = TilePos>) {
        self.occupied.extend(tiles);
    }

    pub fn mark_road(&mut self, tiles: impl IntoIterator<Item = TilePos>) {
        self.roads.extend(tiles);
    }

    pub fn world_position(&self, tile: TilePos, y: f32) -> Vec3 {
        Vec3::new(tile.x as f32 * self.tile_size, y, tile.y as f32 * self.tile_size)
    }

    pub fn tile_from_world(&self, world: Vec3) -> TilePos {
        let x = (world.x / self.tile_size).round() as i32;
        let y = (world.z / self.tile_size).round() as i32;
        TilePos::new(x, y)
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Resource)]
pub struct Cursor {
    pub pos: TilePos,
}

#[derive(Component)]
pub struct CursorMarker;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MapGrid::new(32, 32, 1.2))
            .insert_resource(Cursor {
                pos: TilePos::new(2, 2),
            })
            .add_systems(Startup, spawn_cursor)
            .add_systems(Update, (update_cursor_from_mouse, update_cursor_marker));
    }
}

fn spawn_cursor(
    mut commands: Commands,
    grid: Res<MapGrid>,
    cursor: Res<Cursor>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(
        grid.tile_size * 0.9,
        0.05,
        grid.tile_size * 0.9,
    ));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.95),
        emissive: Color::srgb(0.1, 0.6, 0.7).into(),
        perceptual_roughness: 0.3,
        ..default()
    });

    let position = grid.world_position(cursor.pos, 0.05);
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(position),
        CursorMarker,
    ));
}

fn update_cursor_from_mouse(
    mut cursor: ResMut<Cursor>,
    grid: Res<MapGrid>,
    camera_query: Query<(&Camera, &GlobalTransform), (With<Camera3d>, Without<Camera2d>)>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };
    let Ok(window) = window_query.get_single() else {
        return;
    };
    let Some(cursor_position) = window.cursor_position() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };
    let Some(point) = ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))
    else {
        return;
    };

    let tile = grid.tile_from_world(point);
    if grid.in_bounds(tile) {
        cursor.pos = tile;
    }
}

fn update_cursor_marker(
    cursor: Res<Cursor>,
    grid: Res<MapGrid>,
    mut markers: Query<&mut Transform, With<CursorMarker>>,
) {
    if !cursor.is_changed() {
        return;
    }

    for mut transform in &mut markers {
        transform.translation = grid.world_position(cursor.pos, 0.05);
    }
}

pub fn find_path(grid: &MapGrid, start: TilePos, goal: TilePos) -> Option<Vec<TilePos>> {
    if start == goal {
        return Some(vec![start]);
    }

    let mut frontier = VecDeque::new();
    frontier.push_back(start);

    let mut came_from = std::collections::HashMap::new();
    came_from.insert(start, start);

    while let Some(current) = frontier.pop_front() {
        for next in neighbors(current) {
            if !grid.is_walkable(next) && next != goal {
                continue;
            }
            if !came_from.contains_key(&next) {
                frontier.push_back(next);
                came_from.insert(next, current);
            }
        }
    }

    if !came_from.contains_key(&goal) {
        return None;
    }

    let mut current = goal;
    let mut path = vec![current];
    while current != start {
        current = came_from[&current];
        path.push(current);
    }
    path.reverse();
    Some(path)
}

fn neighbors(pos: TilePos) -> [TilePos; 4] {
    [
        TilePos::new(pos.x + 1, pos.y),
        TilePos::new(pos.x - 1, pos.y),
        TilePos::new(pos.x, pos.y + 1),
        TilePos::new(pos.x, pos.y - 1),
    ]
}
