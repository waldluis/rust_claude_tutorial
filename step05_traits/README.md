# Step 5: Traits and Generics

**Topic:** traits, trait bounds, generic types, `From`/`Into`, static vs. dynamic dispatch (`dyn`).

## Coming from C++
- A trait is like a C++20 concept and an abstract base class in one. There is no inheritance of data.
- Generic code is checked against its bounds at the definition, not when instantiated. Both languages monomorphize.
- You can implement your own trait for existing types.
- `T: Trait` is static dispatch. `Box<dyn Trait>` is dynamic: the vtable pointer sits in the fat pointer, not in the object.

Read: [Book ch. 10](https://doc.rust-lang.org/book/ch10-00-generics.html), [ch. 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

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
