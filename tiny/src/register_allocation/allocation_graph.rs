use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

use super::graph::Graph;

#[derive(Debug, Clone)]
pub struct AllocationGraph {
    pub(crate) graph: Graph,
    pub(crate) collected_blocks: BTreeSet<usize>,

    // key will be target, value will be left and right
    pub(crate) phi_targets: BTreeMap<usize, (usize, usize)>,

    pub(crate) instr_map: BTreeMap<usize, IR>,

    // Any block that branches to block (key) must add all values in the set (value) to its live set
    pub(crate) branch_live_set: BTreeMap<usize, BTreeSet<usize>>,
    pub(crate) branched_to_from: BTreeMap<usize, BlockRef>,
    pub(crate) branches_to: BTreeMap<usize, BlockRef>,

    // Instruction's live set
    pub(crate) instr_live_set: BTreeMap<usize, BTreeSet<usize>>,

    pub(crate) block_prev_map: BTreeMap<usize, usize>,

    last_live_set_for_block: BTreeMap<usize, BTreeSet<usize>>,
}

impl AllocationGraph {
    pub fn new() -> Self {
        AllocationGraph {
            collected_blocks: BTreeSet::new(),
            graph: Graph::new(),
            phi_targets: BTreeMap::new(),
            instr_map: BTreeMap::new(),
            branch_live_set: BTreeMap::new(),
            branched_to_from: BTreeMap::new(),
            instr_live_set: BTreeMap::new(),
            block_prev_map: BTreeMap::new(),
            last_live_set_for_block: BTreeMap::new(),
            branches_to: BTreeMap::new(),
        }
    }

    pub fn build_from(&mut self, block: BlockRef) {
        // self.build_graph_upwards(block.borrow().get_last_child_from_block(), &mut BTreeSet::new());
        let mut block_map: BTreeMap<usize, BlockRef> = BTreeMap::new();
        self.build_block_map_from(block, &mut block_map);

        // For each block, build live sets upwards
        // Special case: For blocks that branch up in the CFG (lower block ID in branch),
        //  live set is static across entire block (all values have edges in block)
        for (block_id, block) in block_map.iter() {
            let block_id = *block_id;
            let block = block;

            // Propagate upwards
            self.propagate_live_set_upwards_starting_at(
                block.clone(),
                &block_map,
                &mut BTreeSet::new(),
            );
        }

        // Iterate through instr_live_set and add edges
        for live_set in self.instr_live_set.values() {
            for l in live_set.iter() {
                self.graph.nodes.insert(*l);
                for r in live_set.iter() {
                    if l != r {
                        self.graph.insert_edge(*l, *r);
                    }
                }
            }
        }
    }

