# Step 7: Smart Pointers and Interior Mutability

**Topic:** `Box`, `Rc`, `Weak`, `Cell`, `RefCell`, `Drop`, reference cycles.

## Coming from C++
- `Box<T>` is `unique_ptr`, but never null. `Rc<T>` is `shared_ptr` with a non-atomic counter. `Arc<T>` is the atomic one. `Weak<T>` is `weak_ptr`.
- `Rc` only gives out `&T`. To change the content you need interior mutability, comparable to `mutable` members.
- `RefCell` moves the borrow rules to run time: a second conflicting borrow panics. Keep borrows short.
- Leaks through cycles are still possible, and count as safe.

## Concepts

### Which pointer?
| Type | Owners | Change the content? |
|---|---|---|
| `Box<T>` | one | through `&mut` |
| `Rc<T>` | several, one thread | no |
| `Weak<T>` | none, only observes | no |
| `Cell<T>` | not a pointer | yes, by copying values in and out |
| `RefCell<T>` | not a pointer | yes, through run-time borrows |

`Box` is what you need for recursive types and for `dyn Trait`. The others are for structures in which one node has several neighbours, like the tree in this step.

### Shared ownership
`Rc::clone` does not copy the content. It creates another owner and increases the counter. The content is dropped together with the last owner:

```rust
use std::rc::Rc;

let a = Rc::new(String::from("shared"));
let b = Rc::clone(&a);
assert_eq!(Rc::strong_count(&a), 2);
assert!(Rc::ptr_eq(&a, &b));
drop(a);
assert_eq!(*b, "shared");
```

### Interior mutability
An `Rc` only hands out `&T`. `Cell` and `RefCell` allow changes behind a shared reference:

```rust
use std::cell::{Cell, RefCell};

let count = Cell::new(1);
count.set(count.get() + 1);
assert_eq!(count.get(), 2);

let names = RefCell::new(vec!["a"]);
names.borrow_mut().push("b");
assert_eq!(names.borrow().len(), 2);
```

`RefCell` checks the borrow rules while the program runs. Breaking them is a panic:

```rust,should_panic
use std::cell::RefCell;

let names = RefCell::new(vec!["a"]);
let first = names.borrow();         // still in use below
names.borrow_mut().push("b");       // panics: already borrowed
println!("{}", first[0]);
```

Watch out for borrows that live longer than expected. In `match x.borrow().get(0) { ... }`, the borrow lasts for the whole `match`. If in doubt, store the result in a variable first, so the borrow ends at the `;`.

### Avoiding cycles
If parent and child both held an `Rc` to each other, neither counter would reach 0, and both would leak. So one direction has to be `Weak`. It does not keep its target alive, so you must ask whether it still exists:

```rust
use std::rc::{Rc, Weak};

let strong = Rc::new(5);
let weak: Weak<i32> = Rc::downgrade(&strong);
assert_eq!(weak.upgrade().as_deref(), Some(&5));
drop(strong);
assert!(weak.upgrade().is_none());
```

`Weak::new()` creates an empty one that never points to anything.

### `self: &Rc<Self>`
`add_child` needs the `Rc` around the node, not just the node, because it has to create a `Weak` from it. This signature allows that. It is still called like any method: `node.add_child(child)`.

Deep nests of `Rc<RefCell<...>>` are rarely the first choice in Rust. Many programs keep all nodes in one `Vec` and use indices instead. Knowing the tools still pays off, because `Arc<Mutex<T>>` in the next step follows the same idea.

## Useful tools
| Tool | Use |
|---|---|
| `Option::cloned()` | `Option<&Rc<T>>` to `Option<Rc<T>>` |
| `iter().position(f)` | index of the first match |
| `Vec::remove(i)` | take an element out |
| `str::split('/')` | note: a leading `/` gives an empty first part |
| `slice::split_last()` | separate the last element from the rest |

## Further reading
[Book ch. 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)

## Exercise
Build a file tree in which children know their parent. The root has the name `""` and the path `/`.

| Command | Effect |
|---|---|
| `add <path> <size>` | create a file and any missing directories, or update its size |
| `rm <path>` | remove a file or a whole directory; ignore unknown paths |

- `total`: own size plus everything below.
- A directory is a node with at least one child.
- Dropping the root must free the whole tree.

**Part 1:** total size of the tree after all commands.

**Part 2:** path of the smallest directory with a total of at least 50,000.

Example:
```text
add /var/log/boot 30000
add /var/log/kernel 25000
add /var/cache 90000
add /var/lock 5
add /home/me/notes 10
add /home/me/notes 20
rm /var/cache
rm /no/such/file
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `55025` | `1982620` |
| Part 2 | `/var/log` | `/usr/lib` |
