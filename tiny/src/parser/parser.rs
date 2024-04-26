use std::borrow::Borrow;

use super::node::Expression;
use super::node::MainFunc;
use super::node::Term;
use super::node::VarDeclaration;
use super::token::ExpressionToken;
use super::token::Token;
use super::tokenizer::Tokenizer;
use crate::ir::ir::IR;
use crate::parser::node::Statement;

pub struct Parser {
    tokenizer: Tokenizer,
}

impl Parser {
    pub fn new(tokenizer: Tokenizer) -> Self {
        Parser { tokenizer }
    }

    fn expect_next_token(&mut self, token: Token) {
        let t = self.tokenizer.get_next().unwrap();
        self.expect_token_eq(t, token);
    }

    fn expect_token_eq(&mut self, t: Token, token: Token) {
        if t != token {
            panic!("Expected token '{:#?}', but got '{:#?}'", token, t);
        }
    }

    pub fn computation(&mut self) -> MainFunc {
        self.expect_next_token(Token::Main);

        // Variable declarations
        let mut vars: Vec<VarDeclaration> = vec![];
        self.expect_next_token(Token::Var);

        let identifier = self.tokenizer.get_identifier();
        vars.push(VarDeclaration { name: identifier });

        let mut t = self.tokenizer.get_next().unwrap();
        while matches!(t, Token::Comma) {
            let identifier = self.tokenizer.get_identifier();
            vars.push(VarDeclaration { name: identifier });

            t = self.tokenizer.get_next().unwrap();
        }
        self.expect_token_eq(t, Token::Semicolon);

        // User-defined function declarations
        // TODO later

        // Main function declaration
        let mut statements: Vec<Statement> = vec![];
        self.expect_next_token(Token::LCurly);
        while self.tokenizer.preview_next() != Token::RCurly {
            t = self.tokenizer.preview_next();
            match t {
                Token::Let => {
                    self.tokenizer.get_next().unwrap(); // Consume
                    let identifier = self.tokenizer.get_identifier();
                    self.expect_next_token(Token::AssignArrow);
                    let expression = self.expression();
                    statements.push(Statement::Assignment(identifier, expression));
                }
                Token::Call => {
                    // self.factor will find a function call here
                    statements.push(Statement::StatementExpr(self.factor()));
                }
                Token::RCurly => self.expect_next_token(Token::Period),
                _ => panic!("Unexpcted token {:?}", t),
            }
            self.expect_next_token(Token::Semicolon);
        }

        dbg!(MainFunc {
            global_vars: vars,
            statements: statements,
        })
    }

    fn factor(&mut self) -> Expression {
        let t = self.tokenizer.preview_next();

        if t == Token::LParen {
            self.tokenizer.get_next().unwrap(); // Consume
            let expr = self.expression();
            self.expect_next_token(Token::RParen);
            expr
        } else if t == Token::Call {
            self.tokenizer.get_next().unwrap(); // Consume

            let identifier = self.tokenizer.get_identifier();
            self.expect_next_token(Token::LParen);

            // Get list of arguments
            let mut args: Vec<Expression> = vec![];
            while self.tokenizer.preview_next() != Token::RParen {
                if !args.is_empty() {
                    self.expect_next_token(Token::Comma);
                }
                args.push(self.expression());
            }
            self.expect_next_token(Token::RParen);

            Expression::FunCall(identifier, args)
        } else if let Token::Identifier(ident) = t {
            self.tokenizer.get_next().unwrap(); // Consume

            Expression::Term(Term::Identifier(ident))
        } else if let Token::Number(num) = t {
            self.tokenizer.get_next().unwrap(); // Consume

            Expression::Term(Term::Number(num))
        } else {
            panic!("Unexpected token {:?}", t);
        }
    }

    fn term(&mut self) -> Expression {
        let left_term = self.factor();

        let t = self.tokenizer.preview_next();
        if t == Token::Times {
            self.tokenizer.get_next().unwrap(); // Consume
            Expression::Expression(
                Box::new(left_term),
                ExpressionToken::Times,
                Box::new(self.term()),
            )
        } else if t == Token::Divide {
            self.tokenizer.get_next().unwrap(); // Consume
            Expression::Expression(
                Box::new(left_term),
                ExpressionToken::Divide,
                Box::new(self.term()),
            )
        } else {
            left_term
        }
    }

    fn expression(&mut self) -> Expression {
        let left_term = self.term();

        let t = self.tokenizer.preview_next();
        if t == Token::Add {
            self.tokenizer.get_next().unwrap(); // Consume
            Expression::Expression(
                Box::new(left_term),
                ExpressionToken::Add,
                Box::new(self.term()),
            )
        } else if t == Token::Subtract {
            self.tokenizer.get_next().unwrap(); // Consume
            Expression::Expression(
                Box::new(left_term),
                ExpressionToken::Subtract,
                Box::new(self.term()),
            )
        } else {
            left_term
        }
    }
}
