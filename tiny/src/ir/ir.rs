use std::fmt;

// #[derive(Debug, Clone, PartialEq, Eq)]
// pub enum Op {
//     Empty,
//     Const,

//     Add,
//     Sub,
//     Mul,
//     Div,
//     Cmp,
//     Phi,

//     End,

//     Bra,
//     Bne,
//     Beq,
//     Ble,
//     Blt,
//     Bge,
//     Bgt,

//     // User-defined functions

//     // Built-ins
//     Read,
//     Write,
//     WriteNL,
// }

// implement display

#[derive(Debug, Clone, PartialEq, Eq)]
// pub struct IR {
//     // TODO this should be refactored to be a single enum
//     pub op: Op,
//     pub x: i32,
//     pub y: i32,
// }
pub enum IR {
    Empty,
    Const(i32),

    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Cmp(usize, usize),
    Phi(usize, usize),

    End,

    Bra(usize),
    Bne(usize, usize),
    Beq(usize, usize),
    Ble(usize, usize),
    Blt(usize, usize),
    Bge(usize, usize),
    Bgt(usize, usize),

    // User-defined functions

    // Built-ins
    Read,
    Write(usize),
    WriteNL,
}

impl IR {
    pub fn is_branch(&self) -> bool {
        match self {
            IR::Bra(_) => true,
            IR::Bne(_, _) => true,
            IR::Beq(_, _) => true,
            IR::Ble(_, _) => true,
            IR::Blt(_, _) => true,
            IR::Bge(_, _) => true,
            IR::Bgt(_, _) => true,
            _ => false,
        }
    }

    pub fn is_io(&self) -> bool {
        match self {
            IR::Read => true,
            IR::Write(_) => true,
            IR::WriteNL => true,
            _ => false,
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            IR::Empty => true,
            _ => false,
        }
    }

    pub fn set_branch_target(&mut self, target: usize) {
        match self {
            IR::Bra(ref mut x) => *x = target,
            IR::Bne(_, ref mut x) => *x = target,
            IR::Beq(_, ref mut x) => *x = target,
            IR::Ble(_, ref mut x) => *x = target,
            IR::Blt(_, ref mut x) => *x = target,
            IR::Bge(_, ref mut x) => *x = target,
            IR::Bgt(_, ref mut x) => *x = target,
            _ => panic!("Cannot set branch target on non-branch instruction"),
        }
    }

    pub fn get_x(&self) -> Option<&usize> {
        match self {
            IR::Add(ref x, _) => Some(x),
            IR::Sub(ref x, _) => Some(x),
            IR::Mul(ref x, _) => Some(x),
            IR::Div(ref x, _) => Some(x),
            IR::Cmp(ref x, _) => Some(x),
            IR::Phi(ref x, _) => Some(x),
            IR::Bne(ref x, _) => Some(x),
            IR::Beq(ref x, _) => Some(x),
            IR::Ble(ref x, _) => Some(x),
            IR::Blt(ref x, _) => Some(x),
            IR::Bge(ref x, _) => Some(x),
            IR::Bgt(ref x, _) => Some(x),
            IR::Write(ref x) => Some(x),
            _ => None,
        }
    }

    pub fn get_x_mut(&mut self) -> Option<&mut usize> {
        match self {
            IR::Add(ref mut x, _) => Some(x),
            IR::Sub(ref mut x, _) => Some(x),
            IR::Mul(ref mut x, _) => Some(x),
            IR::Div(ref mut x, _) => Some(x),
            IR::Cmp(ref mut x, _) => Some(x),
            IR::Phi(ref mut x, _) => Some(x),
            IR::Bne(ref mut x, _) => Some(x),
            IR::Beq(ref mut x, _) => Some(x),
            IR::Ble(ref mut x, _) => Some(x),
            IR::Blt(ref mut x, _) => Some(x),
            IR::Bge(ref mut x, _) => Some(x),
            IR::Bgt(ref mut x, _) => Some(x),
            IR::Write(ref mut x) => Some(x),
            _ => None,
        }
    }

