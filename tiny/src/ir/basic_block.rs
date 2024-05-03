use std::{cell::RefCell, collections::HashMap, rc::Rc};

use super::ir::{Op, IR};

pub type BlockRef = Rc<RefCell<BasicBlock>>;

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub instructions: Vec<(usize, IR)>,
    pub branch: Option<BlockRef>,
    pub fall_through: Option<BlockRef>,

    pub manager: Rc<RefCell<InstructionManager>>,
    pub block_id: usize,
}

impl BasicBlock {
    pub fn new(manager: Rc<RefCell<InstructionManager>>) -> Self {
        let next_idx = manager.borrow_mut().get_next_instruction_id();
        let block_id = manager.borrow_mut().get_next_block_id();

        let mut block = BasicBlock {
            instructions: vec![],
            branch: None,
            fall_through: None,
            manager,
            block_id,
        };

        block.instructions.push((
            next_idx,
            IR {
                op: Op::Empty,
                x: 0,
                y: 0,
            },
        ));

        block
    }

    pub fn add_instruction(&mut self, ir: IR) -> usize {
        if self.instructions.len() == 1 && self.instructions.first().unwrap().1.op == Op::Empty {
            self.instructions[0] = (self.instructions.first().unwrap().0, ir);
            self.instructions.first().unwrap().0
        } else {
            let next_idx = self.manager.borrow_mut().get_next_instruction_id();
            self.add_instruction_at_id(ir, next_idx);
            next_idx
        }
    }

    pub fn add_instruction_at_id(&mut self, ir: IR, idx: usize) {
        self.instructions.push((idx, ir));
    }

    pub fn new_ref(manager: Rc<RefCell<InstructionManager>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(BasicBlock::new(manager)))
    }

    pub fn first_instr_idx(&self) -> usize {
        self.instructions.first().unwrap().0
    }

    pub fn add_block_fall_through(&mut self) -> BlockRef {
        let block = BasicBlock::new_ref(self.manager.clone());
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
}

#[derive(Debug, Clone)]
pub struct BlockManager {
    pub first_block: BasicBlock,

    var_assignments: HashMap<u32, u32>,
    pub instr_manager: Rc<RefCell<InstructionManager>>,
}

#[derive(Debug, Clone)]
pub struct InstructionManager {
    instruction_counter: usize,
    block_counter: usize,
}

impl InstructionManager {
    pub fn get_next_instruction_id(&mut self) -> usize {
        self.instruction_counter += 1;
        self.instruction_counter
    }

    pub fn get_next_block_id(&mut self) -> usize {
        self.block_counter += 1;
        self.block_counter
    }

    pub fn get_current_instr_idx(&self) -> usize {
        self.instruction_counter
    }
}

impl BlockManager {
    pub fn new() -> BlockManager {
        let instr_manager = InstructionManager {
            instruction_counter: 0,
            block_counter: 0,
        };
        let instr_manager_ref = Rc::new(RefCell::new(instr_manager));

        let mut manager = BlockManager {
            first_block: BasicBlock::new(instr_manager_ref.clone()),
            var_assignments: HashMap::new(),
            instr_manager: instr_manager_ref,
        };

        // manager.constant_block.fall_through = Some(Rc::new(manager.first_block));

        manager
    }

    // pub fn insert_instruction(&mut self, block: &mut BasicBlock, ir: IR) {
    //     block.instructions.push((self.assignment_idx, ir));
    // }

    pub fn add_constant(&mut self, val: i32) -> usize {
        // Check if the constant already exists
        for (idx, ir) in self.first_block.instructions.iter() {
            if ir.op == Op::Const && ir.x == val {
                return *idx;
            }
        }
        self.first_block.add_instruction(IR {
            op: Op::Const,
            x: val,
            y: 0,
        })
    }

    pub fn add_assignment(&mut self, var: usize, val: usize) {
        self.var_assignments.insert(var as u32, val as u32);
    }

    pub fn get_assignment(&self, var: usize) -> Option<usize> {
        self.var_assignments
            .get(&(var as u32))
            .map(|val| *val as usize)
    }

    pub fn get_assignment_panic(&self, var: usize) -> usize {
        self.get_assignment(var).unwrap()
    }
}
