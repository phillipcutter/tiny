use crate::{
    ir::{builder::build_program_context, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
};

mod ir;
mod parser;

fn main() {
    println!("alki v0.01 by Phillip Cutter");
    println!("");
    let reader = FileReader::new("./test.alki".into());
    let tokenizer = Tokenizer::new(reader);
    let mut parser = Parser::new(tokenizer);

    let main = parser.computation();

    let ctx = build_program_context(main);
    // dbg!(ctx);

    let mut graph = Graph::new();

    graph.load_program(&ctx);

    println!("{}", graph.build());
}
