
mod function_sim;
use function_sim::Function;
use crate::automata::auto_function::function_sim::Function;

use super::{Automata, StateID};

struct auto_function {
    func: Function,
}

impl Automata for function_sim::Function {
    fn start_state(&self) -> StateID {
        
    }

    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(Condition, impl IntoIterator<Item=StateID>)> {
        todo!()
    }

    fn apply_transition(self: &Self, from: StateID, by: Condition)
        -> Option<SmallVec<[StateID;4]>> {
        todo!()
    }

    fn state_output(self: &Self, state: StateID, input: Condition) -> O {
        todo!()
    }
};