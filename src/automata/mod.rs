
use smallvec::{SmallVec, smallvec};

mod automata_runner;
pub mod ndfa;
pub mod generate;
pub mod auto_function;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct StateID(pub(crate) u64);


// Wrapper surounding an automata allowing arbitrary states, transition conditions, and output
pub trait Automata<Condition, O:Eq> {

    fn start_state(&self) -> StateID;

    // Get transitions from a given state and the associated output
    // A condition is defined as as an arbitrary input condition and the set of
    // states it transitions to
    // The automata output is based on state the transition comes from and the specified condition
    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(Condition, O, impl IntoIterator<Item=StateID>)>;

    // Apply a condition onto a state in the automata
    // If it isn't a valid condition None is returned
    // This could be due to the transition not being defined on the given condition
    // Or incase of a complex condition, it comprises of multiple inputs that
    //  translate to different states
    fn apply_transition(self: &Self, from: StateID, by: Condition)
        -> Option<SmallVec<[StateID;4]>>;

    // Depricated to combine functionallity with get_transitions 
    // // Get automata output from given automata state and input
    // // input may or may not be used depending on underlying automata
    // fn state_output(self: &Self, state: StateID, input: Condition) -> O;
}



// Rudementary Automata for testing
struct BasicAutomata<const INPUT_SPACE: usize> {
    transitions: Vec<[StateID ; INPUT_SPACE]>,
    acceptance: Vec<bool>
}

impl<const INPUT_SPACE: usize> BasicAutomata<INPUT_SPACE> {
    fn new() -> Self {
        BasicAutomata {
            transitions: Vec::new(),
            acceptance: Vec::new()
        }
    }

    // Add state to automata with given acceptance
    // State transitions default to start state
    // First state added is chosen as start state, 
    // use set_start_state(state) to change
    fn add_state(&mut self, accept: bool) -> StateID {
        let id = StateID(self.transitions.len() as u64);
        self.transitions.push([StateID(0);INPUT_SPACE]);
        self.acceptance.push(accept);
        id
    }

    fn set_transitions(&mut self, state: StateID, transitions: &[StateID;INPUT_SPACE]) -> () {
        if state.0 as usize >= self.transitions.len() {
            panic!("Invalid StateID received (out of bounds for state vec)")
        }
        self.transitions[state.0 as usize] = *transitions;
    }
}

struct BaseAutoIter<'a, const I: usize> {
    aut: &'a BasicAutomata<I>,
    state_idx: u64,
    cond_idx: u32
}

impl<'a, const I: usize> Iterator for BaseAutoIter<'a, I> {
    type Item = (u32, bool, [StateID ; 1]);

    fn next(&mut self) -> Option<Self::Item> {
        if self.cond_idx as usize == I {
            None 
        } else {
            let ret = (self.cond_idx, self.aut.acceptance[self.state_idx as usize], [self.aut.transitions
                [self.state_idx as usize][self.cond_idx as usize]]);
            self.cond_idx += 1;
            Some(ret)
        }
    }
}

impl< const INPUT_SPACE: usize> Automata<u32, bool> for BasicAutomata<INPUT_SPACE> {
    fn start_state(&self) -> StateID {
        StateID(0)
    }

    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(u32, bool, impl IntoIterator<Item=StateID>)>
    {
        if from.0 as usize >= self.transitions.len() {
            panic!("Invalid StateID received (out of bounds for state vec)")
        }
        BaseAutoIter { aut: &self, state_idx: from.0, cond_idx: 0 }
    }

    fn apply_transition(self: &Self, from: StateID, by: u32)
        -> Option<SmallVec<[StateID;4]>>
    {
        if from.0 as usize >= self.transitions.len() {
            panic!("Invalid StateID received (out of bounds for state vec)")
        }
        Some(smallvec![self.transitions[from.0 as usize][by as usize]])
    }

    // fn state_output(self: &Self, state: StateID, input: u32) -> bool {
    //     _ = input;
    //     if state.0 as usize >= self.transitions.len() {
    //         panic!("Invalid StateID received (out of bounds for state vec)")
    //     }
    //     self.acceptance[state.0 as usize]
    // }
}

