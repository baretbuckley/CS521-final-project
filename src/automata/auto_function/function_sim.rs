//! Expression evaluation functions for emulating Verylog functions

use core::panic;
use std::{cmp::Ordering::Greater, collections::{HashMap, HashSet}, todo, unreachable};

use low_luajit::PCallError;

use super::super::super::ast::*;


/// Simple method for access most significant big of u32
pub fn get_msb(n: u32) -> u32 {
    let mut pos = 31;
    while n >> (pos) == 0 && pos > 0 {pos -= 1};
    return pos;
}


/// Internal state reference
/// state object should be paired with bitvec which the
/// state indexes into
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Wire(u32), // state[idx]
    Bus(u32,u32,u32), // (from,to,offset) located at state[from..to] with bus range(offset,to-from)
}

/// Expression variable reference
/// Literals: stored by value
/// state: State object indexing into state bitvec
/// params: State object indexing into param bitvec
/// local: index into related expression in Function object
#[derive(Copy, Clone, Debug)]
pub(crate) enum VarRef {
    State(State),
    Local(u32),
    Param(State),
    LitWire(bool),
    LitBus(Value)
}

/// Object for storing arbitrary bus value
/// bus can have any indicies however total convered length
/// can be at most 64bit
/// [^note]: indecies are inclusive
#[derive(Copy, Clone, Debug)]
pub(crate) struct Value {
    pub(crate) val: u64,
    // From and Two of type, not in val data
    // it is located in val[0:to-from+1]
    from: u32, to: u32 
}

impl Value {

    pub(crate) fn new(from: u32, to: u32) -> Self{
        if to-from > 63 {panic!("Tried to create a value larger than 64 bits, we don't do that here")}
        Value {val: 0, from, to}
    }

    pub(crate) fn new_from(from: u32, to: u32, val: u64) -> Self {
        if to-from > 63 {panic!("Tried to create a value larger than 64 bits, we don't do that here")}
        Value {val, to, from}
    }

    /// Pads self so that its range includes other
    /// the result guarantees that self.from <= other.from and self.to >= other.to
    /// #Panics
    /// panics if the resulting range is larger than 64 bits
    pub(crate) fn allign(&mut self, other: &Self) {
        if self.from > other.from {
            self.val << (self.from-other.from);
            self.from = other.from;
        }
        if other.to > self.to {self.to = other.to;}
        if (self.to - self.from > 63) {panic!("woah there buster. you're trying to combine two busses with a range wider than any bus known to man kind (64 bits)")}
    }

    pub(crate) fn add(&mut self, other: &Self) -> &Self {
        self.allign(other);
        self.val += other.val << (other.from-self.from);
        self
    }

    pub(crate) fn sub(&mut self, other: &Self) -> &Self {
        self.allign(other);
        self.val -= other.val << (other.from-self.from);
        return self;
    }

    pub(crate) fn and(&mut self, other: &Self) -> &Self {
        self.allign(other);
        self.val &= other.val << (other.from-self.from);
        return self;
    }

    pub(crate) fn or(&mut self, other: &Self) -> &Self {
        self.allign(other);
        self.val |= other.val << (other.from-self.from);
        return self;
    }
    pub(crate) fn xor(&mut self, other: &Self) -> &Self {
        self.allign(other);
        self.val ^= other.val << (other.from-self.from);
        return self;
    }

    pub(crate) fn neg(&mut self) -> &Self {
        self.val = !(self.val);
        // Zero out extra bits stored in value,
        // makes allignment easier above
        let extra_bits = (63-self.from-self.to);
        self.val = (self.val << extra_bits) >> extra_bits;
        return self;
    }

    pub(crate) fn width(&self) -> u32 {
        self.to - self.from + 1 // range is inclusive so +1
    }



}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        let mut sv = self.val;
        let mut ov = other.val;
        if other.from > self.from {
            // if self range contains less significant bits, check if any are 1, and return false if so
            if other.from - self.from >= 64 || sv << (64-(other.from - self.from)) != 0 {return false;}
            // all bits less significant than other must be 0 so we can get rid of them (also alligns bits)
            sv >>= (other.from - self.from);
        } else {
            // Otherwise other may contain bits less significant than in self's range
            // so check if any are 1
            if (self.from - other.from) >= 64 || ov << (63-(self.from - other.from)) != 0 {return false;}
            // Otherwise we can get rid of the less significant bits (also alligns bits)
            ov >>= (other.from - self.from);
        }
        sv == ov
    }
}

