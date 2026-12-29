# Step 2: Ownership and Borrowing

**Topic:** moves, `&T` / `&mut T`, the borrow checker, `String` vs `&str`, structs and methods.

## Coming from C++
- Assignment and passing by value *move* by default. The source is unusable afterwards, checked at compile time. There are no move constructors and no moved-from state.
- Copies are explicit (`.clone()`), except for small `Copy` types.
- Either many `&T` or exactly one `&mut T` at a time. This rules out iterator invalidation and dangling references.
- `self`, `&self`, `&mut self` correspond to `&&`-, `const&`- and `&`-qualified methods.
- `String` / `&str` is like `std::string` / `std::string_view`, without the dangling.

## Concepts

### Moves
Every value has exactly one owner. When the owner goes out of scope, the value is dropped, as with RAII. Passing a value to a function or assigning it hands over ownership:

```rust,compile_fail
let a = String::from("ore");
let b = a;          // moved, not copied
println!("{a}");    // error: borrow of moved value
```

If you do need a second copy, ask for it with `a.clone()`. Small types such as `u32` or `bool` implement `Copy` and are simply copied.

### Borrowing
A reference gives access without taking ownership. Either any number of shared `&T` may exist, or a single exclusive `&mut T`:

```rust
fn total(v: &[u32]) -> u32 { v.iter().sum() }    // reads
fn add(v: &mut Vec<u32>, n: u32) { v.push(n); }  // changes

let mut v = vec![1, 2];
add(&mut v, 3);
assert_eq!(total(&v), 6);
```

A borrow ends at its last use, not at the end of the block. When the borrow checker complains, it often helps to finish one access before starting the next.

### Borrowing two elements at once
The compiler does not track indices, so it treats `&mut v[0]` and `&mut v[1]` as two exclusive borrows of the same `v`:

```rust,compile_fail
let mut v = vec![vec![1], vec![2]];
let a = &mut v[0];
let b = &mut v[1];  // error: cannot borrow `v` as mutable more than once
a.append(b);
```

The usual way out is to move the data out of the first element, let that borrow end, and then access the second one.

### You cannot move out of a reference
`let c = v[0];` fails for non-`Copy` types, because it would leave a hole in the vector. Methods such as `pop`, `remove`, `split_off` and `drain` move elements out properly. To look at an element, borrow it: `&v[0]`, `v.first()`, `v.last()`.

### `self`, `&self`, `&mut self`
Methods state how they use their object. A method taking `self` consumes it, so the object cannot be used afterwards.

## Useful tools
| Tool | Use |
|---|---|
| `Vec::split_off(at)` | cut off the end of a vector as a new one |
| `Vec::extend`, `Vec::append` | add many elements |
| `slice::swap(i, j)` | exchange two elements |
| `last()`, `last_mut()` | borrow the last element, as an `Option` |
| `iter()` / `iter_mut()` / `into_iter()` | loop by `&T` / `&mut T` / `T` |
| `split_whitespace()` | split a command into words |

## Further reading
[Book ch. 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [ch. 5](https://doc.rust-lang.org/book/ch05-00-structs.html), [ch. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html)

## Exercise
A ship has bays, numbered from 0. Each bay is a stack of crates. The first input line is `bays <n>`, followed by commands:

| Command | Effect |
|---|---|
| `load <bay> <label> <weight>` | put a new crate on top |
| `move <count> <from> <to>` | move the top `count` crates at once, keeping their order |
| `swap <a> <b>` | exchange two bays |
| `rename <bay> <label>` | relabel the top crate |

The input is always valid. `Crate` must stay non-`Clone`.

`unload` consumes the ship and returns all crates, bay 0 first, each bay from bottom to top.

**Part 1:** labels of the top crates in bay order, joined with `-`. Skip empty bays.

**Part 2:** unload the ship and add up `position * weight`, with positions starting at 1.

Example:
```text
bays 3
load 0 ore 10
load 0 tin 20
load 0 gas 5
load 1 ice 50
move 2 0 1
swap 1 2
rename 2 fuel
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `ore-fuel` | `corn694-rope683-pine70-salt559-malt41-teak691-coal696-lead222` |
| Part 2 | `190` | `12002223` |
