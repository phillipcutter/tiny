#![allow(unused)] // TODO remove this

use std::process::Command;

use crate::{
    codegen::arm64::gen::GenContext,
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
    register_allocation::allocator::Allocator,
};

pub mod codegen;
pub mod ir;
pub mod parser;
pub mod register_allocation;

static PRINT_DOM_LABELS: bool = false;
static COMPILER_CSE: bool = true;

pub fn main() {
    println!("tiny compiler v0.01 by Phillip Cutter");
    println!("");
    // let filename = "basic";
    // Get filename from sys.argv[1]
    let filename = std::env::args().nth(1).unwrap_or("spilling".to_string());
    // .expect("Expected filename as first argument");

    let reader = FileReader::new(format!("./tests/programs/{}.tiny", filename).into());
    let mut tokenizer = Tokenizer::new(reader);
    let main;
    {
        let mut parser = Parser::new(tokenizer);

        main = parser.computation();
        tokenizer = parser.tokenizer;
    }

    // println!("\nMain func AST:");
    // dbg!(main.clone());

    let mut builder = IrBuilder::new(COMPILER_CSE, Some(tokenizer.ident_table.clone()));

    let ctx = builder.build_program_context(main);
    // println!("\nIR program context:");
    // dbg!(ctx.clone());

    let mut graph = Graph::new(PRINT_DOM_LABELS, Some(tokenizer));

    // dbg!(&ctx);

    graph.load_program(&ctx);

    let res = graph.build();

    // println!("\nGraph:");
    // println!("{}", res);

    // Write to file
    use std::fs::File;
    use std::io::Write;
    let mut graph_file = File::create("./test/graph.dot").unwrap();
    graph_file.write_all(res.as_bytes()).unwrap();

    let graph_filename = format!("./test/graph/{}.dot", filename);
    let path = std::path::Path::new(&graph_filename);
    let prefix = path.parent().unwrap();
    std::fs::create_dir_all(prefix).unwrap();

    let mut graph_test_output = File::create(&graph_filename).unwrap();
    graph_test_output.write_all(res.as_bytes()).unwrap();

    println!("Graph written to {}", graph_filename);

    println!("Allocating registers...");

    let mut allocator = Allocator::new(3);

    let alloc_result = allocator.allocate(&ctx);

    dbg!(&alloc_result);
    // panic!("Intentional stop");

    // If max register is > 16, panic
    if alloc_result
        .assignments
        .clone()
        .iter()
        .map(|(_, reg)| *reg)
        .max()
        .unwrap()
        > 32
    {
        panic!("Register allocation failed, max register > 16");
    }

    let mut gen = GenContext::new(alloc_result);

    let res = gen.gen(&ctx);

    // Print out asm
    // println!("{}", res);

    // Write to file
    let asm_filename = format!("./test/asm/{}.s", filename);
    let path = std::path::Path::new(&asm_filename);
    let prefix = path.parent().unwrap();
    std::fs::create_dir_all(prefix).unwrap();

    let mut asm_output = File::create(&asm_filename).unwrap();
    asm_output.write_all(res.as_bytes()).unwrap();

    // Also write to test/out.s
    let mut asm_output = File::create("./test/out.s").unwrap();
    asm_output.write_all(res.as_bytes()).unwrap();

    // Cd into test and run `make` to compile the asm
    println!("ASM written to {}", asm_filename);
    println!("ASM written to ./test/out.s");
    println!("\nCompiling asm...");

    let res = Command::new("make")
        .current_dir("./test")
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .output()
        .expect("failed to compile asm");

    // If compilation failed, print error
    if !res.status.success() {
        println!("Compilation failed");
        return;
    }

    println!("\nRunning compiled binary...");

    // Run the compiled binary, stream stdout/stdin/stderr to parent process
    let output = Command::new("./test/out")
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .output()
        .expect("failed to execute process");
}
