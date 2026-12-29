# Rust Bootcamp

Ten small projects for C++ developers. Plan 1-2 hours each and do them in order.

| Step | Topic | Project |
|---|---|---|
| [1](step01_basics/README.md) | Basics | Sensor checksum |
| [2](step02_ownership/README.md) | Ownership and borrowing | Cargo ship |
| [3](step03_enums/README.md) | Enums and pattern matching | Stack machine |
| [4](step04_errors/README.md) | Error handling | Record parser |
| [5](step05_traits/README.md) | Traits and generics | Segment tree |
| [6](step06_iterators/README.md) | Lifetimes, iterators, closures | Log analysis |
| [7](step07_smart_pointers/README.md) | Smart pointers | File tree |
| [8](step08_concurrency/README.md) | Threads | Map-reduce and thread pool |
| [9](step09_unsafe_ffi/README.md) | Unsafe and FFI | Wrapping a C library |
| [10](step10_async/README.md) | Async with Tokio | Key-value server |

## How it works
1. Read the README of the step.
2. Replace every `todo!()` in `src/lib.rs`. Add helpers as you like, but keep the public signatures.
3. Get the tests to pass, first the examples, then the puzzle.

Run the tests of one step:
```bash
cargo test -p step01_basics
```

Run a single test:
```bash
cargo test -p step01_basics example_part1
```

Print your puzzle answers:
```bash
cargo run -p step01_basics
```

A step is done when all its tests pass and `cargo clippy` has nothing to say.
