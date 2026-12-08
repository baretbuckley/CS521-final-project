/*!
All code to generate and use automata, includes the `Automata` trait and implementors
*/

use smallvec::{SmallVec, smallvec};

mod automata_runner;
pub mod ndfa;
pub mod generate;
pub mod auto_function;

/// Holds an id refering to a state in an automata
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct StateID(pub(crate) u64);


/// Wrapper surounding an automata allowing arbitrary states, transition conditions, and output
pub trait Automata<Condition, O:Eq> {

    /// Its here, it works on some things
    fn start_state(&self) -> StateID;

    /// Get transitions from a given state and the associated output
    /// A condition is defined as as an arbitrary input condition and the set of
    /// states it transitions to
    /// The automata output is based on state the transition comes from and the specified condition
    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(Condition, O, impl IntoIterator<Item=StateID>)>;

    /// Apply a condition onto a state in the automata
    /// If it isn't a valid condition None is returned
    /// This could be due to the transition not being defined on the given condition
    /// Or incase of a complex condition, it comprises of multiple inputs that
    ///  translate to different states
    fn apply_transition(self: &Self, from: StateID, by: Condition)
        -> Option<SmallVec<[StateID;4]>>;
}

