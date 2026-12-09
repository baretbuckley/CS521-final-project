use super::{StateID, Automata, auto_function::AutoFunction};
use smallvec::SmallVec;
// use group_by::group_by;
use std::collections::{BTreeMap, hash_map};
use std::fmt::Debug;
use std::unreachable;
use std::{collections::{HashMap, btree_map::Keys}, hash::Hash, path::Component::CurDir, thread::current};
/**
 * The structure and methods for an NDFA
*/

/// Holds a transition from a state to a state on a
/// given input which should return a given output
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Transition<I: Eq+Clone, O: Eq> {
    pub(crate) from: StateID,
    pub(crate) to: StateID,
    pub(crate) on: I,
    pub(crate) output: O
}

#[derive(PartialEq, Eq, Clone, Debug)]
struct TransitionPair<I: Eq+Clone, O: Eq+Clone> {
    trans_a : Transition<I, O>,
    trans_b : Transition<I, O>,
}

impl<I: Eq+Clone, O: Eq+Clone> TransitionPair<I, O> {
    fn get_prev_states(&self) -> (StateID, StateID){
        return (self.trans_a.from, self.trans_b.from)
    }
    fn get_next_states(&self) -> (StateID, StateID){
        return (self.trans_a.to, self.trans_b.to)
    }

    fn get_on(&self) -> Option<I> {
        if self.trans_a.on == self.trans_b.on {
            return Some(self.trans_a.on.clone())
        } else {
            return None
        }
    }

    fn get_out(&self) -> Option<O> {
        if self.trans_a.output == self.trans_b.output {
            Some(self.trans_a.output.clone())
        }
        else {
            None
        }
    }
}

/// An iterator over the transitions of an NDFA state
pub(crate) struct NDFAIterator<'a, I: Ord + Clone, O: Eq> {
    ndfa: &'a NDFA<I, O>,
    state: StateID,
    index: usize
}

/// Holds a set of transitions
#[derive(Debug)]
pub(crate) struct NDFA<I: Ord + Clone, O: Eq> {
    pub(crate) transitions: Vec<Transition<I, O>>,
}

impl<I: Ord + Clone, O: Eq + Copy> Automata<I, O> for NDFA<I, O>{
    /// Don't call this, there is no start state.
    /// If you want a start state use the `get_states` function.
    fn start_state(&self) -> StateID {
        panic!("Just pick one, don't call this");
    }

    /// Returns a transition iterator for the given state
    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(I, O, impl Clone+IntoIterator<Item=StateID>)>
    {
        NDFAIterator{ ndfa: self, state: from, index: 0 }
    }

    /// Takes a state and an input and returns the state(s)
    /// that that combination transitions to
    fn apply_transition(&self, from: StateID, by: I)
        -> Option<(SmallVec<[StateID; 4]>, O)>
    {
        
        let good_trs: Vec<StateID> = self.transitions.iter()
            .filter(|tr| tr.from == from && tr.on == by).map(|tr| tr.to).collect();
        if good_trs.is_empty() {
            None
        } else {
            let out = self.transitions.iter()
                .find(|tr| tr.from == from && tr.on == by)
                .unwrap().output;
            Some((SmallVec::<[StateID; 4]>::from_vec(good_trs), out))
        }
    }
}

impl<I: Ord + Clone + Debug, O: Eq + Copy + Debug> NDFA<I, O> {
    /// Gives a vec of all states
    pub fn get_states(&self) -> Vec<StateID> {
        self.transitions.iter()
            .map(|tr| Vec::from([tr.from, tr.to]))
            .flatten()
            .fold(Vec::new(), |mut acc, state| {
                if !acc.contains(&state) {acc.push(state)} acc
            })
    }