    fn propagate_live_set_upwards_starting_at(
        &mut self,
        block: BlockRef,
        block_map: &BTreeMap<usize, BlockRef>,
        live_set: &mut BTreeSet<usize>,
    ) {
        let block_id = &block.borrow().block_id;

        if let Some(existing_live_set) = self.last_live_set_for_block.get(&block_id) {
            if *existing_live_set == *live_set {
                return;
            }
        }
        self.last_live_set_for_block
            .insert(*block_id, live_set.clone());

        // If has a branch, extend live_set by Phi targets
        if let Some(branch_target) = get_block_branch_ref(block.clone()) {
            if let Some(needed_vals) = self.branch_live_set.get(&branch_target.borrow().block_id) {
                live_set.extend(needed_vals);
            }
        }

        self.apply_live_set_to_block(block.clone(), live_set);

        // If branched_to_from, propagate again using branch_live_set
        if let Some(prev_branch) = self.branched_to_from.get(block_id) {
            self.propagate_live_set_upwards_starting_at(
                prev_branch.clone(),
                block_map,
                &mut BTreeSet::new(),
            );
        }
        if let Some(prev_branch) = self.branches_to.get(block_id) {
            let prev_branch_id = prev_branch.borrow().block_id;

            if let Some(existing_live_set) = self.last_live_set_for_block.get(&prev_branch_id) {
                if *existing_live_set != *live_set {
                    self.propagate_live_set_upwards_starting_at(
                        prev_branch.clone(),
                        block_map,
                        live_set,
                    );
                }
            } else {
                self.propagate_live_set_upwards_starting_at(
                    prev_branch.clone(),
                    block_map,
                    live_set,
                );
            }
        }

        if let Some(prev) = self.block_prev_map.get(block_id) {
            self.propagate_live_set_upwards_starting_at(
                block_map.get(prev).unwrap().clone(),
                block_map,
                live_set,
            );
        }

        // If branch to and branch ID < block_id (going back up, indicates cycle), then apply live set again
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            let branch_id = branch.borrow().block_id;

            if branch_id < *block_id {
                // This is a cycle, take the live set from the first instruction in the branch_to block
                let first_instr_in_branch = branch
                    .borrow()
                    .instructions
                    .first()
                    .map(|(i, _)| *i)
                    .unwrap();
                let mut cycle_live_set = self
                    .instr_live_set
                    .get(&first_instr_in_branch)
                    .unwrap()
                    .clone();

                // Add phi needed values
                if let Some(needed_vals) = self.branch_live_set.get(&branch_id) {
                    cycle_live_set.extend(needed_vals);
                }

                // self.apply_live_set_to_block(block.clone(), live_set);

                // If cycle_live_set in last_live_set_for_block for block, skip
                if let Some(existing_live_set) = self.last_live_set_for_block.get(block_id) {
                    if *existing_live_set == cycle_live_set {
                        return;
                    }
                }
                // self.last_live_set_for_block
                //     .insert(*block_id, cycle_live_set.clone());

                self.propagate_live_set_upwards_starting_at(
                    block.clone(),
                    block_map,
                    &mut cycle_live_set,
                );
            }
        }
    }

    fn apply_live_set_to_block(&mut self, block: BlockRef, live_set: &mut BTreeSet<usize>) {
        let block_id = &block.borrow().block_id;

        let mut phi_live_set = BTreeSet::new();
        for (id, instr) in block.borrow().instructions.iter().rev() {
            self.instr_map.insert(*id, instr.clone());

            // Extend live set from existing live set at instr
            // TODO maybe needed?

            // Copy live_set from next instruction into current
            live_set.extend(self.instr_live_set.get(id).unwrap_or(&BTreeSet::new()));

            // Remove this instr ID (if exists)
            live_set.remove(id);

            // Add instruction args/params to live_set
            // If instruction is a phi, add to phi_targets
            if let IR::Phi(l, r) = instr {
                self.phi_targets.insert(*id, (*l, *r));

                // Right param (fall) becomes part of live_set
                live_set.insert(*r);
                self.graph.nodes.insert(*r);

                // Left param will be tracked in branch_live_set for branch side to add to its live_set
                self.branch_live_set
                    .entry(*block_id)
                    .or_insert(BTreeSet::new())
                    .insert(*l);

                phi_live_set.insert(*l);
                phi_live_set.insert(*id);
                phi_live_set.insert(*r);

                // Add edges between all instructions in phi_live_set
                for x in live_set.iter() {
                    self.graph.nodes.insert(*x);
                    for y in live_set.iter() {
                        if x != y {
                            self.graph.insert_edge(*l, *y);
                        }
                    }
                }
            } else {
                // Add instruction arguments to live set
                live_set.extend(instr.get_assignment_args());
            }

            // Add live set to map
            self.instr_live_set
                .entry(*id - 1)
                .or_insert(BTreeSet::new())
                .extend(live_set.clone());
        }
    }

    fn build_block_map_from(&mut self, block: BlockRef, block_map: &mut BTreeMap<usize, BlockRef>) {
        let block_id = block.borrow().block_id;

        if block_map.contains_key(&block_id) {
            return;
        }

        block_map.insert(block_id, block.clone());

        if let Some(fall) = get_block_fall_through_ref(block.clone()) {
            self.block_prev_map.insert(fall.borrow().block_id, block_id);
            self.build_block_map_from(fall, block_map);
        }

        if let Some(branch) = get_block_branch_ref(block.clone()) {
            let branch_id = branch.borrow().block_id;
            if !self.block_prev_map.contains_key(&branch_id) {
                self.block_prev_map.insert(branch_id, block_id);
            }
            if branch_id > block_id {
                // Non-cycle branch
                self.branched_to_from.insert(branch_id, block.clone());
            }
            self.branches_to.insert(branch_id, block);

            self.build_block_map_from(branch, block_map);
        }
    }

    fn build_graph_upwards(&mut self, block: BlockRef, live_set: &mut BTreeSet<usize>) {
        let block_id = block.borrow().block_id;

        // Check self.branch_live_set for live values from phi instructions
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.branched_to_from
                .insert(branch.borrow().block_id, block.clone());
            live_set.extend(
                self.branch_live_set
                    .remove(&branch.borrow().block_id)
                    .unwrap_or_default()
                    .clone(),
            );
        }

        // Start at bottom of block's instructions, add/remove to live set, continue upwards
        for (id, instr) in block.borrow().instructions.iter().rev() {
            self.instr_map.insert(*id, instr.clone());

            // Add edges between every value in live set
            for l in live_set.iter() {
                self.graph.nodes.insert(*l);
                for r in live_set.iter() {
                    if l != r {
                        self.graph.insert_edge(*l, *r);
                    }
                }
            }

            live_set.remove(id);

            // Add live set info for "after" this instruction
            self.instr_live_set
                .entry(*id)
                .or_insert(BTreeSet::new())
                .extend(live_set.clone());

            // If instruction is a phi, add to phi_targets
            if let IR::Phi(l, r) = instr {
                self.phi_targets.insert(*id, (*l, *r));

                // Right param (fall) becomes part of live_set
                live_set.insert(*r);
                self.graph.nodes.insert(*r);

                // Left param will be tracked in branch_live_set for branch side to add to its live_set
                self.branch_live_set
                    .entry(block_id)
                    .or_insert(BTreeSet::new())
                    .insert(*l);
            } else {
                // Add instruction arguments to live set
                live_set.extend(instr.get_assignment_args());
                self.graph.nodes.extend(instr.get_assignment_args());
            }
        }

        // Add left (branch) edges in new phi live set
        let mut branch_val_live_set = BTreeSet::new();
        for (id, instr) in block.borrow().instructions.iter().rev() {
            // Add edges between every value in live set
            for l in branch_val_live_set.iter() {
                self.graph.nodes.insert(*l);
                self.graph.insert_edge(*l, *id);

                for r in branch_val_live_set.iter() {
                    if l != r {
                        self.graph.insert_edge(*l, *r);
                    }
                }
            }

            if let IR::Phi(l, _) = instr {
                self.graph.nodes.insert(*id);
                branch_val_live_set.insert(*l);
            }
        }

        if let Some(block_ref) = self.branched_to_from.get(&block_id) {
            let branch_id = block_ref.borrow().block_id;
            // Only branch_id < block_id should we go upwards
            if branch_id < block_id {
                self.build_graph_upwards(block_ref.clone(), &mut BTreeSet::new());
                self.branched_to_from.remove(&block_id);
            }
        }

        let has_seen_block_already = self.collected_blocks.contains(&block_id);

        self.collected_blocks.insert(block_id);

        // Continue upwards with current live set
        if let Some(parent) = block.borrow().prev_block.clone() {
            self.build_graph_upwards(parent, live_set);
        }

        if has_seen_block_already {
            return;
        }

        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            self.build_graph_upwards(fall_through, &mut BTreeSet::new());
        }
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.build_graph_upwards(branch, &mut BTreeSet::new());
        }
    }

    pub fn remove_cmps(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Cmp { .. } = instr {
                self.graph.remove_node(*id);
                self.instr_live_set.remove(id);
                // Remove from instr_live_set values
                for (_, live_set) in self.instr_live_set.iter_mut() {
                    live_set.remove(id);
                }
            }
        }
    }

    pub fn remove_consts(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Const { .. } = instr {
                self.graph.remove_node(*id);
                self.instr_live_set.remove(id);
                // Remove from instr_live_set values
                for (_, live_set) in self.instr_live_set.iter_mut() {
                    live_set.remove(id);
                }
            }
        }
    }
}
