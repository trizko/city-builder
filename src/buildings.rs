use bevy::prelude::*;
use std::collections::HashMap;

use crate::resources::{CityResources, Consumption, Production, ResourceKind, ResourceStore};
use crate::tech::{TechId, TechTree};
use crate::world::{Cursor, MapGrid, TilePos};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    House,
    Farm,
    PowerPlant,
    Road,
}

#[derive(Debug, Clone)]
pub struct BuildingTemplate {
    pub name: &'static str,
    pub size: IVec2,
    pub height: f32,
    pub cost: ResourceStore,
    pub production: ResourceStore,
    pub consumption: ResourceStore,
    pub housing: u32,
    pub jobs: u32,
    pub required_tech: Option<TechId>,
    pub color: Color,
    pub is_road: bool,
}

#[derive(Resource)]
pub struct BuildingCatalog {
    templates: HashMap<BuildingKind, BuildingTemplate>,
}

impl BuildingCatalog {
    pub fn new() -> Self {
        let templates = vec![
            (
                BuildingKind::House,
                BuildingTemplate {
                    name: "House",
                    size: IVec2::ONE,
                    height: 0.8,
                    cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 10.0)]),
                    production: ResourceStore::from_pairs(&[]),
                    consumption: ResourceStore::from_pairs(&[(ResourceKind::Food, 0.3)]),
                    housing: 4,
                    jobs: 0,
                    required_tech: None,
                    color: Color::srgb(0.85, 0.7, 0.5),
                    is_road: false,
                },
            ),
            (
                BuildingKind::Farm,
                BuildingTemplate {
                    name: "Farm",
                    size: IVec2::splat(2),
                    height: 0.4,
                    cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 14.0)]),
                    production: ResourceStore::from_pairs(&[(ResourceKind::Food, 1.4)]),
                    consumption: ResourceStore::from_pairs(&[]),
                    housing: 0,
                    jobs: 4,
                    required_tech: Some(TechId::Agriculture),
                    color: Color::srgb(0.45, 0.8, 0.35),
                    is_road: false,
                },
            ),
            (
                BuildingKind::PowerPlant,
                BuildingTemplate {
                    name: "Power Plant",
                    size: IVec2::splat(2),
                    height: 1.2,
                    cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 30.0)]),
                    production: ResourceStore::from_pairs(&[(ResourceKind::Power, 2.5)]),
                    consumption: ResourceStore::from_pairs(&[(ResourceKind::Materials, 0.4)]),
                    housing: 0,
                    jobs: 6,
                    required_tech: Some(TechId::PowerGrid),
                    color: Color::srgb(0.5, 0.55, 0.6),
                    is_road: false,
                },
            ),
            (
                BuildingKind::Road,
                BuildingTemplate {
                    name: "Road",
                    size: IVec2::ONE,
                    height: 0.05,
                    cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 2.0)]),
                    production: ResourceStore::from_pairs(&[]),
                    consumption: ResourceStore::from_pairs(&[]),
                    housing: 0,
                    jobs: 0,
                    required_tech: None,
                    color: Color::srgb(0.2, 0.2, 0.25),
                    is_road: true,
                },
            ),
        ]
        .into_iter()
        .collect();

        Self { templates }
    }

    pub fn get(&self, kind: BuildingKind) -> &BuildingTemplate {
        self.templates
            .get(&kind)
            .expect("Building template missing")
    }
}

impl BuildingKind {
    pub fn label(self) -> &'static str {
        match self {
            BuildingKind::House => "House",
            BuildingKind::Farm => "Farm",
            BuildingKind::PowerPlant => "Power Plant",
            BuildingKind::Road => "Road",
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Building {
    pub kind: BuildingKind,
    pub origin: TilePos,
}

#[derive(Component, Debug, Clone)]
pub struct OccupiesTiles {
    pub tiles: Vec<TilePos>,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct HousingCapacity(pub u32);

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Occupants(pub f32);

#[derive(Component, Debug, Clone, Copy)]
pub struct WorkplaceCapacity(pub u32);

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Employees(pub f32);

#[derive(Message, Debug, Clone, Copy)]
pub struct BuildRequest {
    pub kind: BuildingKind,
    pub origin: TilePos,
}

pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BuildingCatalog::new())
            .add_message::<BuildRequest>()
            .add_systems(Startup, spawn_starter_layout)
            .add_systems(Update, (handle_build_input, process_build_requests));
    }
}