impl Eq for Value {

}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let mut sv = self.val;
        let mut ov = other.val;

        // Fallback incase overlapping portion is equal
        // This handles the case that one bus has values less than the other, and fallback is based on that
        let mut fall_back = std::cmp::Ordering::Equal; 

        if other.from > self.from {
            // if self contains bits less than other
            // If any self's bits below range of other, then set fall back to sv beign greate
            if sv << (63-(other.from - self.from)) != 0 {fall_back = std::cmp::Ordering::Greater;}
            sv >>= (other.from - self.from);
        } else {
            // if other contains bits less than self
            // If any of other's bits below range of self are on, then set fall back to sv beign greate
            if ov << (63-(self.from - other.from)) != 0 {fall_back = std::cmp::Ordering::Less;}
            ov >>= (other.from - self.from);
        }
        let cmp = sv.cmp(&ov);
        match cmp {
            std::cmp::Ordering::Equal => fall_back,
            _ => cmp,
        }
    }
}


/// Structure holds a expression representation of the function.
/// all statements are converted into an expression for each local var,
/// register assignment, and return.
/// Variable references and literals are converted into VarRef types.
#[derive(Debug)]
pub struct Function {
    // bitvec sizes use for objects running the function
    pub(crate) param_size: u32, // Combined bits of all parameters
    pub(crate) state_size: u32, // Total # of bits of state ragisters
    pub(crate) temp_size: u32, // Total # of bits used to handle temp variables
    
    // Optiona initial state, defaults to 0
    pub(crate) init_state: Option<u64>,

    pub(crate) assignments: Vec<(State, Expr<VarRef>)>, // Temp variable assignments 
    pub(crate) state_assign: Vec<(State, Expr<VarRef>)>, // Register sequential assignments
    pub(crate) return_expr: Expr<VarRef>,
}

/// Parital return handles keeping track of conditional returns as the statements
/// are processed. and active partial return is maintained through the process and at
/// a return statment all empty spaces are replaced with the return expression
/// The partialReturn tree is then assembled when handling branching statements
#[derive(Clone)]
enum PartialReturn {
    Full(Expr<VarRef>),
    PartialIf(CmpExpr<VarRef>, Box<PartialReturn>),
    PartialElse(CmpExpr<VarRef>, Box<PartialReturn>),
    PartialIfElse(CmpExpr<VarRef>, Box<PartialReturn>, Box<PartialReturn>),
    None,
}

/// Fill empty portions of a partial return statement into a complete expression
fn fill_partial_return(partial: PartialReturn, default: Expr<VarRef>) -> Expr<VarRef> {
    match partial {
        PartialReturn::Full(expr) => expr,
        PartialReturn::PartialIf(cmp_expr, if_expr) => {
            let if_expr = fill_partial_return(*if_expr, default.clone());
            Expr::Ternary(Box::new(cmp_expr), Box::new(if_expr), Box::new(default))
        },
        PartialReturn::PartialElse(cmp_expr, else_expr) => {
            let else_expr = fill_partial_return(*else_expr, default.clone());
            Expr::Ternary(Box::new(cmp_expr), Box::new(default), Box::new(else_expr))
        },
        PartialReturn::PartialIfElse(cmp_expr, if_expr, else_expr) => {
            let if_expr = fill_partial_return(*if_expr, default.clone());
            let else_expr = fill_partial_return(*else_expr, default.clone());
            Expr::Ternary(Box::new(cmp_expr), Box::new(if_expr), Box::new(else_expr))
        },
        PartialReturn::None => default,
    }
}


/// Fill empty portions of the root_partial return with the tail partial return
/// this enables combining partial returns
fn fill_partial_with_partial(root_partial: PartialReturn, tail_partial: &PartialReturn) -> PartialReturn {
    match root_partial {
        PartialReturn::Full(expr) => PartialReturn::Full(expr), // No space to add tail
        PartialReturn::PartialIf(cmp_expr, partial_return) => {
            PartialReturn::PartialIfElse(cmp_expr, partial_return, Box::new(tail_partial.clone()))
        },
        PartialReturn::PartialElse(cmp_expr, partial_return) => {
            PartialReturn::PartialIfElse(cmp_expr, Box::new(tail_partial.clone()), partial_return)
        },
        PartialReturn::PartialIfElse(cmp_expr, if_ret, else_ret) => {
            PartialReturn::PartialIfElse(
                cmp_expr, 
                Box::new(fill_partial_with_partial(*if_ret, tail_partial)),
                Box::new(fill_partial_with_partial(*else_ret, tail_partial)),
            )
        },
        PartialReturn::None => tail_partial.clone(),
    }
}

