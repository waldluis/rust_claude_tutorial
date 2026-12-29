#![allow(unused)] // remove once you start

use std::collections::HashMap;
use std::iter::Peekable;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry<'a> {
    pub time: u32,
    pub user: &'a str,
    pub action: &'a str,
    pub bytes: u64,
}

pub fn parse_entry(line: &str) -> Option<Entry<'_>> {
    todo!()
}

pub fn parse_log(input: &str) -> Vec<Entry<'_>> {
    todo!()
}

pub fn total_where(entries: &[Entry<'_>], keep: impl Fn(&Entry<'_>) -> bool) -> u64 {
    todo!()
}

pub fn bytes_by_user<'a>(entries: &[Entry<'a>]) -> HashMap<&'a str, u64> {
    todo!()
}

pub fn top_users<'a>(entries: &[Entry<'a>], n: usize) -> Vec<(&'a str, u64)> {
    todo!()
}

pub struct Runs<I: Iterator> {
    inner: Peekable<I>,
}

impl<I> Iterator for Runs<I>
where
    I: Iterator,
    I::Item: PartialEq,
{
    type Item = (I::Item, usize);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

pub trait RunsExt: Iterator + Sized {
    fn runs(self) -> Runs<Self>;
}

impl<I: Iterator> RunsExt for I {
    fn runs(self) -> Runs<Self> {
        todo!()
    }
}

pub fn part1(input: &str) -> u64 {
    todo!()
}

pub fn part2(input: &str) -> String {
    todo!()
}