fn handle_build_input(
    input: Res<ButtonInput<KeyCode>>,
    cursor: Res<Cursor>,
    mut writer: MessageWriter<BuildRequest>,
) {
    let kind = if input.just_pressed(KeyCode::Digit1) {
        Some(BuildingKind::House)
    } else if input.just_pressed(KeyCode::Digit2) {
        Some(BuildingKind::Farm)
    } else if input.just_pressed(KeyCode::Digit3) {
        Some(BuildingKind::PowerPlant)
    } else if input.just_pressed(KeyCode::Digit4) {
        Some(BuildingKind::Road)
    } else {
        None
    };

    if let Some(kind) = kind {
        writer.write(BuildRequest {
            kind,
            origin: cursor.pos,
        });
    }
}

fn process_build_requests(
    mut commands: Commands,
    mut events: MessageReader<BuildRequest>,
    catalog: Res<BuildingCatalog>,
    mut grid: ResMut<MapGrid>,
    mut city_resources: ResMut<CityResources>,
    tech_tree: Res<TechTree>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for request in events.read() {
        let template = catalog.get(request.kind);

        if let Some(required) = template.required_tech {
            if !tech_tree.is_unlocked(required) {
                continue;
            }
        }

        if !grid.is_area_free(request.origin, template.size) {
            continue;
        }

        if !city_resources.can_afford(&template.cost) {
            continue;
        }

        city_resources.spend(&template.cost);
        spawn_building(
            &mut commands,
            &mut grid,
            template,
            request.kind,
            request.origin,
            &mut meshes,
            &mut materials,
        );
    }
}

fn spawn_starter_layout(
    mut commands: Commands,
    catalog: Res<BuildingCatalog>,
    mut grid: ResMut<MapGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let starter = [
        (BuildingKind::Road, TilePos::new(2, 1)),
        (BuildingKind::Road, TilePos::new(3, 1)),
        (BuildingKind::Road, TilePos::new(4, 1)),
        (BuildingKind::Road, TilePos::new(5, 1)),
        (BuildingKind::House, TilePos::new(2, 2)),
        (BuildingKind::House, TilePos::new(3, 2)),
        (BuildingKind::Farm, TilePos::new(5, 2)),
    ];

    for (kind, origin) in starter {
        let template = catalog.get(kind);
        if grid.is_area_free(origin, template.size) {
            spawn_building(
                &mut commands,
                &mut grid,
                template,
                kind,
                origin,
                &mut meshes,
                &mut materials,
            );
        }
    }
}

fn spawn_building(
    commands: &mut Commands,
    grid: &mut MapGrid,
    template: &BuildingTemplate,
    kind: BuildingKind,
    origin: TilePos,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let tiles = tiles_for(origin, template.size);
    grid.occupy(tiles.iter().copied());
    if template.is_road {
        grid.mark_road(tiles.iter().copied());
    }

    let center_x = origin.x as f32 + (template.size.x as f32 - 1.0) * 0.5;
    let center_y = origin.y as f32 + (template.size.y as f32 - 1.0) * 0.5;
    let position = Vec3::new(
        center_x * grid.tile_size,
        template.height * 0.5,
        center_y * grid.tile_size,
    );

    let mesh = meshes.add(Cuboid::new(
        grid.tile_size * template.size.x as f32,
        template.height,
        grid.tile_size * template.size.y as f32,
    ));
    let material = materials.add(StandardMaterial {
        base_color: template.color,
        perceptual_roughness: 0.6,
        ..default()
    });

    let mut entity = commands.spawn((
        Building { kind, origin },
        OccupiesTiles { tiles },
        Production {
            per_second: template.production,
        },
        Consumption {
            per_second: template.consumption,
        },
        Transform::from_translation(position),
        Mesh3d(mesh),
        MeshMaterial3d(material),
    ));

    if template.housing > 0 {
        entity.insert((HousingCapacity(template.housing), Occupants::default()));
    }

    if template.jobs > 0 {
        entity.insert((WorkplaceCapacity(template.jobs), Employees::default()));
    }
}

fn tiles_for(origin: TilePos, size: IVec2) -> Vec<TilePos> {
    (0..size.x)
        .flat_map(|dx| {
            (0..size.y).map(move |dy| TilePos::new(origin.x + dx, origin.y + dy))
        })
        .collect()
}
