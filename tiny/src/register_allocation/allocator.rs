use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    iter,
};

use crate::ir::{basic_block::BlockRef, program_context::ProgramContext};

use super::allocation_graph::AllocationGraph;

#[derive(Debug)]
pub struct Allocator {
    register_count: usize,
    allocation_graph: AllocationGraph,
}

#[derive(Debug)]
pub struct Allocation {
    pub assignments: BTreeMap<usize, usize>,
    // Instruction is key, val is map of SSA val to new target val (which should have a register)
    pub spilled_values: BTreeMap<usize, BTreeMap<usize, usize>>,
}

#[derive(Debug)]
pub struct AllocationGroup {
    pub main: Allocation,
    pub functions: BTreeMap<usize, Allocation>,
}

// Implement iter for AllocationGroup to iterate over main and functions Allocation
pub struct AllocationIter<'a> {
    main: Option<&'a Allocation>,
    functions_iter: iter::Peekable<std::collections::btree_map::Values<'a, usize, Allocation>>,
}

impl<'a> AllocationIter<'a> {
    fn new(allocation_group: &'a AllocationGroup) -> Self {
        AllocationIter {
            main: Some(&allocation_group.main),
            functions_iter: allocation_group.functions.values().peekable(),
        }
    }
}

impl<'a> Iterator for AllocationIter<'a> {
    type Item = &'a Allocation;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(main) = self.main.take() {
            Some(main)
        } else {
            self.functions_iter.next()
        }
    }
}

impl AllocationGroup {
    pub fn iter(&self) -> AllocationIter {
        AllocationIter::new(self)
    }
}

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator {
            register_count,
            allocation_graph: AllocationGraph::new(),
        }
    }

    pub fn allocate(&mut self, ctx: &ProgramContext) -> AllocationGroup {
        let mut functions = BTreeMap::new();
        for (name, func) in &ctx.functions {
            functions.insert(
                *name,
                self.get_allocation_for_block(func.first_block.clone()),
            );
        }

        // Allocate main function
        let main = self.get_allocation_for_block(ctx.main.first_block.clone());

        AllocationGroup { main, functions }
    }

    fn get_allocation_for_block(&mut self, block: BlockRef) -> Allocation {
        self.allocation_graph = AllocationGraph::new();

        // Build interference graph from bottom, upwards, building down as needed too
        self.allocation_graph.build_from(block);

        self.allocation_graph.remove_cmps();
        self.allocation_graph.remove_consts();

        // Assign registers
        let mut assignments = BTreeMap::new();
        let mut spilled = BTreeMap::new();

        // While any node has more edges than there are registers, spill
        while self
            .allocation_graph
            .instr_live_set
            .values()
            .map(|v| v.len())
            .max()
            .unwrap_or(0)
            > self.register_count
        {
            self.spill_value(&mut spilled);
        }

        let mut valid_coloring = self.color_graph(&mut assignments);

        while !valid_coloring {
            self.spill_value(&mut spilled);
            valid_coloring = self.color_graph(&mut assignments);
        }

        if !valid_coloring {
            panic!(
                "Register allocation impossible for CFG with {:?} registers",
                self.register_count
            );
        }

        // panic!();
        Allocation {
            assignments,
            spilled_values: spilled,
        }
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
        }

        false
    }

    fn spill_value(&mut self, spilled: &mut BTreeMap<usize, BTreeMap<usize, usize>>) {
        let mut next_val_id = self.allocation_graph.graph.nodes.iter().max().unwrap() + 1;

        // Find value with most edges, spill it by adding new nodes for each load/store, and adding to spill map
        let spilled_vals = spilled
            .values()
            .flat_map(|v| v.keys().chain(v.values()))
            .copied()
            .collect::<HashSet<usize>>();
        let mut vals: Vec<(usize, usize)> = self
            .allocation_graph
            .graph
            .edges
            .iter()
            .map(|(val, edges)| (*val, edges.len()))
            .collect();
        vals.sort_by_key(|(val, edges)| *edges);
        vals.reverse();

        let val = *vals
            .iter()
            .map(|(val, edges)| val)
            .find(|v| !spilled_vals.contains(v))
            .unwrap();

        // Remove it from graph
        self.allocation_graph.graph.remove_node(val);

        // Build map of instr IDs to next instr ID
        let mut instr_id_to_next = BTreeMap::new();
        let instrs_ids: Vec<usize> = self
            .allocation_graph
            .instr_live_set
            .keys()
            .copied()
            .collect();
        for i in 0..instrs_ids.len() {
            if i >= instrs_ids.len() - 1 {
                break;
            }
            instr_id_to_next.insert(instrs_ids[i] + 1, instrs_ids[i + 1] + 1);
        }

        // For each instruction that references this new value, add a node to graph with necessary edges
        let live_set_ids = self.allocation_graph.instr_live_set.clone();
        for &instr_id in self.allocation_graph.instr_map.keys() {
            if !self.allocation_graph.instr_map.contains_key(&instr_id) {
                continue;
            }
            let instr = self.allocation_graph.instr_map.get(&instr_id).unwrap();

            // If val in instr arguments
            if instr.get_assignment_args().contains(&val) {
                // Add new node to graph
                self.allocation_graph.graph.nodes.insert(next_val_id);

                // Add edge for every value in instr's live set
                let live_set = self
                    .allocation_graph
                    .instr_live_set
                    .entry(instr_id - 1)
                    .or_default();

                // Add value to live_set
                live_set.insert(next_val_id);

                // Add to spilled val map
                spilled
                    .entry(instr_id)
                    .or_default()
                    .insert(val, next_val_id);

                // Increment next_val_id
                next_val_id += 1;
            } else if instr_id == val {
                // println!("instr_id == val: {} == {}", instr_id, val);
                // This instruction generates the value that is spilled

                // Add new node to graph
                self.allocation_graph.graph.nodes.insert(next_val_id);

                // Get the next instr ID to get live set right before it
                let next_instr_id = instr_id_to_next.get(&instr_id).copied();

                // Add edge for every value in live set after instr_id
                let next_live_set = match next_instr_id {
                    Some(next_instr_id) => self
                        .allocation_graph
                        .instr_live_set
                        .entry(next_instr_id - 1)
                        .or_default(),
                    None => self
                        .allocation_graph
                        .instr_live_set
                        .entry(instr_id)
                        .or_default(),
                };

                // Add value to live_set
                next_live_set.insert(next_val_id);

                // Add to spilled val map for store
                spilled
                    .entry(instr_id)
                    .or_default()
                    .insert(instr_id, next_val_id);

                // Increment next_val_id
                next_val_id += 1;
            }
        }

        // Remove val from all live sets
        for live_set in self.allocation_graph.instr_live_set.values_mut() {
            live_set.remove(&val);
        }

        // Connect edges with new values
        for live_set in self.allocation_graph.instr_live_set.values() {
            for l in live_set.iter() {
                // self.allocation_graph.graph.nodes.insert(*l);
                for r in live_set.iter() {
                    self.allocation_graph.graph.insert_edge(*l, *r);
                }
            }
        }
    }
}
