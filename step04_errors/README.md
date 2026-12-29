# Step 4: Error Handling

**Topic:** `Result`, `?`, custom error types, `From`, `Display`, `panic!` vs. recoverable errors.

## Coming from C++
- There are no exceptions for expected failures. Errors are return values, like `std::expected`, and visible in the signature.
- `?` returns early on `Err` and converts the error through `From`.
- Ignoring a `Result` gives a compiler warning.
- `panic!` is for bugs, not for bad input. Keep `unwrap()` out of the library code here.

Read: [Book ch. 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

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
