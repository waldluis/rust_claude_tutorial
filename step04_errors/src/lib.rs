#![allow(unused)] // remove once you start

use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sensor {
    Temp,
    Rpm,
    Fuel,
}

#[derive(Debug, PartialEq)]
pub struct Record {
    pub id: u32,
    pub sensor: Sensor,
    pub value: i32,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingField(&'static str),
    BadNumber(ParseIntError),
    UnknownSensor(String),
    OutOfRange { sensor: Sensor, value: i32 },
}

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse { line: usize, source: ParseError },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for ParseError {}
impl std::error::Error for LoadError {}

impl From<ParseIntError> for ParseError {
    fn from(err: ParseIntError) -> Self {
        todo!()
    }
}

impl From<io::Error> for LoadError {
    fn from(err: io::Error) -> Self {
        todo!()
    }
}

pub fn parse_record(line: &str) -> Result<Record, ParseError> {
    todo!()
}

pub fn load(path: &Path) -> Result<Vec<Record>, LoadError> {
    todo!()
}

pub fn part1(input: &str) -> i64 {
    todo!()
}

pub fn part2(input: &str) -> usize {
    todo!()
}
