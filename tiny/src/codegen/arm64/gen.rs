use std::{
    collections::{BTreeMap, HashMap, HashSet},
    iter::Map,
};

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

    // Key is block where values are joined, value is from-assignment and to-assignment
    join_want_list: HashMap<usize, Vec<(usize, usize)>>,
}

impl GenContext {
    pub fn new(register_assignments: BTreeMap<usize, usize>) -> GenContext {
        GenContext {
            instr_blocks: HashMap::new(),
            register_assignments: register_assignments.into_iter().collect(),
            block_map: HashMap::new(),
            constant_block: None,
            join_want_list: HashMap::new(),
        }
    }

    pub fn gen(&mut self, program: &ProgramContext) -> String {
        // Update constant block
        self.constant_block = Some(program.main.first_block.clone());

        // Iterate over all blocks, process Phis and create join-want-list
        self.process_phis(
            get_block_fall_through_ref(program.main.first_block.clone()).unwrap(),
            &mut HashSet::new(),
        );

        // dbg!(self.join_want_list.clone());

        // Insert instructions starting at first basic block (0th is reserved for constants)
        self.insert_instrs(
            1,
            get_block_fall_through_ref(program.main.first_block.clone()).unwrap(),
        );

        // Add branch to exit at last block
        let last_block = self.instr_blocks.keys().max().unwrap();
        self.get_instr_block_mut(*last_block).push("BL exit".into());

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

        // dbg!(&self.join_want_list);

        // Replace base assembly with generated assembly
        let mut asm = BASE_ASM.to_string();
        asm = asm.replace("//BLOCKS", &generated_asm);
        asm
    }

    fn process_phis(&mut self, block: BlockRef, processed_blocks: &mut HashSet<usize>) {
        let block_id = block.borrow().block_id;

        if processed_blocks.contains(&block_id) {
            return;
        }
        processed_blocks.insert(block_id);

        // If fall-through, look at Phis and add to want-list
        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            for (id, instr) in fall_through.borrow().instructions.iter() {
                if let IR::Phi(_, y) = instr {
                    self.join_want_list
                        .entry(block_id)
                        .or_insert_with(Vec::new)
                        .push((*y, *id));
                } else {
                    break; // Phis are always at beginning, so stop after they end
                }
            }
            // Continue
            self.process_phis(fall_through, processed_blocks);
        }

