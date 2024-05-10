use crate::{
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
};

mod ir;
mod parser;

static PRINT_DOM_LABELS: bool = false;
static COMPILER_CSE: bool = true;

fn main() {
    println!("tiny compiler v0.01 by Phillip Cutter");
    println!("");
    let reader = FileReader::new("./loop.tiny".into());
    let mut tokenizer = Tokenizer::new(reader);
    let mut main;
    {
        let mut parser = Parser::new(tokenizer);

        main = parser.computation();
        tokenizer = parser.tokenizer;
    }

    println!("\nMain func AST:");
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
    let mut file = File::create("graph.dot").unwrap();
    file.write_all(res.as_bytes()).unwrap();
}
