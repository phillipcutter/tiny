use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

use super::allocation_graph::AllocationGraph;

#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: BTreeSet<usize>,
    pub edges: BTreeMap<usize, BTreeSet<usize>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            nodes: BTreeSet::new(),
            edges: BTreeMap::new(),
        }
    }

    pub fn insert_edge(&mut self, node: usize, neighbor: usize) {
        self.edges
            .entry(node)
            .or_insert(BTreeSet::new())
            .insert(neighbor);
        self.edges
            .entry(neighbor)
            .or_insert(BTreeSet::new())
            .insert(node);
    }

    pub fn is_safe(&self, node: usize, color: usize, assignments: &BTreeMap<usize, usize>) -> bool {
        if let Some(neighbors) = self.edges.get(&node) {
            for &neighbor in neighbors {
                if let Some(&neighbor_color) = assignments.get(&neighbor) {
                    if neighbor_color == color {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn remove_node(&mut self, node: usize) {
        self.nodes.remove(&node);
        self.edges.remove(&node);
        for (_, neighbors) in self.edges.iter_mut() {
            neighbors.remove(&node);
        }
    }
}
