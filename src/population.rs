use bevy::prelude::*;

use crate::buildings::{Employees, HousingCapacity, Occupants, WorkplaceCapacity};
use crate::resources::{CityResources, ResourceKind};

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct CityStats {
    pub population: f32,
    pub housing_capacity: u32,
    pub jobs_capacity: u32,
    pub employed: f32,
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct PopulationTuning {
    pub growth_per_second: f32,
    pub decay_per_second: f32,
}

pub struct PopulationPlugin;

impl Plugin for PopulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CityStats::default())
            .insert_resource(PopulationTuning {
                growth_per_second: 0.4,
                decay_per_second: 0.25,
            })
            .add_systems(Update, update_population);
    }
}

fn update_population(
    time: Res<Time>,
    tuning: Res<PopulationTuning>,
    city_resources: Res<CityResources>,
    mut stats: ResMut<CityStats>,
    mut houses: Query<(&HousingCapacity, &mut Occupants)>,
    mut workplaces: Query<(&WorkplaceCapacity, &mut Employees)>,
) {
    let dt = time.delta_secs();
    let mut total_capacity = 0u32;
    let mut total_occupants = 0.0f32;
    let mut house_count = 0usize;

    for (capacity, occupants) in &houses {
        total_capacity += capacity.0;
        total_occupants += occupants.0;
        house_count += 1;
    }

    let has_food = city_resources.store.get(ResourceKind::Food) > 0.1;
    let house_count = house_count.max(1) as f32;

    if has_food {
        let free = total_capacity as f32 - total_occupants;
        if free > 0.0 {
            let growth = (tuning.growth_per_second * dt).min(free);
            let per_house = growth / house_count;
            for (capacity, mut occupants) in &mut houses {
                occupants.0 = (occupants.0 + per_house).min(capacity.0 as f32);
            }
        }
    } else if total_occupants > 0.0 {
        let per_house = tuning.decay_per_second * dt;
        for (_, mut occupants) in &mut houses {
            occupants.0 = (occupants.0 - per_house).max(0.0);
        }
    }

    let mut updated_population = 0.0f32;
    for (_, occupants) in &houses {
        updated_population += occupants.0;
    }

    let mut total_jobs = 0u32;
    for (capacity, _) in &workplaces {
        total_jobs += capacity.0;
    }

    let fill_ratio = if total_jobs > 0 {
        (updated_population / total_jobs as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut employed = 0.0f32;
    for (capacity, mut employees) in &mut workplaces {
        employees.0 = capacity.0 as f32 * fill_ratio;
        employed += employees.0;
    }

    stats.population = updated_population;
    stats.housing_capacity = total_capacity;
    stats.jobs_capacity = total_jobs;
    stats.employed = employed;
}
