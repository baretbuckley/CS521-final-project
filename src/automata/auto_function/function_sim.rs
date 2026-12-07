use core::panic;
use std::{cmp::Ordering::Greater, collections::{HashMap, HashSet}, todo, unreachable};

use low_luajit::PCallError;

use super::super::super::ast::*;

pub fn get_msb(n: u32) -> u32 {
    let mut pos = 31;
    while n >> (pos) == 0 && pos > 0 {pos -= 1};
    return pos;
}

#[derive(Copy, Clone)]
pub(crate) enum State {
    Wire(u32), // state[idx]
    Bus(u32,u32,u32), // (from,to,offset) located at state[from..to] with bus range(offset,to-from)
}
enum VarAssign {
    State(State),
    Local(State),
}

#[derive(Copy, Clone)]
pub(crate) enum VarRef {
    State(State),
    Local(u32),
    Param(State),
    LitWire(bool),
    LitBus(Value)
}

#[derive(Copy, Clone)]
pub(crate) struct Value {
    pub(crate) val: u64,
    // From and Two of type, not in val data
    // it is located in val[0:to-from]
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
        if (self.to - self.from > 0) {panic!("woah there buster. you're trying to combine two busses with a range wider than any bus known to man kind (64 bits)")}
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
            if sv << (64-(other.from - self.from)) != 0 {fall_back = std::cmp::Ordering::Greater;}
            sv >>= (other.from - self.from);
        } else {
            if ov << (64-(self.from - other.from)) != 0 {fall_back = std::cmp::Ordering::Less;}
            ov >>= (other.from - self.from);
        }
        let cmp = sv.cmp(&ov);
        match cmp {
            std::cmp::Ordering::Equal => fall_back,
            _ => cmp,
        }
    }
}


pub struct Function {
    pub(crate) params: Vec<usize>, // manually holding as vec to allow iteration
    pub(crate) state_size: usize,
    pub(crate) temp_size: usize,
    pub(crate) init_state: Option<usize>,
    // state: bv::BitVec,
    // temp: bv::BitVec,
    // next_state: bv::BitVec,


    pub(crate) assignments: Vec<(State, Expr<VarRef>)>, // (VarAssign |-> Expr, evaluated?)
    pub(crate) state_assign: Vec<(State, Expr<VarRef>)>,
    pub(crate) return_expr: Expr<VarRef>,
}

enum AssignGate {
    None,
    Open(CmpExpr<VarRef>),
    Partial(CmpExpr<VarRef>, Expr<VarRef>),
    Closed(Expr<VarRef>)
}

// fn add_gate(expr: Expr<VarRef>, cur_gate: Option<AssignGate>, active_gate)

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
            Type::Bus(from, to) => {
                let start: u32 = *state_size;
                *state_size += to-from;
                State::Bus(start, *state_size-1, *from)
            },
            Type::Constant => panic!("WOAH! a constant ain't sized, now how'd you expect it to be state!?"),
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
                    Type::Bus(from, to) => VarRef::LitBus(Value::new_from(from, to, literal.v as u64)),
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

    // fn process_stmts(
    //     stmts: &mut impl Iterator<Item=Statement>,
    //     ident_map: &mut HashMap<Ident, VarRef>,
    //     locals: &mut Vec<(State, Expr<VarRef>)>,
    //     active_gate: Option<AssignGate>,
    //     state_gates: HashMap<Ident, AssignGate>,
    //     param_size: &mut u32,
    //     temp_size: &mut u32,
    // ) -> Option<Expr<VarRef>> {
    //     let stmt = match stmts.next() {
    //         None => return None,
    //         Some(s) => s,
    //     };
    //     match stmt {
    //         Statement::VarDecl(ident, var_type, expr) => {
    //             let var_state = Self::make_state(&var_type, temp_size);
    //             let expr = Self::process_expr(expr, ident_map);
    //             let var_entry = ident_map.entry(ident);
    //             match var_entry {
    //                 std::collections::hash_map::Entry::Occupied(occupied_entry) => panic!("Woah, you trying to re declare a variable on me? not on my watch! ({:?})", occupied_entry.key()),
    //                 std::collections::hash_map::Entry::Vacant(vacant_entry) => {
    //                     locals.push((var_state, expr));
    //                     vacant_entry.insert(VarRef::Local((locals.len()-1) as u32));
    //                 },
    //             }
    //         },
    //         Statement::Assign(ident, expr) => {
    //             // let var_entry = ;
    //             if let std::collections::hash_map::Entry::Occupied(entry) = ident_map.entry(ident.clone()) {
    //                 match entry.get() {
    //                     VarRef::State(state) => {
    //                         let state_gate = state_gates.get(&ident);
    //                         match state_gate {
    //                             Some(_) => todo!(),
    //                             None => {
    //                                 if let Some(gate) = active_gate {

    //                                 }
    //                             },
    //                         }

    //                     },
    //                     VarRef::Local(l) => {
    //                         locals.push((locals[*l as usize].0, Self::process_expr(expr, ident_map)))
    //                     },
    //                     VarRef::Param(state) => panic!("No assigning parameters here, *I* disallow it"),
    //                     VarRef::LitWire(_) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
    //                     VarRef::LitBus(value) => panic!("Are you assigning to a literal?!?! How'd you evan do that? ...don't"),
    //                 }
    //             } else {
    //                 panic!("What are you on about? \"{:?}\"  don't exist, you're living in a land of make believe I say.", ident)
    //             }

    //         },
    //         Statement::SeqAssign(ident, expr) => todo!(),
    //         Statement::IfStmt(cmp_expr, statements, statements1) => todo!(),
    //         Statement::Return(expr) => todo!(),
    //     }
    //     Self::process_stmts(stmts, ident_map, locals, state_assigns, param_size, temp_size)
    // }

}



