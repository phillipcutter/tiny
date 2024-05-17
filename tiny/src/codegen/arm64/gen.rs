use std::collections::{HashMap, HashSet};

use crate::ir::{
    basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
    ir::IR,
    program_context::ProgramContext,
};

const BASE_ASM: &str = include_str!("base.s");

pub struct GenContext {
    instr_blocks: HashMap<usize, Vec<String>>,
    register_assignments: HashMap<usize, usize>,

    block_map: HashMap<usize, usize>,
    constant_block: Option<BlockRef>,
}

impl GenContext {
    pub fn new(register_assignments: HashMap<usize, usize>) -> GenContext {
        GenContext {
            instr_blocks: HashMap::new(),
            register_assignments,
            block_map: HashMap::new(),
            constant_block: None,
        }
    }

    pub fn gen(&mut self, program: &ProgramContext) -> String {
        // Update constant block
        self.constant_block = Some(program.main.first_block.clone());

        // Insert instructions starting at first basic block (0th is reserved for constants)
        self.insert_instrs(
            1,
            get_block_fall_through_ref(program.main.first_block.clone()).unwrap(),
        );

        // Add branch to exit block
        self.get_instr_block_mut(1).push("BL exit".into());

        // Build assembly into string
        let mut generated_asm = String::new();
        let mut instr_blocks = Vec::from_iter(self.instr_blocks.iter());
        instr_blocks.sort();
        for (id, instrs) in instr_blocks {
            generated_asm.push_str(&format!("bb{}:\n", *id));
            for instr in instrs {
                generated_asm.push_str(&format!("    {}\n", instr));
            }
        }

        // Replace base assembly with generated assembly
        let mut asm = BASE_ASM.to_string();
        asm = asm.replace("//BLOCKS", &generated_asm);
        asm
    }

    fn get_instr_block_mut(&mut self, id: usize) -> &mut Vec<String> {
        self.instr_blocks.entry(id).or_insert_with(Vec::new)
    }

    fn get_reg(&self, id: usize) -> usize {
        *self.register_assignments.get(&id).unwrap_or(&0)
    }

    fn get_val(&self, id: &usize) -> String {
        // Check first if this is a constant
        let constant_block = self.constant_block.as_ref().unwrap();
        if let Some(val) = constant_block.borrow().assignments.get(&id) {
            return format!("#{}", val);
        }

        format!("X{}", self.get_reg(*id))
    }

    fn get_instr_repr(&self, ir: &IR, target: usize, block: BlockRef) -> Vec<String> {
        let target_reg = self.get_reg(target);
        match ir {
            IR::Read => vec![format!("BL InputNum"), format!("MOV X{target_reg}, X17")],
            IR::Write(x) => vec![
                format!("MOV X17, {}", self.get_val(x)),
                format!("BL OutputNum"),
            ],
            IR::Cmp(x, y) => vec![
                // TODO we need some way to tell register allocator cmp doesn't need a target reg
                format!("CMP {}, {}", self.get_val(x), self.get_val(y)),
            ],
            IR::Bge(_, _) => vec![format!(
                "BGE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Blt(_, _) => vec![format!(
                "BLT bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bra(_) => vec![format!(
                "B bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Phi(_, _) => vec![], // TODO is this handled properly?
            IR::Empty => vec![],
            _ => panic!("Unimplemented instruction: {:?}", ir),
        }
    }

    fn insert_instrs(&mut self, instr_block_id: usize, block: BlockRef) {
        let block_id = block.borrow().block_id;
        println!("Inserting instructions for block {}", block_id);

        let mut instrs = Vec::new();
        for (id, instr) in block.borrow().instructions.iter() {
            instrs.extend(self.get_instr_repr(instr, *id, block.clone()));
        }

        // Extend instructions
        self.instr_blocks
            .entry(instr_block_id)
            .or_insert_with(Vec::new)
            .extend(instrs);

        // If fall-through, insert instructions in the same current block
        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            let fall_through_id = fall_through.borrow().block_id;
            self.block_map.insert(fall_through_id, block_id);
            // Branch instructions will need to reference
            self.insert_instrs(block_id, fall_through);
        }

        // If branch instruction, insert instructions for branch block
        if let Some(branch) = get_block_branch_ref(block) {
            let branch_id = branch.borrow().block_id;

            // if branch_id in block_map values, skip
            if self.block_map.get(&branch_id).is_some() {
                return;
            }

            self.block_map.insert(branch_id, branch_id);
            self.insert_instrs(branch_id, branch);
        }
    }
}
