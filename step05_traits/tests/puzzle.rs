use step05_traits::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), -9_196_487_401);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), 1_467_930_646);
}
