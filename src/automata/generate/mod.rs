use crate::ast::{Element, StateDesc, Ident};
use super::ndfa::{NDFA, Transition};
use super::{Automata, StateID};
use std::collections::HashMap;

pub fn generate_ndfa(element: &Element) -> NDFA<u32, u32> {
    if let Element::StatefulFunction(decl, _, _, rules) = element {
        let params = &decl.params;
        let ret_type = &decl.ret_type;
        let mut states = HashMap::new();
        let mut transitions = Vec::new();

        for rule in rules {
            let StateDesc{
                name: Ident{ name: name },
                return_expr: return_exp,
                transition: state_ret
            } = rule;
            
            if !states.contains_key(&name) {
                states.insert(name, StateID(states.len() as u32));
            }
            let in_state = states.get(&name).unwrap();
            panic!()
        }
        NDFA{ transitions: transitions }
    } else {
        panic!("not a function description")
    }
}
