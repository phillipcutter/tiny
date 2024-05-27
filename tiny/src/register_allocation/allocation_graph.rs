use std::collections::{BTreeMap, BTreeSet};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
};

use super::graph::Graph;

#[derive(Debug, Clone)]
pub struct AllocationGraph {
    pub(crate) graph: Graph,

    // key will be target, value will be left and right
    pub(crate) phi_targets: BTreeMap<usize, (usize, usize)>,

    pub(crate) instr_map: BTreeMap<usize, IR>,

    // Any block that branches to block (key) must add all values in the set (value) to its live set
    branches_to: BTreeMap<usize, BlockRef>,
    falls_to: BTreeMap<usize, BlockRef>,

    // Instruction's live set
    pub(crate) instr_live_set: BTreeMap<usize, BTreeSet<usize>>,

    last_live_set_for_block: BTreeMap<usize, BTreeSet<usize>>,
}

impl Default for AllocationGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl AllocationGraph {
    pub fn new() -> Self {
        AllocationGraph {
            graph: Graph::new(),
            phi_targets: BTreeMap::new(),
            instr_map: BTreeMap::new(),
            falls_to: BTreeMap::new(),
            instr_live_set: BTreeMap::new(),
            last_live_set_for_block: BTreeMap::new(),
            branches_to: BTreeMap::new(),
        }
    }

    pub fn build_from(&mut self, block: BlockRef) {
        let mut block_map: BTreeMap<usize, BlockRef> = BTreeMap::new();
        self.build_block_map_from(block, &mut block_map);

        // For each block, build live sets upwards
        for (_, block) in block_map.iter() {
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
                    self.graph.insert_edge(*l, *r);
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

        if let Some(existing_live_set) = self.last_live_set_for_block.get(block_id) {
            if live_set.is_subset(existing_live_set) {
                return;
            }
        }
        self.last_live_set_for_block
            .entry(*block_id)
            .or_default()
            .extend(live_set.clone());

        let (fall_vals, branch_vals) = self.apply_live_set_to_block(block.clone(), live_set);

        // If branched_to_from, propagate again using branch_live_set
        if let Some(prev_branch) = self.branches_to.get(block_id) {
            let mut branch_live_set = live_set.clone();
            branch_live_set.extend(branch_vals);

            self.propagate_live_set_upwards_starting_at(
                prev_branch.clone(),
                block_map,
                &mut branch_live_set,
            );
        }

        if let Some(prev_fall) = self.falls_to.get(block_id) {
            let mut fall_live_set = live_set.clone();
            fall_live_set.extend(fall_vals);

            self.propagate_live_set_upwards_starting_at(
                prev_fall.clone(),
                block_map,
                &mut fall_live_set,
            );
        }
    }

    fn apply_live_set_to_block(
        &mut self,
        block: BlockRef,
        live_set: &mut BTreeSet<usize>,
    ) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let block_id = &block.borrow().block_id;

        let mut fall_vals = BTreeSet::new();
        let mut branch_vals = BTreeSet::new();
        let mut phis = Vec::new();
        for (id, instr) in block.borrow().instructions.iter().rev() {
            self.instr_map.insert(*id, instr.clone());

            // Remove this instr ID (if exists)
            live_set.remove(id);

            // Add instruction args/params to live_set
            // If instruction is a phi, add to phi_targets
            if let IR::Phi(l, r) = instr {
                self.phi_targets.insert(*id, (*l, *r));

                self.graph.nodes.insert(*r);
                self.graph.nodes.insert(*l);

                fall_vals.insert(*r);

                branch_vals.insert(*l);

                phis.push((*id, *l, *r));
            } else {
                // Add instruction arguments to live set
                live_set.extend(instr.get_assignment_args());
            }

            // Add live set to map
            self.instr_live_set
                .entry(*id - 1)
                .or_default()
                .extend(live_set.clone());
        }

        // Add edge between each phi and other Phi's args
        for (id, _, _) in phis.clone() {
            for (other_id, l, r) in phis.clone() {
                // Add edges
                let live_set = self.instr_live_set.entry(id - 1).or_default();
                live_set.insert(l);
                live_set.insert(r);
                live_set.insert(id);
            }
        }

        (fall_vals, branch_vals)
    }

    fn build_block_map_from(&mut self, block: BlockRef, block_map: &mut BTreeMap<usize, BlockRef>) {
        let block_id = block.borrow().block_id;

        if block_map.contains_key(&block_id) {
            return;
        }

        block_map.insert(block_id, block.clone());

        if let Some(fall) = get_block_fall_through_ref(block.clone()) {
            self.falls_to.insert(fall.borrow().block_id, block.clone());
            self.build_block_map_from(fall, block_map);
        }

        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.branches_to
                .insert(branch.borrow().block_id, block.clone());
            self.build_block_map_from(branch, block_map);
        }
    }

    pub fn remove_cmps(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Cmp { .. } = instr {
                self.graph.remove_node(*id);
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
                self.instr_live_set.remove(&(id - 1));
                // Remove from instr_live_set values
                for (_, live_set) in self.instr_live_set.iter_mut() {
                    live_set.remove(id);
                }
            }
        }
    }
}
