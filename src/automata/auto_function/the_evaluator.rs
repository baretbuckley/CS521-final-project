//! Utility functions for evaluating expressions

use crate::bitvec as bv;
use super::function_sim::{Function, State, Value, VarRef};
use super::super::super::ast::*;


// Grab value from bitspace based on state reference
fn grab_value(
    state_ref: &State,
    state_space: bv::BitSlice, 
) -> Value {
    match state_ref {
        State::Wire(idx) => {
            Value::new_from(0, 0, if state_space[*idx as usize] {1} else {0})
        },
        State::Bus(from,to,offset) => {
            let mut val: u64 = state_space.slice(*from as usize, (to+1) as usize).as_u64();
            println!("Slice {:?} produced {:?}", state_space.slice(*from as usize, (to+1) as usize), val);
            Value::new_from(*offset, (to-from)+offset, val)
        }
    }
}

// Store value in bitspace based on state reference
fn store_value(
    val: &Value,
    state_ref: &State,
    state_space: &mut bv::BitVec, 
) -> () {
    match state_ref {
        State::Wire(idx) => {
            if val.width() != 1 {
                panic!("Value width does not match wire width");
            }
            state_space[*idx as usize] = val.val & 1 == 1;
        },
        State::Bus(from,to,offset) => {
            if (to - from + 1) < val.width() {
                panic!("Value width is larger than bus width found {} be we demand {}", val.width(), (to-from+1));
            }
            println!("Storing {:?}", val);
            for i in 0..(to-from+1) {
                state_space[(from + i) as usize] = (val.val & (1 << i)) != 0;
            }
        }
    }
}


// Evaluate term into value either directly extracting value or pulling from state space
fn evaluate_term(
    fun: &Function,
    term: &VarRef,
    param_state: bv::BitSlice,
    cur_state: bv::BitSlice, 
    temp_space: &mut bv::BitVec, 
    temp_cached: &mut Vec<bool>
) -> Value {
    match term {
        VarRef::State(state) => {
            grab_value(state, cur_state)
        },
        VarRef::Local(i) =>  {
            if temp_cached[*i as usize] {
                grab_value(&fun.assignments[*i as usize].0, temp_space.as_slice())
            } else {
                temp_cached[*i as usize] = true;
                let val = evaluate_expr(fun, &fun.assignments[*i as usize].1, param_state, cur_state, temp_space, temp_cached);
                store_value(&val, &fun.assignments[*i as usize].0, temp_space);
                val
            }
        },
        VarRef::Param(state) => {
            grab_value(state, param_state)
        },
        VarRef::LitWire(lit) => Value::new_from(0,0,if *lit {1} else {0}),
        VarRef::LitBus(lit) => *lit,
    }
}

// Evaluate comparison expression into boolean value
fn evaluate_cmp(
    fun: &Function,
    cmp: &CmpExpr<VarRef>,
    param_state: bv::BitSlice,
    cur_state: bv::BitSlice, 
    temp_space: &mut bv::BitVec, 
    temp_cached: &mut Vec<bool>
) -> bool {
    match cmp {
        CmpExpr::CmpOp(expr_l, compare_op, expr_r) => {
            let mut l = evaluate_expr(fun, expr_l, param_state, cur_state, temp_space, temp_cached);
            let r = evaluate_expr(fun, expr_r, param_state, cur_state, temp_space, temp_cached);
            match compare_op {
                CompareOp::LT => l < r,
                CompareOp::LTE => l <= r,
                CompareOp::GT => l > r,
                CompareOp::GTE => l >= r,
                CompareOp::EQ => l == r,
                CompareOp::NEQ => l != r,
            }
        },
        CmpExpr::And(l_cexpr, r_cexpr) => {
            evaluate_cmp(fun, l_cexpr, param_state, cur_state, temp_space, temp_cached)
            && evaluate_cmp(fun, r_cexpr, param_state, cur_state, temp_space, temp_cached)
        },
        CmpExpr::Or(l_cexpr, r_cexpr) => {
            evaluate_cmp(fun, l_cexpr, param_state, cur_state, temp_space, temp_cached)
            || evaluate_cmp(fun, r_cexpr, param_state, cur_state, temp_space, temp_cached)
        },
        CmpExpr::Not(cmp_expr) =>
            !evaluate_cmp(fun, cmp_expr, param_state, cur_state, temp_space, temp_cached),
        CmpExpr::True => true,
        CmpExpr::False => false,
    }
}


// Evaluate expression to value
fn evaluate_expr(
    fun: &Function,
    expr: &Expr<VarRef>,
    param_state: bv::BitSlice,
    cur_state: bv::BitSlice, 
    temp_space: &mut bv::BitVec, 
    temp_cached: &mut Vec<bool>
) -> Value {
    match expr {
        Expr::Binary(expr_l, binary_op, expr_r) => {
            let mut l = evaluate_expr(fun, expr_l, param_state, cur_state, temp_space, temp_cached);
            let r = evaluate_expr(fun, expr_r, param_state, cur_state, temp_space, temp_cached);
            match binary_op {
                BinaryOp::Add => *l.add(&r),
                BinaryOp::Sub => *l.sub(&r),
                BinaryOp::BitAnd => *l.and(&r),
                BinaryOp::BitOr => *l.or(&r),
                BinaryOp::BitXor => *l.xor(&r),
            }
        },
        Expr::BinaryNeg(expr) => 
            *evaluate_expr(fun, expr, param_state, cur_state, temp_space, temp_cached).neg(),
        Expr::Ternary(cmp_expr, if_expr, else_expr) => {
            let cond = evaluate_cmp(fun, cmp_expr, param_state, cur_state, temp_space, temp_cached);
            if (cond) {
                evaluate_expr(fun, if_expr, param_state, cur_state, temp_space, temp_cached)
            } else {
                evaluate_expr(fun, else_expr, param_state, cur_state, temp_space, temp_cached)
            }
        },
        Expr::Term(term) => evaluate_term(fun, term, param_state, cur_state, temp_space, temp_cached),
    }
}

// Fully evaluat function to get return value and update functions next_state bitvec
pub fn evaluate(fun: &Function, param_state: bv::BitSlice, cur_state: bv::BitSlice, temp_space: &mut bv::BitVec, next_state: &mut bv::BitVec, temp_cached: &mut Vec<bool>) -> Value {
    for (state, expr) in fun.state_assign.iter() {
        let res = evaluate_expr(fun, &expr, param_state, cur_state, temp_space, temp_cached);
        store_value(
            &res,
            &state, next_state,
        );
        println!("Evaluated res to {:?}", res);
    }
    let res = evaluate_expr(fun, &fun.return_expr, param_state, cur_state, temp_space, temp_cached);
    println!("Evaluated from state {:?} to {:?} without out {:?}", cur_state, next_state, res);
    
    return res;
}


/// Evaluate just for the return expression without evaluating next state
pub fn evaluate_just_return(fun: &Function, param_state: bv::BitSlice, cur_state: bv::BitSlice, temp_space: &mut bv::BitVec, temp_cached: &mut Vec<bool>) -> Value {

    return evaluate_expr(fun, &fun.return_expr, param_state, cur_state, temp_space, temp_cached);
}
