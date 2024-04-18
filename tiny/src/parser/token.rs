#[derive(Debug)]
pub enum Token {
    EOF,

    Equals,           // ==
    NotEquals,        // !=
    LessThan,         // <
    LessThanEqual,    // <=
    GreaterThan,      // >
    GreaterThanEqual, // >=

    Identifier, // varName
    Number,     // 1234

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
}
