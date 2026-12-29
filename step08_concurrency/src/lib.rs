#![allow(unused)] // remove once you start

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

pub fn par_map_reduce<T, R>(
    items: &[T],
    workers: usize,
    map: impl Fn(&T) -> R + Sync,
    reduce: impl Fn(R, R) -> R + Sync,
) -> Option<R>
where
    T: Sync,
    R: Send,
{
    todo!()
}

type Job = Box<dyn FnOnce() + Send>;

pub struct Pool {
    sender: Option<Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    pub fn new(workers: usize) -> Self {
        todo!()
    }

    pub fn execute(&self, job: impl FnOnce() + Send + 'static) {
        todo!()
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        todo!()
    }
}

pub fn part1(input: &str) -> u64 {
    todo!()
}

pub fn part2(input: &str) -> u64 {
    todo!()
}
