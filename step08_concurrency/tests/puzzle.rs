use step08_concurrency::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), 1_385_306);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), 157_093_547_707);
}
