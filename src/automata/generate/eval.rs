use crate::bitvec::BitVec;
use std::collections::HashMap;
use crate::ast::*;
use super::super::{ndfa::{Transition, NDFA}, StateID};

/// Evaluate a descriptions return statement based on a parameter input
pub fn eval_return(
    param_vals: &BitVec,
    param_lookup: &HashMap<&String, (usize, usize)>,
    return_expr: &Expr<Term>,
) -> u64 {
    match return_expr {
        Expr::Binary(b_t1, op, b_t2) => {
            let v1 = eval_return(param_vals, param_lookup, b_t1);
            let v2 = eval_return(param_vals, param_lookup, b_t2);
            match op {
                BinaryOp::Add =>    {v1 + v2}
                BinaryOp::Sub =>    {v1 - v2}
                BinaryOp::BitAnd => {v1 & v2}
                BinaryOp::BitOr =>  {v1 | v2}
                BinaryOp::BitXor => {v1 ^ v2}
            }
        },
        Expr::BinaryNeg(b_t1) => {
            let v1 = eval_return(param_vals, param_lookup, b_t1);
            ! v1
        },
        Expr::Ternary(b_compex, b_t1, b_t2) => {
            if eval_comp_expr(param_vals, param_lookup, b_compex) {
                eval_return(param_vals, param_lookup, b_t1)
            } else {
                eval_return(param_vals, param_lookup, b_t2)
            }
        },
        Expr::Term(Term::Literal(lit)) => {
            lit.v as u64
        },
        Expr::Term(Term::Ident(id)) => {
            let Ident{ name } = id;
            if let Some((start, len)) = param_lookup.get(name) {
                param_vals.slice_l(*start, *len).into()
            } else {
                panic!("I don't know that identifier ({name}), ahhhhhhhhhhhhhhh")
            }
        }
    }
}

/// Evaluates a comparison expression based on parameter inputs
pub fn eval_comp_expr(
    param_vals: &BitVec,
    param_lookup: &HashMap<&String, (usize, usize)>,
    comp_expr: &CmpExpr<Term>,
) -> bool {
    match comp_expr {
        CmpExpr::CmpOp(b_t1, op, b_t2) => {
            let v1 = eval_return(param_vals, param_lookup, b_t1);
            let v2 = eval_return(param_vals, param_lookup, b_t2);
            match op {
                CompareOp::LT => {v1 < v2}
                CompareOp::LTE => {v1 <= v2}
                CompareOp::GT => {v1 > v2}
                CompareOp::GTE => {v1 >= v2}
                CompareOp::EQ => {v1 == v2}
                CompareOp::NEQ => {v1 != v2}
            }
        }
        CmpExpr::And(b_c1, b_c2) => {
            let v1 = eval_comp_expr(param_vals, param_lookup, b_c1);
            let v2 = eval_comp_expr(param_vals, param_lookup, b_c2);
            v1 && v2
        }
        CmpExpr::Or(b_c1, b_c2) => {
            let v1 = eval_comp_expr(param_vals, param_lookup, b_c1);
            let v2 = eval_comp_expr(param_vals, param_lookup, b_c2);
            v1 || v2
        }
        CmpExpr::Not(b_c1) => {
            let v1 = eval_comp_expr(param_vals, param_lookup, b_c1);
            ! v1
        }
        CmpExpr::True => {true}
        CmpExpr::False => {false}
    }
}

/// Evaluate a state expression based on a parmaeter state and a map of states
pub fn eval_state<'a>(
    param_vals: &BitVec,
    param_lookup: &HashMap<&String, (usize, usize)>,
    states: &'a HashMap<String, StateID>,
    state_expr: &StateExpr,
) -> Vec<&'a StateID> {
    match state_expr {
        StateExpr::Any => {states.values().collect::<Vec<_>>()}
        StateExpr::State(id) => {vec!(states.get(&id.name).expect("fake state bozo"))}
        StateExpr::Optional(b_s1, b_s2) => {
            [
                eval_state(param_vals, param_lookup, states, b_s1), 
                eval_state(param_vals, param_lookup, states, b_s2)
            ].concat()
        }
        StateExpr::Ternary(b_compex, b_s1, b_s2) => {
            if eval_comp_expr(param_vals, param_lookup, b_compex) {
                eval_state(param_vals, param_lookup, states, b_s1)
            } else {
                eval_state(param_vals, param_lookup, states, b_s2)
            }
        }
    }
}

