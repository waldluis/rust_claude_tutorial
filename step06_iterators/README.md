# Step 6: Lifetimes, Iterators and Closures

**Topic:** lifetime annotations, structs that borrow, iterator adaptors, implementing `Iterator`, closures, `HashMap`.

## Coming from C++
- A lifetime `'a` does not change how long something lives. It only describes which borrow a reference comes from, so the compiler can check it.
- `Entry<'a>` is a struct full of `string_view`s that cannot dangle.
- Iterators are lazy, like C++20 ranges, but built around a single method: `next() -> Option<Item>`. There is no begin/end pair.
- Closures capture by the least access needed. `move` forces capture by value. The traits `Fn`, `FnMut`, `FnOnce` say how a closure may be called.

## Concepts

### Lifetimes
A function that returns a reference must say where it comes from. With a single input reference, the compiler works it out. With several, you name the connection:

```rust
fn pick<'a>(text: &'a str, fallback: &'a str) -> &'a str {
    if text.is_empty() { fallback } else { text }
}
assert_eq!(pick("", "none"), "none");
```

Read it as: "the result is valid as long as both inputs are." A struct that holds references needs a lifetime as well:

```rust
struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

fn parse(line: &str) -> Option<Pair<'_>> {
    let (key, value) = line.split_once('=')?;
    Some(Pair { key, value })       // both point into `line`
}
let pair = parse("color=red").unwrap();
assert_eq!((pair.key, pair.value), ("color", "red"));
```

`'_` means "there is a lifetime here, work it out". In `fn f<'a>(list: &[Pair<'a>]) -> &'a str`, there are two lifetimes: that of the slice, which is unnamed, and that of the text, `'a`. The result may outlive the slice, but not the text.

### Iterator chains
An iterator does nothing until something consumes it. Adaptors such as `map` and `filter` build a new iterator. Consumers such as `sum`, `collect` and `for` run it:

```rust
let lengths: Vec<usize> = ["ore", "", "tin", "gold"]
    .iter()
    .filter(|word| !word.is_empty())
    .map(|word| word.len())
    .collect();
assert_eq!(lengths, [3, 3, 4]);
```

`collect` can build many types, so it often needs a type annotation. The chain usually compiles to the same code as a hand-written loop.

### Writing your own iterator
Implement `next`, and all the adaptors come for free. An adaptor of your own is a struct wrapped around another iterator:

```rust
struct EveryOther<I> {
    inner: I,
}

impl<I: Iterator> Iterator for EveryOther<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.inner.next()?;
        self.inner.next();              // skip one
        Some(item)
    }
}
let picked: Vec<u32> = EveryOther { inner: 1..=5 }.collect();
assert_eq!(picked, [1, 3, 5]);
```

`type Item` is an associated type: each iterator has exactly one.

To know whether a run is over, you have to see the next item without consuming it. `Peekable` allows this.

`RunsExt` is an *extension trait*. It adds a method to types you do not own, here to all iterators.

### Closures
`|x| x + 1` is a closure. Each one has its own unnamed type, so functions take them as `impl Fn(...)`:

```rust
fn count(v: &[i32], test: impl Fn(i32) -> bool) -> usize {
    v.iter().filter(|&&n| test(n)).count()
}
let limit = 2;
assert_eq!(count(&[1, 2, 3, 4], |n| n > limit), 2);    // borrows `limit`
```

`Fn` can be called any number of times, `FnMut` may change what it captured, and `FnOnce` can be called only once.

## Useful tools
| Tool | Use |
|---|---|
| `filter_map(f)` | filter and convert in one step |
| `map.entry(key).or_default()` | get or insert, then change through `&mut` |
| `sort_by_key(f)` | sort by a computed key; a tuple gives several criteria |
| `std::cmp::Reverse(x)` | descending order inside such a key |
| `peekable()`, `peek()`, `next_if(f)` | look at the next item first |
| `max_by_key(f)` | careful: on a tie it returns the *last* maximum |

## Further reading
[Book ch. 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html), [ch. 13](https://doc.rust-lang.org/book/ch13-00-functional-features.html), [ch. 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html), [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

## Exercise
Analyse a log with lines of the form `time user action bytes`, without copying any strings out of the input. Skip malformed lines.

- `top_users`: users with the most bytes, highest first, ties by name.
- `runs()`: a new adaptor for *every* iterator. It groups equal neighbours: `a a b` becomes `(a, 2), (b, 1)`. It must be lazy.

Try to get by without index loops.

**Part 1:** total bytes of the top 3 users, counting only `download` entries.

**Part 2:** the longest run of consecutive entries by the same user, as `user:length`. On a tie, the first one.

Example:
```text
1 ann download 500
2 bob upload 900
3 bob download 100
broken line
4 cat download 300
5 cat download 300
6 dan download 200
7 ann download 50
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `1350` | `4765192` |
| Part 2 | `bob:2` | `ivy:14` |