fn combine_partial_return(condition: CmpExpr<VarRef>, partial1: PartialReturn, partial2: PartialReturn) -> PartialReturn {
    match (&partial1, &partial2) {
        (PartialReturn::Full(l), PartialReturn::Full(r)) => {
            PartialReturn::Full(Expr::Ternary(Box::new(condition), Box::new(l.clone()), Box::new(r.clone())))
        },
        (PartialReturn::None, PartialReturn::None) => {
            PartialReturn::None
        },
        (_, PartialReturn::None) => { // 
            PartialReturn::PartialIf(condition, Box::new(partial1))
        },
        (PartialReturn::None, _) => {
            PartialReturn::PartialElse(condition, Box::new(partial2))
        },
        (_,_) => {
            PartialReturn::PartialIfElse(condition, Box::new(partial1), Box::new(partial2))
        }
    }
}

impl Function {

    /// Make a state reference object. The state_size is incremented based on size of type
    /// and the state object will index into that location
    /// Current implemenation does not support clock state.
    /// constants aren't sized and can't be made into state
    fn make_state(var_type: &Type, state_size: &mut u32) -> State {
        match var_type {
            Type::Wire => {
                *state_size += 1;
                State::Wire(*state_size-1)
            },
            Type::Clock => { 
                // To limit scope clock values aren't handled and the language doesn't 
                // support any practical use for them yet anyways
                panic!("oh... we don't support clock types as variables yet...");
                unreachable!()
            },
            Type::Bus(to, from) => {
                println!("Making wire from {} to {}.", *from, *to);
                let start: u32 = *state_size;
                *state_size += to-from+1;
                State::Bus(start, *state_size-1, *from)
            },
            Type::Constant => panic!("WOAH! a constant ain't sized, now how'd you expect it to be state!?"),
        }
    }

    /// Copy from a state reference. New state will be the same size but a new location in state space
    /// will be allocated
    fn copy_state(state_ref: &State, state_size: &mut u32) -> State {
        match state_ref {
            State::Wire(_) => {
                *state_size += 1;
                State::Wire(*state_size-1)
            },
            State::Bus(from, to, off) => {
                let start = *state_size;
                *state_size += to-from+1;
                State::Bus(start, *state_size-1, *off)
            },
        }
    }

    /// Convert cmp expression from Term used in AST, to VarRef used in interpretor
    fn process_cmp_expr(
        cmp: CmpExpr<Term>,
        ident_map: &mut HashMap<Ident, VarRef>,
    ) -> CmpExpr<VarRef> {
        match cmp {
            CmpExpr::CmpOp(lexpr, compare_op, rexpr) =>
                CmpExpr::CmpOp(Self::process_expr(lexpr, ident_map), compare_op, Self::process_expr(rexpr, ident_map)),
            CmpExpr::And(lexpr, rexpr) =>
                CmpExpr::And(Box::new(Self::process_cmp_expr(*lexpr, ident_map)), Box::new(Self::process_cmp_expr(*rexpr, ident_map))),
            CmpExpr::Or(lexpr, rexpr) => 
                CmpExpr::Or(Box::new(Self::process_cmp_expr(*lexpr, ident_map)), Box::new(Self::process_cmp_expr(*rexpr, ident_map))),
            CmpExpr::Not(cmp_expr) => 
                CmpExpr::Not(Box::new(Self::process_cmp_expr(*cmp_expr, ident_map))),
            CmpExpr::True => CmpExpr::True,
            CmpExpr::False => CmpExpr::False,
        }
    }

