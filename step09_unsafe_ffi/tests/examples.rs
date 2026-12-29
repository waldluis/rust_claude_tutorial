use step09_unsafe_ffi::*;

fn example() -> String {
    let mut text = String::new();
    for n in 1..=18 {
        text += &format!("push {n}\n");
    }
    text + "pop\npop\n"
}

#[test]
fn rejects_zero_capacity() {
    assert!(RingBuffer::new(0).is_none());
}

#[test]
fn pushes_and_pops() {
    let mut ring = RingBuffer::new(2).unwrap();
    assert!(ring.is_empty());
    assert_eq!(ring.pop(), None);
    assert_eq!(ring.push(1), None);
    assert_eq!(ring.push(2), None);
    assert_eq!(ring.push(3), Some(1));
    assert_eq!(ring.len(), 2);
    assert_eq!(ring.pop(), Some(2));
    assert_eq!(ring.pop(), Some(3));
    assert_eq!(ring.pop(), None);
}

#[test]
fn passes_closure_through_c() {
    let mut ring = RingBuffer::new(3).unwrap();
    for n in 1..=5 {
        ring.push(n);
    }
    let mut seen = Vec::new();
    ring.for_each(|value| seen.push(value));
    assert_eq!(seen, [3, 4, 5]);
}

#[test]
fn splits_slice() {
    let mut data = [1, 2, 3, 4, 5];
    let (left, right) = split_two(&mut data, 2);
    std::mem::swap(&mut left[0], &mut right[2]);
    assert_eq!((left.len(), right.len()), (2, 3));
    assert_eq!(data, [5, 2, 3, 4, 1]);
    assert!(split_two(&mut data, 5).1.is_empty());
}

#[test]
#[should_panic(expected = "out of bounds")]
fn split_checks_bounds() {
    split_two(&mut [1, 2, 3], 4);
}

#[test]
fn example_part1() {
    assert_eq!(part1(&example()), 4);
}

#[test]
fn example_part2() {
    assert_eq!(part2(&example()), 1435);
}
