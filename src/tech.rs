use bevy::prelude::*;
use std::collections::HashMap;

use crate::buildings::BuildingKind;
use crate::resources::{CityResources, ResourceKind, ResourceStore};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TechId {
    Agriculture,
    PowerGrid,
    AdvancedHousing,
}

#[derive(Debug, Clone)]
pub struct TechNode {
    pub id: TechId,
    pub name: &'static str,
    pub prerequisites: Vec<TechId>,
    pub research_time: f32,
    pub research_cost: ResourceStore,
    pub unlocked: bool,
    pub unlocks: Vec<BuildingKind>,
}

#[derive(Resource)]
pub struct TechTree {
    nodes: HashMap<TechId, TechNode>,
    current: Option<TechId>,
    progress: f32,
    speed: f32,
}

impl TechTree {
    pub fn new(nodes: Vec<TechNode>) -> Self {
        let map = nodes.into_iter().map(|node| (node.id, node)).collect();
        Self {
            nodes: map,
            current: None,
            progress: 0.0,
            speed: 1.0,
        }
    }

    pub fn is_unlocked(&self, tech: TechId) -> bool {
        self.nodes.get(&tech).map(|node| node.unlocked).unwrap_or(false)
    }

    pub fn current_research_details(
        &self,
    ) -> Option<(&'static str, f32, f32, &[BuildingKind])> {
        self.current.and_then(|id| {
            self.nodes
                .get(&id)
                .map(|node| (node.name, self.progress, node.research_time, node.unlocks.as_slice()))
        })
    }
}

pub struct TechPlugin;

impl Plugin for TechPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(TechTree::new(default_tech_tree()))
            .add_systems(Update, progress_research);
    }
}

fn default_tech_tree() -> Vec<TechNode> {
    vec![
        TechNode {
            id: TechId::Agriculture,
            name: "Agriculture",
            prerequisites: vec![],
            research_time: 12.0,
            research_cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 25.0)]),
            unlocked: true,
            unlocks: vec![BuildingKind::Farm],
        },
        TechNode {
            id: TechId::PowerGrid,
            name: "Power Grid",
            prerequisites: vec![TechId::Agriculture],
            research_time: 18.0,
            research_cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 40.0)]),
            unlocked: false,
            unlocks: vec![BuildingKind::PowerPlant],
        },
        TechNode {
            id: TechId::AdvancedHousing,
            name: "Advanced Housing",
            prerequisites: vec![TechId::PowerGrid],
            research_time: 20.0,
            research_cost: ResourceStore::from_pairs(&[(ResourceKind::Money, 60.0)]),
            unlocked: false,
            unlocks: vec![BuildingKind::House],
        },
    ]
}

fn progress_research(
    time: Res<Time>,
    mut tech_tree: ResMut<TechTree>,
    mut city_resources: ResMut<CityResources>,
) {
    if tech_tree.current.is_none() {
        tech_tree.current = find_next_research(&tech_tree, &city_resources);
        if let Some(current) = tech_tree.current {
            if let Some(node) = tech_tree.nodes.get(&current) {
                if city_resources.can_afford(&node.research_cost) {
                    city_resources.spend(&node.research_cost);
                } else {
                    tech_tree.current = None;
                }
            }
        }
    }

    let Some(current) = tech_tree.current else {
        return;
    };

    let progress_step = time.delta_secs() * tech_tree.speed;
    tech_tree.progress += progress_step;

    let progress = tech_tree.progress;
    let Some(node) = tech_tree.nodes.get_mut(&current) else {
        tech_tree.current = None;
        tech_tree.progress = 0.0;
        return;
    };

    if progress >= node.research_time {
        node.unlocked = true;
        tech_tree.current = None;
        tech_tree.progress = 0.0;
    }
}

fn find_next_research(tech_tree: &TechTree, city_resources: &CityResources) -> Option<TechId> {
    tech_tree
        .nodes
        .values()
        .filter(|node| !node.unlocked)
        .filter(|node| {
            node.prerequisites
                .iter()
                .all(|tech| tech_tree.is_unlocked(*tech))
        })
        .find(|node| city_resources.can_afford(&node.research_cost))
        .map(|node| node.id)
}
