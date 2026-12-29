#![allow(unused)] // remove once you start

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub struct Node {
    name: String,
    size: Cell<u64>,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    pub fn new(name: &str, size: u64) -> Rc<Node> {
        todo!()
    }

    pub fn add_child(self: &Rc<Self>, child: Rc<Node>) {
        todo!()
    }

    pub fn child(&self, name: &str) -> Option<Rc<Node>> {
        todo!()
    }

    pub fn remove_child(&self, name: &str) -> Option<Rc<Node>> {
        todo!()
    }

    pub fn parent(&self) -> Option<Rc<Node>> {
        todo!()
    }

    pub fn set_size(&self, size: u64) {
        todo!()
    }

    pub fn total(&self) -> u64 {
        todo!()
    }

    pub fn path(&self) -> String {
        todo!()
    }
}

pub fn build(input: &str) -> Rc<Node> {
    todo!()
}

pub fn part1(input: &str) -> u64 {
    todo!()
}

pub fn part2(input: &str) -> String {
    todo!()
}
