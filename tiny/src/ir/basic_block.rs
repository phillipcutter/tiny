use std::{cell::RefCell, collections::HashMap, rc::Rc};

use super::ir::{Op, IR};

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub instructions: Vec<(usize, IR)>,
    pub branch: Option<Box<BasicBlock>>,
    pub fall_through: Option<Rc<RefCell<BasicBlock>>>,
}

impl BasicBlock {
    pub fn new() -> BasicBlock {
        BasicBlock {
            instructions: vec![],
            branch: None,
            fall_through: None,
        }
    }

    pub fn add_block_fall_through(&mut self) -> Rc<RefCell<BasicBlock>> {
        let block = Rc::new(RefCell::new(BasicBlock::new()));
        self.fall_through = Some(block.clone());
        block
    }
}

#[derive(Debug, Clone)]
pub struct BlockManager {
    pub first_block: BasicBlock,

    var_assignments: HashMap<u32, u32>,
}

impl BlockManager {
    pub fn new() -> BlockManager {
        let mut manager = BlockManager {
            first_block: BasicBlock::new(),
            var_assignments: HashMap::new(),
        };

        // manager.constant_block.fall_through = Some(Rc::new(manager.first_block));

        manager
    }

    // pub fn insert_instruction(&mut self, block: &mut BasicBlock, ir: IR) {
    //     block.instructions.push((self.assignment_idx, ir));
    // }

    pub fn add_constant(&mut self, val: i32) -> usize {
        self.first_block.instructions.push((
            self.first_block.instructions.len() + 1,
            IR {
                op: Op::Const,
                x: val,
                y: 0,
            },
        ));
        self.first_block.instructions.len()
    }

    pub fn add_assignment(&mut self, var: usize, val: usize) {
        self.var_assignments.insert(var as u32, val as u32);
    }
}
