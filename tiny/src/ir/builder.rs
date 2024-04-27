use crate::parser::node::MainFunc;

use super::{basic_block::BlockManager, program_context::ProgramContext};

pub fn build_program_context(main: MainFunc) -> ProgramContext {
    let manager = BlockManager::new();

    // Populate assignment table from MainFunc var declarations

    dbg!(main);

    ProgramContext { main: manager }
}
