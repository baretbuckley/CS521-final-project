use super::{StateID, Automata};
use smallvec::SmallVec;
use group_by::group_by;
use std::hash::Hash;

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

pub(crate) struct NDFA<I: Eq + Hash + Clone, O: Eq> {
    pub(crate) transitions: Vec<Transition<I, O>>,
}

impl<I: Eq + Hash + Clone, O: Eq + Copy> Automata<I, O> for NDFA<I, O>{
    fn start_state(&self) -> StateID {
        panic!("Just pick one, don't call this");
    }

    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(I, impl IntoIterator<Item=StateID>)>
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

    fn state_output(&self, state: StateID, input: I) -> O {
        let trans = self.transitions.iter()
            .filter(|tr| tr.from == state && tr.on == input).collect::<Vec<_>>();
        if trans.is_empty() {
            panic!("bad state, input pair")
        } else {
            trans[0].output
        }
    }
}

impl<I: Eq + Hash + Clone, O: Eq> NDFA<I, O> {
    pub fn get_states(&self) -> Vec<StateID> {
        self.transitions.iter()
            .map(|tr| Vec::from([tr.from, tr.to]))
            .flatten()
            .fold(Vec::new(), |mut acc, state| {
                if !acc.contains(&state) {acc.push(state)} acc
            })
    }
}

impl<'a, I: Eq + Hash + Clone, O: Eq> Iterator for NDFAIterator<'a, I, O> {
    type Item = (I, Vec<StateID>);
    
    fn next(&mut self) -> Option<Self::Item> {
        let filtered = self.ndfa.transitions.iter()
            .filter(|tr| tr.from == self.state).collect::<Vec<_>>();
        let grouped = group_by(filtered, |tr| tr.on.clone());
        let out = grouped.iter()
            .map(|pair| (pair.0.clone(), pair.1.iter().map(|tr| tr.to).collect::<Vec<_>>()))
            .nth(self.index);
        self.index += 1;
        out
    }
}

