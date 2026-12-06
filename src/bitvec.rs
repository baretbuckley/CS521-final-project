use std::ops::{Index, IndexMut};
use std::convert::{From, Into};

pub struct BitVec {
    contents: Vec<bool>
}

impl Index<usize> for BitVec {
    type Output = bool;

    fn index(&self, index: usize) -> &Self::Output {
        &self.contents[index]
    }
}

impl IndexMut<usize> for BitVec {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.contents[index]
    }
}

impl BitVec {
    pub fn add_one(&mut self) {
        self.contents = self.contents.iter()
            .fold(
                (true, Vec::new()),
                |mut acc: (bool, Vec<bool>), cur| {
                    if acc.0 {
                        if *cur {
                            acc.1.push(false);
                            (true, acc.1)
                        } else {
                            acc.1.push(true);
                            (false, acc.1)
                        }
                    } else {
                        acc.1.push(*cur);
                        (false, acc.1)
                    }
                }).1;
    }

    pub fn add(&mut self, num: u64) {
        for _ in 0..num {
            self.add_one();
        }
    }

    pub fn add_to_range(&mut self, start: usize, length: usize, num: u64) {
        let mut temp = self.new_from_range(start, length);
        temp.add(num);
        for i in 0..length {
            self[start + i] = temp[i]
        }
    }

    pub fn new_from_range(&self, start: usize, length: usize) -> BitVec {
        let mut bv = BitVec::new();
        for _ in 0..64-length {bv.contents.push(false)}
        for i in 0..length {bv.contents.push(self[start + i])}
        bv
    }

    pub fn set(&mut self, i: usize, b: bool) {
        self[i] = b
    }

    fn new() -> BitVec {
        BitVec{ contents: Vec::new() }
    }

}

impl From<u64> for BitVec {
    fn from(mut n: u64) -> BitVec {
        let mut bv = BitVec::new();
        let mut last_bit = 64;
        while let Some(bit) = n.highest_one() {
            n -= 2_u64.pow(bit);
            for _ in 0..last_bit-(bit+1) {bv.contents.push(false)}
            last_bit = bit;
            bv.contents.push(true);
        }
        bv            
    }
}

impl Into<u64> for BitVec {
    fn into(mut self) -> u64 {
        let mut i = 0;
        let mut sum = 0;
        while let Some(b) = self.contents.pop() {
            sum += (b as u64).pow(i);
            i += 1;
        }
        sum
    }
}

