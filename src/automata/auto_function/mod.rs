
mod function_sim;
mod func_iter;
mod the_evaluator;
pub use the_evaluator::evaluate;
use std::todo;

use function_sim::Function;

use super::{Automata, StateID};

struct AutoFunction {
    func: Function,
}





// impl Automata for function_sim::Function {
//     fn start_state(&self) -> StateID {
//         StateID(self.func.init_state.or_else(0))
//     }

//     fn get_transitions<'a>(&'a self, from: StateID)
//         -> impl Iterator<Item=(Condition, impl IntoIterator<Item=StateID>)> {
//         todo!()
//     }

//     fn apply_transition(self: &Self, from: StateID, by: Condition)
//         -> Option<SmallVec<[StateID;4]>> {
//         todo!()
//     }
// }