    /// Convert a Term from the AST to VarRef.
    /// ident_map contains all in scope variables
    /// constants are then reduced to a Value type
    /// panics! on unknown ident
    fn process_term(
        term: Term,
        ident_map: &mut HashMap<Ident, VarRef>
    ) -> VarRef {
        match term {
            Term::Literal(literal) => {
                match literal.tp {
                    Type::Constant => VarRef::LitBus(Value::new_from(0, get_msb(literal.v), literal.v as u64)),
                    Type::Wire => VarRef::LitWire(literal.v != 0),
                    Type::Clock => VarRef::LitWire(literal.v != 0),
                    Type::Bus(to, from) => VarRef::LitBus(Value::new_from(from, to, literal.v as u64)),
                }
            },
            Term::Ident(ident) => {
                match ident_map.entry(ident.clone()) {
                    std::collections::hash_map::Entry::Occupied(occupied_entry) => 
                        *occupied_entry.get(),
                    std::collections::hash_map::Entry::Vacant(vacant_entry) =>
                        panic!("Now this \"{:?}\" just don't exist. I don't know when, how, or what you want to do with it, but it won't work.", ident),
                }
            },
        }
    }

    /// Convert expression from Term used in AST, to VarRef used in interpretor
    fn process_expr(
        expr: Expr<Term>,
        ident_map: &mut HashMap<Ident, VarRef>,
    ) -> Expr<VarRef> {
        match expr {
            Expr::Binary(lexpr, binary_op, rexpr) => {
                Expr::<VarRef>::Binary(
                    Box::new(Self::process_expr(*lexpr, ident_map)),
                    binary_op,
                    Box::new(Self::process_expr(*rexpr, ident_map)),
                )
            },
            Expr::BinaryNeg(expr) => {
                Expr::BinaryNeg(Box::new(Self::process_expr(*expr, ident_map)))
            },
            Expr::Ternary(cmp_expr, if_expr, else_expr) => {
                Expr::Ternary(
                    Box::new(Self::process_cmp_expr(*cmp_expr, ident_map)),
                    Box::new(Self::process_expr(*if_expr, ident_map)),
                    Box::new(Self::process_expr(*else_expr, ident_map)),
                )
            },
            Expr::Term(t) => {
                Expr::Term(Self::process_term(t, ident_map))
            },
        }
    }


    /// Process statements of if block and else block (if exists)
    /// Combine and maintain the active partial return expression
    /// Gather new sequential assignments in blocks and combine expressions
    ///  (If only one branch sequentially assigns, defaults to maintaining current value in other branch)
    fn handle_if_statment(
        cmp_expr: CmpExpr<Term>, 
        if_stmts: Vec<Statement>,
        else_stmts: Option<Vec<Statement>>,
        mut rest_stmts: impl Iterator<Item=Statement>,
        ident_map: &mut HashMap<Ident, VarRef>,
        locals: &mut Vec<(State, Expr<VarRef>)>,
        active_ret: PartialReturn,
        state_assigns: &mut Vec<(State, Expr<VarRef>)>,
        temp_size: &mut u32,
    ) -> PartialReturn {
        // 
        let cmp_expr = Self::process_cmp_expr(cmp_expr, ident_map);

        // Creat fresh state assignment vectors, will be combined with state_assigns later
        let mut if_state_assigns = Vec::new();
        let mut else_state_assigns = Vec::new();

        // create cloned ident_map and process if block, prevents scope from going back
        let mut if_imap = ident_map.clone();
        let if_ret = Self::process_stmts(if_stmts.into_iter(), &mut if_imap, locals, PartialReturn::None, &mut if_state_assigns, temp_size);
       
        // If theres an else block process it    
        let else_ret = if let Some(else_st) = else_stmts {
            let mut else_imap = ident_map.clone();
            Self::process_stmts(else_st.into_iter(), &mut else_imap, locals, PartialReturn::None, &mut else_state_assigns, temp_size)
        } else {
            PartialReturn::None
        };

        // Combine partial returns 
        let if_else_ret = combine_partial_return(cmp_expr.clone(), if_ret, else_ret);
        
        // Insert branch return into active partial return
        let new_ret = fill_partial_with_partial(active_ret, &if_else_ret);

        // Combine if and else state assigns to state_assigns
        // If it only only one branch sequentially assigns for a register
        // assume value is maintained (i.e. `reg_var := reg_var`) in other brach

        // Go through else assignments and find ones that don't appear in if
        for (state, expr) in else_state_assigns.iter() {
            if let Some(_) = state_assigns.iter().find(|(s, _)| *s == *state) {panic!("I see someones trying to sequentially assign to one register twice, you should know only 1 driver per register :(")}
            if !if_state_assigns.iter().any(|(s, _)| *s == *state) {
                // Only the else branch assigns, use the current state value for the if branch
                let current_state_value = Expr::Term(VarRef::State(*state));
                let merged_expr = Expr::Ternary(
                    Box::new(cmp_expr.clone()),
                    Box::new(current_state_value),
                    Box::new(expr.clone()),
                );
                state_assigns.push((*state, merged_expr));
            }
        }
        
        // This is terrebly inefficient, but we are going back through but the other way
        // Merge rest of the state assignments from both branches
        for (state, expr) in if_state_assigns {
            if let Some(_) = state_assigns.iter().find(|(s, _)| *s == state) {panic!("I see someones trying to sequentially assign to one register twice, you should know only 1 driver per register :(")}
            if let Some((_, else_expr)) = else_state_assigns.iter().find(|(s, _)| *s == state) {
                let merged_expr = Expr::Ternary(
                    Box::new(cmp_expr.clone()),
                    Box::new(expr),
                    Box::new(else_expr.clone()),
                );

                state_assigns.push((state, merged_expr));
            } else {
                // Only the if branch assigns, use the current state value for the else branch
                let current_state_value = Expr::Term(VarRef::State(state));
                let merged_expr = Expr::Ternary(
                    Box::new(cmp_expr.clone()),
                    Box::new(expr),
                    Box::new(current_state_value),
                );
                state_assigns.push((state, merged_expr));
            }
        }

        return Self::process_stmts(rest_stmts, ident_map, locals, new_ret, state_assigns, temp_size);
    }

