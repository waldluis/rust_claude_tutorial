use step03_enums::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), 3_630_164);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), 144);
}
