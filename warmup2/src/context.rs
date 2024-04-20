use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SyntaxError;

#[derive(Debug, Clone)]
pub struct RuntimeError;

pub struct Context {
    input: String,
    current_idx: usize,
    pub(crate) output: String,
    variables: HashMap<String, i32>,
}

impl Context {
    pub fn new(input: String) -> Self {
        Context {
            input: input,
            current_idx: 0,
            output: "".to_string(),
            variables: HashMap::new(),
        }
    }

    // Variable functions
    pub fn value_of_var(&self, var: &String) -> Result<i32, RuntimeError> {
        match self.variables.get(var) {
            Some(val) => Ok(*val),
            None => Err(RuntimeError),
        }
    }

    pub fn define_var(&mut self, var: String, val: i32) {
        self.variables.insert(var, val);
    }

    // IO functions
    pub fn curr(&self) -> char {
        self.input.chars().nth(self.current_idx).unwrap_or('\0')
    }

    pub fn next(&mut self) {
        self.current_idx = self.current_idx + 1;

        // Skip if whitespace
        while self.curr() == ' ' || self.curr() == '\n' {
            self.next();
        }
    }

    pub fn has_next(&self) -> bool {
        self.current_idx < self.input.len()
    }

    pub fn match_char(&mut self, c: char) -> Result<(), SyntaxError> {
        return if self.curr() == c {
            self.next();
            Ok(())
        } else {
            Err(SyntaxError)
        };
    }

    pub fn match_str(&mut self, s: &str) {
        let mut found = String::new();

        for i in 0..s.len() {
            found.push(self.curr());

            if self.curr() != s.as_bytes()[i] as char {
                panic!("Expected '{}', got '{}'", s, found);
            }

            // current char is expected
            self.next();
        }
    }

    pub fn print(&mut self, msg: String) {
        self.output.push_str(&msg);
    }
}
