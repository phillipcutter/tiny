use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::{
    ir::{
        basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
        ir::IR,
        program_context::ProgramContext,
    },
    register_allocation::allocator::Allocation,
};

const BASE_ASM: &str = include_str!("base.s");

pub struct GenContext {
    instr_blocks: HashMap<usize, Vec<String>>,
    allocation: Allocation,

    block_map: HashMap<usize, usize>,
    constant_block: Option<BlockRef>,

    // Key is block where values are joined, value is from-assignment and to-assignment
    join_want_list: HashMap<usize, Vec<(usize, usize)>>,

    stack_map: HashMap<usize, usize>,
}

impl GenContext {
    pub fn new(allocation: Allocation) -> GenContext {
        GenContext {
            instr_blocks: HashMap::new(),
            allocation,
            block_map: HashMap::new(),
            constant_block: None,
            join_want_list: HashMap::new(),
            stack_map: HashMap::new(),
        }
    }

    pub fn gen(&mut self, program: &ProgramContext) -> String {
        // Update constant block
        self.constant_block = Some(program.main.first_block.clone());

        // Determine stack positions for spilled values
        self.build_stack_map();
        let mut stack_size = self.stack_map.len() * 8;
        stack_size += stack_size % 16; // Ensure stack_size is 16-byte aligned

        // Iterate over all blocks, process Phis and create join-want-list
        self.process_phis(
            get_block_fall_through_ref(program.main.first_block.clone()).unwrap(),
            &mut HashSet::new(),
        );

        // Insert instructions starting at first basic block (0th is reserved for constants)
        self.insert_instrs(
            1,
            get_block_fall_through_ref(program.main.first_block.clone()).unwrap(),
        );

        // Reserve space on stack
        if stack_size > 0 {
            self.get_instr_block_mut(1)
                .insert(0, format!("SUB sp, sp, #{stack_size} // reserve space"));
        }

        // Restore stack pointer and branch to exit at last block
        let last_block = self.instr_blocks.keys().max().unwrap();
        let mut last_instrs = vec![];
        if stack_size > 0 {
            last_instrs.push(format!("ADD sp, sp, #{stack_size} // restore stack"));
        }
        last_instrs.push("BL exit".into());
        self.get_instr_block_mut(*last_block).extend(last_instrs);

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

    fn build_stack_map(&mut self) {
        let vals_on_stack = self
            .allocation
            .spilled_values
            .values()
            .map(|v| v.keys())
            .flatten()
            .map(|v| *v)
            .collect::<BTreeSet<usize>>();

        let mut i = 0;
        for &val in vals_on_stack.iter() {
            self.stack_map.insert(val, i);
            i += 8;
        }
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
                        .or_default()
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
                        .or_default()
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
        self.instr_blocks.entry(id).or_default()
    }

    fn get_reg(&self, id: usize) -> Option<usize> {
        self.allocation.assignments.get(&id).copied()
    }

    fn get_const(&self, id: &usize) -> Option<String> {
        // Check first if this is a constant
        let constant_block = self.constant_block.as_ref().unwrap();
        constant_block
            .borrow()
            .instructions
            .iter()
            .find(|(instr_id, _)| instr_id == id)
            .map(|(_, v)| v)
            .map(|val| format!("#{}", val.get_const_val().unwrap()))
    }

    fn get_val(&self, id: &usize) -> String {
        if let Some(const_val) = self.get_const(id) {
            return const_val;
        }

        format!(
            "X{}",
            self.get_reg(*id)
                .unwrap_or_else(|| panic!("No register for {}", id))
        )
    }

    fn get_store(&mut self, target: usize) -> Option<(usize, String)> {
        if let Some(spilled) = self.allocation.spilled_values.get(&target) {
            if let Some(target_val) = spilled.get(&target) {
                let target_reg = self.get_reg(*target_val).unwrap();
                let stack_pos = self.stack_map.get(&target).unwrap();
                return Some((
                    target_reg,
                    format!("STR X{target_reg}, [sp, #{stack_pos}] // store {target} on stack"),
                ));
            }
        }
        return None;
    }

    fn get_val_in_reg(
        &mut self,
        instr_id: usize,
        val: usize,
        const_target_reg: Option<usize>,
    ) -> (Vec<String>, String) {
        if let Some(const_val) = self.get_const(&val) {
            if let Some(target_reg) = const_target_reg {
                return (
                    vec![format!("MOV X{}, {}", target_reg, const_val)],
                    format!("X{}", target_reg),
                );
            }
            return (vec![], const_val);
        }

        // Not a constant, try to return value from reg, otherwise try to load
        if let Some(reg) = self.get_reg(val) {
            return (vec![], format!("X{}", reg));
        } else if let Some(spilled) = self.allocation.spilled_values.get(&instr_id) {
            if let Some(load_into_val) = spilled.get(&val) {
                let load_into_reg = self.get_reg(*load_into_val).unwrap();
                let stack_pos = self.stack_map.get(&val).unwrap();
                return (
                    vec![format!(
                        "LDR X{load_into_reg}, [sp, #{stack_pos}] // load {val} from stack"
                    )],
                    format!("X{load_into_reg}"),
                );
            }
        }
        panic!(
            "Unable to find a register for value {} at instr ID {}",
            val, instr_id
        );
    }

    fn get_instr_repr(&mut self, ir: &IR, target: usize, block: BlockRef) -> Vec<String> {
        let target_store = self.get_store(target);
        let mut target_reg = self.get_reg(target);
        if let Some((reg, _)) = target_store {
            target_reg = Some(reg);
        }
        let mut res = Vec::new();

        let ensure_is_reg = |x: &usize, reg: usize| {
            if let Some(const_val) = self.get_const(x) {
                (
                    vec![format!("MOV X{}, {}", reg, const_val)],
                    format!("X{}", reg),
                )
            } else {
                // Check if this value is spilled from another register and requires a load

                (vec![], "X0".to_string())
                //(vec![], self.get_val(x))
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

        let mut phi = false;
        res.extend(match ir {
            IR::Read => vec![format!("BL InputNum"), format!("MOV X{target_reg}, X17")],
            IR::Write(x) => {
                let (mut instrs, x) = self.get_val_in_reg(target, *x, None);
                instrs.extend(vec![format!("MOV X17, {}", x), format!("BL OutputNum")]);
                instrs
            }
            IR::WriteNL => vec![format!("BL OutputNewline")],
            IR::Add(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(target, *x, Some(target_reg));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("ADD X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Sub(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(target, *x, Some(target_reg));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("SUB X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Div(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(target, *x, Some(target_reg));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(target, *y, Some(19));
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("SDIV X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Mul(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(target, *x, Some(target_reg));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(target, *y, Some(19));
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("MUL X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Cmp(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(target, *x, None);
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("CMP {}, {}", reg_x, reg_y)]);
                instrs
            }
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
            IR::Phi(_, _) => {
                phi = true;
                vec![]
            } // TODO is this handled properly?
            IR::Empty => vec![],
            IR::End => panic!("Unexpected end IR"),
            IR::Const(_) => panic!("Unexpected constant IR"),
            // _ => panic!("Unimplemented instruction: {:?}", ir),
        });

        if let Some((_, store_instr)) = target_store {
            if !phi {
                res.push(store_instr);
            }
        }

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
            .find(|(_, instr)| instr.starts_with('B') && !instr.starts_with("BL"))
            .map(|(i, _)| instrs.len() - i - 1)
            .unwrap_or(instrs.len());

        // Add any necessary moves for Phi statements in next join-block
        let join_want_list = self.join_want_list.clone();
        if let Some(block_join_list) = join_want_list.get(&block_id) {
            // Sort block_join_list by ascending order of from register
            for (from, to) in block_join_list.iter().rev() {
                if self.get_reg(*to).is_some() {
                    let (load_instrs, from_val) = self.get_val_in_reg(*to, *from, None);

                    for (i, e) in load_instrs.iter().enumerate() {
                        instrs.insert(last_instr_index + i, e.to_owned());
                    }

                    // If not in same register, add move
                    let to_val = self.get_val(to);
                    if from_val != to_val {
                        // instrs.insert(last_instr_index, load_instrs);
                        instrs.insert(
                            last_instr_index + load_instrs.len(),
                            format!("MOV {to_val}, {from_val} // Move val from {from} to {to}"),
                        );
                    }
                } else {
                    // If target is on stack, emit store
                    if let Some(spilled) = self.allocation.spilled_values.get(&to) {
                        if let Some(target_val) = spilled.get(&to) {
                            let target_reg = self.get_reg(*target_val).unwrap();

                            let (load_instrs, from_val) =
                                self.get_val_in_reg(*to, *from, Some(target_reg));

                            for (i, e) in load_instrs.iter().enumerate() {
                                instrs.insert(last_instr_index + i, e.to_owned());
                            }

                            let stack_pos = self.stack_map.get(&to).unwrap();
                            instrs.insert(
                                last_instr_index + load_instrs.len(),
                                format!("STR {from_val}, [sp, #{stack_pos}] // load into {to}"),
                            );
                        }
                    }
                }
            }
        }

        // Extend instructions
        self.instr_blocks
            .entry(instr_block_id)
            .or_default()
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
