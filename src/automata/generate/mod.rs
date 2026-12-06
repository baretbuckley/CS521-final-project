use crate::ast::{Element, StateDesc, Ident, Type};
use super::ndfa::{NDFA, Transition};
use super::{Automata, StateID};
use std::collections::HashMap;
use crate::bitvec::BitVec;

fn size_of(typ: &Type) -> usize {
    match typ {
        Type::Clock => panic!("Clock not implemented bozo"),
        Type::Wire => 1,
        Type::Bus(r, l) => (l - r + 1) as usize,
        Type::Constant => panic!("dont call size on constant, wth"),
    }
}

pub fn generate_ndfa(element: &Element) -> NDFA<u64, u64> {
    if let Element::StatefulFunction(decl, _, _, rules) = element {
        let param_info = &decl.params;
        let ret_type = &decl.ret_type;
        let mut states = HashMap::new();
        let mut transitions = Vec::new();

        let size_all_params =
            param_info.iter().fold(0, |acc, pair| acc + size_of(&pair.1));

        for rule in rules {
            let StateDesc{
                name: Ident{ name },
                return_expr: return_exp,
                transition: state_ret
            } = rule;
            
            if !states.contains_key(&name) {
                states.insert(name, StateID(states.len() as u32));
            }
            let in_state = states.get(&name).unwrap();
            
            for _ in [0..size_all_params] {

            }

            panic!()
        }
        NDFA{ transitions: transitions }
    } else {
        panic!("not a function description")
    }
}
