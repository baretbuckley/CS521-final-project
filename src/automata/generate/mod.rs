use crate::ast::{Element, StateDesc, Ident, Type};
use crate::automata::ndfa::{NDFA, Transition};
use crate::automata::{Automata, StateID};
use std::collections::HashMap;
use crate::bitvec::BitVec;
use eval::*;

mod eval;

/// Gives the size of a type
fn size_of(typ: &Type) -> usize {
    match typ {
        Type::Clock => panic!("Clock not implemented bozo"),
        Type::Wire => 1,
        Type::Bus(r, l) => (l - r + 1) as usize,
        Type::Constant => panic!("dont call size on constant, wth"),
    }
}

/// Generates an NDFA based on an elements description block
pub fn generate_ndfa(element: &Element) -> NDFA<u64, u64> {
    if let Element::StatefulFunction(decl, _, _, rules) = element {
        let mut param_info = HashMap::new();
        let ret_type = &decl.ret_type;
        let mut states = HashMap::new();
        let mut transitions = Vec::new();

        for (ident, typ) in &decl.params {
            let pos = param_info.values().fold(0, |acc, cur: &(usize, usize)| cur.1 + acc);
            param_info.insert(&ident.name, (pos, size_of(&typ)));
        }


        let size_all_params = param_info.values().fold(0, |acc, cur| acc + cur.1);

        let get_param = |bitv: &BitVec, name: String| -> u64 {
            let (start, length) = param_info.get(&name).unwrap();
            bitv.slice_l(*start, *length).into()
        };

        for rule in rules {
            if !states.contains_key(&rule.name.name) {
                states.insert(rule.name.name.clone(), StateID(states.len() as u64));
            }
        }

        for rule in rules {
            let StateDesc{
                name: Ident{ name },
                return_expr: return_exp,
                transition: state_ret
            } = rule;

            let in_state = states.get(name).unwrap();
            
            for param_state in 0..size_all_params+1 {
                let ret = eval_return(
                    &BitVec::from(param_state as u64),
                    &param_info,
                    &return_exp
                );
                let new_states = eval_state(
                    &BitVec::from(param_state as u64),
                    &param_info,
                    &states,
                    &state_ret
                );
                for state in new_states {
                    transitions.push(Transition {
                        from: *in_state,
                        to: *state,
                        on: param_state as u64,
                        output: ret
                    });
                }
            }
        }
        NDFA{ transitions: transitions }
    } else {
        panic!("not a function description")
    }
}
