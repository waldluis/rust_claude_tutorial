#![allow(unused)] // remove once you start

use core::num;

pub fn parse_readings(input: &str) -> Vec<u32> {
    let nums : Vec<u32> = input.lines().map(|line| line.trim().parse().unwrap()).collect();
    nums
}

pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    let mut num = n;
    while num > 0 {
        sum += num % 10;
        num /= 10;
    }
    sum
}

pub fn longest_rise(readings: &[u32]) -> &[u32] {
    let mut best = 0..0;
    let mut start = 0;

    for end in 0..readings.len() {
        if end > 0 && readings[end - 1] >= readings[end] {
            start = end;
        }
        if end + 1 - start > best.len() {
            best = start..end + 1
        }
    }
    &readings[best]
}

pub fn checksum(readings: &[u32]) -> u8 {
    let mut checksum = 0u8;

    for &n in readings {
        checksum = checksum.rotate_left(1);
        checksum = checksum.wrapping_add(n as u8);
    }
    checksum
}

pub fn part1(input: &str) -> u64 {
    let mut result= 0;
    let nums = parse_readings(input);

    for &n in nums.iter() {
        if digit_sum(n) % 2 == 0 {
            result += n as u64;
        }
    }
    result
}

pub fn part2(input: &str) -> u64 {
    let nums = parse_readings(input);

    let checksum = checksum(&nums);
    let sum_of_rise : u64 = longest_rise(&nums).iter().map(|&x| u64::from(x)).sum();

    sum_of_rise * checksum as u64
}
