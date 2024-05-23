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
    pub(crate) branches_to: BTreeMap<usize, BlockRef>,
}

impl AllocationGraph {
    pub fn new() -> Self {
        AllocationGraph {
            collected_blocks: BTreeSet::new(),
            graph: Graph::new(),
            phi_targets: BTreeMap::new(),
            instr_map: BTreeMap::new(),
            branch_live_set: BTreeMap::new(),
            branches_to: BTreeMap::new(),
        }
    }

    pub fn build_from(&mut self, block: BlockRef) {
        self.build_graph_upwards(block, &mut BTreeSet::new());
    }

    fn build_graph_upwards(&mut self, block: BlockRef, live_set: &mut BTreeSet<usize>) {
        let block_id = block.borrow().block_id;

        // Check self.branch_live_set for live values from phi instructions
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.branches_to
                .insert(branch.borrow().block_id, block.clone());
            // println!(
            //     "Got branch to {:?} from {:?}",
            //     branch.borrow().block_id,
            //     block_id
            // );
            // println!(
            //     "In live set? {} {:?}",
            //     self.branch_live_set.contains_key(&branch.borrow().block_id),
            //     self.branch_live_set
            // );
            live_set.extend(
                self.branch_live_set
                    .remove(&branch.borrow().block_id)
                    .unwrap_or_default()
                    .clone(),
            );
        }

        // println!(
        //     "Building graph for block {:?}, live_set {:?}, seen_blocks {:?} - bottom from here {:?} - prev {:?}",
        //     block_id, live_set, &self.collected_blocks, block.borrow().get_strictly_increasing_last_child_from_block().map_or(999, |b| b.borrow().block_id),
        //     block.borrow().prev_block.as_ref().map_or(999, |b| b.borrow().block_id)
        // );

        // Left-side (branch) phi vals to be removed before going up
        // let mut branch_phi_vals = BTreeSet::new();

        // Start at bottom of block's instructions, add/remove to live set, continue upwards
        for (id, instr) in block.borrow().instructions.iter().rev() {
            // println!("\t{} instr {:?}, live_set {:?}", id, instr, &live_set);
            // Remove i from live set
            live_set.remove(id);

            self.instr_map.insert(*id, instr.clone());

            // Add edges between every value in live set
            for l in live_set.iter() {
                self.graph.nodes.insert(*l);
                for r in live_set.iter() {
                    if l != r {
                        self.graph
                            .edges
                            .entry(*l)
                            .or_insert(BTreeSet::new())
                            .insert(*r);
                    }
                }
            }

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

            // println!("\tnew live_set {:?}", &live_set);
        }

        // Add left (branch) edges in new phi live set
        let mut branch_val_live_set = BTreeSet::new();
        for (id, instr) in block.borrow().instructions.iter().rev() {
            // Add edges between every value in live set
            for l in branch_val_live_set.iter() {
                self.graph.nodes.insert(*l);
                self.graph
                    .edges
                    .entry(*l)
                    .or_insert(BTreeSet::new())
                    .insert(*id);
                self.graph
                    .edges
                    .entry(*id)
                    .or_insert(BTreeSet::new())
                    .insert(*l);

                for r in branch_val_live_set.iter() {
                    if l != r {
                        self.graph
                            .edges
                            .entry(*l)
                            .or_insert(BTreeSet::new())
                            .insert(*r);
                    }
                }
            }

            if let IR::Phi(l, _) = instr {
                self.graph.nodes.insert(*id);
                branch_val_live_set.insert(*l);
                // println!("\tAdding {} to live set: {:?}", l, branch_val_live_set);
            }
        }

        if let Some(block_ref) = self.branches_to.get(&block_id) {
            let branch_id = block_ref.borrow().block_id;
            // Only branch_id < block_id should we go upwards
            if branch_id < block_id {
                // println!("Building up branch {:?} from {:?}", branch_id, block_id);
                self.build_graph_upwards(block_ref.clone(), &mut BTreeSet::new());
                self.branches_to.remove(&block_id);
            }
        }

        // Remove branch phi vals from live set
        // for phi_val in branch_phi_vals {
        //     live_set.remove(&phi_val);
        // }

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
            }
        }
    }

    pub fn remove_consts(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Const { .. } = instr {
                self.graph.remove_node(*id);
            }
        }
    }
}
