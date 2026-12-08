
pub mod function_sim;
mod func_iter;
mod the_evaluator;
use smallvec::{SmallVec, smallvec};
pub use the_evaluator::evaluate;
use func_iter::FuncParamIter;

use function_sim::Function;

use crate::ast::{FunctionDecl, Ident, Statement, Type};

use super::{Automata, StateID};

#[derive(Debug)]
pub struct AutoFunction {
    func: Function,
}


impl AutoFunction {
    pub fn new_from_func(decl: FunctionDecl, state: Vec<(Ident,Type)>, stmts: Vec<Statement>) -> Self {
        AutoFunction {
            func: Function::from_function(decl, state, stmts)
        }
    }
}


impl Automata<u64, u64> for AutoFunction {
    fn start_state(&self) -> StateID {
        StateID(self.func.init_state.unwrap_or(0))
    }

    fn get_transitions<'a>(&'a self, from: StateID)
        -> impl Iterator<Item=(u64, u64, impl IntoIterator<Item=StateID>)> {
        FuncParamIter::new_from(&self.func)
    }

    fn apply_transition(self: &Self, from: StateID, by: u64)
        -> Option<SmallVec<[StateID;4]>> {
        Some(smallvec![StateID(FuncParamIter::new_from(&self.func).eval_condition(from.0, by))])
    }
}