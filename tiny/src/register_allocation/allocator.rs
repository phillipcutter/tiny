use std::collections::{HashMap, HashSet};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    program_context::ProgramContext,
};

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

    pub fn allocate(&mut self, ctx: ProgramContext) {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let bottom = ctx.main.first_block.borrow().get_last_child_from_block();

        // Build graph from bottom, upwards
        self.build_graph_upwards(bottom.unwrap());
    }

    fn build_graph_upwards(&mut self, block: BlockRef) {
        let block_id = block.borrow().block_id;
        if self.seen_blocks.contains(&block_id) {
            return;
        }
        self.seen_blocks.insert(block_id);

        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            self.build_graph_upwards(fall_through);
        }
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.build_graph_upwards(branch);
        }
    }
}
