use super::node::Expression;
use super::node::FunctionDeclaration;
use super::node::MainFunc;
use super::node::Relation;
use super::node::ReturnType;
use super::node::Term;
use super::node::VarDeclaration;
use super::token::ExpressionToken;
use super::token::RelationToken;
use super::token::Token;
use super::tokenizer::Tokenizer;
use super::verify::verify_program;
use crate::parser::node::Statement;

pub struct Parser {
    pub tokenizer: Tokenizer,
    strict_mode: bool,
}

impl Parser {
    pub fn new(tokenizer: Tokenizer, strict_mode: bool) -> Self {
        Parser {
            tokenizer,
            strict_mode,
        }
    }

    fn expect_next_token(&mut self, token: Token) {
        let t = self.tokenizer.get_next().unwrap();
        self.expect_token_eq(t, token);
    }

    fn expect_token_eq(&mut self, t: Token, token: Token) {
        if t != token {
            self.tokenizer.error(&format!(
                "Expected token '{:#?}', but got '{:#?}'",
                token, t
            ));
        }
    }

    fn parse_var_declarations(&mut self) -> Vec<VarDeclaration> {
        let mut vars: Vec<VarDeclaration> = vec![];
        if self.tokenizer.preview_next() == Token::Var {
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
        }
        vars
    }

    pub fn computation(&mut self) -> MainFunc {
        self.expect_next_token(Token::Main);

        // Variable declarations
        let vars = self.parse_var_declarations();

        // User-defined function declarations
        let mut functions: Vec<FunctionDeclaration> = vec![];
        while self.tokenizer.preview_next() != Token::LCurly {
            // If next token is void, type is void
            let return_type = match self.tokenizer.preview_next() {
                Token::Void => {
                    self.tokenizer.get_next().unwrap(); // Consume
                    ReturnType::Void
                }
                _ => ReturnType::Integer,
            };

            self.expect_next_token(Token::Function);

            let function_identifier = self.tokenizer.get_identifier();

            self.expect_next_token(Token::LParen);

            let mut args: Vec<VarDeclaration> = vec![];
            while self.tokenizer.preview_next() != Token::RParen {
                if !args.is_empty() {
                    self.expect_next_token(Token::Comma);
                }
                args.push(VarDeclaration {
                    name: self.tokenizer.get_identifier(),
                });
            }
            self.expect_next_token(Token::RParen);
            self.expect_next_token(Token::Semicolon);

            // Parse variables
            let func_vars = self.parse_var_declarations();

            // Parse body
            self.expect_next_token(Token::LCurly);
            let mut body_statements = self.statement_list(&[Token::RCurly]);

            // If the main block doesn't have a return statement, add one
            let mut has_return = false;
            for statement in &body_statements {
                if let Statement::ReturnStatement(_) = statement {
                    has_return = true;
                    break;
                }
            }

            if !has_return {
                body_statements.push(Statement::ReturnStatement(None));
            }

            self.expect_next_token(Token::RCurly);
            self.expect_next_token(Token::Semicolon);

            functions.push(FunctionDeclaration {
                name: function_identifier,
                return_type,
                args,
                variables: func_vars,
                statements: body_statements,
                builtin: false,
            });
        }

        // Main function declaration
        self.expect_next_token(Token::LCurly);

        let statements = self.statement_list(&[Token::RCurly]);

        let mut main = MainFunc {
            global_vars: vars,
            functions,
            statements,
            ident_to_var: self
                .tokenizer
                .ident_table
                .iter()
                .map(|(k, v)| (v.clone(), k.clone()))
                .collect(),
        };

        main.add_builtin_funcs();

        verify_program(&main);

        main
    }

