use step01_basics::*;

const EXAMPLE: &str = "4000000000\n17\n21\n22\n500\n12\n4000000000\n";

#[test]
fn parses_one_number_per_line() {
    assert_eq!(parse_readings("1\n20\n300\n"), vec![1, 20, 300]);
}

#[test]
fn sums_digits() {
    assert_eq!(digit_sum(0), 0);
    assert_eq!(digit_sum(1234), 10);
    assert_eq!(digit_sum(u32::MAX), 57);
}

#[test]
fn finds_longest_rise() {
    assert_eq!(longest_rise(&[5, 1, 2, 3, 3, 9]), &[1, 2, 3]);
    assert_eq!(longest_rise(&[1, 2, 1, 2]), &[1, 2]);
    assert_eq!(longest_rise(&[7]), &[7]);
    assert!(longest_rise(&[]).is_empty());
}

#[test]
fn checksum_wraps() {
    assert_eq!(checksum(&[]), 0);
    assert_eq!(checksum(&[200, 100]), 245);
    assert_eq!(checksum(&[255, 255]), 254);
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 8_000_000_039);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 7_840);
}
