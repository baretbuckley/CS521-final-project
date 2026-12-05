


// Ast representing the parsed Verylog



pub(crate) struct Ident {
    name: String
}
struct Literal {

}

pub(crate) enum Type {
    Wire,
    Clock,
    Bus(u32, u32),
}



struct FnCall {

}


struct StateDecl {

}

pub(crate) struct FunctionDecl {
    pub(crate) name: Ident,
    pub(crate) params: Vec<(Ident, Type)>,
    pub(crate) ret_type: Type,
}


// State Description

struct StateRule {
    name: Ident,
    return_expr: Expr<Term>,
    transition: StateExpr
}

enum StateExpr {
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

enum CompareOp {
    LT, // <
    LTE, // <=
    GT, // >
    GTE, // >=
    EQ, // ==
    NEQ, // !=
}

enum CmpTerm<T> {
    True,
    False,
    Group(Box<CmpExpr<T>>)
}

enum CmpExpr<T> {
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

enum Term {
    Literal(Literal),
    Ident(Ident),
}

pub(crate) enum BinaryOp {
    Add,
    Sub,
    BitAnd,
    BitOr,
    BitXor,
}

pub(crate) enum Expr<T> {
    Binary(Box<Expr<T>>, BinaryOp, Box<Expr<T>>),
    BinaryNeg(Box<Expr<T>>),
    Ternary(Box<CmpExpr<T>>, Box<Expr<T>>, Box<Expr<T>>),
    Term(T),
}

pub(crate) enum Statement {
    VarDecl(Ident, Type, Expr<Term>),
    Assign(Ident, Expr<Term>),
    SeqAssign(Ident, Expr<Term>),
    IfStmt(CmpExpr<Term>, Vec<Statement>, Option<Vec<Statement>>),
    Return(Expr<Term>),
}

enum Element {
    Description(Ident, FnCall, Vec<StateRule>),
    Function(FunctionDecl, Statement),
    StatefulFunction(FunctionDecl, Vec<(Ident,Type)>, Vec<Statement>),
}

struct Module {
    elements: Vec<Element>,
}
