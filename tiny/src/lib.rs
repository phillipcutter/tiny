pub mod codegen;
pub mod ir;
pub mod parser;
pub mod register_allocation;

use crate::{
    codegen::arm64::gen::GenContext,
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
    register_allocation::allocator::Allocator,
};

fn main() {}
