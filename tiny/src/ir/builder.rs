use std::{cell::RefMut, ops::Mul};

use crate::parser::{
    node::{Expression, MainFunc, Statement, Term},
    token::ExpressionToken,
    tokenizer::{INPUT_NUM, OUTPUT_NEWLINE, OUTPUT_NUM},
};

use super::{
    basic_block::{BasicBlock, BlockManager},
    ir::{Op, IR},
    program_context::ProgramContext,
};

enum ExpressionResult {
    // usize is the variable where the expression value is
    Variable(usize),
    // usize is the instruction wheter the expression value is calculated
    Instructions(usize),
}

impl ExpressionResult {
    fn val(&self) -> usize {
        match *self {
            ExpressionResult::Variable(val) => val,
            ExpressionResult::Instructions(instr) => instr,
        }
    }
}

fn expression(
    manager: &mut BlockManager,
    block: &mut RefMut<BasicBlock>,
    expr: &Expression,
) -> ExpressionResult {
    match expr {
        Expression::FunCall(ident, arg_exprs) => match *ident {
            INPUT_NUM => {
                let val_idx = block.instructions.len() + 1;
                block.instructions.push((
                    val_idx,
                    IR {
                        op: Op::Read,
                        x: 0,
                        y: 0,
                    },
                ));
                ExpressionResult::Instructions(val_idx)
            }
            OUTPUT_NUM => {
                if arg_exprs.len() != 1 {
                    panic!(
                        "InputNum found with {} args, while exactly 1 is required",
                        arg_exprs.len()
                    );
                }

                let arg_res = expression(manager, block, arg_exprs.first().unwrap());

                let val_idx = block.instructions.len() + 1;
                block.instructions.push((
                    val_idx,
                    IR {
                        op: Op::Write,
                        x: arg_res.val() as i32,
                        y: 0,
                    },
                ));
                ExpressionResult::Instructions(val_idx)
            }
            OUTPUT_NEWLINE => {
                let val_idx = block.instructions.len() + 1;
                block.instructions.push((
                    val_idx,
                    IR {
                        op: Op::WriteNL,
                        x: 0,
                        y: 0,
                    },
                ));
                ExpressionResult::Instructions(val_idx)
            }
            _ => panic!("Unknown identifier {:?}", ident),
        },
        Expression::Term(ident) => match ident {
            Term::Number(num) => ExpressionResult::Variable(manager.add_constant(*num)),
            Term::Identifier(ident) => ExpressionResult::Variable(*ident),
        },
        Expression::Expression(left, op, right) => {
            let left_val = expression(manager, block, left).val();
            let right_val = expression(manager, block, right).val();
            let val_idx = block.instructions.len() + 1;
            block.instructions.push((
                val_idx,
                IR {
                    op: match op {
                        ExpressionToken::Times => Op::Mul,
                        ExpressionToken::Add => Op::Add,
                        ExpressionToken::Divide => Op::Div,
                        ExpressionToken::Subtract => Op::Sub,
                    },
                    x: left_val as i32,
                    y: right_val as i32,
                },
            ));
            ExpressionResult::Instructions(val_idx)
        }
        _ => panic!("Unknown expression type {:?}", expr),
    }
}

pub fn build_program_context(main: MainFunc) -> ProgramContext {
    let mut manager = BlockManager::new();

    // Add constant #0
    let const_zero = manager.add_constant(0);

    // Populate assignment table from MainFunc var declarations
    for var in main.global_vars.iter() {
        manager.add_assignment(var.name, const_zero);
    }

    let block = manager.first_block.add_block_fall_through();

    // Add instructions to first block
    for stmt in main.statements.iter() {
        match stmt {
            Statement::Assignment(var, expr) => {
                // Emit expression instructions
                let expr_result = expression(&mut manager, &mut block.borrow_mut(), expr);
                manager.add_assignment(*var, expr_result.val());

                println!("Emitted expression");
            }
            Statement::StatementExpr(expr) => {
                expression(&mut manager, &mut block.borrow_mut(), expr);

                println!("Emitted statement expr");
            }
            _ => panic!("Unknown statement type {:?}", stmt),
        }
    }

    dbg!(main);

    ProgramContext { main: manager }
}
