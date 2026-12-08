use super::{StateID, Automata};
use smallvec::SmallVec;
use group_by::group_by;
use std::hash::Hash;
/**
 * The structure and methods for an NDFA
*/

/// Holds a transition from a state to a state on a
/// given input which should return a given output
#[derive(Debug)]
pub(crate) struct Transition<I: Eq, O: Eq> {
    pub(crate) from: StateID,
    pub(crate) to: StateID,
    pub(crate) on: I,
    pub(crate) output: O
}

/// An iterator over the transitions of an NDFA state
pub(crate) struct NDFAIterator<'a, I: Eq + Hash + Clone, O: Eq> {
    ndfa: &'a NDFA<I, O>,
    state: StateID,
    index: usize
}

/// Holds a set of transitions
#[derive(Debug)]
pub(crate) struct NDFA<I: Eq + Hash + Clone, O: Eq> {
    pub(crate) transitions: Vec<Transition<I, O>>,
}

impl<I: Eq + Hash + Clone, O: Eq + Copy> Automata<I, O> for NDFA<I, O>{
    /// Don't call this, there is no start state.
    /// If you want a start state use the `get_states` function.
    fn start_state(&self) -> StateID {
        panic!("Just pick one, don't call this");
    }

    /// Returns a transition iterator for the given state
    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(I, O, impl IntoIterator<Item=StateID>)>
    {
        NDFAIterator{ ndfa: self, state: from, index: 0 }
    }

    /// Takes a state and an input and returns the state(s)
    /// that that combination transitions to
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

impl<I: Eq + Hash + Clone, O: Eq> NDFA<I, O> {
    /// Gives a vec of all states
    pub fn get_states(&self) -> Vec<StateID> {
        self.transitions.iter()
            .map(|tr| Vec::from([tr.from, tr.to]))
            .flatten()
            .fold(Vec::new(), |mut acc, state| {
                if !acc.contains(&state) {acc.push(state)} acc
            })
    }
}

impl<'a, I: Eq + Hash + Clone, O: Eq + Copy> Iterator for NDFAIterator<'a, I, O> {
    type Item = (I, O, Vec<StateID>);
    
    /// Returns the next transition if any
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

