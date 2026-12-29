use step10_async::{part1, part2};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let input = include_str!("../input.txt");
    println!("part 1: {}", part1(input).await?);
    println!("part 2: {}", part2(input).await?);
    Ok(())
}
