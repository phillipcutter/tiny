use super::token::Token;
use super::tokenizer::Tokenizer;
use crate::ir::ir::IR;

pub struct Parser {
    tokenizer: Tokenizer,
}

impl Parser {
    pub fn new(tokenizer: Tokenizer) -> Self {
        Parser { tokenizer }
    }

    fn expect_token(&mut self, token: Token) {
        let t = self.tokenizer.get_next().unwrap();
        if !matches!(t, token) {
            panic!("Expected token '{:#?}', but got '{:#?}'", token, t);
        }
    }

    pub fn computation(&mut self) -> IR {
        self.expect_token(Token::Main);

        // Variable declarations

        // User-defined function declarations

        // Main function declaration
    }
}
