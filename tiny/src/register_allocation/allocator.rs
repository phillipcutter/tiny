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

    pub fn allocate(&mut self, ctx: ProgramContext) -> HashMap<usize, usize> {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let bottom = ctx.main.first_block.borrow().get_last_child_from_block();

        // Build interference graph from bottom, upwards, building down as needed too
        self.build_graph_upwards(bottom.unwrap(), &mut HashSet::new());

        println!("Finished adding edges");
        dbg!(&self);

        // Assign registers
        dbg!(self.get_assignments())
    }

    fn get_assignments(&mut self) -> HashMap<usize, usize> {
        // TODO this is a very basic allocator, and should be improved
        // It does not handle Phi statements, and requires more registers than the max instr ID

        // Returns a hashmap of value ID to register ID
        let mut assignments = HashMap::new();

        // Sort nodes by degree
        let mut nodes: Vec<_> = self.nodes.iter().collect();
        nodes.sort_by(|a, b| {
            let a_degree = self.edges.get(a).map(|x| x.len()).unwrap_or(0);
            let b_degree = self.edges.get(b).map(|x| x.len()).unwrap_or(0);
            b_degree.cmp(&a_degree)
        });

        // Assign registers
        let mut registers = vec![None; self.register_count];
        for &node in nodes.iter() {
            let mut used_registers = HashSet::new();
            for &neighbor in self.edges.get(node).unwrap_or(&HashSet::new()) {
                if let Some(register) = registers[neighbor] {
                    used_registers.insert(register);
                }
            }

            let register = (0..self.register_count)
                .find(|&x| !used_registers.contains(&x))
                .unwrap();
            registers[*node] = Some(register);
            assignments.insert(*node, register);
        }

        assignments
    }

    fn build_graph_upwards(&mut self, block: BlockRef, live_set: &mut HashSet<usize>) {
        let block_id = block.borrow().block_id;

        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            self.build_graph_upwards(fall_through, &mut HashSet::new());
        }
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            self.build_graph_upwards(branch, &mut HashSet::new());
        }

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
    }
}
