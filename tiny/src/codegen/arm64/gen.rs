use std::{
    collections::{BTreeSet, HashMap, HashSet},
    iter,
};

use crate::{
    ir::{
        basic_block::{get_block_branch_ref, get_block_fall_through_ref, BlockRef},
        ir::IR,
        program_context::ProgramContext,
    },
    register_allocation::allocator::{Allocation, AllocationGroup},
};

const BASE_APPLE_ASM: &str = include_str!("apple_base.s");
const BASE_LINUX_ASM: &str = include_str!("linux_base.s");

const SAVE_REGISTERS_ASM: &str = "\
    // Save frame pointer, link register, and X0-X16
    STP X29, X30, [SP, #-16]!
    STP X0, X1, [SP, #-16]!
    STP X2, X3, [SP, #-16]!
    STP X4, X5, [SP, #-16]!
    STP X6, X7, [SP, #-16]!
    STP X8, X9, [SP, #-16]!
    STP X10, X11, [SP, #-16]!
    STP X12, X13, [SP, #-16]!
    STP X14, X15, [SP, #-16]!
    STR X16, [SP, #-16]!
    ";

const STORE_ASM_OFFSET: usize = 160;

const RESTORE_REGISTERS_ASM: &str = "\
\n    // Restore X0-X16, link register, and frame pointer
    LDR X16, [SP], #16
    LDP X14, X15, [SP], #16
    LDP X12, X13, [SP], #16
    LDP X10, X11, [SP], #16
    LDP X8, X9, [SP], #16
    LDP X6, X7, [SP], #16
    LDP X4, X5, [SP], #16
    LDP X2, X3, [SP], #16
    LDP X0, X1, [SP], #16
    LDP X29, X30, [SP], #16
    ";

#[derive(Debug, Clone)]
pub enum ArmPlatform {
    Apple,
    Linux,
}

pub struct GenContext {
    platform: ArmPlatform,

    instr_blocks: HashMap<usize, Vec<String>>,
    allocation: AllocationGroup,

    block_map: HashMap<usize, usize>,
    constant_block: Option<BlockRef>,

    // Key is block where values are joined, value is from-assignment and to-assignment
    join_want_list: HashMap<usize, Vec<(usize, usize)>>,

    stack_map: HashMap<usize, usize>,

    current_func_depth: usize,
    call_arg_depth: usize,
    getpar_count: usize,
    current_stack_offset: usize,
}

impl GenContext {
    pub fn new(platform: &ArmPlatform, allocation: AllocationGroup) -> GenContext {
        GenContext {
            platform: platform.clone(),
            instr_blocks: HashMap::new(),
            allocation,
            block_map: HashMap::new(),
            constant_block: None,
            join_want_list: HashMap::new(),
            stack_map: HashMap::new(),
            current_func_depth: 0,
            call_arg_depth: 0,
            getpar_count: 0,
            current_stack_offset: 0,
        }
    }

    pub fn gen(&mut self, program: &ProgramContext) -> String {
        // Prepare generated assembly
        let mut generated_asm = String::new();

        // Handle user-defined functions
        for (name, function) in program.functions.iter() {
            self.current_func_depth = 0; // Reset current function depth

            // Update constant block
            self.constant_block = Some(function.first_block.clone());

            // Iterate over all blocks, process Phis and create join-want-list
            self.process_phis(
                get_block_fall_through_ref(function.first_block.clone()).unwrap(),
                &mut HashSet::new(),
            );

            // Insert instructions starting at first basic block (0th is reserved for constants)
            self.insert_instrs(
                Some(*name),
                1,
                get_block_fall_through_ref(function.first_block.clone()).unwrap(),
            );

            // Insert save registers
            self.get_instr_block_mut(1)
                .insert(0, SAVE_REGISTERS_ASM.to_string());

            let mut instr_blocks = Vec::from_iter(self.instr_blocks.iter());
            instr_blocks.sort();
            for (id, instrs) in instr_blocks {
                generated_asm.push_str(&format!("func{name}_bb{}:\n", *id));
                for instr in instrs {
                    generated_asm.push_str(&format!("    {}\n", instr));
                }
            }

            self.join_want_list.clear();
            self.block_map.clear();
            self.instr_blocks.clear();
        }
        // Update constant block
        self.constant_block = Some(program.main.first_block.clone());

        // Determine stack positions for spilled values
        self.stack_map.clear();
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
            None,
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
        last_instrs.push("BL tiny_exit".into());
        self.get_instr_block_mut(*last_block).extend(last_instrs);

        let mut instr_blocks = Vec::from_iter(self.instr_blocks.iter());
        instr_blocks.sort();
        for (id, instrs) in instr_blocks {
            generated_asm.push_str(&format!("bb{}:\n", *id));
            for instr in instrs {
                generated_asm.push_str(&format!("    {}\n", instr));
            }
        }

        // Replace base assembly with generated assembly
        let mut asm = match self.platform {
            ArmPlatform::Apple => BASE_APPLE_ASM.to_string(),
            ArmPlatform::Linux => BASE_LINUX_ASM.to_string(),
        };
        asm = asm.replace("//BLOCKS", &generated_asm);
        asm
    }

    fn build_stack_map(&mut self) {
        let allocation = &self.allocation.main;
        let vals_on_stack = allocation
            .spilled_values
            .values()
            .flat_map(|v| v.keys())
            .copied()
            .collect::<BTreeSet<usize>>();

        let mut i = 0;
        for &val in vals_on_stack.iter() {
            self.stack_map.insert(val, i);
            i += 8; // 8 bytes per value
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

    fn get_reg(&self, func: Option<usize>, id: usize) -> Option<usize> {
        match func {
            Some(func) => self
                .allocation
                .functions
                .get(&func)
                .unwrap()
                .assignments
                .get(&id)
                .copied(),
            None => self.allocation.main.assignments.get(&id).copied(),
        }
    }

    fn get_const(&self, func: Option<usize>, id: &usize) -> Option<String> {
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

    fn get_val(&self, func: Option<usize>, id: &usize) -> String {
        if let Some(const_val) = self.get_const(func, id) {
            return const_val;
        }

        format!(
            "X{}",
            self.get_reg(func, *id)
                .unwrap_or_else(|| panic!("No register for {}", id))
        )
    }

    fn get_store(&mut self, func: Option<usize>, target: usize) -> Option<(usize, String)> {
        let spilled = match func {
            Some(func) => self.allocation.functions.get(&func).unwrap(),
            None => &self.allocation.main,
        }
        .spilled_values
        .get(&target);

        if let Some(spilled) = spilled {
            if let Some(target_val) = spilled.get(&target) {
                let target_reg = self.get_reg(func, *target_val).unwrap();
                let stack_pos = self.stack_map.get(&target).unwrap();
                return Some((
                    target_reg,
                    format!("STR X{target_reg}, [sp, #{stack_pos}] // store {target} on stack"),
                ));
            }
        }
        None
    }

    fn get_val_in_reg(
        &mut self,
        func: Option<usize>,
        instr_id: usize,
        val: usize,
        const_target_reg: Option<usize>,
    ) -> (Vec<String>, String) {
        if let Some(const_val) = self.get_const(func, &val) {
            if let Some(target_reg) = const_target_reg {
                return (
                    vec![format!("MOV X{}, {}", target_reg, const_val)],
                    format!("X{}", target_reg),
                );
            }
            return (vec![], const_val);
        }

        let spilled = match func {
            Some(func) => self.allocation.functions.get(&func).unwrap(),
            None => &self.allocation.main,
        }
        .spilled_values
        .get(&instr_id);

        // Not a constant, try to return value from reg, otherwise try to load
        if let Some(reg) = self.get_reg(func, val) {
            return (vec![], format!("X{}", reg));
        } else if let Some(spilled) = spilled {
            if let Some(load_into_val) = spilled.get(&val) {
                let load_into_reg = self.get_reg(func, *load_into_val).unwrap();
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

    fn get_instr_repr(
        &mut self,
        func: Option<usize>,
        ir: &IR,
        target: usize,
        block: BlockRef,
    ) -> Vec<String> {
        let target_store = self.get_store(func, target);
        let mut target_reg = self.get_reg(func, target);
        if let Some((reg, _)) = target_store {
            target_reg = Some(reg);
        }
        let mut res = Vec::new();

        let ensure_is_reg = |x: &usize, reg: usize| {
            if let Some(const_val) = self.get_const(func, x) {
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
        let no_result_reg = target_reg.is_none();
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

        let func_prefix = match func {
            Some(func) => format!("func{}_", func),
            None => "".to_string(),
        };

        let mut phi = false;
        res.extend(match ir {
            IR::Read => vec![format!("BL InputNum"), format!("MOV X{target_reg}, X17")],
            IR::Write(x) => {
                let (mut instrs, x) = self.get_val_in_reg(func, target, *x, None);
                instrs.extend(vec![format!("MOV X17, {}", x), format!("BL OutputNum")]);
                instrs
            }
            IR::WriteNL => vec![format!("BL OutputNewLine")],
            // User-defined functions
            IR::Jsr(func) => {
                let mut instrs = vec![];

                // If func has any params, subtract from SP for callee to process them
                if self.call_arg_depth > 0 {
                    instrs.push(format!(
                        "SUB SP, SP, #{} // Make space for params",
                        self.call_arg_depth * 16
                    ));
                }

                instrs.push(format!("BL func{}_bb1", func));
                if !no_result_reg {
                    instrs.push(format!("MOV X{target_reg}, X17"));
                }
                instrs
            }
            IR::Ret(val) => {
                if let Some(val) = val {
                    let (mut instrs, val) = self.get_val_in_reg(func, target, *val, None);
                    instrs.extend(vec![
                        self.get_stack_dealloc_for_spilled_vals(),
                        format!("MOV X17, {}", val),
                        RESTORE_REGISTERS_ASM.to_string(),
                        // Restore current_func_depth from loading params
                        format!(
                            "ADD SP, SP, #{} // Restore stack after loading params",
                            self.current_func_depth
                        ),
                        "RET".to_string(),
                    ]);
                    instrs
                } else {
                    vec![
                        self.get_stack_dealloc_for_spilled_vals(),
                        RESTORE_REGISTERS_ASM.to_string(),
                        "RET".to_string(),
                    ]
                }
            }
            IR::GetParam(idx) => {
                self.current_func_depth += 16;
                vec![format!(
                    "LDR X{target_reg}, [SP, #{}] // {} + ({} - {}) * 16 + {}",
                    STORE_ASM_OFFSET + (self.getpar_count - idx) * 16 + self.current_stack_offset,
                    STORE_ASM_OFFSET,
                    self.getpar_count,
                    idx,
                    self.current_stack_offset
                )]
            }
            IR::SetParam(idx, val) => {
                if *idx == 0 {
                    self.call_arg_depth = 0;
                }
                self.call_arg_depth += 1;

                let (mut instrs, val) = self.get_val_in_reg(func, target, *val, Some(17)); // TODO: This should be allocated by register allocator
                instrs.extend(vec![
                    format!("// Set param{} with val {}", idx, val),
                    // "SUB SP, SP, #16".to_string(),
                    format!("STR {}, [SP, {}]", val, -16 * ((*idx as i32) + 1)),
                ]);
                instrs
            }
            IR::Add(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(func, target, *x, Some(17));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(func, target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("ADD X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Sub(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(func, target, *x, Some(17));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(func, target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("SUB X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Div(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(func, target, *x, Some(17));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(func, target, *y, Some(19));
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("SDIV X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Mul(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(func, target, *x, Some(17));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(func, target, *y, Some(19));
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("MUL X{target_reg}, {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Cmp(x, y) => {
                let (mut instrs, reg_x) = self.get_val_in_reg(func, target, *x, Some(17));
                let mut reg_y = reg_x.clone();
                if x != y {
                    let (y_instrs, new_reg_y) = self.get_val_in_reg(func, target, *y, None);
                    instrs.extend(y_instrs);
                    reg_y = new_reg_y;
                }
                instrs.extend(vec![format!("CMP {}, {}", reg_x, reg_y)]);
                instrs
            }
            IR::Bge(_, _) => vec![format!(
                "BGE {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Blt(_, _) => vec![format!(
                "BLT {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bra(_) => vec![format!(
                "B {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Beq(_, _) => vec![format!(
                "BEQ {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bne(_, _) => vec![format!(
                "BNE {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Ble(_, _) => vec![format!(
                "BLE {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Bgt(_, _) => vec![format!(
                "BGT {func_prefix}bb{}",
                get_block_branch_ref(block).unwrap().borrow().block_id
            )],
            IR::Phi(_, _) => {
                phi = true;
                vec![]
            }
            IR::Empty => vec![],
            IR::End => panic!("Unexpected end IR"),
            IR::Const(_) => panic!("Unexpected constant IR"),
        });

        if let Some((_, store_instr)) = target_store {
            if !phi {
                res.push(store_instr);
            }
        }

        res
    }

    fn insert_instrs(&mut self, func: Option<usize>, instr_block_id: usize, block: BlockRef) {
        // If block already inserted, skip
        if self.instr_blocks.contains_key(&block.borrow().block_id) {
            return;
        }

        let block_id = block.borrow().block_id;

        // Add instructions to basic block
        let mut instrs = Vec::new();

        if let Some(func) = func {
            if block.borrow().block_id == 1 {
                instrs.push(self.get_stack_alloc_for_spilled_vals(func));
            }
        }

        for (id, instr) in block.borrow().instructions.iter() {
            // If instr is a getpar, count consecutive getpars
            if let IR::GetParam(x) = instr {
                if self.getpar_count == 0 {
                    let mut count = false;
                    let mut getpar_count = *x;
                    for (next_id, next_instr) in block.borrow().instructions.iter() {
                        if *id == *next_id {
                            count = true;
                        }
                        if count {
                            if let IR::GetParam(next_x) = next_instr {
                                getpar_count = *next_x;
                            } else {
                                break;
                            }
                        }
                    }
                    self.getpar_count = getpar_count;
                }
            } else {
                self.getpar_count = 0;
            }

            instrs.extend(self.get_instr_repr(func, instr, *id, block.clone()));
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
                if self.get_reg(func, *to).is_some() {
                    let (load_instrs, from_val) = self.get_val_in_reg(func, *to, *from, None);

                    for (i, e) in load_instrs.iter().enumerate() {
                        instrs.insert(last_instr_index + i, e.to_owned());
                    }

                    // If not in same register, add move
                    let to_val = self.get_val(func, to);
                    if from_val != to_val {
                        // instrs.insert(last_instr_index, load_instrs);
                        instrs.insert(
                            last_instr_index + load_instrs.len(),
                            format!("MOV {to_val}, {from_val} // Move val from {from} to {to}"),
                        );
                    }
                } else {
                    let spilled = match func {
                        Some(func) => self.allocation.functions.get(&func).unwrap(),
                        None => &self.allocation.main,
                    }
                    .spilled_values
                    .get(&to);

                    // If target is on stack, emit store
                    if let Some(spilled) = spilled {
                        if let Some(target_val) = spilled.get(to) {
                            let target_reg = self.get_reg(func, *target_val).unwrap();

                            let (load_instrs, from_val) =
                                self.get_val_in_reg(func, *to, *from, Some(target_reg));

                            for (i, e) in load_instrs.iter().enumerate() {
                                instrs.insert(last_instr_index + i, e.to_owned());
                            }

                            let stack_pos = self.stack_map.get(to).unwrap();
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

            self.block_map.insert(fall_through_id, fall_through_id);
            self.insert_instrs(func, fall_through_id, fall_through);
        }

        // If branch instruction, insert instructions for branch block
        if let Some(branch) = get_block_branch_ref(block) {
            let branch_id = branch.borrow().block_id;

            // if branch_id in block_map values, skip
            if self.block_map.contains_key(&branch_id) {
                return;
            }

            self.block_map.insert(branch_id, branch_id);
            self.insert_instrs(func, branch_id, branch);
        }
    }

    fn get_stack_alloc_for_spilled_vals(&mut self, func: usize) -> String {
        self.stack_map.clear();

        let allocation = &self.allocation.functions.get(&func).unwrap();
        let vals_on_stack = allocation
            .spilled_values
            .values()
            .flat_map(|v| v.keys())
            .copied()
            .collect::<BTreeSet<usize>>();

        let mut i = 0;
        for &val in vals_on_stack.iter() {
            self.stack_map.insert(val, i);
            i += 8; // 8 bytes per value
        }

        self.current_stack_offset = i + (i % 16);
        format!("SUB sp, sp, #{}", self.current_stack_offset)
    }

    fn get_stack_dealloc_for_spilled_vals(&mut self) -> String {
        format!("ADD sp, sp, #{}", self.current_stack_offset)
    }
}
