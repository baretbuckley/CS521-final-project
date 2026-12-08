use std::iter;
use std::ops::{Index, IndexMut};
use std::convert::{From, Into};

#[derive(Debug)]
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

    pub fn new_with_size(size: usize) -> Self {
        let mut contents = Vec::with_capacity(size);
        contents.extend(iter::repeat(false).take(size));
        BitVec{ contents }
    }

    pub fn add_one(&mut self) -> bool {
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
        self.is_zero()
    }

    pub fn slice<'a>(&'a self, from: usize, to: usize) -> BitSlice<'a> {
        BitSlice::from(&self.contents[from..to])
    }

    pub fn slice_l<'a>(&'a self, from: usize, length: usize) -> BitSlice<'a> {
        BitSlice::from(&self.contents[from..from+length])
    }

    pub fn as_slice<'a>(&'a self) -> BitSlice<'a> {
        BitSlice::from(&self.contents)
    }

    pub fn add(&mut self, num: u64) -> bool {
        for _ in 0..num {
            self.add_one();
        }
        self.is_zero()
    }

    pub fn add_to_range(&mut self, start: usize, length: usize, num: u64) {
        let mut temp = self.new_from_range(start, length);
        let _ = temp.add(num);
        for i in 0..length {
            self[start + i] = temp[i]
        }
    }

    pub fn is_zero(&self) -> bool {
        self.contents.iter().fold(true, |acc, cur| acc && !cur)
    }
    
    pub fn copy_from_u64(&mut self, val: u64) {
        let mut v = val;
        let mut last_bit = 64;
        for i in 0..(std::cmp::max(64, self.contents.len())) {
            self.contents[i] = (v & 1_u64 != 0);
            v >>= 1;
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

    pub fn any(&self) -> bool {
        self.as_slice().any()
    }

    pub fn all(&self) -> bool {
        self.as_slice().all()
    }

    pub fn as_u64(&self) -> u64 {
        self.as_slice().as_u64()
    }

}

impl From<u64> for BitVec {
    fn from(mut n: u64) -> BitVec {
        let mut bv = BitVec::new();
        let mut last_bit = 64;
        for i in 0..64 {
            bv.contents.push(n & 1_u64 != 0);
            n >>= 1;
        }
        bv
    }
}

impl Into<u64> for BitVec {
    fn into(mut self) -> u64 {
        self.as_slice().into()
    }
}


#[derive(Copy, Clone, Debug)]
pub struct BitSlice<'a> {
    slice: &'a [bool]
}

impl<'a> BitSlice<'a> {
    fn from(slice: &'a[bool]) -> BitSlice<'a> {
        BitSlice{slice}
    }

    pub fn slice(&self, from: usize, to: usize) -> BitSlice<'a> {
        BitSlice::from(&self.slice[from..to])
    }

    pub fn any(&self) -> bool {
        for b in self.slice {if *b {return true;}}
        return false;
    }

    pub fn all(&self) -> bool {
        for b in self.slice {if !b {return false;}}
        return true;
    }

    pub fn as_u64(&self) -> u64 {
        let mut val = 0;
        let used_len = std::cmp::min(self.slice.len(), 64);
        for i in 0..used_len {
            if (self.slice[i]) {val |= 1_u64 << 63};
            val >>= 1;
        }
        val >> 63-used_len // If any bits are unused, they be on the LSB side, we need to change that
    }
}


impl<'a> Index<usize> for BitSlice<'a> {
    type Output = bool;

    fn index(&self, index: usize) -> &Self::Output {
        &self.slice[index]
    }
}

impl<'a> Into<u64> for BitSlice<'a> {
    fn into(self) -> u64 {
        self.as_u64()
    }
}
