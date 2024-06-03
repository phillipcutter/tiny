use super::token::{ExpressionToken, RelationToken};

#[derive(Debug, Clone)]
pub struct VarDeclaration {
    // Type
    pub name: usize,
}

#[derive(Debug, Clone)]
pub struct FunctionDeclaration {
    pub variables: Vec<VarDeclaration>,
    pub return_type: ReturnType,
    pub name: usize,
    pub args: Vec<VarDeclaration>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub enum ReturnType {
    Void,
    Integer,
}

type Identifier = usize;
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
pub struct Relation {
    pub left: Expression,
    pub op: RelationToken,
    pub right: Expression,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Assignment(usize, Expression),
    StatementExpr(Expression),
    IfStatement(Relation, Vec<Statement>, Vec<Statement>),
    WhileStatement(Relation, Vec<Statement>),
    ReturnStatement(Option<Expression>),
}

#[derive(Debug, Clone)]
pub struct MainFunc {
    // List of global vars
    pub global_vars: Vec<VarDeclaration>,
    pub functions: Vec<FunctionDeclaration>,
    pub statements: Vec<Statement>,
}
