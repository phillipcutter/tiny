use std::{collections::HashMap, rc::Rc};

use super::ir::{Op, IR};

#[derive(Debug, Clone)]
pub struct BasicBlock {
    instructions: Vec<(u32, IR)>,
    branch: Option<Box<BasicBlock>>,
    fall_through: Option<Rc<BasicBlock>>,
}

impl BasicBlock {
    pub fn new() -> BasicBlock {
        BasicBlock {
            instructions: vec![],
            branch: None,
            fall_through: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BlockManager {
    constant_block: BasicBlock,
    first_block: BasicBlock,

    assignment_idx: u32,
    var_assignments: HashMap<u32, u32>,
}

impl BlockManager {
    pub fn new() -> BlockManager {
        let mut manager = BlockManager {
            constant_block: BasicBlock::new(),
            first_block: BasicBlock::new(),
            assignment_idx: 1,
            var_assignments: HashMap::new(),
        };

        manager.constant_block.instructions.push((
            manager.assignment_idx,
            IR {
                op: Op::Const,
                x: 0,
                y: 0,
            },
        ));
        manager.assignment_idx += 1;

        manager
    }

    pub fn insert_instruction(&mut self, block: &mut BasicBlock, ir: IR) {
        block.instructions.push((self.assignment_idx, ir));
        self.assignment_idx += 1;
    }
}
