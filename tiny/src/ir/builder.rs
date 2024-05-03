use std::{
    cell::{RefCell, RefMut},
    mem,
    rc::Rc,
};

use crate::parser::{
    node::{Expression, MainFunc, Relation, Statement, Term},
    token::{ExpressionToken, RelationToken},
    tokenizer::{INPUT_NUM, OUTPUT_NEWLINE, OUTPUT_NUM},
};

use super::{
    basic_block::{BasicBlock, BlockManager, BlockRef},
    ir::{Op, IR},
    program_context::ProgramContext,
};

#[derive(Debug, Clone)]
enum BlockControlFlow {
    // TODO we can remove this
    SingleBlock(BlockRef),
    BranchBlocks {
        branch: BlockRef,
        fall_through: BlockRef,
    },
}

pub struct IrBuilder {
    manager: BlockManager,
}

impl IrBuilder {
    pub fn new() -> Self {
        IrBuilder {
            manager: BlockManager::new(),
        }
    }

    fn relation(
        &mut self,
        block: &mut RefMut<BasicBlock>,
        relation: &Relation,
        branch_to: usize,
    ) -> usize {
        let left_res = self.expression(block, &relation.left);
        let right_res = self.expression(block, &relation.right);

        // First, emit comparison instruction
        let cmp_res = block.add_instruction(IR {
            op: Op::Cmp,
            x: left_res as i32,
            y: right_res as i32,
        });

        // Then, emit branch instruction
        match relation.op {
            RelationToken::Equals => block.add_instruction(IR {
                op: Op::Beq,
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            RelationToken::NotEquals => block.add_instruction(IR {
                op: Op::Bne,
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            RelationToken::LessThan => block.add_instruction(IR {
                op: Op::Bge, // Cmp result is 0 if left >= right
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            RelationToken::LessThanEqual => block.add_instruction(IR {
                op: Op::Bgt, // Cmp result is 0 if left > right
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            RelationToken::GreaterThan => block.add_instruction(IR {
                op: Op::Ble, // Cmp result is 0 if left <= right
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            RelationToken::GreaterThanEqual => block.add_instruction(IR {
                op: Op::Blt, // Cmp result is 0 if left < right
                x: cmp_res as i32,
                y: branch_to as i32,
            }),
            _ => panic!("Invalid relation operator"),
        }
    }

    fn expression(&mut self, block: &mut RefMut<BasicBlock>, expr: &Expression) -> usize {
        match expr {
            Expression::FunCall(ident, arg_exprs) => match *ident {
                INPUT_NUM => block.add_instruction(IR {
                    op: Op::Read,
                    x: 0,
                    y: 0,
                }),
                OUTPUT_NUM => {
                    if arg_exprs.len() != 1 {
                        panic!(
                            "InputNum found with {} args, while exactly 1 is required",
                            arg_exprs.len()
                        );
                    }

                    let arg_res = self.expression(block, arg_exprs.first().unwrap());

                    block.add_instruction(IR {
                        op: Op::Write,
                        x: arg_res as i32,
                        y: 0,
                    })
                }
                OUTPUT_NEWLINE => block.add_instruction(IR {
                    op: Op::WriteNL,
                    x: 0,
                    y: 0,
                }),
                _ => panic!("Unknown identifier {:?}", ident),
            },
            Expression::Term(ident) => match ident {
                Term::Number(num) => self.manager.add_constant(*num),
                Term::Identifier(ident) => self.manager.get_assignment_panic(*ident),
            },
            Expression::Expression(left, op, right) => {
                let left_val = self.expression(block, left);
                let right_val = self.expression(block, right);
                block.add_instruction(IR {
                    op: match op {
                        ExpressionToken::Times => Op::Mul,
                        ExpressionToken::Add => Op::Add,
                        ExpressionToken::Divide => Op::Div,
                        ExpressionToken::Subtract => Op::Sub,
                    },
                    x: left_val as i32,
                    y: right_val as i32,
                })
            }
            _ => panic!("Unknown expression type {:?}", expr),
        }
    }

    pub fn build_program_context(&mut self, main: MainFunc) -> ProgramContext {
        // Add constant #0
        let const_zero = self.manager.add_constant(0);

        // Populate assignment table from MainFunc var declarations
        for var in main.global_vars.iter() {
            self.manager.add_assignment(var.name, const_zero);
        }

        let block = self.manager.first_block.add_block_fall_through();

        self.add_stmts_to_block(block, &main.statements);

        dbg!(main);

        ProgramContext {
            main: mem::replace(&mut self.manager, BlockManager::new()),
        }
    }

    // fn join_flow_into_block(&mut self, block: BlockRef, flow: &BlockControlFlow) {
    //     // Recursively join flow branches and fall_through into current block

    // }

    pub fn add_stmts_to_block(&mut self, mut block: BlockRef, stmts: &Vec<Statement>) -> BlockRef {
        let mut last_flow = BlockControlFlow::SingleBlock(block.clone());

        if stmts.is_empty() {
            // Output single empty IR
            return block;
        }

        // Add instructions to first block
        for stmt in stmts.iter() {
            // Join last_flow into current block
            self.collect_flow(last_flow, &mut block);

            last_flow = BlockControlFlow::SingleBlock(block.clone());
            match stmt {
                Statement::Assignment(var, expr) => {
                    // Emit expression instructions
                    let expr_result = self.expression(&mut block.borrow_mut(), expr);
                    self.manager.add_assignment(*var, expr_result);
                }
                Statement::StatementExpr(expr) => {
                    self.expression(&mut block.borrow_mut(), expr);
                }
                Statement::IfStatement(rel, then_stmts, else_stmts) => {
                    // // Create next block, which will be passed to branch and fall_through
                    // let next_block = BasicBlock::new_ref(self.manager.instr_manager.clone());

                    // Output relation
                    let rel_branch_instr_id = self.relation(
                        &mut block.borrow_mut(),
                        rel,
                        0, // Will be updated later once branch block is created
                    );

                    // Construct then block (fall_through)
                    let then_block = BasicBlock::new_ref(self.manager.instr_manager.clone());
                    block.borrow_mut().fall_through = Some(then_block.clone());

                    // Output then_stmts in branch block
                    let then_branch = self.add_stmts_to_block(then_block.clone(), then_stmts);

                    // Construct else block (branch)
                    let else_block = BasicBlock::new_ref(self.manager.instr_manager.clone());
                    block.borrow_mut().branch = Some(else_block.clone());

                    let else_branch = self.add_stmts_to_block(else_block.clone(), else_stmts);

                    // Update branch instruction to point to then block
                    let mut block_mut = block.borrow_mut();
                    let rel_branch_instr = block_mut.get_mut_ir_at_id(rel_branch_instr_id);
                    rel_branch_instr.y = else_block.borrow().first_instr_idx() as i32;

                    // Branch side needs a new bra instruction pointing to "next" block
                    // "next" block could be end of program or new block
                    // so, update last_flow and let loop handle or return

                    // Update return state if this is last instruction
                    last_flow = BlockControlFlow::BranchBlocks {
                        branch: else_branch,
                        fall_through: then_branch,
                    };

                    println!("created branches");
                    dbg!(last_flow.clone());
                }
                _ => panic!("Unknown statement type {:?}", stmt),
            }
        }

        self.collect_flow(last_flow, &mut block);

        block.clone()
    }

    fn collect_flow(&mut self, last_flow: BlockControlFlow, block: &mut Rc<RefCell<BasicBlock>>) {
        if let BlockControlFlow::BranchBlocks {
            branch,
            fall_through,
        } = last_flow
        {
            *block = BasicBlock::new_ref(self.manager.instr_manager.clone());

            branch.borrow_mut().fall_through = Some((*block).clone());

            fall_through.borrow_mut().add_instruction(IR {
                op: Op::Bra,
                x: block.borrow().first_instr_idx() as i32,
                y: 0,
            });
            fall_through.borrow_mut().branch = Some((*block).clone());
        }
    }
}
