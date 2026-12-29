use step05_traits::*;

const EXAMPLE: &str = "\
4 -2 7 1 9
sum 0 3
max 1 4
set 2 -5
sum 0 5
min 0 5
max 0 5
";

#[derive(Debug, Clone, PartialEq)]
struct Text(String);

impl Combine for Text {
    fn identity() -> Self {
        Text(String::new())
    }

    fn combine(&self, other: &Self) -> Self {
        Text(format!("{}{}", self.0, other.0))
    }
}

#[test]
fn queries_and_updates() {
    let mut tree = RangeTree::new(&[Sum(1), Sum(2), Sum(3), Sum(4), Sum(5)]);
    assert_eq!(tree.query(0..5), Sum(15));
    assert_eq!(tree.query(1..4), Sum(9));
    tree.set(2, Sum(10));
    assert_eq!(tree.query(1..4), Sum(16));
}

#[test]
fn empty_range_is_identity() {
    let tree = RangeTree::new(&[Max(1), Max(2)]);
    assert_eq!(tree.query(1..1), Max::identity());
}

#[test]
fn works_with_foreign_types_in_order() {
    let letters: Vec<Text> = "abcdefg".chars().map(|c| Text(c.to_string())).collect();
    let mut tree = RangeTree::new(&letters);
    for start in 0..=7 {
        for end in start..=7 {
            assert_eq!(tree.query(start..end).0, "abcdefg"[start..end]);
        }
    }
    tree.set(3, Text("-".to_string()));
    assert_eq!(tree.query(1..6).0, "bc-ef");
}

#[test]
fn picks_store_at_runtime() {
    let values = [3, 1, 2];
    let answers: Vec<i64> = ["sum", "max", "min"]
        .iter()
        .map(|kind| {
            let mut store = make_store(kind, &values).unwrap();
            store.set_raw(1, 7);
            store.query_raw(0..3)
        })
        .collect();
    assert_eq!(answers, [12, 7, 2]);
    assert!(make_store("avg", &values).is_none());
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 16);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 21);
}
