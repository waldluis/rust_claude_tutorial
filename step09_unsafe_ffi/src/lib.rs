#![allow(unused)] // remove once you start
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::{c_int, c_void};
use std::ptr::NonNull;

mod ffi {
    use super::*;

    #[repr(C)]
    pub struct Ring {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        pub fn ring_new(capacity: usize) -> *mut Ring;
        // Declare the rest of csrc/ring.h here.
    }
}

pub struct RingBuffer {
    raw: NonNull<ffi::Ring>,
}

impl RingBuffer {
    pub fn new(capacity: usize) -> Option<Self> {
        todo!()
    }

    /// Returns the evicted value, if any.
    pub fn push(&mut self, value: i32) -> Option<i32> {
        todo!()
    }

    pub fn pop(&mut self) -> Option<i32> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn for_each<F: FnMut(i32)>(&self, f: F) {
        todo!()
    }
}

impl Drop for RingBuffer {
    fn drop(&mut self) {
        todo!()
    }
}

pub fn live_rings() -> usize {
    todo!()
}

/// Like `slice::split_at_mut`, but written by hand. Panics if `mid > slice.len()`.
pub fn split_two<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    todo!()
}

pub fn part1(input: &str) -> i64 {
    todo!()
}

pub fn part2(input: &str) -> i64 {
    todo!()
}
