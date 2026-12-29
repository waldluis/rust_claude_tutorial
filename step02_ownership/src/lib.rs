#![allow(unused)] // remove once you start

// Do not derive Clone or Copy.
#[derive(Debug, PartialEq)]
pub struct Crate {
    pub label: String,
    pub weight: u32,
}

pub struct Ship {
    bays: Vec<Vec<Crate>>,
}

impl Ship {
    pub fn new(bays: usize) -> Self {
        todo!()
    }

    pub fn load(&mut self, bay: usize, item: Crate) {
        todo!()
    }

    pub fn move_top(&mut self, count: usize, from: usize, to: usize) {
        todo!()
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        todo!()
    }

    pub fn top(&self, bay: usize) -> Option<&Crate> {
        todo!()
    }

    pub fn top_mut(&mut self, bay: usize) -> Option<&mut Crate> {
        todo!()
    }

    pub fn heaviest(&self) -> Option<&Crate> {
        todo!()
    }

    pub fn unload(self) -> Vec<Crate> {
        todo!()
    }

    pub fn apply(&mut self, command: &str) {
        todo!()
    }
}

pub fn part1(input: &str) -> String {
    todo!()
}

pub fn part2(input: &str) -> u64 {
    todo!()
}
