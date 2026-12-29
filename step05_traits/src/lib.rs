#![allow(unused)] // remove once you start

use std::ops::Range;

pub trait Combine: Clone {
    fn identity() -> Self;
    fn combine(&self, other: &Self) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sum(pub i64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Max(pub i64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Min(pub i64);

impl Combine for Sum {
    fn identity() -> Self {
        todo!()
    }

    fn combine(&self, other: &Self) -> Self {
        todo!()
    }
}

impl Combine for Max {
    fn identity() -> Self {
        todo!()
    }

    fn combine(&self, other: &Self) -> Self {
        todo!()
    }
}

impl Combine for Min {
    fn identity() -> Self {
        todo!()
    }

    fn combine(&self, other: &Self) -> Self {
        todo!()
    }
}

// Also needed: conversions between i64 and Sum, Max, Min.

pub struct RangeTree<T> {
    nodes: Vec<T>,
    len: usize,
}

impl<T: Combine> RangeTree<T> {
    pub fn new(values: &[T]) -> Self {
        todo!()
    }

    pub fn set(&mut self, index: usize, value: T) {
        todo!()
    }

    pub fn query(&self, range: Range<usize>) -> T {
        todo!()
    }
}

pub trait RangeStore {
    fn set_raw(&mut self, index: usize, value: i64);
    fn query_raw(&self, range: Range<usize>) -> i64;
}

// Implement RangeStore once, for every suitable RangeTree<T>.

pub fn make_store(kind: &str, values: &[i64]) -> Option<Box<dyn RangeStore>> {
    todo!()
}

pub fn part1(input: &str) -> i64 {
    todo!()
}

pub fn part2(input: &str) -> i64 {
    todo!()
}
