use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

use super::allocation_graph::AllocationGraph;

#[derive(Debug)]
pub struct Allocator {
    register_count: usize,
    allocation_graph: AllocationGraph,
}

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator {
            register_count,
            allocation_graph: AllocationGraph::new(),
        }
    }

    pub fn allocate(&mut self, ctx: &ProgramContext) -> BTreeMap<usize, usize> {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let first = ctx.main.first_block.clone();

        // Build interference graph from bottom, upwards, building down as needed too
        self.allocation_graph.build_from(first);
        self.allocation_graph.remove_cmps();
        self.allocation_graph.remove_consts();

        // Assign registers
        let mut assignments = BTreeMap::new();
        let valid_coloring = self.color_graph(&mut assignments);
        assignments
    }

    fn color_graph(&mut self, assignments: &mut BTreeMap<usize, usize>) -> bool {
        let mut graph = self.allocation_graph.graph.clone();

        // If assignments == number of edges, we've assigned all values
        if assignments.len() == graph.nodes.len() {
            return true;
        }

        // Get first node without color assigned
        let node = *graph
            .nodes
            .iter()
            .find(|n| !assignments.contains_key(n))
            .unwrap();

        // Assign first color that neighbor doesn't have
        for color in 0..self.register_count {
            if let Some(neighbors) = graph.edges.get(&node) {
                if graph.is_safe(node, color, assignments) {
                    // Assign color
                    assignments.insert(node, color);

                    // Try coloring rest of graph from here
                    let valid = self.color_graph(assignments);
                    if valid {
                        return true;
                    }

                    // Remove color assignment, try again
                    assignments.remove(&node);
                }
            } else {
                // Any color is safe, no neighbors
                assignments.insert(node, color);

                return self.color_graph(assignments);
            }
        }

        false
    }

    fn get_assignments(&mut self) -> BTreeMap<usize, usize> {
        let mut graph = &mut self.allocation_graph.graph;
        let mut phi_targets = &self.allocation_graph.phi_targets;

        let mut assignments = BTreeMap::new();
        // Naive assignment
        for (i, val) in graph.nodes.iter().enumerate() {
            assignments.insert(*val, i);
        }
        return assignments;

        let mut available_registers: BTreeSet<usize> = (0..self.register_count).collect();

        while !graph.nodes.is_empty() {
            let mut node_to_remove = None;
            for &node in &graph.nodes {
                // If node has fewer edges than available registers, remove it
                if graph.edges.get(&node).map_or(0, |edges| edges.len()) < available_registers.len()
                {
                    node_to_remove = Some(node);
                    break;
                }
            }

            // If there is a node to remove, remove it and assign a register, otherwise panic
            if let Some(node) = node_to_remove {
                graph.nodes.remove(&node);
                let mut used_registers = BTreeSet::new();
                if let Some(edges) = graph.edges.get(&node) {
                    for &neighbor in edges {
                        if let Some(&reg) = assignments.get(&neighbor) {
                            used_registers.insert(reg);
                        }
                    }
                }

                let mut register = *available_registers
                    .difference(&used_registers)
                    .next()
                    .unwrap();

                // If node is a phi, check if either left or right is assigned a register
                // If so, use that register if it is not in used_registers
                // If neither are assigned, use the first available register
                if let Some(&(left, right)) = phi_targets.get(&node) {
                    if let Some(&left_reg) = assignments.get(&left) {
                        if !used_registers.contains(&left_reg) {
                            register = left_reg;
                        }
                    } else if let Some(&right_reg) = assignments.get(&right) {
                        if !used_registers.contains(&right_reg) {
                            register = right_reg;
                        }
                    } else {
                        // panic!("Neither left nor right of phi is assigned a register");
                        register = *available_registers.iter().next().unwrap();
                    }
                }

                assignments.insert(node, register);
                available_registers.remove(&register);
            } else {
                panic!("Unable to allocate registers");
            }
        }

        assignments
    }
}
