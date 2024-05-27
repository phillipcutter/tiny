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
    pub(crate) branch_live_set: BTreeMap<usize, BTreeSet<usize>>,
    pub(crate) branch_non_live_set: BTreeMap<usize, BTreeSet<usize>>,
    pub(crate) branches_from: BTreeMap<usize, BlockRef>,
    pub(crate) branches_to: BTreeMap<usize, BlockRef>,
    pub(crate) falls_to: BTreeMap<usize, BlockRef>,

    // Instruction's live set
    pub(crate) instr_live_set: BTreeMap<usize, BTreeSet<usize>>,

    pub(crate) block_prev_map: BTreeMap<usize, usize>,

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
            branch_live_set: BTreeMap::new(),
            branch_non_live_set: BTreeMap::new(),
            falls_to: BTreeMap::new(),
            branches_from: BTreeMap::new(),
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
        println!("BB{}", block_id);

        // If falls from, extend live_set
        // if let Some(prev_fall) = self.falls_to.get(block_id) {
        //     let last_instr = prev_fall.borrow().instructions.last().unwrap().0;
        //     if let Some(last_live_set) = self.instr_live_set.get(&last_instr) {
        //         println!("Extending by last fall");
        //     }
        // }

        if let Some(existing_live_set) = self.last_live_set_for_block.get(block_id) {
            if live_set.is_subset(existing_live_set) {
                return;
            }
        }
        self.last_live_set_for_block
            .entry(*block_id)
            .or_default()
            .extend(live_set.clone());

        // If has a branch, extend live_set by Phi targets
        // if let Some(branch_target) = get_block_branch_ref(block.clone()) {
        //     if let Some(needed_vals) = self.branch_live_set.get(&branch_target.borrow().block_id) {
        //         live_set.extend(needed_vals);
        //     }
        // }

        println!("BB{} before live_set {:?}", block_id, &live_set);

        let (fall_vals, branch_vals) = self.apply_live_set_to_block(block.clone(), live_set);

        println!("BB{} after live_set {:?}", block_id, &live_set);
        println!(
            "fall_vals: {:?}, branch_vals: {:?}",
            &fall_vals, &branch_vals
        );

        // If branched_to_from, propagate again using branch_live_set
        if let Some(prev_branch) = self.branches_to.get(block_id) {
            println!("prev branch: {:?}", prev_branch.borrow().block_id);
            let mut branch_live_set = live_set.clone();
            branch_live_set.extend(branch_vals);

            self.propagate_live_set_upwards_starting_at(
                prev_branch.clone(),
                block_map,
                &mut branch_live_set,
            );
        }

        if let Some(prev_fall) = self.falls_to.get(block_id) {
            println!("prev fall: {:?}", prev_fall.borrow().block_id);
            let mut fall_live_set = live_set.clone();
            fall_live_set.extend(fall_vals);

            self.propagate_live_set_upwards_starting_at(
                prev_fall.clone(),
                block_map,
                &mut fall_live_set,
            );
        }

        // If branch to and branch ID < block_id (going back up, indicates cycle), then apply live set again
        // if let Some(branch) = get_block_branch_ref(block.clone()) {
        //     let branch_id = branch.borrow().block_id;

        //     if branch_id < *block_id {
        //         // This is a cycle, take the live set from the first instruction in the branch_to block
        //         let first_instr_in_branch = branch
        //             .borrow()
        //             .instructions
        //             .first()
        //             .map(|(i, _)| *i)
        //             .unwrap();
        //         let mut cycle_live_set = self
        //             .instr_live_set
        //             .get(&first_instr_in_branch)
        //             .unwrap()
        //             .clone();

        //         // Add phi needed values
        //         if let Some(needed_vals) = self.branch_live_set.get(&block_id) {
        //             cycle_live_set.extend(needed_vals);
        //         }

        //         // Remove unneeded Phi values
        //         if let Some(not_needed_vals) = self.branch_non_live_set.get(&block_id) {
        //             cycle_live_set.retain(|v| !not_needed_vals.contains(v))
        //         }

        //         // If cycle_live_set in last_live_set_for_block for block, skip
        //         self.propagate_live_set_upwards_starting_at(
        //             block.clone(),
        //             block_map,
        //             &mut cycle_live_set,
        //         );
        //     }
        // }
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

        // Add edges between all fall_vals
        for &v in fall_vals.iter() {
            for &o in fall_vals.iter() {
                self.graph.insert_edge(v, o);
            }
            // for &o in live_set.iter() {
            //     self.graph.insert_edge(v, o);
            // }
        }

        // Add edges between all branch_vals
        for &v in branch_vals.iter() {
            for &o in branch_vals.iter() {
                self.graph.insert_edge(v, o);
            }
            // for &o in live_set.iter() {
            //     self.graph.insert_edge(v, o);
            // }
        }

        // Add edge between each phi and other Phi's args
        for (id, _, _) in phis.clone() {
            for (other_id, l, r) in phis.clone() {
                if id != other_id {
                    // Add edges
                    let live_set = self.instr_live_set.entry(id - 1).or_default();
                    live_set.insert(l);
                    live_set.insert(r);
                    live_set.insert(id);
                    // self.graph.insert_edge(id, l);
                    // self.graph.insert_edge(id, r);
                }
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
            self.block_prev_map.insert(fall.borrow().block_id, block_id);
            self.build_block_map_from(fall, block_map);
        }

        if let Some(branch) = get_block_branch_ref(block.clone()) {
            let branch_id = branch.borrow().block_id;
            self.block_prev_map.entry(branch_id).or_insert(block_id);
            // if branch_id > block_id {
            // Non-cycle branch
            // }
            // self.branches_to.insert(branch_id, block);
            self.branches_to.insert(branch_id, block.clone());
            self.branches_from.insert(block_id, block.clone());

            self.build_block_map_from(branch, block_map);
        }
    }

    pub fn remove_cmps(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Cmp { .. } = instr {
                self.graph.remove_node(*id);
                // self.instr_live_set.remove(&(id - 1));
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
