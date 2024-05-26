use std::collections::{BTreeMap, BTreeSet};



#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: BTreeSet<usize>,
    pub edges: BTreeMap<usize, BTreeSet<usize>>,
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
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
            .or_default()
            .insert(neighbor);
        self.edges
            .entry(neighbor)
            .or_default()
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
