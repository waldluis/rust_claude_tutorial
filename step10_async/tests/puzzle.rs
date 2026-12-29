use step10_async::{part1, part2};

const INPUT: &str = include_str!("../input.txt");

#[tokio::test]
async fn puzzle_part1() {
    assert_eq!(part1(INPUT).await.unwrap(), 201_484);
}

#[tokio::test]
async fn puzzle_part2() {
    assert_eq!(part2(INPUT).await.unwrap(), 4_655);
}
