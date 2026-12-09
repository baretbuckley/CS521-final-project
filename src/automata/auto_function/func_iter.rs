
//! Iterator for simulating stateful function over input space

use crate::automata::StateID;
use crate::automata::auto_function::the_evaluator::evaluate_just_return;
use crate::bitvec as bv;

use super::function_sim::Function;
use super::the_evaluator::evaluate;


/// FuncParamIter maintains internal function state for emulating
/// function over whole parameter space to access transitions and outputs.
#[derive(Clone)]
pub struct FuncParamIter<'a> {
    func: &'a Function,
    state: bv::BitVec,
    param: bv::BitVec,
    local: bv::BitVec,
    next_state: bv::BitVec,
    temps_cached: Vec<bool>,
    end: bool,
}

impl<'a> FuncParamIter<'a> {
    /// Construct iterator around a given function at a specified state
    /// Allocates and maintains internal variable state 
    /// Internal state representation must not exceed 64 bits of statespace
    pub fn new_from(func: &'a Function, state: u64) -> Self {
        if func.state_size > 64 {panic!("Function iterator does not support state sizes over 64 bits")}
        FuncParamIter {
            func, 
            state: bv::BitVec::from(state), 
            param: bv::BitVec::new_with_size(func.param_size as usize), 
            local: bv::BitVec::new_with_size(func.temp_size as usize), 
            next_state: bv::BitVec::new_with_size(func.state_size as usize), 
            temps_cached: vec![false ; func.assignments.len()], 
            end: false 
        }
    }

    /// Helper function for utalizing iterator to get output of arbitrary input/conditions
    pub fn eval_condition(&mut self, state: u64, condition: u64) -> u64 {
        self.state.copy_from_u64(state);
        self.param.copy_from_u64(condition);
        let ret = evaluate_just_return(
            self.func, 
            self.param.as_slice(), 
            self.state.as_slice(), 
            &mut self.local, 
            &mut self.temps_cached
        );
        ret.val
    }
}

impl<'a> Iterator for FuncParamIter<'a> {
    type Item = (u64, u64, [StateID;1]);

    /// Iterate function results in format (parameter, return, [next state])
    /// in case of multiple parameters or state variables, values are compressed 
    /// into bitvec < 64 bits
    fn next(&mut self) -> Option<Self::Item> {
        println!("Evaluating next");
        if self.end {return None;}
        
        let val = evaluate(
            self.func, 
            self.param.as_slice(), 
            self.state.as_slice(),
            &mut self.local,
            &mut self.next_state,
            &mut self.temps_cached
        );

        let param_u64 = self.param.as_u64();

        self.param.add(1);
        if !self.param.any() {self.end = true;} // If parameter space overflowed we no we reached end of iteration
        
        // iterator caches values to prevent re-evaluating local variables
        // this needs to be reset before next call
        for cache in self.temps_cached.iter_mut() {
            *cache = false;
        }


        Some((param_u64, val.val, [StateID(self.next_state.as_u64())]))
    }
}