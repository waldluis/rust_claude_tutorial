# Step 4: Error Handling

**Topic:** `Result`, `?`, custom error types, `From`, `Display`, `panic!` vs. recoverable errors.

## Coming from C++
- There are no exceptions for expected failures. Errors are return values, like `std::expected`, and visible in the signature.
- `?` returns early on `Err` and converts the error through `From`.
- Ignoring a `Result` gives a compiler warning.
- `panic!` is for bugs, not for bad input. Keep `unwrap()` out of the library code here.

## Concepts

### `Result` and `?`
`Result<T, E>` is an enum: `Ok(T)` or `Err(E)`. `?` unpacks `Ok` and returns early on `Err`:

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let a: i32 = a.parse()?;
    let b: i32 = b.parse()?;
    Ok(a + b)
}
assert_eq!(add("2", "3"), Ok(5));
assert!(add("2", "x").is_err());
```

### Your own error type
A function that can fail in several ways usually returns an enum with one variant per cause. Callers can then `match` on it. Three traits belong to such a type:

- `Debug` for developers. `unwrap()` prints it.
- `Display` for users. It also gives you `to_string()`.
- `std::error::Error` marks it as an error type. It is often empty.

```rust
use std::fmt;

#[derive(Debug)]
enum DoorError {
    Locked,
    TooHeavy { kg: u32 },
}

impl fmt::Display for DoorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DoorError::Locked => write!(f, "the door is locked"),
            DoorError::TooHeavy { kg } => write!(f, "{kg} kg is too heavy"),
        }
    }
}

impl std::error::Error for DoorError {}

assert_eq!(DoorError::TooHeavy { kg: 90 }.to_string(), "90 kg is too heavy");
```

### Converting errors
`?` calls `From::from` on the error. If your type implements `From<OtherError>`, `?` converts it without any extra code:

```rust
use std::num::ParseFloatError;

#[derive(Debug)]
enum AppError {
    Number(ParseFloatError),
}

impl From<ParseFloatError> for AppError {
    fn from(err: ParseFloatError) -> Self {
        AppError::Number(err)
    }
}

fn double(text: &str) -> Result<f64, AppError> {
    Ok(text.parse::<f64>()? * 2.0)      // ParseFloatError becomes AppError
}
assert_eq!(double("1.5").unwrap(), 3.0);
```

`From` only sees the error itself. If you want to add context, such as a line number, use `map_err` with a closure.

### When to panic
Panic if the *program* is wrong, such as an index that should always be valid. Return a `Result` if the *input or environment* can be wrong. `expect("reason")` is better than `unwrap()`, because it documents the assumption.

In real projects, the crates `thiserror` (for libraries) and `anyhow` (for applications) take over most of this boilerplate. Do it by hand once here.

## Useful tools
| Tool | Use |
|---|---|
| `Option::ok_or(err)` | turn an `Option` into a `Result` |
| `Result::map_err(f)` | change or enrich the error |
| `collect::<Result<Vec<_>, _>>()` | all values, or the first error |
| `(a..=b).contains(&x)` | range check |
| `std::fs::read_to_string(path)` | read a whole file |
| `iter().enumerate()` | count along, from 0 |

## Further reading
[Book ch. 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

## Exercise
Each line should be `id,sensor,value`. Check the fields from left to right and return the first error.

| Sensor | Valid range |
|---|---|
| `temp` | -50 to 150 |
| `rpm` | 0 to 9000 |
| `fuel` | 0 to 100 |

- Empty or absent fields are `MissingField`.
- `load` reads a file and stops at the first bad line. Lines are numbered from 1.
- See `tests/examples.rs` for the two error messages checked. Word the others as you like.

**Part 1:** sum of the values of all valid records.

**Part 2:** for each bad line, `line number * code`. Add them up. Codes: `MissingField` 1, `BadNumber` 2, `UnknownSensor` 3, `OutOfRange` 4.

Example:
```text
1,temp,20
2,rpm
3,fuel,abc
4,warp,9
5,fuel,101
6,temp,-5
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `15` | `795833` |
| Part 2 | `40` | `72107` |
