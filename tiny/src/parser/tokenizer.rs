use std::fmt::format;

use super::error::SyntaxError;
use super::file_reader::FileReader;
use super::token::Token;

pub struct Tokenizer {
    reader: FileReader,
}

fn is_whitespace(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n'
}

impl Tokenizer {
    pub fn new(reader: FileReader) -> Self {
        Tokenizer { reader }
    }

    fn get_next_tok_char(&mut self) -> char {
        let mut c = self.reader.next_char();
        while c == ' ' || c == '\t' || c == '\n' {
            c = self.reader.next_char();
        }
        c
    }

    fn match_str(&mut self, s: &str) -> bool {
        for c in s.chars() {
            if c != self.reader.next_char() {
                return false;
            }
        }
        true
    }

    pub fn get_next(&mut self) -> Result<Token, SyntaxError> {
        let mut c = self.reader.next_char();
        while !self.reader.is_eof() && is_whitespace(c) {
            c = self.reader.next_char();
        }

        if self.reader.is_eof() {
            return Ok(Token::EOF);
        } else {
            match c {
                '=' => {
                    c = self.reader.next_char();
                    if c == '=' {
                        Ok(Token::Equals)
                    } else {
                        Err(SyntaxError('='.into(), c.into()))
                    }
                }
                '!' => {
                    c = self.reader.next_char();
                    if c == '=' {
                        Ok(Token::NotEquals)
                    } else {
                        // If we later support logical not (!not_var), return it here
                        Err(SyntaxError('='.into(), c.into()))
                    }
                }
                '<' => {
                    c = self.reader.next_char();
                    if c == '=' {
                        Ok(Token::LessThanEqual)
                    } else if c == '-' {
                        Ok(Token::AssignArrow)
                    } else if is_whitespace(c) {
                        Ok(Token::LessThan)
                    } else {
                        // Otherwise, treat next char as token and backup
                        self.reader.rewind_once();
                        Ok(Token::LessThan)
                    }
                }
                '>' => {
                    c = self.reader.next_char();
                    if c == '=' {
                        Ok(Token::LessThanEqual)
                    } else if is_whitespace(c) {
                        Ok(Token::LessThan)
                    } else {
                        // Otherwise, treat next char as token and backup
                        self.reader.rewind_once();
                        Ok(Token::LessThan)
                    }
                }
                '*' => Ok(Token::Times),
                '/' => Ok(Token::Divide),
                '+' => Ok(Token::Add),
                '-' => Ok(Token::Subtract),
                'l' => {
                    if self.match_str("et") {
                        Ok(Token::Let)
                    } else {
                        Err(SyntaxError("let".into(), "N/A".into()))
                    }
                }
                'c' => {
                    if self.match_str("all") {
                        Ok(Token::Call)
                    } else {
                        Err(SyntaxError("call".into(), "N/A".into()))
                    }
                }
                'f' => {
                    if self.match_str("unction") {
                        Ok(Token::Function)
                    } else {
                        Err(SyntaxError("function".into(), "N/A".into()))
                    }
                }
                'r' => {
                    if self.match_str("eturn") {
                        Ok(Token::Return)
                    } else {
                        Err(SyntaxError("return".into(), "N/A".into()))
                    }
                }
                'v' => {
                    c = self.reader.next_char();
                    if c == 'a' {
                        if self.match_str("r") {
                            Ok(Token::Var)
                        } else {
                            Err(SyntaxError("var".into(), "N/A".into()))
                        }
                    } else if c == 'o' {
                        if self.match_str("id") {
                            Ok(Token::Var)
                        } else {
                            Err(SyntaxError("void".into(), "N/A".into()))
                        }
                    } else {
                        Err(SyntaxError("void/var".into(), format!("v{}", c)))
                    }
                }
                'm' => {
                    if self.match_str("ain") {
                        Ok(Token::Main)
                    } else {
                        Err(SyntaxError("main".into(), "N/A".into()))
                    }
                }
                'i' => {
                    if self.match_str("f") {
                        Ok(Token::If)
                    } else {
                        Err(SyntaxError("if".into(), "N/A".into()))
                    }
                }
                't' => {
                    if self.match_str("hen") {
                        Ok(Token::Then)
                    } else {
                        Err(SyntaxError("then".into(), "N/A".into()))
                    }
                }
                'e' => {
                    if self.match_str("lse") {
                        Ok(Token::Else)
                    } else {
                        Err(SyntaxError("else".into(), "N/A".into()))
                    }
                }
                'f' => {
                    if self.match_str("i") {
                        Ok(Token::Fi)
                    } else {
                        Err(SyntaxError("fi".into(), "N/A".into()))
                    }
                }
                'w' => {
                    if self.match_str("hile") {
                        Ok(Token::While)
                    } else {
                        Err(SyntaxError("while".into(), "N/A".into()))
                    }
                }
                'd' => {
                    if self.match_str("o") {
                        Ok(Token::Do)
                    } else {
                        Err(SyntaxError("do".into(), "N/A".into()))
                    }
                }
                'o' => {
                    if self.match_str("d") {
                        Ok(Token::Od)
                    } else {
                        Err(SyntaxError("od".into(), "N/A".into()))
                    }
                }
                '(' => Ok(Token::LParen),
                ')' => Ok(Token::RParen),
                '{' => Ok(Token::LCurly),
                '}' => Ok(Token::RCurly),
                ';' => Ok(Token::Semicolon),
                ',' => Ok(Token::Comma),
            }
        }
    }
}