        // If branch, look at Phis and add to want-list
        if let Some(branch) = get_block_branch_ref(block.clone()) {
            for (id, instr) in branch.borrow().instructions.iter() {
                if let IR::Phi(x, _) = instr {
                    self.join_want_list
                        .entry(block_id)
                        .or_insert_with(Vec::new)
                        .push((*x, *id));
                } else {
                    break; // Phis are always at beginning, so stop after they end
                }
            }
            // Continue
            self.process_phis(branch, processed_blocks);
        }
    }

    fn get_instr_block_mut(&mut self, id: usize) -> &mut Vec<String> {
        self.instr_blocks.entry(id).or_insert_with(Vec::new)
    }

    fn get_reg(&self, id: usize) -> Option<usize> {
        self.register_assignments.get(&id).copied()
    }

    fn get_const(&self, id: &usize) -> Option<String> {
        // Check first if this is a constant
        let constant_block = self.constant_block.as_ref().unwrap();
        if let Some(val) = constant_block
            .borrow()
            .instructions
            .iter()
            .find(|(instr_id, _)| instr_id == id)
            .map(|(_, v)| v)
        {
            Some(format!("#{}", val.get_const_val().unwrap()))
        } else {
            None
        }
    }

    fn get_val(&self, id: &usize) -> String {
        if let Some(const_val) = self.get_const(id) {
            return const_val;
        }

        format!(
            "X{}",
            self.get_reg(*id)
                .expect(format!("No register for {}", id).as_str())
        )
    }

    fn get_instr_repr(&self, ir: &IR, target: usize, block: BlockRef) -> Vec<String> {
        let target_reg = self.get_reg(target);
        let mut res = Vec::new();

        let mut ensure_is_reg = |x: &usize, reg: usize| {
            if let Some(const_val) = self.get_const(x) {
                (
                    vec![format!("MOV X{}, {}", reg, const_val)],
                    format!("X{}", reg),
                )
            } else {
                (vec![], self.get_val(x))
            }
        };

        // For any instruction that needs target_reg, if target_reg is none, return empty
        if target_reg.is_none() {
            match ir {
                IR::Read => return res,
                IR::Add(_, _) => return res,
                IR::Sub(_, _) => return res,
                IR::Mul(_, _) => return res,
                IR::Div(_, _) => return res,
                _ => {}
            }
        }
        let target_reg = target_reg.unwrap_or(1000000); // TODO rearchitect this so we don't need to unwrap target_reg

        res.extend(match ir {
            IR::Read => vec![format!("BL InputNum"), format!("MOV X{target_reg}, X17")],
            IR::Write(x) => vec![
                format!("MOV X17, {}", self.get_val(x)),
                format!("BL OutputNum"),
            ],
            IR::WriteNL => vec![format!("BL OutputNewline")],
            IR::Add(x, y) => {
                let (mut l, x) = ensure_is_reg(x, target_reg);
                l.extend(vec![format!(
                    "ADD X{target_reg}, {}, {}",
                    x,
                    self.get_val(y)
                )]);
                l
            }
            IR::Sub(x, y) => {
                let (mut l, x) = ensure_is_reg(x, target_reg);
                l.extend(vec![format!(
                    "SUB X{target_reg}, {}, {}",
                    x,
                    self.get_val(y)
                )]);
                l
            }
            IR::Div(x, y) => {
                let (mut l, x) = ensure_is_reg(x, target_reg);
                let (mut r, y) = ensure_is_reg(y, 19);
                l.extend(r);
                l.extend(vec![format!("SDIV X{target_reg}, {}, {}", x, y,)]);
                l
            }
            IR::Mul(x, y) => {
                let (mut l, x) = ensure_is_reg(x, target_reg);
                let (mut r, y) = ensure_is_reg(y, 19);
                l.extend(r);
                l.extend(vec![format!("MUL X{target_reg}, {}, {}", x, y,)]);
                l
            }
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
            IR::Beq(_, _) => vec![format!(
                "BEQ bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bne(_, _) => vec![format!(
                "BNE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bne(_, _) => vec![format!(
                "BNE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bne(_, _) => vec![format!(
                "BNE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Ble(_, _) => vec![format!(
                "BLE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bne(_, _) => vec![format!(
                "BNE bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bgt(_, _) => vec![format!(
                "BGT bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Phi(_, _) => vec![], // TODO is this handled properly?
            IR::Empty => vec![],
            IR::End => panic!("Unexpected end IR"),
            IR::Const(_) => panic!("Unexpected constant IR"),
            // _ => panic!("Unimplemented instruction: {:?}", ir),
        });
        res
    }

    fn insert_instrs(&mut self, instr_block_id: usize, block: BlockRef) {
        // If block already inserted, skip
        if self.instr_blocks.get(&block.borrow().block_id).is_some() {
            return;
        }

        let block_id = block.borrow().block_id;

        // Add instructions to basic block
        let mut instrs = Vec::new();
        for (id, instr) in block.borrow().instructions.iter() {
            instrs.extend(self.get_instr_repr(instr, *id, block.clone()));
        }

        // Get index of last instr or branch, to insert MOVs before branch
        let last_instr_index = instrs
            .iter()
            .rev()
            .enumerate()
            .find(|(_, instr)| instr.starts_with("B") && !instr.starts_with("BL"))
            .map(|(i, _)| instrs.len() - i - 1)
            .unwrap_or(instrs.len());

        // Add any necessary moves for Phi statements in next join-block
        if let Some(block_join_list) = self.join_want_list.get(&block_id) {
            // Sort block_join_list by ascending order of from register
            let mut block_join_list = block_join_list.iter().collect::<Vec<_>>();
            block_join_list.sort_by(|(a, _), (b, _)| b.cmp(a));
            for (from, to) in block_join_list {
                // Get register for from and to
                let from_val = self.get_val(&from);
                let to_val = self.get_val(&to);

                // If not in same register, add move
                if from_val != to_val {
                    instrs.insert(
                        last_instr_index,
                        format!("MOV {to_val}, {from_val} // Move val from {from} to {to}"),
                    );
                }
            }
        }

        // Extend instructions
        self.instr_blocks
            .entry(instr_block_id)
            .or_insert_with(Vec::new)
            .extend(instrs);

        // If fall-through, insert instructions in the same current block
        if let Some(fall_through) = get_block_fall_through_ref(block.clone()) {
            let fall_through_id = fall_through.borrow().block_id;
            // self.block_map.insert(fall_through_id, block_id);
            // // Branch instructions will need to reference
            // self.insert_instrs(block_id, fall_through);
            self.block_map.insert(fall_through_id, fall_through_id);
            // Branch instructions will need to reference
            self.insert_instrs(fall_through_id, fall_through);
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
