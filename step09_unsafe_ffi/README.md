# Step 9: Unsafe and FFI

**Topic:** raw pointers, `unsafe`, `extern "C"`, safe wrappers around C code, build scripts.

## Coming from C++
- `unsafe` does not switch off the borrow checker. It allows a few extra operations, mainly dereferencing raw pointers and calling unsafe functions. You guarantee the rules instead of the compiler.
- The goal is a small `unsafe` core behind a safe API that cannot be misused.
- FFI goes through the C ABI. For C++ libraries you need an `extern "C"` layer, or the [`cxx`](https://cxx.rs) crate.
- Two overlapping `&mut` are undefined behaviour, even if never used at the same time.

Read: [Book ch. 20.1](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html), [Nomicon: FFI](https://doc.rust-lang.org/nomicon/ffi.html)

## Exercise
`csrc/` contains a finished ring buffer in C. `build.rs` compiles and links it. Do not change either. You need a C compiler.

- Declare the functions from `ring.h` in the `ffi` module.
- Wrap them in the safe type `RingBuffer`, including `Drop`.
- `for_each`: pass a Rust closure through the `void *user` pointer.
- `split_two`: use raw pointers, not `split_at_mut`. The panic message should contain `out of bounds`.
- Put a `// SAFETY:` comment on every `unsafe` block, saying why it is sound.

The input has the commands `push <n>` and `pop`. Use a ring with capacity 16. Popping an empty ring does nothing.

**Part 1:** sum of all popped values minus the sum of all evicted values.

**Part 2:** add up `position * value` for the values left at the end, oldest first, positions starting at 1. Use `for_each`.

Example: `push 1` to `push 18`, then `pop` twice.

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `4` | `-29019627746` |
| Part 2 | `1435` | `-59061943136` |
