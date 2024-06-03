use super::basic_block::BlockManager;

#[derive(Debug, Clone)]
pub struct ProgramContext {
    // Global top-level basic block (global vars)
    // global: BasicBlock,

    // User-defined functions
    pub functions: Vec<(usize, BlockManager)>,

    // Main function
    pub main: BlockManager,
}
