use crate::ir::{basic_block::BasicBlock, ir::Op, program_context::ProgramContext};

pub struct Graph {
    blocks: Vec<String>,
    edges: Vec<String>,
    block_idx: usize,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            blocks: Vec::new(),
            edges: Vec::new(),
            block_idx: 0,
        }
    }

    pub fn load_program(&mut self, program: &ProgramContext) {
        self.traverse_block(&program.main.first_block);
    }

    fn traverse_block(&mut self, block: &BasicBlock) {
        // Add instructions
        let mut instructions = vec![];
        for (idx, instr) in block.instructions.iter() {
            instructions.push(match instr.op {
                Op::Read => format!("{}: read", idx),
                Op::WriteNL => format!("{}: writeNL", idx),
                Op::Write => format!("{}: write {}", idx, instr.x),
                Op::Const => format!("{}: const #{}", idx, instr.x),
                Op::End => format!("{}: end", idx),
                // 1 arg funcs
                Op::Bra => format!("{}: bra {}", idx, instr.x),
                // Remaining 2 arg funcs
                _ => format!("{}: {:?} ({}) ({})", idx, instr.op, instr.x, instr.y),
            })
        }

        let block_num = self.block_idx;

        // Add block to graph
        self.blocks.push(format!(
            "\tbb{block_num} [shape=record, label=\"<b>BB{block_num}| {{{}}}\"];",
            instructions.join("|"),
        ));

        // Add edges

        // Traverse fall through
        if let Some(fall_through) = &block.fall_through {
            self.block_idx += 1;
            self.edges.push(format!(
                "\tbb{block_num}:s -> bb{next_block_num}:n;",
                block_num = block_num,
                next_block_num = self.block_idx
            ));
            self.traverse_block(&fall_through.borrow());
        }
    }

    pub fn build(&mut self) -> String {
        format!(
            "digraph G {{
{}
{}
}}",
            self.blocks.join("\n"),
            self.edges.join("\n")
        )
    }
}
