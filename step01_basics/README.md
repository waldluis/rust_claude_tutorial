# Step 1: Basics

**Topic:** variables and mutability, integer types, functions, expressions, loops, `Vec`, slices, tests.

## Coming from C++
- Everything is `const` by default; `mut` opts out.
- No implicit numeric conversions. Use `as`, `from` or `try_from`.
- Integer overflow is never undefined behaviour: it panics in debug and wraps in release. Say what you mean with `wrapping_*`, `checked_*` or `saturating_*`.
- `if`, `match` and blocks are expressions. The last expression without `;` is the return value.
- `&[T]` is roughly `std::span<const T>`, but bounds-checked.

Read: [Book ch. 3](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html), [ch. 8.1](https://doc.rust-lang.org/book/ch08-01-vectors.html)

## Exercise
`input.txt` holds one sensor reading (`u32`) per line.

- `digit_sum`: sum of the decimal digits.
- `longest_rise`: the longest consecutive, strictly rising part of the slice. On a tie, the first one.
- `checksum`: start with `0u8`. For each reading, rotate the checksum left by 1 bit, then add the lowest 8 bits of the reading, wrapping.

**Part 1:** sum of all readings with an even digit sum.

**Part 2:** sum of the longest rise, multiplied by the checksum of *all* readings.

Example:
```text
4000000000
17
21
22
500
12
4000000000
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `8000000039` | `571704503448` |
| Part 2 | `7840` | `4509450820297` |
