use std::rc::Rc;
use step07_smart_pointers::*;

const EXAMPLE: &str = "\
add /var/log/boot 30000
add /var/log/kernel 25000
add /var/cache 90000
add /var/lock 5
add /home/me/notes 10
add /home/me/notes 20
rm /var/cache
rm /no/such/file
";

#[test]
fn links_both_ways() {
    let root = Node::new("", 0);
    let dir = Node::new("etc", 0);
    dir.add_child(Node::new("hosts", 7));
    root.add_child(dir);

    let file = root.child("etc").unwrap().child("hosts").unwrap();
    assert_eq!(file.path(), "/etc/hosts");
    assert_eq!(root.path(), "/");
    assert!(Rc::ptr_eq(&file.parent().unwrap().parent().unwrap(), &root));
    assert!(root.child("usr").is_none());
}

#[test]
fn changes_through_shared_handle() {
    let root = Node::new("", 0);
    root.add_child(Node::new("a", 1));
    let a = root.child("a").unwrap();
    a.set_size(5);
    assert_eq!(root.total(), 5);
}

#[test]
fn removed_child_has_no_parent() {
    let root = Node::new("", 0);
    root.add_child(Node::new("a", 1));
    let a = root.remove_child("a").unwrap();
    assert!(a.parent().is_none());
    assert_eq!(root.total(), 0);
    assert!(root.remove_child("a").is_none());
}

#[test]
fn does_not_leak() {
    let root = build(EXAMPLE);
    assert_eq!(Rc::strong_count(&root), 1);
    let weak = Rc::downgrade(&root.child("var").unwrap());
    assert!(weak.upgrade().is_some());
    drop(root);
    assert!(weak.upgrade().is_none());
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 55_025);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), "/var/log");
}
