


// Ast representing the parsed Verylog



struct Ident {

}

struct FnCall {

}

struct StateRule {

}
struct StateDecl {

}

struct FunctionDecl {
    name: Ident,
    
}

enum Statement {

}

enum Element {
    Description(Ident, FnCall, Vec<StateRule>),
    Function(FunctionDecl, Statement),
    StatefulFunction(FunctionDecl, StateDecl, Statement),
}

struct Module {
    elements: Vec<Element>,
}