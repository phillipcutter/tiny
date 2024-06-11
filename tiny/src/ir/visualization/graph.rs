use std::collections::HashSet;

use crate::{
    ir::{basic_block::BasicBlock, ir::IR, program_context::ProgramContext},
    parser::tokenizer::Tokenizer,
};

pub struct Graph {
    blocks: Vec<String>,
    edges: Vec<String>,
    blocks_added: HashSet<usize>,
    edges_added: HashSet<(usize, usize)>,

    dom_labels: HashSet<(usize, usize)>,
    print_dom_labels: bool,

    tokenizer: Option<Tokenizer>,
}

impl Graph {
    pub fn new(print_dom_labels: bool, tokenizer: Option<Tokenizer>) -> Self {
        Graph {
            blocks: Vec::new(),
            edges: Vec::new(),
            blocks_added: HashSet::new(),
            edges_added: HashSet::new(),
            dom_labels: HashSet::new(),
            print_dom_labels,
            tokenizer,
        }
    }

    pub fn load_program(&mut self, program: &ProgramContext) {
        // Traverse function blocks
        for (name, function) in program.functions.iter() {
            self.traverse_block(&function.first_block.borrow(), &format!("Func{}_", name));
            self.blocks_added.clear();
            self.edges_added.clear();
        }

        self.traverse_block(&program.main.first_block.borrow(), "");
    }

    fn traverse_block(&mut self, block: &BasicBlock, prefix: &str) {
        if self.blocks_added.contains(&block.block_id) {
            return;
        }

        // Add instructions
        let mut instructions = vec![];
        for (idx, instr) in block.instructions.iter() {
            instructions.push(match instr {
                IR::Phi(l, r) => match &self.tokenizer {
                    Some(tokenizer) => {
                        let mut vars = Vec::new();
                        for (var, val) in block.assignments.iter() {
                            if *val == *idx {
                                vars.push(tokenizer.get_ident(*var));
                            }
                        }
                        format!("{}: ({}) phi ({}) ({})", idx, vars.join(", "), l, r)
                    }
                    None => format!("{}: {}", idx, instr),
                },
                // Remaining 2 arg funcs
                _ => format!("{}: {}", idx, instr),
            })
        }

        let mut block_annotation = "";
        // If any contain phi instructions, add "join "
        for (_, instr) in block.instructions.iter() {
            if let IR::Phi(_, _) = instr {
                block_annotation = "join\\n";
                break;
            }
        }

        // Replace underscores
        let title_prefix = prefix.replace("_", " ");

        // Add block to graph
        self.blocks.push(format!(
            "\t{prefix}bb{block_num} [shape=record, label=\"<b>{title_prefix}{block_annotation}BB{block_num}| {{{}}}\"];",
            instructions.join("|"),
            block_annotation = block_annotation,
            block_num = block.block_id,
        ));

        // Add dom labels (this will traverse prev_block until it is None)
        let mut prev_block = block.prev_block.clone();
        while prev_block.is_some() {
            let prev = prev_block.unwrap();
            if prev.borrow().block_id != 0 {
                self.dom_labels
                    .insert((prev.borrow().block_id, block.block_id));
            }
            let new_prev_block = prev.borrow().prev_block.clone();
            drop(prev);
            prev_block = new_prev_block;
        }

        // Traverse branch
        if let Some(branch) = &block.branch {
            if self
                .edges_added
                .contains(&(block.block_id, branch.borrow().block_id))
            {
                return;
            }
            self.edges.push(format!(
                "\t{prefix}bb{block_num}:s -> {prefix}bb{next_block_num}:n {label};",
                label = if block.fall_through.is_some() {
                    "[color=red, label=\"branch\"]"
                } else {
                    "[color=red, label=\"branch\"]"
                },
                block_num = block.block_id,
                next_block_num = branch.borrow().block_id
            ));
            self.edges_added
                .insert((block.block_id, branch.borrow().block_id));
            self.traverse_block(&branch.borrow(), prefix);
        }

        // Traverse fall through
        if let Some(fall_through) = &block.fall_through {
            if self
                .edges_added
                .contains(&(block.block_id, fall_through.borrow().block_id))
            {
                return;
            }

            self.edges.push(format!(
                "\t{prefix}bb{block_num}:s -> {prefix}bb{next_block_num}:n {label};",
                block_num = block.block_id,
                next_block_num = fall_through.borrow().block_id,
                label = if block.branch.is_some() {
                    "[color=green, label=\"fall-through\"]"
                } else {
                    "[color=green, label=\"fall-through\"]"
                }
            ));
            self.edges_added
                .insert((block.block_id, fall_through.borrow().block_id));
            self.traverse_block(&fall_through.borrow(), prefix);
        }
    }

    pub fn build(&mut self) -> String {
        format!(
            "digraph G {{
{}
{}
{}
}}",
            self.blocks.join("\n"),
            self.edges.join("\n"),
            if self.print_dom_labels {
                self.dom_labels
                    .iter()
                    .map(|(from, to)| {
                        format!(
                            "\tbb{}:b -> bb{}:b [color=blue, style=dotted, label=\"dom\"];",
                            from, to
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("\n")
            } else {
                "".to_string()
            },
        )
    }
}
