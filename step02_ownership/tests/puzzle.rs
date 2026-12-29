use step02_ownership::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[test]
fn puzzle_part1() {
    assert_eq!(
        part1(INPUT),
        "corn694-rope683-pine70-salt559-malt41-teak691-coal696-lead222"
    );
}

#[test]
fn puzzle_part2() {
    assert_eq!(part2(INPUT), 12_002_223);
}
