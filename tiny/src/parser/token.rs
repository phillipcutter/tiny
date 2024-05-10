use super::node::Integer;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token {
    EOF,

    Equals,           // ==
    NotEquals,        // !=
    LessThan,         // <
    LessThanEqual,    // <=
    GreaterThan,      // >
    GreaterThanEqual, // >=

    Identifier(usize), // varName
    Number(Integer),   // 1234

    Times,    // *
    Divide,   // /
    Add,      // +
    Subtract, // -

    Let,         // let
    AssignArrow, // <-

    Call,     // call
    Function, // function
    Return,   // return

    Void, // void
    Var,  // var
    Main, // main

    If,   // if
    Then, // then
    Else, // else
    Fi,   // fi

    While, // while
    Do,    // do
    Od,    // od

    LParen, // (
    RParen, // )
    LCurly, // {
    RCurly, // }

    Semicolon, // ;
    Comma,     // ,
    Period,    // .
}

#[derive(Debug, Clone)]
pub enum RelationToken {
    Equals,           // ==
    NotEquals,        // !=
    LessThan,         // <
    LessThanEqual,    // <=
    GreaterThan,      // >
    GreaterThanEqual, // >=
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionToken {
    Times,    // *
    Divide,   // /
    Add,      // +
    Subtract, // -
}
