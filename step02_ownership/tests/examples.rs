use step02_ownership::*;

const EXAMPLE: &str = "\
bays 3
load 0 ore 10
load 0 tin 20
load 0 gas 5
load 1 ice 50
move 2 0 1
swap 1 2
rename 2 fuel
";

fn item(label: &str, weight: u32) -> Crate {
    Crate {
        label: label.to_string(),
        weight,
    }
}

fn labels(crates: &[Crate]) -> Vec<&str> {
    crates.iter().map(|c| c.label.as_str()).collect()
}

#[test]
fn move_keeps_order() {
    let mut ship = Ship::new(2);
    for label in ["a", "b", "c"] {
        ship.load(1, item(label, 1));
    }
    ship.move_top(2, 1, 0);
    assert_eq!(ship.top(0), Some(&item("c", 1)));
    assert_eq!(ship.top(1), Some(&item("a", 1)));
    assert_eq!(labels(&ship.unload()), ["b", "c", "a"]);
}

#[test]
fn swaps_bays() {
    let mut ship = Ship::new(2);
    ship.load(0, item("a", 1));
    ship.swap(0, 1);
    assert_eq!(ship.top(0), None);
    assert_eq!(ship.top(1), Some(&item("a", 1)));
}

#[test]
fn changes_crate_in_place() {
    let mut ship = Ship::new(1);
    assert!(ship.top_mut(0).is_none());
    ship.load(0, item("a", 1));
    ship.top_mut(0).unwrap().weight = 9;
    assert_eq!(ship.top(0), Some(&item("a", 9)));
}

#[test]
fn finds_heaviest() {
    let mut ship = Ship::new(2);
    assert_eq!(ship.heaviest(), None);
    ship.load(0, item("a", 3));
    ship.load(1, item("b", 8));
    ship.load(1, item("c", 5));
    assert_eq!(ship.heaviest(), Some(&item("b", 8)));
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), "ore-fuel");
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 190);
}
