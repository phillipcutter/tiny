use crate::{
    ir::{builder::IrBuilder, visualization::graph::Graph},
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

    let mut builder = IrBuilder::new();

    let ctx = builder.build_program_context(main);
    // dbg!(ctx);

    let mut graph = Graph::new();

    dbg!(&ctx);

    graph.load_program(&ctx);

    let res = graph.build();

    println!("{}", res);

    // Write to file
    use std::fs::File;
    use std::io::Write;
    let mut file = File::create("graph.dot").unwrap();
    file.write_all(res.as_bytes()).unwrap();
}
