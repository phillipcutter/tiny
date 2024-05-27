use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::ir::program_context::ProgramContext;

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

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator {
            register_count,
            allocation_graph: AllocationGraph::new(),
        }
    }

    pub fn allocate(&mut self, ctx: &ProgramContext) -> Allocation {
        // TODO what do we do if we have an instruction that goes unused (no reference?)

        // Traverse to bottom (block with largest block_id)
        let first = ctx.main.first_block.clone();

        // Build interference graph from bottom, upwards, building down as needed too
        self.allocation_graph.build_from(first);

        // dbg!(&self.allocation_graph.graph);

        self.allocation_graph.remove_cmps();
        self.allocation_graph.remove_consts();

        dbg!(&self.allocation_graph.graph);
        dbg!(&self.allocation_graph.instr_live_set);

        // Assign registers
        let mut assignments = BTreeMap::new();
        let mut spilled = BTreeMap::new();

        // panic!("test");

        while (self
            .allocation_graph
            .graph
            .edges
            .values()
            .map(|v| v.len())
            .max()
            .unwrap()
            > self.register_count)
        {
            self.spill_value(&mut spilled);
        }

        let mut valid_coloring = self.color_graph(&mut assignments, &mut spilled);
        while !valid_coloring {
            // Spill a value (requires new values for each load/store)
            self.spill_value(&mut spilled);

            assignments = BTreeMap::new();
            // dbg!(&self.allocation_graph.graph);
            valid_coloring = self.color_graph(&mut assignments, &mut spilled);
            // panic!("No valid coloring available");
        }
        dbg!(&self.allocation_graph.graph);
        dbg!(&self.allocation_graph.instr_live_set);

        dbg!(Allocation {
            assignments,
            spilled_values: spilled,
        })
    }

    fn spill_value(&mut self, spilled: &mut BTreeMap<usize, BTreeMap<usize, usize>>) {
        let mut next_val_id = self.allocation_graph.graph.nodes.iter().max().unwrap() + 1;

        // Find a value (random right now), spill it by adding new nodes for each load/store, and adding to spill map
        // dbg!(&spilled);
        let spilled_vals = spilled
            .values()
            .map(|v| v.keys().chain(v.values()))
            .flatten()
            .map(|v| *v)
            .collect::<HashSet<usize>>();
        // dbg!(&spilled_vals);
        // let val = *self
        //     .allocation_graph
        //     .graph
        //     .nodes
        //     .iter()
        //     .find(|v| !spilled_vals.contains(v))
        //     .unwrap();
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
        println!("Spilling {:?}", val);

        // Remove it from graph
        self.allocation_graph.graph.remove_node(val);

        // For each instruction that references this new value, add a node to graph with necessary edges
        let live_set_ids = self.allocation_graph.instr_live_set.clone();
        for &instr_id in self.allocation_graph.instr_map.keys() {
            if !self.allocation_graph.instr_map.get(&instr_id).is_some() {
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
                // for other_id in live_set.iter() {
                //     if *other_id != val {
                //         self.allocation_graph
                //             .graph
                //             .insert_edge(next_val_id, *other_id);
                //     }
                // }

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

                // Add edge for every value in live set after instr_id
                let next_live_set = self
                    .allocation_graph
                    .instr_live_set
                    .entry(instr_id)
                    .or_default();
                // for other_id in next_live_set.iter() {
                //     if *other_id != val {
                //         self.allocation_graph
                //             .graph
                //             .insert_edge(next_val_id, *other_id);
                //     }
                // }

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

    fn color_graph(
        &mut self,
        assignments: &mut BTreeMap<usize, usize>,
        spilled: &mut BTreeMap<usize, BTreeMap<usize, usize>>,
    ) -> bool {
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
            // if graph.edges.get(&node).is_some() {
            if graph.is_safe(node, color, assignments) {
                // Assign color
                assignments.insert(node, color);

                // Try coloring rest of graph from here
                let valid = self.color_graph(assignments, spilled);
                if valid {
                    return true;
                }

                // Remove color assignment, try again
                assignments.remove(&node);
            }
            // } else {
            //     // Any color is safe, no neighbors
            //     assignments.insert(node, color);

            //     return self.color_graph(assignments, spilled);
            // }
        }

        false
    }
}
