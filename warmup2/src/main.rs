use std::io::{self, BufRead, Write};

mod context;
mod parser;

fn process_input(input: &mut context::Context) {
    // Consume computation, check for ".", and continue or error
    while input.has_next() {
        parser::computation(input);
    }
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let mut ctx = context::Context::new(line.expect("Couldn't parse stdin"));
        process_input(&mut ctx);
        print!("{}", ctx.output);
        io::stdout().flush().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use crate::{context, process_input};

    const TESTS: &'static [(&str, &str)] = &[
        ("computation 1+1.", "2\n"),
        ("computation 4+4/2-(1+0-1).", "6\n"),
        ("computation 1+1.computation 4+4/2-(1+0-1).", "2\n6\n"),
        ("computation 1 +2 *(3+4) . computation 7 * 6 .", "15\n42\n"),
        (
            "computation
            var i <- 1;
            var b <- 2*2;
            i + b.",
            "5\n",
        ),
        (
            "computation var i <- 2 * 3; var abracadabra <- 7; (((abracadabra * i))); i - 5 - 1 .",
            "42\n0\n",
        ),
        (
            "computation
            var i <- 1;
            var b <- 2*2;
            i + b;
            var x <- b + i / 2;
            x * b * 4.",
            "5\n64\n",
        ),
    ];

    #[test]
    fn test_inputs() {
        for (input, output) in TESTS {
            let mut ctx = context::Context::new(input.to_string());
            println!(
                "{} should result in {}",
                input,
                output.replace("\n", ", ").strip_suffix(", ").unwrap()
            );
            process_input(&mut ctx);
            assert_eq!(ctx.output, *output);
        }
    }
}
