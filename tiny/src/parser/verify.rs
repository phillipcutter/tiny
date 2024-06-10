use super::node::{Expression, FunctionDeclaration, MainFunc, ReturnType, Statement};

pub fn verify_program(program: &MainFunc) {
    dbg!(program);
    // Verify functions return a value if not void, otherwise no return vals
    for func in &program.functions {
        if func.builtin {
            continue;
        }
        verify_func_return(program, &func);
    }

    // Verify functions are all called with correct number of arguments
    for func in &program.functions {
        verify_func_call_in_stmts(program, &func.statements);
    }
    verify_func_call_in_stmts(program, &program.statements);

    // Verify no return in main
    for stmt in &program.statements {
        if let Statement::ReturnStatement(_) = stmt {
            panic!("Unexpected return statement in main function");
        }
    }
}

fn verify_func_return(program: &MainFunc, func: &FunctionDeclaration) {
    // Verify all return statements return proper value
    verify_return_in_stmts(program, &func.statements, func);

    // Ensure return is in outer-level of function
    let mut has_return = false;
    let mut has_extra = false;
    for stmt in &func.statements {
        if has_return {
            has_extra = true;
            break;
        }
        if matches!(stmt, Statement::ReturnStatement(_)) {
            has_return = true;
        }
    }

    // Emit error if not has return and type is not void
    if !has_return && !matches!(func.return_type, ReturnType::Void) {
        panic!(
            "Function {} does not return a value",
            program
                .ident_to_var
                .get(&func.name)
                .unwrap_or(&"<UNKNOWN>".to_string())
        );
    }

    // Emit warning if extra unreachable instructions after return
    if has_extra {
        println!(
            "Warning: Function {} has unreachable instructions after return",
            program
                .ident_to_var
                .get(&func.name)
                .unwrap_or(&"<UNKNOWN>".to_string())
        );
    }
}

fn verify_return_in_stmts(program: &MainFunc, stmts: &Vec<Statement>, func: &FunctionDeclaration) {
    let return_type = &func.return_type;

    for stmt in stmts {
        match stmt {
            Statement::ReturnStatement(expr) => {
                if expr.is_some() && !matches!(return_type, ReturnType::Integer) {
                    // Verify that return type is Integer
                    panic!(
                        "Function {} returned a value, but expected void",
                        program
                            .ident_to_var
                            .get(&func.name)
                            .unwrap_or(&"<UNKNOWN>".to_string())
                    );
                } else if expr.is_none() && !matches!(return_type, ReturnType::Void) {
                    // Verify that return type is Void
                    dbg!(stmt);
                    panic!(
                        "Function {} returned nothing, but expected a value",
                        program
                            .ident_to_var
                            .get(&func.name)
                            .unwrap_or(&"<UNKNOWN>".to_string())
                    );
                }
            }
            Statement::IfStatement(_, if_stmts, else_stmts) => {
                verify_return_in_stmts(program, if_stmts, func);
                verify_return_in_stmts(program, else_stmts, func);
            }
            Statement::WhileStatement(_, while_stmts) => {
                verify_return_in_stmts(program, while_stmts, func);
            }
            _ => {}
        }
    }
}

fn verify_func_call_in_expr(program: &MainFunc, expr: &Expression, used_as_val: bool) {
    match expr {
        Expression::FunCall(name, args) => {
            let num_args = args.len();
            let func = program.get_function(name).expect(
                format!(
                    "Function '{}' was called but not defined",
                    program
                        .ident_to_var
                        .get(name)
                        .unwrap_or(&"<UNKNOWN>".to_string())
                )
                .as_str(),
            );

            // Verify call has correct number of arguments
            if num_args != func.args.len() {
                panic!(
                    "Function '{}' was called with {} arguments, but expected {}",
                    program
                        .ident_to_var
                        .get(name)
                        .unwrap_or(&"<UNKNOWN>".to_string()),
                    num_args,
                    func.args.len()
                );
            }

            // Verify each arg if it's a function call
            for arg in args {
                verify_func_call_in_expr(program, arg, true);
            }

            // If used as a value, verify return type
            if used_as_val && !matches!(func.return_type, ReturnType::Integer) {
                panic!(
                    "Function call to '{}' was used as a value, but doesn't return anything",
                    program
                        .ident_to_var
                        .get(name)
                        .unwrap_or(&"<UNKNOWN>".to_string())
                );
            }
        }
        Expression::Expression(left, _, right) => {
            verify_func_call_in_expr(program, left, true);
            verify_func_call_in_expr(program, right, true);
        }
        _ => {}
    }
}

fn verify_func_call_in_stmts(program: &MainFunc, stmts: &Vec<Statement>) {
    for stmt in stmts {
        match stmt {
            Statement::Assignment(_, expr) => {
                verify_func_call_in_expr(program, expr, true);
            }
            Statement::StatementExpr(expr) => {
                verify_func_call_in_expr(program, expr, false);
            }
            Statement::ReturnStatement(expr) => {
                if let Some(expr) = expr {
                    verify_func_call_in_expr(program, expr, true);
                }
            }
            Statement::IfStatement(_, if_stmts, else_stmts) => {
                verify_func_call_in_stmts(program, if_stmts);
                verify_func_call_in_stmts(program, else_stmts);
            }
            Statement::WhileStatement(_, while_stmts) => {
                verify_func_call_in_stmts(program, while_stmts);
            }
            _ => {}
        }
    }
}
