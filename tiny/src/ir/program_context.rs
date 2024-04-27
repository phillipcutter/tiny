use super::basic_block::{BasicBlock, BlockManager};

#[derive(Debug, Clone)]
pub struct ProgramContext {
    // Global top-level basic block (global vars)
    // global: BasicBlock,

    // User-defined functions
    //

    // Main function
    pub main: BlockManager,
}
