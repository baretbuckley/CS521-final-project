use std::{cmp::Ordering::Greater, collections::HashMap, todo, unreachable};

use low_luajit::PCallError;

use super::super::super::ast::*;


pub(crate) enum State {
    Wire(u32), // state[idx]
    Bus(u32,u32,u32), // (from,to,offset) located at state[from..to] with bus range(offset,to-from)
}
enum VarAssign {
    State(State),
    Local(State),
}

pub(crate) enum VarRef {
    State(State),
    Local(u32),
    Param(State),
    LitWire(bool),
    LitBus(Value)
}

#[derive(Copy, Clone)]
pub(crate) struct Value {
    val: u64,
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

impl Function {

    // fn make_state(var_type: &Type, state_size: &mut u32) -> State {
    //     match var_type {
    //         Type::Wire => {
    //             *state_size += 1;
    //             State::Wire(*state_size-1)
    //         },
    //         Type::Clock => {
    //             panic!("oh... we don't support clock types as variables yet...");
    //             unreachable!()
    //         },
    //         Type::Bus(from, to) => {
    //             let start: u32 = *state_size;
    //             *state_size += to-from;
    //             State::Bus(start, *state_size-1, *from)
    //         },
    //         Type::Constant => todo!(),
    //     }
    // }

    // fn process_stmts(
    //     stmts: impl Iterator<Item=Statement>,
    //     ident_map: &HashMap<Ident, VarRef>,
    //     param_size: &mut u32,
    //     state_size: &mut u32,
    //     temp_size: &mut u32,
    // ) -> () {
    //     let stmt = match stmts.next() {
    //         None => return,
    //         Some(s) => s,
    //     };
    //     match stmt {
    //         Statement::VarDecl(ident, var_type, expr) => {
    //             let var_state = Self::make_state(&var_type, &mut temp_size);
    //             let var_entry = ident_map.entry(ident);
    //             match var_entry {
    //                 std::collections::hash_map::Entry::Occupied(occupied_entry) => panic!("Woah, you trying to re initialize a variable on me? not on my watch"),
    //                 std::collections::hash_map::Entry::Vacant(vacant_entry) => todo!(),
    //             }
    //         },
    //         Statement::Assign(ident, expr) => todo!(),
    //         Statement::SeqAssign(ident, expr) => todo!(),
    //         Statement::IfStmt(cmp_expr, statements, statements1) => todo!(),
    //         Statement::Return(expr) => todo!(),
    //     }
    // }

    // pub fn new_from(fn_decl: FunctionDecl, state: Vec<(Ident,Type)>, stmts: Vec<Statement>) -> Self {
    //     let ident_map: HashMap<Ident,VarRef> = HashMap::new();
    //     let param_size: u32 = 0;
    //     let state_size: u32 = 0;
    //     let temp_size: u32 = 0;


    //     // Process params while also getting a count for amount of bits needed for it
    //     ident_map.extend(
    //         fn_decl.params.iter()
    //         .map(|(id, ty)|  {
    //             (id, VarRef::Param(Self::make_state(ty, &mut state_size)))
    //         })
    //     );
    //     // Handle state
    //     ident_map.extend(
    //         state.iter()
    //         .map(|(id, ty)|  {
    //             (id, VarRef::Param(Self::make_state(ty, &mut state_size)))
    //         })
    //     );
        
    //     for stmt in stmts {
    //         match stmt {
    //             Statement::VarDecl(ident, var_type, expr) => {
    //                 let var_state = Self::make_state(&var_type, &mut temp_size);

    //             },
    //             Statement::Assign(ident, expr) => todo!(),
    //             Statement::SeqAssign(ident, expr) => todo!(),
    //             Statement::IfStmt(cmp_expr, statements, statements1) => todo!(),
    //             Statement::Return(expr) => todo!(),
    //         }
    //     }

    //     todo!()
    // }

    // fn grab_value(
    //     state_ref: &State,
    //     state_space: &bv::BitSlice, 
    // ) -> Value {
    //     return Value::new(0,0);
    // }

    // fn store_value(
    //     val: &Value,
    //     state_ref: &State,
    //     state_space: &mut bv::BitSlice, 
    // ) -> () {
        
    // }



    // fn evaluate_term(
    //     &self,
    //     term: &VarRef,
    //     param_state: &bv::BitSlice,
    //     cur_state: &bv::BitSlice, 
    //     temp_space: &mut bv::BitSlice, 
    //     next_state: &mut bv::BitSlice,
    //     temp_cached: &mut Vec<bool>
    // ) -> Value {
    //     match term { // TODO after replacing with Joe's util library, fix
    //         VarRef::State(state) => {
    //             Self::grab_value(state, cur_state)
    //         },
    //         VarRef::Local(i) =>  {
    //             if temp_cached[*i as usize] {
    //                 Self::grab_value(&self.assignments[*i as usize].0, temp_space)
    //             } else {
    //                 temp_cached[*i as usize] = true;
    //                 let val = self.evaluate_expr(&self.assignments[*i as usize].1, param_state, cur_state, temp_space, next_state, temp_cached);
    //                 Self::store_value(&val, &self.assignments[*i as usize].0, temp_space);
    //                 val
    //             }
    //         },
    //         VarRef::Param(state) => {
    //             Self::grab_value(state, param_state)
    //         },
    //         VarRef::LitWire(lit) => Value::new_from(0,0,if *lit {1} else {0}),
    //         VarRef::LitBus(lit) => *lit,
    //     }
    // }

