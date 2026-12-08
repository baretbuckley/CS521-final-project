use core::panic;
use std::{cmp::Ordering::Greater, collections::{HashMap, HashSet}, todo, unreachable};

use low_luajit::PCallError;

use super::super::super::ast::*;

pub fn get_msb(n: u32) -> u32 {
    let mut pos = 31;
    while n >> (pos) == 0 && pos > 0 {pos -= 1};
    return pos;
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Wire(u32), // state[idx]
    Bus(u32,u32,u32), // (from,to,offset) located at state[from..to] with bus range(offset,to-from)
}
enum VarAssign {
    State(State),
    Local(State),
}

#[derive(Copy, Clone, Debug)]
pub(crate) enum VarRef {
    State(State),
    Local(u32),
    Param(State),
    LitWire(bool),
    LitBus(Value)
}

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

    pub(crate) fn allign(&mut self, other: &Self) {
        if self.from > other.from {
            self.val << (self.from-other.from);
            self.from = other.from;
        }
        if other.to > self.to {self.to = other.to;}
        if (self.to - self.from > 64) {panic!("woah there buster. you're trying to combine two busses with a range wider than any bus known to man kind (64 bits)")}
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
        self.to - self.from + 1
    }



}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        let mut sv = self.val;
        let mut ov = other.val;
        if other.from > self.from {
            if sv << (64-(other.from - self.from)) != 0 {return false;}
            sv >>= (other.from - self.from);
        } else {
            if ov << (64-(self.from - other.from)) != 0 {return false;}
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
        let mut fall_back = std::cmp::Ordering::Equal; // Fallback incase overlapping portion is equal
        if other.from > self.from {
            if sv << (63-(other.from - self.from)) != 0 {fall_back = std::cmp::Ordering::Greater;}
            sv >>= (other.from - self.from);
        } else {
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


#[derive(Debug)]
pub struct Function {
    pub(crate) param_size: u32,
    pub(crate) state_size: u32,
    pub(crate) temp_size: u32,
    pub(crate) init_state: Option<u64>,
    // state: bv::BitVec,
    // temp: bv::BitVec,
    // next_state: bv::BitVec,


    pub(crate) assignments: Vec<(State, Expr<VarRef>)>, // (VarAssign |-> Expr, evaluated?)
    pub(crate) state_assign: Vec<(State, Expr<VarRef>)>,
    pub(crate) return_expr: Expr<VarRef>,
}

// fn add_gate(expr: Expr<VarRef>, cur_gate: Option<AssignGate>, active_gate)

enum PartialReturn {
    Full(Expr<VarRef>),
    PartialIf(CmpExpr<VarRef>, Box<PartialReturn>),
    PartialElse(CmpExpr<VarRef>, Box<PartialReturn>),
    PartialIfElse(CmpExpr<VarRef>, Box<PartialReturn>, Box<PartialReturn>),
    None,
}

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

impl Function {

    fn make_state(var_type: &Type, state_size: &mut u32) -> State {
        match var_type {
            Type::Wire => {
                *state_size += 1;
                State::Wire(*state_size-1)
            },
            Type::Clock => {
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

    // fn type_of_varref(ref: &)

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
            Statement::Assign(ident, expr) => {
                // let var_entry = ;
                if let std::collections::hash_map::Entry::Occupied(entry) = ident_map.entry(ident.clone()) {
                    match entry.get() {
                        VarRef::Local(l) => {
                            let new_state = Self::copy_state(&locals[*l as usize].0, temp_size);
                            locals.push((new_state, Self::process_expr(expr, ident_map)))
                        },
                        VarRef::State(_) => panic!("Don't be assigning to registers all willy nilly, you gotta use sequential assignment operator (\":=\") for that. ({:?})", ident),
                        VarRef::Param(state) => panic!("No assigning parameters here, *I* disallow it"),
                        VarRef::LitWire(_) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
                        VarRef::LitBus(value) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
                    }
                } else {
                    panic!("What are you on about? \"{:?}\"  don't exist, you're living in a land of make believe I say.", ident.clone())
                }

            },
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
            Statement::IfStmt(cmp_expr, if_stmts, else_stmts) => {
                let cmp_expr = Self::process_cmp_expr(cmp_expr, ident_map);
                let mut if_state_assigns = Vec::new();
                let mut else_state_assigns = Vec::new();
                let mut ret_expr = PartialReturn::None;
                let if_ret = Self::process_stmts(if_stmts.into_iter(), ident_map, locals, PartialReturn::None, &mut if_state_assigns, temp_size);
                if let Some(else_st) = else_stmts {
                    let else_ret = Self::process_stmts(else_st.into_iter(), ident_map, locals, PartialReturn::None, &mut else_state_assigns, temp_size);
                    match (&if_ret, &else_ret) {
                        (PartialReturn::Full(if_expr), PartialReturn::Full(else_expr)) => {
                            ret_expr = PartialReturn::Full(Expr::Ternary(Box::new(cmp_expr.clone()), Box::new(if_expr.clone()), Box::new(else_expr.clone())));
                        },
                        (PartialReturn::None, PartialReturn::None) => {
                            ret_expr = PartialReturn::None;
                        },
                        (_, PartialReturn::None) => {
                            ret_expr = PartialReturn::PartialIf(cmp_expr.clone(), Box::new(if_ret));
                        },
                        (PartialReturn::None, _) => {
                            ret_expr = PartialReturn::PartialElse(cmp_expr.clone(), Box::new(else_ret));
                        },
                        (_,_) => {
                            ret_expr = PartialReturn::PartialIfElse(cmp_expr.clone(), Box::new(if_ret), Box::new(else_ret));
                        }
                    }
                } else {
                    if let PartialReturn::None = if_ret {
                        ret_expr = PartialReturn::None;
                    } else {
                        ret_expr = PartialReturn::PartialIf(cmp_expr.clone(), Box::new(if_ret));
                    }
                }

                // Go through else assignments and find ones that don't appear in if
                for (state, expr) in else_state_assigns.iter() {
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
                return Self::process_stmts(stmts_iter, ident_map, locals, ret_expr, state_assigns, temp_size);
            },
            Statement::Return(expr) => {
                return PartialReturn::Full(fill_partial_return(active_ret, Self::process_expr(expr, ident_map)));
            },
        }
        Self::process_stmts(stmts_iter, ident_map, locals, active_ret, state_assigns, temp_size)
    }

    pub fn from_function(decl: FunctionDecl, state: Vec<(Ident, Type)>, stmts: Vec<Statement>) -> Self {
        let mut param_size = 0;
        let mut state_size = 0;
        let mut temp_size = 0;
        let mut ident_map: HashMap<Ident, VarRef> = HashMap::new();
        let mut locals: Vec<(State, Expr<VarRef>)> = Vec::new();
        let mut state_assigns: Vec<(State, Expr<VarRef>)> = Vec::new();

        for (param_ident, param_type) in decl.params {
            let param_state = Self::make_state(&param_type, &mut param_size);
            ident_map.insert(param_ident, VarRef::Param(param_state));
        }

        for (state_ident, state_type) in state.iter() {
            let state_state = Self::make_state(state_type, &mut state_size);
            ident_map.insert(state_ident.clone(), VarRef::State(state_state));
        }

        let partial_return = Self::process_stmts(stmts.into_iter(), &mut ident_map, &mut locals, PartialReturn::None, &mut state_assigns, &mut temp_size);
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



