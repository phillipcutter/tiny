use std::collections::{HashMap, HashSet};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

#[derive(Debug)]
pub struct Allocator {
    register_count: usize,
    seen_blocks: HashSet<usize>,
    nodes: HashSet<usize>,
    edges: HashMap<usize, HashSet<usize>>,

    // key will be target, value will be left and right
    phi_targets: HashMap<usize, (usize, usize)>,
}

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator {
            register_count,
            seen_blocks: HashSet::new(),
            nodes: HashSet::new(),
            edges: HashMap::new(),
            phi_targets: HashMap::new(),
        }
    }

    pub fn allocate(&mut self, ctx: &ProgramContext) -> HashMap<usize, usize> {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let bottom = ctx.main.first_block.borrow().get_last_child_from_block();

        // Build interference graph from bottom, upwards, building down as needed too
        self.build_graph_upwards(bottom.unwrap(), &mut HashSet::new());

        // println!("Finished building interference graph");
        // dbg!(&self);

        // Assign registers
        self.get_assignments()
    }

    fn get_assignments(&mut self) -> HashMap<usize, usize> {
        // TODO simple greedy coloring algorithm, should be analyzed/optimized
        let mut stack = self.nodes.iter().cloned().collect::<Vec<_>>();
        let mut assignments = HashMap::new();

        dbg!(&self.nodes);
        // dbg!(&self.edges);
        // debug max edges
        dbg!(self.edges.iter().map(|(k, v)| v.len()).max());

        while let Some(node) = stack.pop() {
            let mut available_colors = (0..self.register_count).collect::<HashSet<_>>();

            if let Some(neighbors) = self.edges.get(&node) {
                for neighbor in neighbors {
                    if let Some(&color) = assignments.get(neighbor) {
                        available_colors.remove(&color);
                    }
                }
            }

            if let Some(&color) = available_colors.iter().next() {
                assignments.insert(node, color);
            } else {
                stack.push(node);
            }
        }

        for (&target, &(left, right)) in &self.phi_targets {
            if let (Some(&left_color), Some(&right_color)) =
                (assignments.get(&left), assignments.get(&right))
            {
                assignments.insert(target, std::cmp::min(left_color, right_color));
            }
        }

        assignments
    }

    fn build_graph_upwards(&mut self, block: BlockRef, live_set: &mut HashSet<usize>) {
        let block_id = block.borrow().block_id;

        // Start at bottom of block's instructions, add/remove to live set, continue upwards
        for (id, instr) in block.borrow().instructions.iter().rev() {
            // println!("{} instr {:?}", id, instr);
            // Remove i from live set
            live_set.remove(id);

            // Add edges between every value in live set
            for l in live_set.iter() {
                self.nodes.insert(*l);
                for r in live_set.iter() {
                    if l != r {
                        self.edges.entry(*l).or_insert(HashSet::new()).insert(*r);
                    }
                }
            }

            // If instruction is a phi, add to phi_targets
            if let IR::Phi(l, r) = instr {
                self.phi_targets.insert(*id, (*l, *r));
            }

            // Add instruction arguments to live set
            live_set.extend(instr.get_assignment_args());
            self.nodes.extend(instr.get_assignment_args());
        }

        if self.seen_blocks.contains(&block_id) {
            return;
        }
        self.seen_blocks.insert(block_id);

        // Continue upwards with current live set
        if let Some(parent) = block.borrow().prev_block.clone() {
            self.build_graph_upwards(parent, live_set);
        }

        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            self.build_graph_upwards(fall_through, &mut HashSet::new());
        }
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.build_graph_upwards(branch, &mut HashSet::new());
        }
    }
}
