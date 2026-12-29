# Step 6: Lifetimes, Iterators and Closures

**Topic:** lifetime annotations, structs that borrow, iterator adaptors, implementing `Iterator`, closures, `HashMap`.

## Coming from C++
- A lifetime `'a` does not change how long something lives. It only describes which borrow a reference comes from, so the compiler can check it.
- `Entry<'a>` is a struct full of `string_view`s that cannot dangle.
- Iterators are lazy, like C++20 ranges, but built around a single method: `next() -> Option<Item>`. There is no begin/end pair.
- Closures capture by the least access needed. `move` forces capture by value. The traits `Fn`, `FnMut`, `FnOnce` say how a closure may be called.

Read: [Book ch. 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html), [ch. 13](https://doc.rust-lang.org/book/ch13-00-functional-features.html), [ch. 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html), [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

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
