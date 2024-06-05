use core::fmt;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use super::ir::IR;

pub type BlockRef = Rc<RefCell<BasicBlock>>;

#[derive(Clone)]
pub struct BasicBlock {
    pub instructions: Vec<(usize, IR)>,
    pub branch: Option<BlockRef>,
    pub fall_through: Option<BlockRef>,

    pub manager: Rc<RefCell<InstructionManager>>,
    pub block_id: usize,

    pub assignments: HashMap<usize, usize>,
    pub prev_block: Option<BlockRef>,
}

impl fmt::Debug for BasicBlock {
    // match &self.branch {
    //     Some(b) => b.borrow().block_id,
    //     None() => "none",
    // }
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let branch = match &self.branch {
            Some(b) => format!(
                "block {}",
                b.try_borrow().map(|b| b.block_id).unwrap_or(0) as i32
            ),
            None => "none".to_string(),
        };
        let fall_through = match &self.fall_through {
            Some(b) => format!(
                "block {}",
                b.try_borrow().map(|b| b.block_id).unwrap_or(0) as i32
            ),
            None => "none".to_string(),
        };
        let prev_block = match &self.prev_block {
            Some(b) => format!(
                "block {}",
                b.try_borrow().map(|b| b.block_id).unwrap_or(0) as i32
            ),
            None => "none".to_string(),
        };

        f.debug_struct("BasicBlock")
            .field("instructions", &self.instructions)
            .field("branch", &branch)
            .field("fall_through", &fall_through)
            .field("block_id", &self.block_id)
            .field("prev_block", &prev_block)
            .field("var_assignments", &self.assignments)
            .finish()
    }
}

impl BasicBlock {
    pub fn new(manager: Rc<RefCell<InstructionManager>>, prev_block: Option<BlockRef>) -> Self {
        // let next_idx = manager.borrow_mut().get_next_instruction_id();
        let block_id = manager.borrow_mut().get_next_block_id();

        // block.instructions.push((
        //     next_idx,
        //     IR {
        //         op: Op::Empty,
        //         x: 0,
        //         y: 0,
        //     },
        // ));

        BasicBlock {
            instructions: vec![],
            branch: None,
            fall_through: None,
            manager,
            block_id,
            assignments: HashMap::new(),
            prev_block,
        }
    }

    pub fn add_assignment(&mut self, var: usize, val: usize) {
        self.assignments.insert(var, val);
    }

    pub fn get_assignment(&self, var: usize) -> Option<usize> {
        match self.assignments.get(&var).copied() {
            Some(v) => Some(v),
            None => self
                .prev_block
                .as_ref()
                .and_then(|block| block.borrow().get_assignment(var)),
        }
    }

    pub fn get_assignment_panic(&self, var: usize) -> usize {
        let var_name = self
            .manager
            .borrow()
            .ident_table
            .get(&var)
            .cloned()
            .unwrap_or("unknown".to_string());
        self.get_assignment(var).unwrap_or_else(|| {
            println!(
                "WARN: variable {} ({}) accessed before assignment",
                var_name, var
            );
            1 // Constant 0
        })
    }

    pub fn get_assignments_up_to(&self, block_id: usize) -> HashMap<usize, usize> {
        if self.block_id == block_id {
            return HashMap::new();
        }

        let mut assignments = HashMap::new();
        if let Some(prev_block) = &self.prev_block {
            assignments.extend(prev_block.borrow().get_assignments_up_to(block_id));
        }

        assignments.extend(self.assignments.clone());

        assignments
    }

    pub fn iter_all_assignments(&self) -> HashMap<usize, usize> {
        let mut assignments = HashMap::new();
        if let Some(prev_block) = &self.prev_block {
            assignments.extend(prev_block.borrow().iter_all_assignments());
        }

        assignments.extend(self.assignments.clone());

        assignments
    }

    pub fn add_instruction(&mut self, ir: IR) -> usize {
        self.add_instruction_with_cse(ir, true)
    }

    pub fn add_empty_instruction(&mut self) -> usize {
        self.add_instruction_with_cse(IR::Empty, false)
    }

