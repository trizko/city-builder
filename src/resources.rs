use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ResourceKind {
    Money = 0,
    Food = 1,
    Power = 2,
    Materials = 3,
}

impl ResourceKind {
    pub const COUNT: usize = 4;
    pub const ALL: [ResourceKind; Self::COUNT] = [
        ResourceKind::Money,
        ResourceKind::Food,
        ResourceKind::Power,
        ResourceKind::Materials,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ResourceKind::Money => "Money",
            ResourceKind::Food => "Food",
            ResourceKind::Power => "Power",
            ResourceKind::Materials => "Materials",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ResourceStore {
    values: [f32; ResourceKind::COUNT],
}

impl ResourceStore {
    pub fn from_pairs(pairs: &[(ResourceKind, f32)]) -> Self {
        let mut store = Self::default();
        for (kind, amount) in pairs {
            store.values[*kind as usize] = *amount;
        }
        store
    }

    pub fn get(self, kind: ResourceKind) -> f32 {
        self.values[kind as usize]
    }

    pub fn add_scaled(&mut self, other: &ResourceStore, scale: f32) {
        for kind in ResourceKind::ALL {
            let idx = kind as usize;
            self.values[idx] += other.values[idx] * scale;
        }
    }

    pub fn is_affordable(self, cost: &ResourceStore) -> bool {
        ResourceKind::ALL
            .iter()
            .all(|kind| self.get(*kind) >= cost.get(*kind))
    }

    pub fn to_lines(self) -> String {
        ResourceKind::ALL
            .iter()
            .map(|kind| format!("{}: {:.1}", kind.label(), self.get(*kind)))
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct CityResources {
    pub store: ResourceStore,
}

impl CityResources {
    pub fn new(store: ResourceStore) -> Self {
        Self { store }
    }

    pub fn can_afford(&self, cost: &ResourceStore) -> bool {
        self.store.is_affordable(cost)
    }

    pub fn spend(&mut self, cost: &ResourceStore) {
        let mut delta = ResourceStore::default();
        for kind in ResourceKind::ALL {
            let idx = kind as usize;
            delta.values[idx] -= cost.get(kind);
        }
        self.apply_delta(delta);
    }

    pub fn apply_delta(&mut self, delta: ResourceStore) {
        for kind in ResourceKind::ALL {
            let idx = kind as usize;
            self.store.values[idx] = (self.store.values[idx] + delta.values[idx]).max(0.0);
        }
    }
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Production {
    pub per_second: ResourceStore,
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Consumption {
    pub per_second: ResourceStore,
}

pub struct ResourcesPlugin;

impl Plugin for ResourcesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CityResources::new(ResourceStore::from_pairs(&[
            (ResourceKind::Money, 120.0),
            (ResourceKind::Food, 40.0),
            (ResourceKind::Power, 20.0),
            (ResourceKind::Materials, 80.0),
        ])))
        .add_systems(Update, apply_resource_flows);
    }
}

fn apply_resource_flows(
    time: Res<Time>,
    mut city_resources: ResMut<CityResources>,
    producers: Query<&Production>,
    consumers: Query<&Consumption>,
) {
    let mut delta = ResourceStore::default();
    let step = time.delta_secs();

    for production in &producers {
        delta.add_scaled(&production.per_second, step);
    }

    for consumption in &consumers {
        delta.add_scaled(&consumption.per_second, -step);
    }

    city_resources.apply_delta(delta);
}
