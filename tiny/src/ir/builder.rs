use std::{
    cell::{RefCell, RefMut},
    collections::{HashMap, HashSet},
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

pub struct IrBuilder {
    manager: BlockManager,
    ident_to_var: HashMap<usize, String>,
}

impl IrBuilder {
    pub fn new(enable_cse: bool, var_to_ident: Option<HashMap<String, usize>>) -> Self {
        IrBuilder {
            manager: BlockManager::new(enable_cse),
            ident_to_var: match var_to_ident {
                Some(map) => map.iter().map(|(k, v)| (*v, k.clone())).collect(),
                None => HashMap::new(),
            },
        }
    }

    fn get_var_name(&self, ident: usize) -> String {
        self.ident_to_var
            .get(&ident)
            .unwrap_or(&format!("{}", ident))
            .clone()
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
                Term::Identifier(ident) => block.get_assignment_panic(*ident),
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
        // // Add constant #0
        // let const_zero = self.manager.add_constant(0);
        //
        // // Populate assignment table from MainFunc var declarations
        // for var in main.global_vars.iter() {
        //     self.manager
        //         .first_block
        //         .borrow_mut()
        //         .add_assignment(var.name, const_zero);
        // }

        let block = self
            .manager
            .first_block
            .borrow_mut()
            .add_block_fall_through(self.manager.first_block.clone());

        self.add_stmts_to_block(block, &main.statements);

        let new_manager = BlockManager::new(self.manager.instr_manager.borrow().is_cse_enabled());

        ProgramContext {
            main: mem::replace(&mut self.manager, new_manager),
        }
    }

    pub fn add_stmts_to_block(&mut self, mut block: BlockRef, stmts: &Vec<Statement>) -> BlockRef {
        if stmts.is_empty() {
            // Output single empty IR
            return block;
        }

        // Add instructions to first block
        for stmt in stmts.iter() {
            match stmt {
                Statement::Assignment(var, expr) => {
                    // Emit expression instructions
                    let expr_result = self.expression(&mut block.borrow_mut(), expr);
                    block.borrow_mut().add_assignment(*var, expr_result);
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
                    let then_block = BasicBlock::new_ref(
                        self.manager.instr_manager.clone(),
                        Some(block.clone()),
                    );
                    block.borrow_mut().fall_through = Some(then_block.clone());

                    // Output then_stmts in branch block
                    let then_branch = self.add_stmts_to_block(then_block.clone(), then_stmts);

                    // Construct else block (branch)
                    let else_block = BasicBlock::new_ref(
                        self.manager.instr_manager.clone(),
                        Some(block.clone()),
                    );
                    block.borrow_mut().branch = Some(else_block.clone());

                    let else_branch = self.add_stmts_to_block(else_block.clone(), else_stmts);

                    // Branch side needs a new bra instruction pointing to "next" block
                    // "next" block could be end of program or new block
                    // so, update last_flow and let loop handle or return

                    let prev_block = block.clone();

                    // Update return state if this is last instruction
                    self.collect_if_else_branches(else_branch.clone(), then_branch, &mut block);

                    // Add empty instruction if else_stmts is empty
                    if else_branch.borrow().instructions.is_empty() {
                        else_block.borrow_mut().add_empty_instruction();
                    }

                    // Update branch instruction to point to then block
                    prev_block
                        .borrow_mut()
                        .get_mut_ir_at_id(rel_branch_instr_id)
                        .y = else_block.borrow().first_instr_id() as i32;
                }
                Statement::WhileStatement(rel, stmts) => {
                    // Generate new fall-through "header" block
                    let header_block = block.borrow_mut().add_block_fall_through(block.clone());

                    // Output Phi functions for all variables currently defined
                    let mut assignments =
                        Vec::from_iter(block.borrow().iter_all_assignments().into_iter());
                    assignments.sort();
                    for (var, val) in assignments {
                        let new_var_val = header_block.borrow_mut().add_instruction_with_cse(
                            IR {
                                op: Op::Phi,
                                x: val as i32,
                                y: val as i32,
                            },
                            false,
                        );
                        header_block
                            .borrow_mut()
                            .add_assignment(var as usize, new_var_val);
                    }

                    // Output relation
                    let rel_branch_instr_id = self.relation(
                        &mut header_block.borrow_mut(),
                        rel,
                        0, // Will be updated later once branch block is created
                    );

                    // Create new fall-through block with stmts, insert stmts
                    let mut body_block = header_block
                        .borrow_mut()
                        .add_block_fall_through(header_block.clone());

                    body_block = self.add_stmts_to_block(body_block.clone(), stmts);

                    // Update new block's bra instr to point to header
                    // Merge and update phi functions
                    self.collect_loop_branches(header_block, body_block, &mut block);
                }
                _ => panic!("Unknown statement type {:?}", stmt),
            }
        }

        block
    }

    fn collect_loop_branches(
        &mut self,
        header_block: BlockRef,
        body_block: BlockRef,
        block: &mut BlockRef,
    ) {
        // The header_block will already have Phi statements for every variable, so update those with assignments from body_block
        // We also need add a bra instruction at the end of body_block pointing to the start of header_block
        // Lastly, create a new block and update header_block's last branch instruction to point to the new block, which will continue the program

        let all_body_assignments = body_block
            .borrow()
            .get_assignments_up_to(header_block.borrow().block_id);
        // Update Phi instructions
        for (var, val) in all_body_assignments {
            // Update phi instruction, if any
            // Note: This could and should be improved with a map or array, rather than iterating over the array
            let original_var_val = header_block.borrow().get_assignment_panic(var as usize);
            header_block
                .borrow_mut()
                .instructions
                .iter_mut()
                .for_each(|(id, instr)| {
                    if instr.op == Op::Phi && *id == original_var_val {
                        instr.y = val as i32;
                    }
                });
        }

        // Create bra instruction at the end of body_block
        body_block.borrow_mut().add_instruction(IR {
            op: Op::Bra,
            x: header_block.borrow().first_instr_id() as i32,
            y: 0,
        });
        body_block.borrow_mut().branch = Some(header_block.clone());

        // Create new block for rest of program, update header_block branch
        *block = BasicBlock::new_ref(
            self.manager.instr_manager.clone(),
            Some(header_block.clone()),
        );

        self.remove_duplicated_phis(header_block.clone());

        // Update branch
        header_block
            .borrow_mut()
            .instructions
            .last_mut()
            .unwrap()
            .1
            .y = block.borrow_mut().add_empty_instruction() as i32;
        header_block.borrow_mut().branch = Some(block.clone());
    }

    fn remove_duplicated_phis(&mut self, block: BlockRef) {
        // Find Phi functions to delete
        let mut phis_to_remove = Vec::new();
        for (id, ir) in block.borrow().instructions.iter() {
            if ir.op == Op::Phi && ir.x == ir.y {
                // No-op phi function
                phis_to_remove.push(*id);
            }
        }

        // For each Phi to remove, remove from list and update statement IDs
        let mut ids_removed = 0;
        for id in phis_to_remove.iter() {
            let idx = block
                .borrow()
                .instructions
                .iter()
                .position(|(i, _)| *i == *id - ids_removed)
                .unwrap();
            // Print the instruction to remove
            // println!(
            //     "Removing instruction {:?} from block {:?}",
            //     block.borrow().instructions[idx],
            //     block.borrow().block_id
            // );
            self.remove_instr_at_idx(block.clone(), idx);
            ids_removed += 1;
        }
    }

    fn decrement_stmt_ids_starting_at_block(
        &mut self,
        block: BlockRef,
        id_threshold: i32,
        to: i32,
        seen_block_ids: &mut HashSet<usize>,
    ) {
        if seen_block_ids.contains(&block.borrow().block_id) {
            return;
        }

        // println!(
        //     "\tDrecement stmt IDs at block {}, fall {}, branch {}",
        //     block.borrow().block_id,
        //     block.borrow().fall_through.is_some(),
        //     block.borrow().branch.is_some()
        // );
        self.decrement_stmt_ids_in_block(block.clone(), id_threshold, to);
        seen_block_ids.insert(block.borrow().block_id);

        let mut branch_block = None;
        if let Some(branch) = block.borrow().branch.clone() {
            branch_block = Some(branch.clone());
        }

        let mut fall_through = None;
        if let Some(fall) = block.borrow().fall_through.clone() {
            fall_through = Some(fall.clone());
        }

        if let Some(branch) = branch_block {
            self.decrement_stmt_ids_starting_at_block(branch, id_threshold, to, seen_block_ids);
        }

        if let Some(fall) = fall_through {
            self.decrement_stmt_ids_starting_at_block(fall, id_threshold, to, seen_block_ids);
        }

        self.deduplicate_instructions_in_block(block);
    }

    fn decrement_stmt_ids_in_block(&mut self, block: BlockRef, id_threshold: i32, to: i32) {
        let block_id = block.borrow().block_id;
        for (id, instr) in block.borrow_mut().instructions.iter_mut() {
            if (*id) as i32 > id_threshold {
                *id -= 1;
            }
            // If instruction is not in [const, bra, beq, bge, bgt, blt, ble]
            if !vec![
                Op::Const,
                // Op::Bra,
                // Op::Beq,
                // Op::Bge,
                // Op::Bgt,
                // Op::Blt,
                // Op::Ble,
            ]
            .contains(&instr.op)
            {
                if instr.x == id_threshold {
                    // println!(
                    //     "\t\tRewrite instr {:?} x to {}, block {}",
                    //     instr, to, block_id
                    // );

                    if instr.op != Op::Bra {
                        instr.x = to;
                    }
                } else if instr.x > id_threshold {
                    // println!("\t\tDecrement instr {:?} x, block {}", instr, block_id);
                    instr.x -= 1;
                }

                if instr.y == id_threshold {
                    // println!(
                    //     "\t\tRewrite instr {:?} y to {}, block {}",
                    //     instr, to, block_id
                    // );
                    if !vec![Op::Beq, Op::Bge, Op::Bgt, Op::Blt, Op::Ble].contains(&instr.op) {
                        instr.y = to;
                    }
                } else if instr.y > id_threshold {
                    // println!("\t\tDecrement instr {:?} y, block {}", instr, block_id);
                    instr.y -= 1;
                }
            }
        }

        // Update assignment table
        for (var, val) in block.borrow_mut().assignments.iter_mut() {
            if *val as i32 == id_threshold {
                *val = to as u32;
            } else if *val as i32 > id_threshold {
                *val -= 1;
            }
        }
    }

    fn deduplicate_instructions_in_block(&mut self, block: BlockRef) {
        // Deduplicate instructions
        let mut duplicated = HashSet::new();
        {
            let mut block_mut = block.borrow_mut();
            if let Some(parent) = block_mut.prev_block.clone() {
                let parent_mut = parent.borrow();
                for (idx, (id, instr)) in block_mut.instructions.iter_mut().enumerate() {
                    // Ignore IO instructions
                    if instr.op == Op::Read || instr.op == Op::Write || instr.op == Op::WriteNL {
                        continue;
                    }

                    if let Some(new_instr) = parent_mut.has_instruction(instr) {
                        instr.x = new_instr as i32;
                        duplicated.insert(*id);
                    }
                }
            }
        }

        // Remove duplicated instructions
        let mut duplicated_ids = Vec::from_iter(duplicated.iter());
        // Sort in descending order
        duplicated_ids.sort_by(|a, b| b.cmp(a));

        let mut ids_removed = 0;
        for id in duplicated_ids {
            let idx = block
                .borrow()
                .instructions
                .iter()
                .position(|(i, _)| *i == *id - ids_removed)
                .unwrap();
            self.remove_instr_at_idx(block.clone(), idx);
            ids_removed += 1;
        }
    }

    fn remove_instr_at_idx(&mut self, block: BlockRef, idx: usize) -> (usize, IR) {
        let (id, ir) = block.borrow_mut().instructions.remove(idx);

        let mut assignments_to_update = HashSet::new();
        block.borrow().assignments.iter().for_each(|(var, val)| {
            if *val == id as u32 {
                assignments_to_update.insert(*var);
            }
        });
        assignments_to_update.iter().for_each(|var| {
            block
                .borrow_mut()
                .add_assignment((*var) as usize, ir.x as usize);
        });

        self.decrement_stmt_ids_in_block(self.manager.first_block.clone(), id as i32, ir.x);
        self.decrement_stmt_ids_starting_at_block(
            block.clone(),
            id as i32,
            ir.x,
            &mut HashSet::new(),
        );
        self.manager.instr_manager.borrow_mut().instruction_counter -= 1;
        (id, ir)
    }

    fn collect_if_else_branches(
        &mut self,
        branch: BlockRef,
        fall_through: BlockRef,
        block: &mut BlockRef,
    ) {
        *block = BasicBlock::new_ref(self.manager.instr_manager.clone(), Some(block.clone()));

        // Join assignment tables
        let mut join_assignments: HashSet<(usize, usize, usize)> = HashSet::new();

        // TODO do these need to be get_assignments_up_to as well, similar for for loop code?
        // for (var, val) in branch.borrow().assignments.iter() {
        for (var, val) in branch
            .borrow()
            .get_assignments_up_to(block.borrow().block_id)
            .iter()
        {
            join_assignments.insert((
                *var as usize,
                fall_through.borrow().get_assignment_panic(*var as usize),
                *val as usize,
            ));
        }

        // for (var, val) in fall_through.borrow().assignments.iter() {
        for (var, val) in fall_through
            .borrow()
            .get_assignments_up_to(block.borrow().block_id)
            .iter()
        {
            join_assignments.insert((
                *var as usize,
                *val as usize,
                branch.borrow().get_assignment_panic(*var as usize),
            ));
        }

        let mut assignments_vec = Vec::from_iter(join_assignments.iter());
        assignments_vec.sort();

        // Insert phi statements
        for (var, val1, val2) in assignments_vec {
            if val1 == val2 {
                continue;
            }
            let phi = block.borrow_mut().add_instruction(IR {
                op: Op::Phi,
                x: (*val1) as i32,
                y: (*val2) as i32,
            });
            // Add new assignment to block
            block.borrow_mut().add_assignment(*var as usize, phi);
        }

        branch.borrow_mut().fall_through = Some((*block).clone());

        fall_through.borrow_mut().add_instruction(IR {
            op: Op::Bra,
            x: block.borrow().first_instr_id() as i32,
            y: 0,
        });
        fall_through.borrow_mut().branch = Some((*block).clone());
    }
}
