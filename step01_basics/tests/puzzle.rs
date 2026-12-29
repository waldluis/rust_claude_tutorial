use step01_basics::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), 571_704_503_448);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), 4_509_450_820_297);
}
