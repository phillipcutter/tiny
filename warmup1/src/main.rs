use std::io::{self, BufRead};

#[derive(Debug, Clone)]
struct SyntaxError;

struct Input {
    input: String,
    current_idx: usize,
}

impl Input {
    fn curr(&self) -> char {
        self.input.chars().nth(self.current_idx).unwrap_or('\0')
    }

    fn next(&mut self) {
        self.current_idx = self.current_idx + 1;

        // Skip if whitespace
        while self.curr() == ' ' {
            self.next();
        }
    }

    fn has_next(&self) -> bool {
        self.current_idx < self.input.len()
    }

    fn match_char(&mut self, c: char) -> Result<(), SyntaxError> {
        return if self.curr() == c {
            self.next();
            Ok(())
        } else {
            Err(SyntaxError)
        }
    }
}

fn print(msg: &str) {
    println!("{}", msg);
}

fn error() {
    println!("Syntax error!");
}


fn number(input: &mut Input) -> i32 {
    let mut result;
    if '0' <= input.curr() && input.curr() <= '9' {
        result = input.curr().to_digit(10).expect("can't convert int");
        input.next();
    } else {
        panic!("syntax error, expected number");
    }

    while '0' <= input.curr() && input.curr() <= '9' {
        result = result * 10 + input.curr().to_digit(10).expect("can't convert int");
        input.next();
    }

    return result as i32;
}

fn factor(input: &mut Input) -> i32 {
    if '0' <= input.curr() && input.curr() <= '9' {
        return number(input);
    } else if input.curr() == '(' {
        input.next();
        let result = expression(input);
        input.match_char(')').expect("syntax error");
        result
    } else {
        panic!("syntax error");
    }
}

fn term(input: &mut Input) -> i32 {
    let mut result = factor(input);

    while input.curr() == '*' || input.curr() == '/' {
        if input.curr() == '*' {
            input.next();
            result *= term(input);
        } else if input.curr() == '/' {
            input.next();
            result /= term(input);
        }
    }

    result
}

fn expression(input: &mut Input) -> i32 {
    let mut result = term(input);

    while input.curr() == '+' || input.curr() == '-' {
        if input.curr() == '-' {
            input.next();
            result -= term(input);
        } else if input.curr() == '+' {
            input.next();
            result += term(input);
        }
    }

    result
}

fn computation(input: &mut Input) -> i32 {
    let result = expression(input);
    input.match_char('.').expect("syntax error, expected '.'");
    result
}

fn process_input(mut input: Input) {
    // Consume computation, check for ".", and continue or error

    while input.has_next() {
        let result = computation(&mut input);
        println!("{}", result);
    }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        process_input(Input { input: line.expect("Couldn't parse stdin"), current_idx: 0})
    }
}
