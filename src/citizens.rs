use bevy::prelude::*;

use crate::buildings::{HousingCapacity, WorkplaceCapacity};
use crate::population::CityStats;
use crate::time::GameTime;
use crate::world::{find_path, MapGrid};

const MAX_CITIZENS: usize = 50;

#[derive(Component)]
pub struct Citizen {
    pub home: Entity,
    pub work: Option<Entity>,
    pub mode: CitizenMode,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CitizenMode {
    Home,
    Work,
}

#[derive(Component, Default)]
pub struct CitizenPath {
    pub waypoints: Vec<Vec3>,
    pub index: usize,
}

pub struct CitizensPlugin;

impl Plugin for CitizensPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                sync_citizens_with_population,
                update_citizen_targets,
                move_citizens,
            ),
        );
    }
}

fn sync_citizens_with_population(
    mut commands: Commands,
    stats: Res<CityStats>,
    homes: Query<(Entity, &Transform), With<HousingCapacity>>,
    workplaces: Query<(Entity, &Transform), With<WorkplaceCapacity>>,
    citizens: Query<Entity, With<Citizen>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if homes.iter().next().is_none() {
        return;
    }

    let desired = stats.population.floor().min(MAX_CITIZENS as f32) as usize;
    let current = citizens.iter().count();

    if current > desired {
        let excess = current - desired;
        for entity in citizens.iter().take(excess) {
            commands.entity(entity).despawn();
        }
        return;
    }

    if current == desired {
        return;
    }

    let home_list: Vec<_> = homes
        .iter()
        .map(|(entity, transform)| (entity, transform.translation))
        .collect();
    let work_list: Vec<_> = workplaces
        .iter()
        .map(|(entity, transform)| (entity, transform.translation))
        .collect();

    let mesh = meshes.add(Sphere::new(0.15));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.2, 0.2),
        perceptual_roughness: 0.4,
        ..default()
    });

    for index in current..desired {
        let (home_entity, home_pos) = home_list[index % home_list.len()];
        let work_entity = if work_list.is_empty() {
            None
        } else {
            work_list.get(index % work_list.len()).map(|(entity, _)| *entity)
        };

        commands.spawn((
            Citizen {
                home: home_entity,
                work: work_entity,
                mode: CitizenMode::Home,
                speed: 1.1,
            },
            CitizenPath::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(home_pos + Vec3::Y * 0.2),
        ));
    }
}

fn update_citizen_targets(
    time: Res<GameTime>,
    grid: Res<MapGrid>,
    homes: Query<&Transform, With<HousingCapacity>>,
    workplaces: Query<&Transform, With<WorkplaceCapacity>>,
    mut citizens: Query<(&mut Citizen, &Transform, &mut CitizenPath)>,
) {
    let is_work_time = time.time_of_day >= 8.0 && time.time_of_day <= 18.0;

    for (mut citizen, transform, mut path) in &mut citizens {
        let desired_mode = if is_work_time && citizen.work.is_some() {
            CitizenMode::Work
        } else {
            CitizenMode::Home
        };

        if desired_mode == citizen.mode && !path.waypoints.is_empty() {
            continue;
        }

        citizen.mode = desired_mode;
        let target = match citizen.mode {
            CitizenMode::Home => homes.get(citizen.home).ok().map(|t| t.translation),
            CitizenMode::Work => citizen
                .work
                .and_then(|entity| workplaces.get(entity).ok().map(|t| t.translation)),
        };

        let Some(target) = target else {
            continue;
        };

        let start_tile = grid.tile_from_world(transform.translation);
        let target_tile = grid.tile_from_world(target);

        let waypoints = find_path(&grid, start_tile, target_tile)
            .unwrap_or_else(|| vec![start_tile, target_tile])
            .into_iter()
            .map(|tile| grid.world_position(tile, 0.2))
            .collect::<Vec<_>>();

        path.waypoints = waypoints;
        path.index = 0;
    }
}

fn move_citizens(time: Res<Time>, mut citizens: Query<(&mut Transform, &mut CitizenPath, &Citizen)>) {
    let dt = time.delta_secs();

    for (mut transform, mut path, citizen) in &mut citizens {
        let Some(target) = path.waypoints.get(path.index).copied() else {
            continue;
        };

        let direction = target - transform.translation;
        let distance = direction.length();

        if distance < 0.05 {
            path.index += 1;
            if path.index >= path.waypoints.len() {
                path.waypoints.clear();
                path.index = 0;
            }
            continue;
        }

        let step = citizen.speed * dt;
        transform.translation += direction.normalize() * step.min(distance);
    }
}
