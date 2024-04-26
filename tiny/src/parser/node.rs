use super::token::ExpressionToken;

#[derive(Debug, Clone)]
pub struct VarDeclaration {
    // Type
    pub name: String,
}

type Identifier = String;
pub type Integer = i32;

#[derive(Debug, Clone)]
pub enum Term {
    Identifier(Identifier),
    Number(Integer),
}

#[derive(Debug, Clone)]
pub enum Expression {
    Term(Term),
    FunCall(Identifier, Vec<Expression>),
    Expression(Box<Expression>, ExpressionToken, Box<Expression>),
}

#[derive(Debug, Clone)]
pub enum Statement {
    Assignment(String, Expression),
    StatementExpr(Expression),
    IfStatement(Expression, Vec<Statement>, Option<Box<Statement>>),
    WhileStatement(Expression, Vec<Statement>),
    ReturnStatement(Expression),
}

#[derive(Debug, Clone)]
pub struct MainFunc {
    // List of global vars
    pub global_vars: Vec<VarDeclaration>,
    pub statements: Vec<Statement>,
}
