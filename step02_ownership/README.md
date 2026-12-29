# Step 2: Ownership and Borrowing

**Topic:** moves, `&T` / `&mut T`, the borrow checker, `String` vs `&str`, structs and methods.

## Coming from C++
- Assignment and passing by value *move* by default. The source is unusable afterwards, checked at compile time. There are no move constructors and no moved-from state.
- Copies are explicit (`.clone()`), except for small `Copy` types.
- Either many `&T` or exactly one `&mut T` at a time. This rules out iterator invalidation and dangling references.
- `self`, `&self`, `&mut self` correspond to `&&`-, `const&`- and `&`-qualified methods.
- `String` / `&str` is like `std::string` / `std::string_view`, without the dangling.

Read: [Book ch. 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html), [ch. 5](https://doc.rust-lang.org/book/ch05-00-structs.html), [ch. 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html)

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
