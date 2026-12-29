use step07_smart_pointers::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(part1(INPUT), 1_982_620);
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), "/usr/lib");
}