    /// Process statements from Relying on AST Term into set of expressions using VarRef
    fn process_stmts(
        mut stmts_iter: impl Iterator<Item=Statement>,
        ident_map: &mut HashMap<Ident, VarRef>,
        locals: &mut Vec<(State, Expr<VarRef>)>,
        active_ret: PartialReturn,
        state_assigns: &mut Vec<(State, Expr<VarRef>)>,
        temp_size: &mut u32,
    ) -> PartialReturn {
        let stmt = match stmts_iter.next() {
            None => return PartialReturn::None,
            Some(s) => s,
        };

        match stmt {

            // Variable declaration
            // Add varable state to temp space and add a new assignment expression expressing it
            // Panics if declaration shadows previous variable
            Statement::VarDecl(ident, var_type, expr) => {
                let var_state = Self::make_state(&var_type, temp_size);
                let expr = Self::process_expr(expr, ident_map);
                let var_entry = ident_map.entry(ident);
                match var_entry {
                    std::collections::hash_map::Entry::Occupied(occupied_entry) => 
                        panic!("Woah, you trying to re declare a variable on me? not on my watch! ({:?})", occupied_entry.key()),
                    std::collections::hash_map::Entry::Vacant(vacant_entry) => {
                        locals.push((var_state, expr));
                        vacant_entry.insert(VarRef::Local((locals.len()-1) as u32));
                    },
                }
            },

            // Assignment converts to SSA by copying state space and replacing the variables VarRef in the ident map
            // panics if assigning to non local variable (registers must use sequential logic) or on unknown ident
            Statement::Assign(ident, expr) => {
                // let var_entry = ;
                panic!("Woah, woah, woah, slow down, we don't do that reassignment 'round here. it SSA only")
                // The reassignment didn't work well for converting to expressions so we turned it off.
                // Further effert can be taken to fix the issue to ensure correctness with reassignment

                // if let std::collections::hash_map::Entry::Occupied(entry) = ident_map.entry(ident.clone()) {
                   
                //     // match entry.get() {
                //     //     VarRef::Local(l) => {
                //     //         let new_state = Self::copy_state(&locals[*l as usize].0, temp_size);
                //     //         locals.push((new_state, Self::process_expr(expr, ident_map)));
                //     //         ident_map.insert(ident, VarRef::Local((locals.len()-1) as u32));
                //     //     },
                //     //     VarRef::State(_) => panic!("Don't be assigning to registers all willy nilly, you gotta use sequential assignment operator (\":=\") for that. ({:?})", ident),
                //     //     VarRef::Param(state) => panic!("No assigning parameters here, *I* disallow it"),
                //     //     VarRef::LitWire(_) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
                //     //     VarRef::LitBus(value) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
                //     // }
                // } else {
                //     panic!("What are you on about? \"{:?}\"  don't exist, you're living in a land of make believe I say.", ident.clone())
                // }
            },

            // Add sequential assignment
            // function maintains track of past sequential assigns in vec
            // If ident was already assigned in it panic, otherwise insert it 
            Statement::SeqAssign(ident, expr) =>  {
                let reg_state = match ident_map.get(&ident) {
                    Some(VarRef::State(state)) => *state,
                    Some(_) => panic!("Now, now, we can only be sequentailly assigning registers, last I checked \"{:?}\" ain't no register.", ident),
                    None => panic!("What are you on about? \"{:?}\"  don't exist, you're living in a land of make believe I say.", ident),
                };
                let state_gate = state_assigns.iter().find(|(state, _)| *state == reg_state);
                match state_gate {
                    Some(_) => {
                        panic!("Woah, don't you know how sequential logic works? You can't be assigning \"{:?}\"multiple times (only one driver per wire).", ident)
                    }
                    None => {
                        let new_expr = Self::process_expr(expr, ident_map);
                        state_assigns.push((reg_state, new_expr));
                    }
                    _ => panic!("Invalid sequential assignment for identifier: {:?}", ident),
                }
            },

            // Process statements of if block and else block (if exists)
            // Combine and maintain the active partial return expression
            // Gather new sequential assignments in blocks and combine expressions
            //  (If only one branch sequentially assigns, defaults to maintaining current value in other branch)
            Statement::IfStmt(cmp_expr, if_stmts, else_stmts) => {
                return Self::handle_if_statment(cmp_expr, if_stmts, else_stmts, stmts_iter, ident_map, locals, active_ret, state_assigns, temp_size)
            },

            // Fill partial return with expression (for any return condition not handled by active_ret fill with the current return expr)
            // Also short circuit and don't handle further statements
            Statement::Return(expr) => {
                return PartialReturn::Full(fill_partial_return(active_ret, Self::process_expr(expr, ident_map)));
            },
        }
        Self::process_stmts(stmts_iter, ident_map, locals, active_ret, state_assigns, temp_size)
    }


