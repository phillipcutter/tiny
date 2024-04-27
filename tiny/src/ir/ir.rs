#[derive(Debug, Clone)]
pub enum Op {
    Const, // Do we want this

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

#[derive(Debug, Clone)]
pub struct IR {
    pub op: Op,
    pub x: u32,
    pub y: u32,
}
