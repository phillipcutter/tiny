use std::fmt;

#[derive(Debug, Clone)]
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
    Jsr(usize),
    Ret(Option<usize>),
    GetParam(usize),
    SetParam(usize, usize),

    // Built-ins
    Read,
    Write(usize),
    WriteNL,
}

impl PartialEq for IR {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (IR::Empty, IR::Empty) => true,
            (IR::Const(a), IR::Const(b)) => a == b,
            (IR::Add(a, b), IR::Add(c, d)) => {
                // Commutative
                (a == c && b == d) || (a == d && b == c)
            }
            (IR::Sub(a, b), IR::Sub(c, d)) => a == c && b == d,
            (IR::Mul(a, b), IR::Mul(c, d)) => {
                // Commutative
                (a == c && b == d) || (a == d && b == c)
            }
            (IR::Div(a, b), IR::Div(c, d)) => a == c && b == d,
            (IR::Cmp(a, b), IR::Cmp(c, d)) => a == c && b == d,
            (IR::Phi(a, b), IR::Phi(c, d)) => a == c && b == d,
            (IR::End, IR::End) => true,
            (IR::Bra(a), IR::Bra(b)) => a == b,
            (IR::Bne(a, b), IR::Bne(c, d)) => a == c && b == d,
            (IR::Beq(a, b), IR::Beq(c, d)) => a == c && b == d,
            (IR::Ble(a, b), IR::Ble(c, d)) => a == c && b == d,
            (IR::Blt(a, b), IR::Blt(c, d)) => a == c && b == d,
            (IR::Bge(a, b), IR::Bge(c, d)) => a == c && b == d,
            (IR::Bgt(a, b), IR::Bgt(c, d)) => a == c && b == d,
            (IR::Jsr(a), IR::Jsr(b)) => a == b,
            (IR::Ret(a), IR::Ret(b)) => a == b,
            (IR::GetParam(a), IR::GetParam(b)) => a == b,
            (IR::SetParam(a, b), IR::SetParam(c, d)) => a == c && b == d,
            (IR::Read, IR::Read) => true,
            (IR::Write(a), IR::Write(b)) => a == b,
            (IR::WriteNL, IR::WriteNL) => true,
            _ => false,
        }
    }
}

impl IR {
    pub fn is_branch(&self) -> bool {
        matches!(
            self,
            IR::Bra(_)
                | IR::Bne(_, _)
                | IR::Beq(_, _)
                | IR::Ble(_, _)
                | IR::Blt(_, _)
                | IR::Bge(_, _)
                | IR::Bgt(_, _)
        )
    }

    pub fn is_io(&self) -> bool {
        matches!(
            self,
            IR::Read | IR::Write(_) | IR::WriteNL | IR::Ret(_) | IR::Jsr(_)
        )
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, IR::Empty)
    }

    pub fn get_assignment_args(&self) -> Vec<usize> {
        match self {
            IR::Add(x, y) => vec![*x, *y],
            IR::Sub(x, y) => vec![*x, *y],
            IR::Mul(x, y) => vec![*x, *y],
            IR::Div(x, y) => vec![*x, *y],
            IR::Cmp(x, y) => vec![*x, *y],
            IR::Phi(x, y) => vec![*x, *y],
            IR::Bne(x, y) => vec![*x],
            IR::Beq(x, y) => vec![*x],
            IR::Ble(x, y) => vec![*x],
            IR::Blt(x, y) => vec![*x],
            IR::Bge(x, y) => vec![*x],
            IR::Bgt(x, y) => vec![*x],
            IR::Write(x) => vec![*x],
            IR::Ret(x) => match x {
                Some(x) => vec![*x],
                None => vec![],
            },
            IR::SetParam(_, x) => vec![*x],
            _ => vec![],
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
            IR::Ret(ref x) => match x {
                Some(ref x) => Some(x),
                None => None,
            },
            IR::SetParam(_, ref x) => Some(x),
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
            IR::Ret(ref mut x) => match x {
                Some(ref mut x) => Some(x),
                None => None,
            },
            IR::SetParam(_, ref mut x) => Some(x),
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

    pub fn get_const_val(&self) -> Option<&i32> {
        match self {
            IR::Const(ref x) => Some(x),
            _ => None,
        }
    }
}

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

            // User-defined instructions
            IR::Jsr(target) => write!(f, "jsr ({})", target),
            IR::Ret(val) => match val {
                Some(x) => write!(f, "ret ({})", x),
                None => write!(f, "ret"),
            },
            IR::SetParam(idx, val) => write!(f, "setpar{} ({})", idx + 1, val),
            IR::GetParam(idx) => write!(f, "getpar{}", idx + 1),

            IR::Read => write!(f, "read"),
            IR::Write(x) => write!(f, "write ({})", x),
            IR::WriteNL => write!(f, "writeNL"),
            IR::Empty => write!(f, "\\<empty\\>"),
        }
    }
}
