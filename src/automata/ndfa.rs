use super::{StateID, Automata};
use smallvec::SmallVec;
use group_by::group_by;
use std::{collections::{HashMap, btree_map::Keys}, hash::Hash, path::Component::CurDir, thread::current};

#[derive(Debug)]
pub(crate) struct Transition<I: Eq, O: Eq> {
    pub(crate) from: StateID,
    pub(crate) to: StateID,
    pub(crate) on: I,
    pub(crate) output: O
}

pub(crate) struct NDFAIterator<'a, I: Eq + Hash + Clone, O: Eq> {
    ndfa: &'a NDFA<I, O>,
    state: StateID,
    index: usize
}

#[derive(Debug)]
pub(crate) struct NDFA<I: Eq + Hash + Clone, O: Eq> {
    pub(crate) transitions: Vec<Transition<I, O>>,
}

impl<I: Eq + Hash + Clone, O: Eq + Copy> Automata<I, O> for NDFA<I, O>{
    fn start_state(&self) -> StateID {
        panic!("Just pick one, don't call this");
    }

    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(I, O, impl IntoIterator<Item=StateID>)>
    {
        NDFAIterator{ ndfa: self, state: from, index: 0 }
    }

    fn apply_transition(&self, from: StateID, by: I)
        -> Option<SmallVec<[StateID; 4]>>
    {
        let good_trs: Vec<StateID> = self.transitions.iter()
            .filter(|tr| tr.from == from && tr.on == by).map(|tr| tr.to).collect();
        if good_trs.is_empty() {
            None
        } else {
            Some(SmallVec::<[StateID; 4]>::from_vec(good_trs))
        }
    }
}

impl<I: Eq + Hash + Clone, O: Eq + Copy> NDFA<I, O> {
    pub fn get_states(&self) -> Vec<StateID> {
        self.transitions.iter()
            .map(|tr| Vec::from([tr.from, tr.to]))
            .flatten()
            .fold(Vec::new(), |mut acc, state| {
                if !acc.contains(&state) {acc.push(state)} acc
            })
    }

    pub fn eq(&self, dfa: NDFA<I, O>) -> bool {
        let mut next_stack: Vec<StateID> = vec![];
        
        for self_start_state in self.get_states() {
            
            let mut mapping: HashMap<StateID, Vec<StateID>> = HashMap::new();
            // DFS until differing transitions are found
            next_stack.push(self_start_state);
            while !next_stack.is_empty() {
                let top = match(next_stack.pop()) {
                    Some(s) => s,
                    _ => panic!("somehow, the top of the next_stack was empty")
                };
                for self_to in self.get_transitions(top) {
                    let mut other_next = vec![dfa.get_states()[0]];
                    let to_states: Vec<_> = self_to.2.into_iter().collect();
                    while !other_next.is_empty() {
                        let current_other_next = match(other_next.pop()) {
                            Some(s) => s,
                            _ => panic!("somehow, the top of the other_next stack was empty")
                        };

                        if mapping.contains_key(&current_other_next) {
                            match mapping.get_mut(&current_other_next) {
                                Some(v) => v.push(top),
                                None => ()
                            }
                        } else {
                            mapping.insert(current_other_next, vec![top]);
                        }
                        
                        // Check if all states in both this and the other dfa have been visited
                        let mut all_seen = true;
                        for s in self.get_states() {
                            let mut seen = false;
                            for k in mapping.keys() {
                                if s == k.clone() {
                                    seen = true;
                                }
                            }
                            if !seen {all_seen = false}
                        }

                        for s in dfa.get_states() {
                            let mut seen = false;
                            // Check if each of the states in the dfa are mapped to
                            for k in mapping.keys() {
                                if mapping[k].contains(&s) {
                                    seen = true;
                                }
                            }
                            if !seen {all_seen = false}
                        }
                        if all_seen {return true}
                        
                        for other_to in self.get_transitions(current_other_next) {
                            // If top transitions are over the same symbol
                            if self_to.0 == other_to.0 {
                                for s in to_states.iter() {
                                    next_stack.push(s.clone());
                                }
                                for s in other_to.2 {
                                    other_next.push(s);
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }
}

impl<'a, I: Eq + Hash + Clone, O: Eq + Copy> Iterator for NDFAIterator<'a, I, O> {
    type Item = (I, O, Vec<StateID>);
    
    fn next(&mut self) -> Option<Self::Item> {
        let filtered = self.ndfa.transitions.iter()
            .filter(|tr| tr.from == self.state).collect::<Vec<_>>();
        let grouped = group_by(filtered, |tr| tr.on.clone());
        let out = grouped.iter()
            .map(|pair| (pair.0.clone(), pair.1[0].output, pair.1.iter().map(|tr| tr.to).collect::<Vec<_>>()))
            .nth(self.index);
        self.index += 1;
        out
    }
}

