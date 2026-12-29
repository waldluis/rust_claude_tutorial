# Step 5: Traits and Generics

**Topic:** traits, trait bounds, generic types, `From`/`Into`, static vs. dynamic dispatch (`dyn`).

## Coming from C++
- A trait is like a C++20 concept and an abstract base class in one. There is no inheritance of data.
- Generic code is checked against its bounds at the definition, not when instantiated. Both languages monomorphize.
- You can implement your own trait for existing types.
- `T: Trait` is static dispatch. `Box<dyn Trait>` is dynamic: the vtable pointer sits in the fat pointer, not in the object.

## Concepts

### Traits and bounds
A trait lists methods that a type can offer. A bound such as `T: Area` lets generic code use exactly those methods, and nothing else:

```rust
trait Area {
    fn area(&self) -> f64;

    fn is_big(&self) -> bool {          // default implementation
        self.area() > 100.0
    }
}

struct Square(f64);

impl Area for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}

fn total<T: Area>(shapes: &[T]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}
assert_eq!(total(&[Square(2.0), Square(3.0)]), 13.0);
assert!(Square(11.0).is_big());
```

A trait function without `self`, like `identity()` in this step, is called on the type: `T::identity()`. It works like a static member function.

`struct Square(f64)` is a tuple struct; its field is `.0`. Wrapping a type like this is called the *newtype* pattern. Here, `Sum(i64)` and `Max(i64)` hold the same data but behave differently.

### `From` and `Into`
Implement `From`, and you get the matching `Into` for free:

```rust
struct Meters(f64);

impl From<f64> for Meters {
    fn from(value: f64) -> Self { Meters(value) }
}
let m: Meters = 2.5.into();
assert_eq!(m.0, 2.5);
```

For the way back, write `impl From<Meters> for f64`.

### One impl for many types
An `impl` can itself be generic. This one covers every type that can be printed:

```rust
use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String { format!("{self}!") }
}
assert_eq!(5.shout(), "5!");
```

If there are several bounds, a `where` clause after the header is easier to read.

### Static and dynamic dispatch
With `T: Trait`, the compiler creates one version per type, so a `Vec<T>` holds a single type. `Box<dyn Trait>` picks the method at run time, so different types fit into one `Vec`:

```rust
trait Animal {
    fn sound(&self) -> &str;
}
struct Dog;
struct Cat;
impl Animal for Dog { fn sound(&self) -> &str { "woof" } }
impl Animal for Cat { fn sound(&self) -> &str { "meow" } }

let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
let sounds: Vec<&str> = zoo.iter().map(|a| a.sound()).collect();
assert_eq!(sounds, ["woof", "meow"]);
```

### The segment tree
A segment tree is a binary tree over an array. Each leaf holds one value, and each inner node holds its two children combined. A common layout uses a single `Vec`, with the root at index 1:

```text
index 1:              a+b+c+d
index 2, 3:       a+b         c+d
index 4 to 7:    a   b       c   d
```

- The children of node `i` are `2i` and `2i + 1`, so its parent is `i / 2`.
- `set` changes a leaf, then recomputes its parents up to the root.
- `query` puts the range together from a few large nodes instead of visiting every leaf. For `b, c, d` these are the leaf `b` and the node `c+d`.

The layout is easiest to picture if you round the number of leaves up to a power of two and fill the rest with `identity()`.

## Useful tools
| Tool | Use |
|---|---|
| `i64::MIN`, `i64::MAX` | limits of the type |
| `Ord::max`, `Ord::min` | `a.max(b)` |
| `vec![value; n]` | `n` copies, needs `Clone` |
| `usize::next_power_of_two()` | round up |
| `#[derive(...)]` | generate common trait impls |

## Further reading
[Book ch. 10](https://doc.rust-lang.org/book/ch10-00-generics.html), [ch. 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Exercise
Build a generic segment tree, `RangeTree<T>`. `set` and `query` should take O(log n).

- `combine` is associative but not necessarily commutative, so keep the order.
- An empty range gives `T::identity()`.
- `RangeStore` hides `T` behind plain `i64`, so different trees fit into one collection. Write *one* generic impl for it.

The first input line holds the values. Then follow commands, with half-open ranges `[a, b)`:

| Command | Effect |
|---|---|
| `set <i> <value>` | overwrite one value |
| `sum <a> <b>`, `max <a> <b>`, `min <a> <b>` | query |

**Part 1:** sum of all `sum` answers.

**Part 2:** sum of all `max` answers minus the sum of all `min` answers.

Example:
```text
4 -2 7 1 9
sum 0 3
max 1 4
set 2 -5
sum 0 5
min 0 5
max 0 5
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `16` | `-9196487401` |
| Part 2 | `21` | `1467930646` |
