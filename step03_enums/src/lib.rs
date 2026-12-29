#![allow(unused)] // remove once you start

pub const STEP_LIMIT: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instr {
    Push(i64),
    Pop,
    Add,
    Sub,
    Mul,
    Dup,
    Swap,
    Over,
    Jmp(usize),
    Jz(usize),
    Halt,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Halted(i64),
    Underflow { pc: usize },
    StepLimit,
}

pub fn parse_instr(line: &str) -> Option<Instr> {
    todo!()
}

pub fn parse_program(text: &str) -> Option<Vec<Instr>> {
    todo!()
}

pub fn run(program: &[Instr], start: i64) -> Outcome {
    todo!()
}

pub fn part1(input: &str) -> i64 {
    todo!()
}

pub fn part2(input: &str) -> i64 {
    todo!()
}