    // fn evaluate_cmp_term(
    //     &self,
    //     term: &CmpTerm<VarRef>,
    //     param_state: &bv::BitSlice,
    //     cur_state: &bv::BitSlice, 
    //     temp_space: &mut bv::BitSlice, 
    //     next_state: &mut bv::BitSlice,
    //     temp_cached: &mut Vec<bool>
    // ) -> bool {
    //     match term {
    //         CmpTerm::True => true,
    //         CmpTerm::False => false,
    //         CmpTerm::Group(cmp_expr) => 
    //             self.evaluate_cmp(cmp_expr, param_state, cur_state, temp_space, next_state, temp_cached),
    //     }
    // }

    // fn evaluate_cmp(
    //     &self,
    //     cmp: &CmpExpr<VarRef>,
    //     param_state: &bv::BitSlice,
    //     cur_state: &bv::BitSlice, 
    //     temp_space: &mut bv::BitSlice, 
    //     next_state: &mut bv::BitSlice,
    //     temp_cached: &mut Vec<bool>
    // ) -> bool {
    //     match cmp {
    //         CmpExpr::CmpOp(expr_l, compare_op, expr_r) => {
    //             let mut l = self.evaluate_expr(expr_l, param_state, cur_state, temp_space, next_state, temp_cached);
    //             let r = self.evaluate_expr(expr_r, param_state, cur_state, temp_space, next_state, temp_cached);
    //             match compare_op {
    //                 CompareOp::LT => l < r,
    //                 CompareOp::LTE => l <= r,
    //                 CompareOp::GT => l > r,
    //                 CompareOp::GTE => l >= r,
    //                 CompareOp::EQ => l == r,
    //                 CompareOp::NEQ => l != r,
    //             }
    //         },
    //         CmpExpr::And(cmp_term, cmp_expr) => {
    //             self.evaluate_cmp_term(cmp_term, param_state, cur_state, temp_space, next_state, temp_cached)
    //             && self.evaluate_cmp(cmp_expr, param_state, cur_state, temp_space, next_state, temp_cached)
    //         },
    //         CmpExpr::Or(cmp_term, cmp_expr) => {
    //             self.evaluate_cmp_term(cmp_term, param_state, cur_state, temp_space, next_state, temp_cached)
    //             || self.evaluate_cmp(cmp_expr, param_state, cur_state, temp_space, next_state, temp_cached)
    //         },
    //         CmpExpr::Not(cmp_term) =>
    //             !self.evaluate_cmp_term(cmp_term, param_state, cur_state, temp_space, next_state, temp_cached),
    //         CmpExpr::Term(cmp_term) => 
    //             self.evaluate_cmp_term(cmp_term, param_state, cur_state, temp_space, next_state, temp_cached),
    //     }
    // }

    // fn evaluate_expr(
    //     &self,
    //     expr: &Expr<VarRef>,
    //     param_state: &bv::BitSlice,
    //     cur_state: &bv::BitSlice, 
    //     temp_space: &mut bv::BitSlice, 
    //     next_state: &mut bv::BitSlice,
    //     temp_cached: &mut Vec<bool>
    // ) -> Value {
    //     match expr {
    //         Expr::Binary(expr_l, binary_op, expr_r) => {
    //             let mut l = self.evaluate_expr(expr_l, param_state, cur_state, temp_space, next_state, temp_cached);
    //             let r = self.evaluate_expr(expr_r, param_state, cur_state, temp_space, next_state, temp_cached);
    //             match binary_op {
    //                 BinaryOp::Add => *l.add(&r),
    //                 BinaryOp::Sub => *l.sub(&r),
    //                 BinaryOp::BitAnd => *l.and(&r),
    //                 BinaryOp::BitOr => *l.or(&r),
    //                 BinaryOp::BitXor => *l.xor(&r),
    //             }
    //         },
    //         Expr::BinaryNeg(expr) => 
    //             *self.evaluate_expr(expr, param_state, cur_state, temp_space, next_state, temp_cached).neg(),
    //         Expr::Ternary(cmp_expr, if_expr, else_expr) => {
    //             let cond = self.evaluate_cmp(cmp_expr, param_state, cur_state, temp_space, next_state, temp_cached);
    //             if (cond) {
    //                 self.evaluate_expr(if_expr, param_state, cur_state, temp_space, next_state, temp_cached)
    //             } else {
    //                 self.evaluate_expr(else_expr, param_state, cur_state, temp_space, next_state, temp_cached)
    //             }
    //         },
    //         Expr::Term(term) => self.evaluate_term(term, param_state, cur_state, temp_space, next_state, temp_cached),
    //     }
    // }


    // pub fn evaluate(&self, param_state: &bv::BitSlice, cur_state: &bv::BitSlice, temp_space: &mut bv::BitSlice, next_state: &mut bv::BitSlice, temp_cached: &mut Vec<bool>) -> Value {
    //     for (state, expr) in self.state_assign.iter() {
    //         Self::store_value(
    //             &self.evaluate_expr(&expr, param_state, cur_state, temp_space, next_state, temp_cached),
    //             &state, next_state,
    //         );
    //     }
    //     return self.evaluate_expr(&self.return_expr, param_state, cur_state, temp_space, next_state, temp_cached);

    //     todo!()
    // }
}



