use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

#[derive(Debug, Clone)]
struct Graph {
    nodes: BTreeSet<usize>,
    edges: BTreeMap<usize, BTreeSet<usize>>,
}

impl Graph {
    pub fn is_safe(&self, node: usize, color: usize, num_colors: usize) -> bool {
        if let Some(neighbors) = self.edges.get(&node) {
            for &neighbor in neighbors {
                if color == neighbor % num_colors {
                    return false;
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

#[derive(Debug)]
pub struct Allocator {
    register_count: usize,
    collected_blocks: BTreeSet<usize>,

    graph: Graph,

    // key will be target, value will be left and right
    phi_targets: BTreeMap<usize, (usize, usize)>,

    instr_map: BTreeMap<usize, IR>,

    // Any block that branches to block (key) must add all values in the set (value) to its live set
    branch_live_set: BTreeMap<usize, BTreeSet<usize>>,
    branches_to: BTreeMap<usize, BlockRef>,
}

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator {
            register_count,
            collected_blocks: BTreeSet::new(),
            graph: Graph {
                nodes: BTreeSet::new(),
                edges: BTreeMap::new(),
            },
            phi_targets: BTreeMap::new(),
            instr_map: BTreeMap::new(),
            branch_live_set: BTreeMap::new(),
            branches_to: BTreeMap::new(),
        }
    }

    pub fn allocate(&mut self, ctx: &ProgramContext) -> BTreeMap<usize, usize> {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let bottom = ctx.main.first_block.borrow().get_last_child_from_block();

        // Build interference graph from bottom, upwards, building down as needed too
        self.build_graph_upwards(bottom.unwrap(), &mut BTreeSet::new());

        self.remove_cmps();
        self.remove_consts();

        // println!("Finished building interference graph");
        dbg!(&self.graph);
        dbg!(&self.collected_blocks);

        // Assign registers
        self.get_assignments()
    }

    fn remove_cmps(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Cmp { .. } = instr {
                self.graph.remove_node(*id);
            }
        }
    }

    fn remove_consts(&mut self) {
        for (id, instr) in self.instr_map.iter() {
            if let IR::Const { .. } = instr {
                self.graph.remove_node(*id);
            }
        }
    }

    fn get_assignments(&mut self) -> BTreeMap<usize, usize> {
        let mut assignments = BTreeMap::new();
        // Naive assignment
        // for (i, val) in self.graph.nodes.iter().enumerate() {
        //     assignments.insert(*val, i);
        // }
        // return assignments;

        let mut available_registers: BTreeSet<usize> = (0..self.register_count).collect();

        while !self.graph.nodes.is_empty() {
            let mut node_to_remove = None;
            for &node in &self.graph.nodes {
                // If node has fewer edges than available registers, remove it
                if self.graph.edges.get(&node).map_or(0, |edges| edges.len())
                    < available_registers.len()
                {
                    node_to_remove = Some(node);
                    break;
                }
            }

            // If there is a node to remove, remove it and assign a register, otherwise panic
            if let Some(node) = node_to_remove {
                self.graph.nodes.remove(&node);
                let mut used_registers = BTreeSet::new();
                if let Some(edges) = self.graph.edges.get(&node) {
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
                if let Some(&(left, right)) = self.phi_targets.get(&node) {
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
}