    pub fn add_instruction_with_cse(&mut self, ir: IR, mut deduplicate: bool) -> usize {
        // Disable CSE for IO operations
        if ir.is_io() {
            deduplicate = false;
        }

        if self.instructions.len() == 1 && self.instructions.first().unwrap().1.is_empty() {
            if self.manager.borrow().is_cse_enabled() && deduplicate {
                if let Some(instr_id) = self.has_instruction(&ir) {
                    return instr_id;
                }
            }
            self.instructions[0] = (self.instructions.first().unwrap().0, ir);
            self.instructions.first().unwrap().0
        } else {
            let next_idx = self.manager.borrow_mut().get_next_instruction_id();
            let created_id = self.add_instruction_at_id(ir, next_idx, deduplicate);

            if created_id != next_idx {
                self.manager.borrow_mut().instruction_counter -= 1;
            }
            created_id
        }
    }

    fn add_instruction_at_id(&mut self, ir: IR, idx: usize, deduplicate: bool) -> usize {
        if self.manager.borrow().is_cse_enabled() && deduplicate {
            // If instruction already exists in this block, or parent, return the existing instruction ID
            if let Some(instr_id) = self.has_instruction(&ir) {
                return instr_id;
            }
        }
        self.instructions.push((idx, ir));
        idx
    }

    pub fn has_instruction(&self, ir: &IR) -> Option<usize> {
        self.instructions
            .iter()
            .find(|(_, i)| i == ir)
            .map(|(idx, _)| *idx)
            .or(self
                .prev_block
                .as_ref()
                .and_then(|block| block.borrow().has_instruction(ir)))
    }