    pub fn get_y(&self) -> Option<&usize> {
        match self {
            IR::Add(_, ref y) => Some(y),
            IR::Sub(_, ref y) => Some(y),
            IR::Mul(_, ref y) => Some(y),
            IR::Div(_, ref y) => Some(y),
            IR::Cmp(_, ref y) => Some(y),
            IR::Phi(_, ref y) => Some(y),
            IR::Bne(_, ref y) => Some(y),
            IR::Beq(_, ref y) => Some(y),
            IR::Ble(_, ref y) => Some(y),
            IR::Blt(_, ref y) => Some(y),
            IR::Bge(_, ref y) => Some(y),
            IR::Bgt(_, ref y) => Some(y),
            _ => None,
        }
    }

    pub fn get_y_mut(&mut self) -> Option<&mut usize> {
        match self {
            IR::Add(_, ref mut y) => Some(y),
            IR::Sub(_, ref mut y) => Some(y),
            IR::Mul(_, ref mut y) => Some(y),
            IR::Div(_, ref mut y) => Some(y),
            IR::Cmp(_, ref mut y) => Some(y),
            IR::Phi(_, ref mut y) => Some(y),
            IR::Bne(_, ref mut y) => Some(y),
            IR::Beq(_, ref mut y) => Some(y),
            IR::Ble(_, ref mut y) => Some(y),
            IR::Blt(_, ref mut y) => Some(y),
            IR::Bge(_, ref mut y) => Some(y),
            IR::Bgt(_, ref mut y) => Some(y),
            _ => None,
        }
    }
}

// Implement display
// impl fmt::Display for Op {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         match self {
//             Op::Const => write!(f, "const"),
//             Op::Add => write!(f, "add"),
//             Op::Sub => write!(f, "sub"),
//             Op::Mul => write!(f, "mul"),
//             Op::Div => write!(f, "div"),
//             Op::Cmp => write!(f, "cmp"),
//             Op::Phi => write!(f, "phi"),
//             Op::End => write!(f, "end"),
//             Op::Bra => write!(f, "bra"),
//             Op::Bne => write!(f, "bne"),
//             Op::Beq => write!(f, "beq"),
//             Op::Ble => write!(f, "ble"),
//             Op::Blt => write!(f, "blt"),
//             Op::Bge => write!(f, "bge"),
//             Op::Bgt => write!(f, "bgt"),
//             Op::Read => write!(f, "read"),
//             Op::Write => write!(f, "write"),
//             Op::WriteNL => write!(f, "writeNL"),
//             Op::Empty => write!(f, "\\<empty\\>"),
//         }
//     }
// }

impl fmt::Display for IR {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            IR::Const(x) => write!(f, "const #{}", x),
            IR::Add(x, y) => write!(f, "add ({}) ({})", x, y),
            IR::Sub(x, y) => write!(f, "sub ({}) ({})", x, y),
            IR::Mul(x, y) => write!(f, "mul ({}) ({})", x, y),
            IR::Div(x, y) => write!(f, "div ({}) ({})", x, y),
            IR::Cmp(x, y) => write!(f, "cmp ({}) ({})", x, y),
            IR::Phi(x, y) => write!(f, "phi ({}) ({})", x, y),
            IR::End => write!(f, "end"),
            IR::Bra(target) => write!(f, "bra ({})", target),
            IR::Bne(x, target) => write!(f, "bne ({}) ({})", x, target),
            IR::Beq(x, target) => write!(f, "beq ({}) ({})", x, target),
            IR::Ble(x, target) => write!(f, "ble ({}) ({})", x, target),
            IR::Blt(x, target) => write!(f, "blt ({}) ({})", x, target),
            IR::Bge(x, target) => write!(f, "bge ({}) ({})", x, target),
            IR::Bgt(x, target) => write!(f, "bgt ({}) ({})", x, target),
            IR::Read => write!(f, "read"),
            IR::Write(x) => write!(f, "write ({})", x),
            IR::WriteNL => write!(f, "writeNL"),
            IR::Empty => write!(f, "\\<empty\\>"),
        }
    }
}
