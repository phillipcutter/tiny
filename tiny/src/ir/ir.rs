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

pub struct IR {
    op: Op,
    x: u32,
    y: u32,
}
