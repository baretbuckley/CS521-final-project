
// use super::function_sim;

use crate::bitvec as bv;

use super::function_sim::Function;
use super::the_evaluator::evaluate;


struct FuncParamIter<'a> {
    func: &'a Function,
    state: bv::BitVec,
    param: bv::BitVec,
    local: bv::BitVec,
    next_state: bv::BitVec,
    temps_cached: Vec<bool>,
    end: bool,
}

impl<'a> Iterator for FuncParamIter<'a> {
    type Item = (u64, [u64;1]);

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

        Some((val.val, [self.next_state.as_u64()]))
    }
}