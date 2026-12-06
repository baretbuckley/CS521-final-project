#![allow(unused)]
// Ast representing the parsed Verylog

#[derive(Hash, PartialEq, Eq, Debug, Clone)]
pub(crate) struct Ident {
    pub(crate) name: String
}

impl Ident {
    pub fn new(s: &str) -> Self {
        Self { name: String::from(s) }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Literal {
    pub(crate) tp: Type,
    pub(crate) v: u32,
}

#[derive(Debug, Clone)]
pub(crate) enum Type {
    Constant,
    Wire,
    Clock,
    Bus(u32, u32),
}

#[derive(Debug, Clone)]
pub(crate) struct FnCall {

}

#[derive(Debug, Clone)]
pub(crate) struct FunctionDecl {
    pub(crate) name: Ident,
    pub(crate) params: Vec<(Ident, Type)>,
    pub(crate) ret_type: Type,
}

// State Description

#[derive(Debug, Clone)]
pub(crate) struct StateDesc {
    pub(crate) name: Ident,
    pub(crate) return_expr: Expr<Term>,
    pub(crate) transition: StateExpr
}

#[derive(Debug, Clone)]
pub(crate) enum StateExpr {
    Any,
    State(Ident),
    Optional(Box<StateExpr>, Box<StateExpr>), // Can go to either state (non-deterministically)
    Ternary(CmpExpr<Term>, Box<StateExpr>, Box<StateExpr>)
}


// Compare Expressions

// CmpExpr = Expr CmpOp Expr 
//         | CmpTerm && CmpTerm 
//         | CmpTerm || Cmpterm
//         | !CmpTerm
//         | CmpTerm
//         ;
// CmpOp = < | <= | > | >= | == | != ;
// CmpTerm = true | false | ( CmpExpr )

#[derive(Debug, Clone)]
pub(crate) enum CompareOp {
    LT, // <
    LTE, // <=
    GT, // >
    GTE, // >=
    EQ, // ==
    NEQ, // !=
}

#[derive(Debug, Clone)]
pub(crate) enum CmpTerm<T> {
    True,
    False,
    Group(Box<CmpExpr<T>>)
}

#[derive(Debug, Clone)]
pub(crate) enum CmpExpr<T> {
    CmpOp(Expr<T>, CompareOp, Expr<T>),
    And(CmpTerm<T>, Box<CmpExpr<T>>),
    Or(CmpTerm<T>, Box<CmpExpr<T>>),
    Not(CmpTerm<T>),
    Term(CmpTerm<T>)
}

// Expressions
// Expr = Term BinaryOp Expr
//      | ~Term | Term
//      | CmpExpr ? Expr : Expr 
//      ;
// BinaryOp = +  |  -  |  &  |  "|"  |  ^  ;
// Term = Literal | Ident | ( Expr )  | Expr

#[derive(Debug, Clone)]
pub(crate) enum Term {
    Literal(Literal),
    Ident(Ident),
}

#[derive(Debug, Clone)]
pub(crate) enum BinaryOp {
    Add,
    Sub,
    BitAnd,
    BitOr,
    BitXor,
}

#[derive(Debug, Clone)]
pub(crate) enum Expr<T> {
    Binary(Box<Expr<T>>, BinaryOp, Box<Expr<T>>),
    BinaryNeg(Box<Expr<T>>),
    Ternary(Box<CmpExpr<T>>, Box<Expr<T>>, Box<Expr<T>>),
    Term(T),
}

#[derive(Debug, Clone)]
pub(crate) enum Statement {
    VarDecl(Ident, Type, Expr<Term>),
    Assign(Ident, Expr<Term>),
    SeqAssign(Ident, Expr<Term>),
    IfStmt(CmpExpr<Term>, Vec<Statement>, Option<Vec<Statement>>),
    Return(Expr<Term>),
}

#[derive(Debug, Clone)]
pub(crate) enum Element {
    Function(FunctionDecl, Statement),
    StatefulFunction(FunctionDecl, Vec<(Ident,Type)>, Vec<Statement>, Vec<StateDesc>),
}

#[derive(Debug)]
pub(crate) struct Module {
    elements: Vec<Element>,
}
