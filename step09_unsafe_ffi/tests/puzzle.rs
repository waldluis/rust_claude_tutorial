use step09_unsafe_ffi::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), -29_019_627_746);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), -59_061_943_136);
}
