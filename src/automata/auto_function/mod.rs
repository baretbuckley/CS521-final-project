//! Abstraction around a stateful function intended to simulate execution
//! and iterate over transitions.

pub mod function_sim;
mod func_iter;
mod the_evaluator;
use smallvec::{SmallVec, smallvec};
pub use the_evaluator::evaluate;
use func_iter::FuncParamIter;

use function_sim::Function;
use crate::ast::{FunctionDecl, Ident, Statement, Type};
use super::{Automata, StateID};



/// AutoFunction wraps around an internal function object 
/// implementing the Automata trait generic. The trait is specified
/// for u64 input and output results, the given function must not use more than 64
/// bits for parameters or output.
/// 
/// [^note]: The Automata function provides the ability to have non deterministic transitions,
/// however this implementation does not utalize it 
#[derive(Debug)]
pub struct AutoFunction {
    func: Function,
}

impl AutoFunction {
    /// Construct AutoFunction from function declaration, internal state, and function statements
    pub fn new_from_func(decl: FunctionDecl, state: Vec<(Ident,Type)>, stmts: Vec<Statement>) -> Self {
        AutoFunction {
            func: Function::from_function(decl, state, stmts)
        }
    }
}


impl Automata<u64, u64> for AutoFunction {
    /// Start state of the functions internal state, this defaults to 0 when not specified by the function
    fn start_state(&self) -> StateID {
        StateID(self.func.init_state.unwrap_or(0))
    }

    /// Iterate through parameters and execute the function to get transitions
    /// [^note]: The trait enables non-deterministic transitions, however this is not used
    /// all instances of `impl IntoIterator<Item=StateID>` will comprise of one state 
    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(u64, u64, impl Clone+IntoIterator<Item=StateID>)> {
        FuncParamIter::new_from(&self.func, from.0)
    }

    /// Apply apply transition to state, returns next state
    /// transitoins is guaranteed to by Some(smallvec![next_state])
    fn apply_transition(self: &Self, from: StateID, by: u64)
        -> Option<(SmallVec<[StateID;4]>, u64)> {
        let res = FuncParamIter::new_from(&self.func, from.0).next().unwrap();
        Some((smallvec![res.2[0]], res.1))
    }
}