    /// Construct a function object from the given function declaration and definition.
    /// The statements are remapped into equivalent expressions of outputs
    pub fn from_function(decl: FunctionDecl, state: Vec<(Ident, Type)>, stmts: Vec<Statement>) -> Self {

        // Note the implementation converts statements into expressions
        // in the current implementation this doesn't hold significant benift, however
        // This allows caching shared intermediary values, future additions can add
        // A dependacny mapping so that iterating over parameter space should only
        // recompute what is dependant on the change. 
        // This means if only 1 param changes, output based on other params shouldn't be recomputed

        // Size of each variable space in bits
        let mut param_size = 0;
        let mut state_size = 0;
        let mut temp_size = 0;

        // Identifier mapping to respective variable referance
        let mut ident_map: HashMap<Ident, VarRef> = HashMap::new();

        // Local variable assignments
        let mut locals: Vec<(State, Expr<VarRef>)> = Vec::new();
        // Register sequential assignments
        let mut state_assigns: Vec<(State, Expr<VarRef>)> = Vec::new();

        // First allocate each param in param bit space, and add to ident_map
        for (param_ident, param_type) in decl.params {
            let param_state = Self::make_state(&param_type, &mut param_size);
            ident_map.insert(param_ident, VarRef::Param(param_state));
        }

        // Then allocate space for each state register and add to ident_map
        for (state_ident, state_type) in state.iter() {
            let state_state = Self::make_state(state_type, &mut state_size);
            ident_map.insert(state_ident.clone(), VarRef::State(state_state));
        }

        // Process statemnts to build up expressions
        let partial_return = Self::process_stmts(stmts.into_iter(), &mut ident_map, &mut locals, PartialReturn::None, &mut state_assigns, &mut temp_size);
        // If partial return isn't full, that means there exists control flow path that doesn't have a return value
        let return_expr = match partial_return {
            PartialReturn::Full(expr) => expr,
            _ => panic!("I think you might be missing a return there buster."),
        };

        Function {
            param_size: param_size,
            state_size: state_size,
            temp_size: temp_size,
            init_state: None,
            assignments: locals,
            state_assign: state_assigns,
            return_expr,
        }
    }

}