    fn statement_list(&mut self, end_tokens: &[Token]) -> Vec<Statement> {
        let mut statements: Vec<Statement> = vec![];
        let mut t = self.tokenizer.preview_next();
        let mut need_semicolon = true;
        while !end_tokens.contains(&t) {
            need_semicolon = true;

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
                Token::If => {
                    self.tokenizer.get_next().unwrap(); // Consume

                    let relation = self.relation();
                    self.expect_next_token(Token::Then);
                    let if_statements = self.statement_list(&[Token::Else, Token::Fi]);
                    if self.tokenizer.preview_next() == Token::Fi {
                        self.tokenizer.get_next().unwrap(); // Consume

                        statements.push(Statement::IfStatement(relation, if_statements, vec![]))
                    } else if self.tokenizer.preview_next() == Token::Else {
                        self.tokenizer.get_next().unwrap(); // Consume

                        let else_statements = self.statement_list(&[Token::Fi]);

                        self.expect_next_token(Token::Fi);

                        statements.push(Statement::IfStatement(
                            relation,
                            if_statements,
                            else_statements,
                        ))
                    } else {
                        self.tokenizer.error(&format!("Unexpected token {:?}", t));
                    }

                    if !self.strict_mode {
                        need_semicolon = false;
                    }
                }
                Token::While => {
                    self.tokenizer.get_next().unwrap(); // Consume

                    let relation = self.relation();
                    self.expect_next_token(Token::Do);
                    let while_statements = self.statement_list(&[Token::Od]);
                    statements.push(Statement::WhileStatement(relation, while_statements));
                    self.expect_next_token(Token::Od);
                    if !self.strict_mode {
                        need_semicolon = false;
                    }
                }
                Token::RCurly => self.expect_next_token(Token::Period),
                Token::Return => {
                    self.tokenizer.get_next().unwrap(); // Consume

                    if matches!(
                        self.tokenizer.preview_next(),
                        Token::Semicolon | Token::RParen | Token::Fi | Token::Do
                    ) {
                        statements.push(Statement::ReturnStatement(None));
                    } else {
                        statements.push(Statement::ReturnStatement(Some(self.expression())));
                    }
                }
                _ => self.tokenizer.error(&format!("Unexpcted token {:?}", t)),
            }
            // if next token is semicolon, expect, else break
            if self.tokenizer.preview_next() == Token::Semicolon {
                self.expect_next_token(Token::Semicolon);
            } else {
                t = self.tokenizer.preview_next();
                if !end_tokens.contains(&t) {
                    if !need_semicolon {
                        continue;
                    }

                    self.tokenizer
                        .error("Multiple statements must be separated by a semicolon");
                }
                break;
            }
            t = self.tokenizer.preview_next();
        }
        statements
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

            let mut args: Vec<Expression> = vec![];

            // Parse args, if any
            let t = self.tokenizer.preview_next();
            if t == Token::LParen {
                self.tokenizer.get_next().unwrap(); // Consume

                // Get list of arguments
                while self.tokenizer.preview_next() != Token::RParen {
                    if !args.is_empty() {
                        self.expect_next_token(Token::Comma);
                    }
                    args.push(self.expression());
                }
                self.expect_next_token(Token::RParen);
            }

            Expression::FunCall(identifier, args)
        } else if let Token::Identifier(ident) = t {
            self.tokenizer.get_next().unwrap(); // Consume

            Expression::Term(Term::Identifier(ident))
        } else if let Token::Number(num) = t {
            self.tokenizer.get_next().unwrap(); // Consume

            Expression::Term(Term::Number(num))
        } else {
            self.tokenizer.error(&format!("Unexpected token {:?}", t));
        }
    }

    fn term(&mut self) -> Expression {
        let mut left_term = self.factor();

        let mut t = self.tokenizer.preview_next();
        while t == Token::Times || t == Token::Divide {
            self.tokenizer.get_next().unwrap(); // Consume
            if t == Token::Times {
                left_term = Expression::Expression(
                    Box::new(left_term),
                    ExpressionToken::Times,
                    Box::new(self.term()),
                );
            } else if t == Token::Divide {
                left_term = Expression::Expression(
                    Box::new(left_term),
                    ExpressionToken::Divide,
                    Box::new(self.term()),
                );
            }
            t = self.tokenizer.preview_next();
        }
        left_term
    }

    fn expression(&mut self) -> Expression {
        let mut left_term = self.term();

        let mut t = self.tokenizer.preview_next();
        while matches!(t, Token::Add | Token::Subtract | Token::Number(_)) {
            if let Token::Number(num) = t {
                // If the next token is negative, then emit a subtract instead and rewind
                t = Token::Subtract;

                // Number of rewinds = length of number in base 10
                let num_rewind = num.to_string().len();
                self.tokenizer.reader.rewind_n(num_rewind as i32 - 1);
            }

            self.tokenizer.get_next().unwrap(); // Consume
            if t == Token::Add {
                left_term = Expression::Expression(
                    Box::new(left_term),
                    ExpressionToken::Add,
                    Box::new(self.term()),
                );
            } else if t == Token::Subtract {
                left_term = Expression::Expression(
                    Box::new(left_term),
                    ExpressionToken::Subtract,
                    Box::new(self.term()),
                );
            }

            t = self.tokenizer.preview_next();
        }
        left_term
    }

    fn relation(&mut self) -> Relation {
        let left_term = self.expression();

        let op = match self.tokenizer.get_next().unwrap() {
            Token::Equals => RelationToken::Equals,
            Token::NotEquals => RelationToken::NotEquals,
            Token::LessThan => RelationToken::LessThan,
            Token::LessThanEqual => RelationToken::LessThanEqual,
            Token::GreaterThan => RelationToken::GreaterThan,
            Token::GreaterThanEqual => RelationToken::GreaterThanEqual,
            t => self.tokenizer.error(&format!("Unexpected token {:?}", t)),
        };

        let right_term = self.expression();

        Relation {
            left: left_term,
            op,
            right: right_term,
        }
    }
}
