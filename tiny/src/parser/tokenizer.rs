use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt::format;

use super::error::SyntaxError;
use super::file_reader::FileReader;
use super::node::Integer;
use super::token::Token;

pub struct Tokenizer {
    pub reader: FileReader,
    next: Option<Token>,
    pub last_tok_start: usize,
    pub last_tok_end: usize,
    pub ident_table: HashMap<String, usize>,
}

fn is_whitespace(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n'
}

pub const INPUT_NUM: usize = 0;
pub const OUTPUT_NUM: usize = 1;
pub const OUTPUT_NEWLINE: usize = 2;

impl Tokenizer {
    pub fn new(reader: FileReader) -> Self {
        let mut ident_table = HashMap::new();

        ident_table.insert("InputNum".to_string(), INPUT_NUM);
        ident_table.insert("OutputNum".to_string(), OUTPUT_NUM);
        ident_table.insert("OutputNewLine".to_string(), OUTPUT_NEWLINE);

        Tokenizer {
            reader,
            next: None,
            last_tok_start: 0,
            last_tok_end: 0,
            ident_table,
        }
    }

    fn get_next_tok_char(&mut self) -> char {
        let mut c = self.reader.next_char();
        while c == ' ' || c == '\t' || c == '\n' {
            c = self.reader.next_char();
        }
        c
    }

    pub fn preview_next_char(&mut self) -> char {
        let c = self.get_next_tok_char();
        self.reader.rewind_once();
        c
    }

    fn match_str(&mut self, s: &str) -> bool {
        let mut i = 0;
        for c in s.chars() {
            i += 1;
            if c != self.reader.next_char() {
                self.reader.rewind_n(i);
                return false;
            }
        }
        true
    }

    pub fn get_identifier(&mut self) -> usize {
        let mut s = String::new();

        let mut c = self.reader.next_char();
        while !self.reader.is_eof() && is_whitespace(c) {
            c = self.reader.next_char();
        }

        if self.reader.is_eof() {
            panic!("Wanted identifier, but found EOF");
        } else {
            while ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || ('0' <= c && c <= '9') {
                s.push(c);
                c = self.reader.next_char();
            }
            self.reader.rewind_once();
        }
        self.str_to_ident(s)
    }

    pub fn get_number(&mut self) -> Integer {
        let mut num: i32 = 0;

        let mut c = self.reader.next_char();
        while !self.reader.is_eof() && is_whitespace(c) {
            c = self.reader.next_char();
        }

        if self.reader.is_eof() {
            panic!("Wanted identifier, but found EOF");
        } else {
            while '0' <= c && c <= '9' {
                num = num * 10 + (c.to_digit(10).unwrap()) as i32;
                c = self.reader.next_char();
            }
            self.reader.rewind_once();
        }
        num
    }

    pub fn preview_next(&mut self) -> Token {
        if self.next.is_none() {
            self.next = Some(self.get_next().unwrap());
        }
        self.next.as_ref().unwrap().clone()
    }

