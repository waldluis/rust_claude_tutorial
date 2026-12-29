# Step 3: Enums and Pattern Matching

**Topic:** enums with data, `match`, `Option`, `if let`, `let else`, slice patterns.

## Coming from C++
- An `enum` is a tagged union, like `std::variant`, but with named cases and language support.
- `match` is exhaustive: add a variant and the compiler lists every place to update.
- There is no `nullptr`. "Maybe a value" is `Option<T>`, and you must unpack it to use it.
- `?` works on `Option` too: it returns `None` early.

## Concepts

### Enums carry data
Each variant can have its own fields. A value is always exactly one variant, and you cannot read the fields of the wrong one:

```rust
enum Shape {
    Point,
    Circle(f64),
    Rect { w: f64, h: f64 },
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Point => 0.0,
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Rect { w, h } => w * h,
    }
}
assert_eq!(area(&Shape::Rect { w: 2.0, h: 3.0 }), 6.0);
```

Leaving out a variant is a compile error. A catch-all `_ =>` switches this check off for later additions, so avoid it for your own enums.

### `Option`
`Option<T>` is an ordinary enum: `Some(T)` or `None`. There are several ways to unpack it:

```rust
fn first_even(v: &[i32]) -> Option<i32> {
    v.iter().copied().find(|n| n % 2 == 0)
}

fn half_of_first_even(v: &[i32]) -> Option<i32> {
    let n = first_even(v)?;         // returns None early
    Some(n / 2)
}

if let Some(n) = first_even(&[1, 4]) {
    assert_eq!(n, 4);               // only one case matters
}

let Some(n) = first_even(&[8]) else {
    panic!("no even number");       // must leave the scope
};
assert_eq!(n, 8);
assert_eq!(half_of_first_even(&[1, 3]), None);
assert_eq!(first_even(&[]).unwrap_or(0), 0);
```

`?` only works in functions that return an `Option` themselves. If your function returns something else, a small helper that returns `Option` keeps the code short.

### Slice patterns
Patterns also match the length and content of slices, which suits command parsing:

```rust
fn describe(words: &[&str]) -> String {
    match words {
        [] => "nothing".to_string(),
        ["wait"] => "waiting".to_string(),
        ["go", place] => format!("going to {place}"),
        [other, ..] => format!("unknown: {other}"),
    }
}
let words: Vec<&str> = "go home".split_whitespace().collect();
assert_eq!(describe(&words), "going to home");
```

Patterns can have an extra condition, a guard: `Some(n) if n > 10 => ...`.

## Useful tools
| Tool | Use |
|---|---|
| `str::parse::<T>()` | text to number, gives a `Result` |
| `Result::ok()` | turn a `Result` into an `Option` |
| `collect::<Option<Vec<_>>>()` | all values, or `None` if one is missing |
| `slice::get(i)` | like `[i]`, but gives an `Option` instead of panicking |
| `usize::checked_sub` | `None` instead of an overflow |
| `matches!(value, pattern)` | does the value fit the pattern? |

## Further reading
[Book ch. 6](https://doc.rust-lang.org/book/ch06-00-enums.html), [ch. 19](https://doc.rust-lang.org/book/ch19-00-patterns.html)

## Exercise
Build a small stack machine. The stack starts with one value, `start`.

| Instruction | Effect |
|---|---|
| `push <n>` / `pop` | add / remove the top value |
| `add`, `sub`, `mul` | pop `b`, pop `a`, push `a op b` |
| `dup` | push a copy of the top value |
| `swap` | exchange the top two values |
| `over` | push a copy of the second value from the top |
| `jmp <i>` | continue at instruction `i` (from 0) |
| `jz <i>` | pop a value, jump to `i` if it is 0 |
| `halt` | pop a value and stop with it |

- Running past the end acts like `halt`.
- Too few values on the stack: `Underflow` with the index of the instruction.
- Still running after `STEP_LIMIT` instructions: `StepLimit`.

`input.txt` holds several programs, separated by blank lines.

**Part 1:** run every program with `start = 10`. Add up the results of those that halt.

**Part 2:** the smallest `start >= 0` for which the *first* program halts with a result above 1,000,000.

Example:
```text
dup
mul
halt

pop
add
halt

jmp 0

push 5
sub
halt
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `105` | `3630164` |
| Part 2 | `1001` | `144` |
