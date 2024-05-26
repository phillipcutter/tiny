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

        if !valid_coloring {
            panic!("No valid coloring available");
        }

        assignments
    }

    fn color_graph(&mut self, assignments: &mut BTreeMap<usize, usize>) -> bool {
        let graph = self.allocation_graph.graph.clone();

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
            if graph.edges.get(&node).is_some() {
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
}