    fn check_eq_from<OTHER:Automata<I,O>>(&self, other: &OTHER, self_start: StateID, other_start: StateID, mut visited_pairs: Vec<(StateID, StateID)>, depth: usize) -> bool {
        let mut to_visit: Vec<TransitionPair<I, O>> = vec![];
        let mut sections: Vec<usize> = Vec::new();
        for next_other in other.get_transitions(other_start) {
            // let next_self_opt = self.apply_transition(self_start, next_other.0.clone());
            // for  in other.get_transitions(other_start) 
            // if let Some(next_self) = next_self_opt {
            println!("Temp");
            for next_self in self.get_transitions(self_start) {
                println!("Checking combo {:?} {:?}", next_self.0, next_other.0);
                if (next_other.0 != next_self.0) {
                    continue;
                }
                for i in 0..=depth {print!(" ");}
                println!("the outputs divide with states {:?}, {:?} with outputs {:?} {:?}", self_start, other_start, next_self.1, next_other.1);
                if next_self.1 != next_other.1 {
                    return false;
                }

                
                for next_self_state in next_self.2.clone().into_iter() {
                    let next_other_iter = next_other.2.clone();
                    // println!("Should start evaluating, {:?}\n", next_other_iter);
                    for next_other_state in next_other_iter.into_iter() {
                        let pair = TransitionPair {
                            trans_a: Transition {from: self_start, to: next_self_state, on: next_self.0.clone(), output: next_self.1},
                            trans_b: Transition {from: other_start, to: next_other_state, on: next_other.0.clone(), output: next_other.1},
                        };
                        // Check if the both transitions move on the same symbol AND both have same output
                        // If so, they should be visited next
                        match (pair.get_out(), pair.get_on()) {
                            (Some(_), Some(_)) => {
                                to_visit.push(pair)
                            },
                            (_) => {
                                ()
                            }
                        }
                        
                    }
                }

                let last = sections.last().unwrap_or(&0);
                if to_visit.len() == *last {
                    return false;
                } else {
                    sections.push(to_visit.len());
                }


            }
            //  else {
            //     println!("Wait theres not transitions!?!?");
            //     return false;
            // }
        }

        visited_pairs.push((self_start, other_start));
        for i in 0..=depth {print!(" ");}
        println!("Checking next: {:?}", to_visit);
        println!("Sections {:?}", sections);
        let mut section_idx = 0;
        let mut section_ok = false;
        for (i, pair) in to_visit.iter().enumerate() {
            if section_ok == true {continue;}

            let next_visit_state = pair.get_next_states();
            if visited_pairs.contains(&next_visit_state) {
                section_ok = true;
            } else {
                println!("checking self: {:?}, other: {:?}", next_visit_state.0, next_visit_state.1);

                let eq_res =  self.check_eq_from(other, next_visit_state.0, next_visit_state.1, visited_pairs.clone(), depth+1);
                section_ok |= eq_res;
            }
            
            if i+1 == sections[section_idx] {
                println!("Checking section {}, {}",i, sections[section_idx]);
                if !section_ok {
                    return false;
                }
                section_ok = false;
                section_idx += 1;
            }
        }
        true
    }

    /**
     * Tests the equality between this NDFA and an AutoFunction DFA
     */
    pub fn eq<OTHER:Automata<I,O>>(&self, other: &OTHER) -> bool {
        for self_start_state in self.get_states() {
            println!("checking");
            if self_start_state.0 != 0 {continue;}
            if self.check_eq_from(other, self_start_state, other.start_state(), vec![], 0) {
                return true
            }
        }
        false
    }
    
}

fn group_by<T, K, F>(x: T, f: F) -> BTreeMap<K, Vec<T::Item>>
    where T: IntoIterator,
          F: Fn(&T::Item) -> K,
          K: Ord
{
    let mut map = BTreeMap::new();
    for item in x {
        let hash = f(&item);
        map.entry(hash).or_insert(vec![]).push(item);
    }
    map
}


impl<'a, I: Ord + Clone, O: Eq + Copy> Iterator for NDFAIterator<'a, I, O> {
    type Item = (I, O, Vec<StateID>);
    
    /// Returns the next transition if any
    fn next(&mut self) -> Option<Self::Item> {
        let filtered = self.ndfa.transitions.iter()
            .filter(|tr| tr.from == self.state).collect::<Vec<_>>();
        let grouped: BTreeMap<I, Vec<&Transition<I, O>>> = group_by(filtered, |tr| tr.on.clone());
        let out = grouped.iter()
            .map(|pair| (pair.0.clone(), pair.1[0].output, pair.1.iter().map(|tr| tr.to).collect::<Vec<_>>()))
            .nth(self.index);
        self.index += 1;
        out
    }
}