    pub fn new_ref(
        manager: Rc<RefCell<InstructionManager>>,
        prev_block: Option<BlockRef>,
    ) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(BasicBlock::new(manager, prev_block)))
    }

    pub fn first_instr_id(&mut self) -> usize {
        self.instructions
            .first()
            .map(|(i, _)| *i)
            .unwrap_or_else(|| self.add_empty_instruction())
    }

    pub fn add_block_fall_through(&mut self, self_ref: BlockRef) -> BlockRef {
        let block = BasicBlock::new_ref(self.manager.clone(), Some(self_ref));
        self.fall_through = Some(block.clone());
        block
    }

    pub fn get_mut_ir_at_id(&mut self, idx: usize) -> &mut IR {
        &mut self
            .instructions
            .iter_mut()
            .find(|(i, _)| *i == idx)
            .unwrap()
            .1
    }

    pub fn get_last_child_from_block(&self) -> Option<BlockRef> {
        self._get_last_child_from_block(None, &mut HashSet::new())
    }

    pub fn get_strictly_increasing_last_child_from_block(&self) -> Option<BlockRef> {
        self._get_strictly_increasing_last_child_from_block(None, &mut HashSet::new())
    }

    fn _get_strictly_increasing_last_child_from_block(
        &self,
        self_ref: Option<BlockRef>,
        seen_blocks: &mut HashSet<usize>,
    ) -> Option<BlockRef> {
        if seen_blocks.contains(&self.block_id) {
            return None;
        }
        seen_blocks.insert(self.block_id);

        let mut fall_block = None;
        if let Some(fall) = self.fall_through.clone() {
            if fall.borrow().block_id > self.block_id {
                fall_block = Some(fall.clone());
            }
        }

        let last_fall_child = match fall_block {
            Some(fall) => fall
                .borrow()
                ._get_strictly_increasing_last_child_from_block(Some(fall.clone()), seen_blocks),
            None => None,
        };

        let mut branch_block = None;
        if let Some(branch) = self.branch.clone() {
            if branch.borrow().block_id > self.block_id {
                branch_block = Some(branch.clone());
            }
        }

        let last_branch_child = match branch_block {
            Some(branch) => branch
                .borrow()
                ._get_strictly_increasing_last_child_from_block(Some(branch.clone()), seen_blocks),
            None => None,
        };

        match (last_fall_child, last_branch_child) {
            (Some(fall), Some(branch)) => {
                if fall.borrow().block_id > branch.borrow().block_id {
                    Some(fall)
                } else {
                    Some(branch)
                }
            }
            (Some(fall), None) => Some(fall),
            (None, Some(branch)) => Some(branch),
            (None, None) => self_ref,
        }
    }

    fn _get_last_child_from_block(
        &self,
        self_ref: Option<BlockRef>,
        seen_blocks: &mut HashSet<usize>,
    ) -> Option<BlockRef> {
        if seen_blocks.contains(&self.block_id) {
            return None;
        }
        seen_blocks.insert(self.block_id);
        // If fall side, get last child from fall
        let mut fall_block = None;
        if let Some(fall) = self.fall_through.clone() {
            fall_block = Some(fall.clone());
        }

        let last_fall_child = match fall_block {
            Some(fall) => fall
                .borrow()
                ._get_last_child_from_block(Some(fall.clone()), seen_blocks),
            None => None,
        };

        let mut branch_block = None;
        if let Some(branch) = self.branch.clone() {
            branch_block = Some(branch.clone());
        }

        let last_branch_child = match branch_block {
            Some(branch) => branch
                .borrow()
                ._get_last_child_from_block(Some(branch.clone()), seen_blocks),
            None => None,
        };

        // Compare last fall child and last branch child, return the one with the highest block ID
        match (last_fall_child, last_branch_child) {
            (Some(fall), Some(branch)) => {
                if fall.borrow().block_id > branch.borrow().block_id {
                    Some(fall)
                } else {
                    Some(branch)
                }
            }
            (Some(fall), None) => Some(fall),
            (None, Some(branch)) => Some(branch),
            (None, None) => self_ref,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstructionManager {
    pub instruction_counter: usize,
    block_counter: usize,
    enable_cse: bool,
    ident_table: HashMap<usize, String>,
}

impl InstructionManager {
    pub fn get_next_instruction_id(&mut self) -> usize {
        self.instruction_counter += 1;
        self.instruction_counter
    }

    pub fn get_next_block_id(&mut self) -> usize {
        let id = self.block_counter;
        self.block_counter += 1;
        id
    }

    pub fn get_current_instr_idx(&self) -> usize {
        self.instruction_counter
    }

    pub fn is_cse_enabled(&self) -> bool {
        self.enable_cse
    }
}

#[derive(Debug, Clone)]
pub struct BlockManager {
    pub first_block: BlockRef,

    pub instr_manager: Rc<RefCell<InstructionManager>>,
}

impl BlockManager {
    pub fn new(enable_cse: bool, ident_table: HashMap<usize, String>) -> BlockManager {
        let instr_manager = InstructionManager {
            instruction_counter: 0,
            block_counter: 0,
            enable_cse,
            ident_table,
        };
        let instr_manager_ref = Rc::new(RefCell::new(instr_manager));

        // Remove first empty instruction, so it doesn't take instr id 0
        // manager.first_block.borrow_mut().instructions.remove(0);
        // manager.instr_manager.borrow_mut().instruction_counter -= 1;

        // manager.constant_block.fall_through = Some(Rc::new(manager.first_block));

        BlockManager {
            first_block: BasicBlock::new_ref(instr_manager_ref.clone(), None),
            instr_manager: instr_manager_ref,
        }
    }

    // pub fn insert_instruction(&mut self, block: &mut BasicBlock, ir: IR) {
    //     block.instructions.push((self.assignment_idx, ir));
    // }

    pub fn add_constant(&mut self, val: i32) -> usize {
        // Check if the constant already exists
        for (idx, ir) in self.first_block.borrow_mut().instructions.iter() {
            if let IR::Const(x) = ir {
                if *x == val {
                    return *idx;
                }
            }
        }
        self.first_block
            .borrow_mut()
            .add_instruction(IR::Const(val))
    }
}

pub fn get_block_fall_through_ref(block: BlockRef) -> Option<BlockRef> {
    let mut fall_through = None;
    if let Some(fall) = block.borrow().fall_through.clone() {
        fall_through = Some(fall);
    }
    fall_through
}

pub fn get_block_branch_ref(block: BlockRef) -> Option<BlockRef> {
    let mut branch_block = None;
    if let Some(branch) = block.borrow().branch.clone() {
        branch_block = Some(branch);
    }
    branch_block
}
