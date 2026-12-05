


// Ast representing the parsed Verylog



struct Ident {
    name: String
}
struct Literal {

}

enum Type {
    Wire,
    Clock,
    Bus(u32),
}


struct FnCall {

}


struct StateDecl {

}

struct FunctionDecl {
    name: Ident,
    
}


// State Description

struct StateRule {
    name: Ident,
    return_expr: Expr,
    transition: StateExpr
}

enum StateExpr {
    Any,
    State(Ident),
    Optional(Box<StateExpr>, Box<StateExpr>), // Can go to either state (non-deterministically)
    Ternary(CmpExpr, Box<StateExpr>, Box<StateExpr>)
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

enum CmpTerm {
    True,
    False,
    Paren(Box<CmpExpr>)
}

enum CmpExpr {
    CmpOp(Expr, CompareOp, Expr),
    And(CmpTerm, Box<CmpExpr>),
    Or(CmpTerm, Box<CmpExpr>),
    Not(CmpTerm),
    Term(CmpTerm)
}

// Expressions
// Expr = Term BinaryOp Expr
//      | ~Term | Term
//      | CmpExpr ? Expr : Expr 
//      ;
// BinaryOp = +  |  -  |  &  |  "|"  |  ^  ;
// Term = Literal | Ident | ( Expr ) 

enum Term {
    Literal(Literal),
    Ident(Ident),
    Paran(Box<Expr>)
}

enum BinaryOp {
    Add,
    Sub,
    BitAnd,
    BitOr,
    BitXor,
}

enum Expr {
    Binary(Term, BinaryOp, Box<Expr>),
    BinaryNeg(Term),
    Ternary(Box<CmpExpr>, Box<Expr>, Box<Expr>)
}



enum Statement {
    VarDecl(Ident, Type, Expr),
    Assign(Ident, Expr),
    SeqAssign(Ident, Expr),
    IfStmt(CmpExpr, Vec<Statement>, Option<Vec<Statement>>),
    Return(Expr),
}

enum Element {
    Description(Ident, FnCall, Vec<StateRule>),
    Function(FunctionDecl, Statement),
    StatefulFunction(FunctionDecl, StateDecl, Statement),
}

struct Module {
    elements: Vec<Element>,
}
