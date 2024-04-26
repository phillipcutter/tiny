use super::basic_block::BasicBlock;

pub struct ProgramContext {
    // Global top-level basic block (global vars)
    // global: BasicBlock,

    // User-defined functions
    //

    // Main function
    main: BasicBlock,
}
