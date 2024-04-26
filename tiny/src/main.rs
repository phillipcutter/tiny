use crate::parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer};

mod ir;
mod parser;

fn main() {
    println!("alki v0.01 by Phillip Cutter");
    println!("");
    let reader = FileReader::new("./test.alki".into());
    let tokenizer = Tokenizer::new(reader);
    let mut parser = Parser::new(tokenizer);

    parser.computation();
}
