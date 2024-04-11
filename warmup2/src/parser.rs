use crate::context::Context;

fn identifier(input: &mut Context) -> String {
    let mut result = String::new();

    if 'a' <= input.curr() && input.curr() <= 'z' {
        result.push(input.curr());
        input.next();

        while ('a' <= input.curr() && input.curr() <= 'z')
            || ('0' <= input.curr() && input.curr() <= '9')
        {
            result.push(input.curr());
            input.next();
        }
    } else {
        panic!("syntax error, expected identifier starting with chars a to z")
    }

    result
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
    if 'a' <= input.curr() && input.curr() <= 'z' {
        let var_ident = identifier(input);
        return input
            .value_of_var(&var_ident)
            .expect(format!("Variable {} is not defined", var_ident).as_str());
    } else if '0' <= input.curr() && input.curr() <= '9' {
        return number(input);
    } else if input.curr() == '(' {
        input.next();
        let result = expression(input);
        input.match_char(')').expect("syntax error");
        result
    } else {
        panic!(
            "syntax error, got '{}' but expected variable, number, or expression",
            input.curr()
        );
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

pub fn computation(input: &mut Context) {
    input.match_str("computation");
    // Match var 0 or more times

    while (input.curr() != '.') {
        // Case of var
        if (input.curr() == 'v') {
            input.match_str("var");

            let var = identifier(input);
            input.match_str("<-");
            let val = expression(input);

            input.define_var(var, val);
        } else {
            // Expression
            let result = expression(input);
            input.print(format!("{}\n", result));
        }

        if input.curr() != '.' {
            input.match_char(';').unwrap();
        }
    }

    input.match_char('.').expect("syntax error, expected '.'");
}
