
// use super::function_sim;

use crate::automata::StateID;
use crate::automata::auto_function::the_evaluator::evaluate_just_return;
use crate::bitvec as bv;

use super::function_sim::Function;
use super::the_evaluator::evaluate;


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

    fn next(&mut self) -> Option<Self::Item> {
        if self.end {return None;}
        
        let val = evaluate(
            self.func, 
            self.param.as_slice(), 
            self.state.as_slice(),
            &mut self.local,
            &mut self.next_state,
            &mut self.temps_cached
        );

        self.param.add(1);
        if !self.param.any() {self.end = true;}
        
        for cache in self.temps_cached.iter_mut() {
            *cache = false;
        }


        Some((self.param.as_u64(), val.val, [StateID(self.next_state.as_u64())]))
    }
}