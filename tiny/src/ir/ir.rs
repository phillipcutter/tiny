use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Empty,
    Const,

    Add,
    Sub,
    Mul,
    Div,
    Cmp,
    Phi,

    End,

    Bra,
    Bne,
    Beq,
    Ble,
    Blt,
    Bge,
    Bgt,

    // User-defined functions

    // Built-ins
    Read,
    Write,
    WriteNL,
}

// implement display

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Op::Const => write!(f, "const"),
            Op::Add => write!(f, "add"),
            Op::Sub => write!(f, "sub"),
            Op::Mul => write!(f, "mul"),
            Op::Div => write!(f, "div"),
            Op::Cmp => write!(f, "cmp"),
            Op::Phi => write!(f, "phi"),
            Op::End => write!(f, "end"),
            Op::Bra => write!(f, "bra"),
            Op::Bne => write!(f, "bne"),
            Op::Beq => write!(f, "beq"),
            Op::Ble => write!(f, "ble"),
            Op::Blt => write!(f, "blt"),
            Op::Bge => write!(f, "bge"),
            Op::Bgt => write!(f, "bgt"),
            Op::Read => write!(f, "read"),
            Op::Write => write!(f, "write"),
            Op::WriteNL => write!(f, "writeNL"),
            Op::Empty => write!(f, "\\<empty\\>"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IR {
    // TODO this should be refactored to be a single enum
    pub op: Op,
    pub x: i32,
    pub y: i32,
}