    pub fn get_next(&mut self) -> Result<Token, SyntaxError> {
        match self.next.as_ref() {
            Some(t) => {
                let tok = t.clone();
                self.next = None;
                return Ok(tok);
            }
            _ => (),
        }

        let mut c = self.reader.next_char();
        while !self.reader.is_eof() && is_whitespace(c) {
            c = self.reader.next_char();
        }

        self.last_tok_start = self.reader.get_line_position() - 1;

        if self.reader.is_eof() {
            return Ok(Token::EOF);
        } else {
            let tok = match c {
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
                        Ok(self.match_remaining_to_identifier('l'.into()))
                    }
                }
                'c' => {
                    if self.match_str("all") {
                        Ok(Token::Call)
                    } else {
                        Ok(self.match_remaining_to_identifier('c'.into()))
                    }
                }
                'f' => {
                    c = self.reader.next_char();
                    if c == 'u' {
                        if self.match_str("nction") {
                            Ok(Token::Function)
                        } else {
                            Ok(self.match_remaining_to_identifier("fu".into()))
                        }
                    } else {
                        if c == 'i' {
                            Ok(Token::Fi)
                        } else {
                            Ok(self.match_remaining_to_identifier(format!("f{}", c)))
                        }
                    }
                }
                'r' => {
                    if self.match_str("eturn") {
                        Ok(Token::Return)
                    } else {
                        Ok(self.match_remaining_to_identifier('r'.into()))
                    }
                }
                'v' => {
                    c = self.reader.next_char();
                    if c == 'a' {
                        if self.match_str("r") {
                            Ok(Token::Var)
                        } else {
                            Ok(self.match_remaining_to_identifier("va".into()))
                        }
                    } else if c == 'o' {
                        if self.match_str("id") {
                            Ok(Token::Var)
                        } else {
                            Ok(self.match_remaining_to_identifier("vo".into()))
                        }
                    } else {
                        Ok(self.match_remaining_to_identifier('v'.into()))
                    }
                }
                'm' => {
                    if self.match_str("ain") {
                        Ok(Token::Main)
                    } else {
                        Ok(self.match_remaining_to_identifier('m'.into()))
                    }
                }
                'i' => {
                    if self.match_str("f") {
                        Ok(Token::If)
                    } else {
                        Ok(self.match_remaining_to_identifier('i'.into()))
                    }
                }
                't' => {
                    if self.match_str("hen") {
                        Ok(Token::Then)
                    } else {
                        Ok(self.match_remaining_to_identifier('t'.into()))
                    }
                }
                'e' => {
                    if self.match_str("lse") {
                        Ok(Token::Else)
                    } else {
                        Ok(self.match_remaining_to_identifier('e'.into()))
                    }
                }
                'w' => {
                    if self.match_str("hile") {
                        Ok(Token::While)
                    } else {
                        Ok(self.match_remaining_to_identifier('w'.into()))
                    }
                }
                'd' => {
                    if self.match_str("o") {
                        Ok(Token::Do)
                    } else {
                        Ok(self.match_remaining_to_identifier('d'.into()))
                    }
                }
                'o' => {
                    if self.match_str("d") {
                        Ok(Token::Od)
                    } else {
                        Ok(self.match_remaining_to_identifier('o'.into()))
                    }
                }
                '(' => Ok(Token::LParen),
                ')' => Ok(Token::RParen),
                '{' => Ok(Token::LCurly),
                '}' => Ok(Token::RCurly),
                ';' => Ok(Token::Semicolon),
                ',' => Ok(Token::Comma),
                '.' => Ok(Token::Period),
                _ => {
                    if ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') {
                        Ok(self.match_remaining_to_identifier(c.into()))
                    } else if '0' <= c && c <= '9' {
                        self.reader.rewind_once();
                        Ok(self.match_number())
                    } else {
                        panic!("Unknown token for char '{}'", c);
                    }
                }
            };
            self.last_tok_end = self.reader.get_line_position();
            tok
        }
    }

    pub fn str_to_ident(&mut self, s: String) -> usize {
        let id = self.ident_table.get(&s);
        match id {
            Some(&id) => id,
            None => {
                let id = self.ident_table.len();
                self.ident_table.insert(s, id);
                id
            }
        }
    }

    pub fn get_ident(&self, id: usize) -> &str {
        self.ident_table
            .iter()
            .find(|&(_, &v)| v == id)
            .map(|(k, _)| k.as_str())
            .unwrap()
    }

    fn match_remaining_to_identifier(&mut self, mut s: String) -> Token {
        let mut c = self.reader.next_char();
        while ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || ('0' <= c && c <= '9') {
            s.push(c);
            c = self.reader.next_char();
        }
        self.reader.rewind_once();
        Token::Identifier(self.str_to_ident(s))
    }

    fn match_number(&mut self) -> Token {
        let mut num: Integer = 0;

        let mut c = self.reader.next_char();
        while '0' <= c && c <= '9' {
            num = num * 10 + (c as Integer - '0' as Integer);
            c = self.reader.next_char();
        }
        self.reader.rewind_once();
        Token::Number(num)
    }
}
