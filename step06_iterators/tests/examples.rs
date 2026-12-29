use step06_iterators::*;

const EXAMPLE: &str = "\
1 ann download 500
2 bob upload 900
3 bob download 100
broken line
4 cat download 300
5 cat download 300
6 dan download 200
7 ann download 50
";

#[test]
fn parses_entries() {
    assert_eq!(
        parse_entry("7 ann upload 12"),
        Some(Entry {
            time: 7,
            user: "ann",
            action: "upload",
            bytes: 12
        })
    );
    assert_eq!(parse_entry("7 ann upload"), None);
    assert_eq!(parse_entry("x ann upload 12"), None);
    assert_eq!(parse_log(EXAMPLE).len(), 7);
}

#[test]
fn filters_with_closure() {
    let entries = parse_log(EXAMPLE);
    let limit = 300;
    assert_eq!(total_where(&entries, |e| e.bytes > limit), 1400);
}

#[test]
fn result_outlives_entries() {
    let input = EXAMPLE.to_string();
    let totals = {
        let entries = parse_log(&input);
        bytes_by_user(&entries)
    };
    assert_eq!(totals["bob"], 1000);
}

#[test]
fn sorts_top_users() {
    let entries = parse_log("1 zoe up 5\n2 amy up 5\n3 kim up 9\n4 lou up 1");
    assert_eq!(top_users(&entries, 3), [("kim", 9), ("amy", 5), ("zoe", 5)]);
    assert_eq!(top_users(&entries, 10).len(), 4);
}

#[test]
fn groups_runs() {
    let runs: Vec<_> = "aabccc".chars().runs().collect();
    assert_eq!(runs, [('a', 2), ('b', 1), ('c', 3)]);
    assert_eq!(std::iter::empty::<u8>().runs().next(), None);
}

#[test]
fn runs_is_lazy() {
    let runs: Vec<_> = (0..).map(|x| x / 3).runs().take(2).collect();
    assert_eq!(runs, [(0, 3), (1, 3)]);
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 1350);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), "bob:2");
}
