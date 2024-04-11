use std::io::{self, BufRead};

#[derive(Debug, Clone)]
struct SyntaxError;

struct Context {
    input: String,
    current_idx: usize,
    output: String,
}

impl Context {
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
        };
    }
}

fn print(msg: String, context: &mut Context) {
    context.output.push_str(&msg);
}

fn number(input: &mut Context) -> i32 {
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

fn factor(input: &mut Context) -> i32 {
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

fn term(input: &mut Context) -> i32 {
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

fn expression(input: &mut Context) -> i32 {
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

fn computation(input: &mut Context) -> i32 {
    let result = expression(input);
    input.match_char('.').expect("syntax error, expected '.'");
    result
}

fn process_input(input: &mut Context) {
    // Consume computation, check for ".", and continue or error

    while input.has_next() {
        let result = computation(input);
        print(format!("{}\n", result), input);
    }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let mut ctx = Context {
            input: line.expect("Couldn't parse stdin"),
            current_idx: 0,
            output: "".to_string(),
        };
        process_input(&mut ctx);
        print!("{}", ctx.output);
    }
}

#[cfg(test)]
mod tests {
    use crate::{process_input, Context};

    const TESTS: &'static [(&str, &str)] = &[
        ("1+1.", "2\n"),
        ("4+4/2-(1+0-1).", "6\n"),
        ("1+1.4+4/2-(1+0-1).", "2\n6\n"),
        ("1 +2 *(3+4) . 7 * 6 .", "15\n42\n"),
    ];

    #[test]
    fn test_inputs() {
        for (input, output) in TESTS {
            let mut ctx = Context {
                input: input.to_string(),
                current_idx: 0,
                output: "".to_string(),
            };
            process_input(&mut ctx);
            assert_eq!(ctx.output, *output);
        }
    }
}
