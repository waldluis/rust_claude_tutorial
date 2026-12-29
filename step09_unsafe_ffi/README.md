# Step 9: Unsafe and FFI

**Topic:** raw pointers, `unsafe`, `extern "C"`, safe wrappers around C code, build scripts.

## Coming from C++
- `unsafe` does not switch off the borrow checker. It allows a few extra operations, mainly dereferencing raw pointers and calling unsafe functions. You guarantee the rules instead of the compiler.
- The goal is a small `unsafe` core behind a safe API that cannot be misused.
- FFI goes through the C ABI. For C++ libraries you need an `extern "C"` layer, or the [`cxx`](https://cxx.rs) crate.
- Two overlapping `&mut` are undefined behaviour, even if never used at the same time.

## Concepts

### Raw pointers
`*const T` and `*mut T` behave like C pointers: they may be null, dangling or aliased. Creating one is safe, dereferencing it is not:

```rust
let mut x = 5;
let p: *mut i32 = &raw mut x;
// SAFETY: `p` points to `x`, which is alive and not borrowed elsewhere.
unsafe {
    *p += 1;
}
assert_eq!(x, 6);
```

There are two sides to `unsafe`:

- An `unsafe fn` *states* conditions that the caller must meet. Its docs list them under `# Safety`.
- An `unsafe { }` block *claims* that they are met. The `// SAFETY:` comment gives the reason.

Keep the blocks small. A function that is safe to call must be sound for *every* input that safe code can pass. If a pointer calculation needs `mid <= len`, check it.

### Calling C
Declare foreign functions in an `extern` block. The compiler cannot check these declarations against the header, so a wrong type is undefined behaviour:

```rust
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(n: c_int) -> c_int;      // from the C standard library
}
// SAFETY: `abs` is defined for every value except `c_int::MIN`.
assert_eq!(unsafe { abs(-3) }, 3);
```

| C | Rust |
|---|---|
| `int` | `c_int` |
| `int32_t` | `i32` |
| `size_t` | `usize` |
| `T *` / `const T *` | `*mut T` / `*const T` |
| `void *` | `*mut c_void` |
| `void (*f)(int32_t)` | `extern "C" fn(i32)` |

### Wrapping a C object
A typical safe wrapper has these parts:

1. A struct that owns the pointer. `NonNull<T>` is a raw pointer that is never null.
2. A constructor that turns `NULL` into `None`.
3. Methods that take `&self` or `&mut self`, so the borrow checker guards the C object too.
4. A `Drop` impl that frees it. The type must not be `Clone`, or it would be freed twice.

C functions often return a value through an *out parameter*. Create a local variable and pass `&mut value`, which converts to `*mut T`.

### Callbacks with a `void *`
A C callback is a plain function pointer, so it cannot capture anything. The extra `void *user` carries the state. Here with a simple counter:

```rust
use std::ffi::c_void;

extern "C" fn add(value: i32, user: *mut c_void) {
    // SAFETY: the caller passes a pointer to an `i32` that nobody else uses.
    let sum = unsafe { &mut *user.cast::<i32>() };
    *sum += value;
}

// Stands in for a C function.
fn call_twice(callback: extern "C" fn(i32, *mut c_void), user: *mut c_void) {
    callback(1, user);
    callback(2, user);
}

let mut sum = 0;
call_twice(add, (&raw mut sum).cast());
assert_eq!(sum, 3);
```

For `for_each`, the state is the closure itself. Its type `F` has no name you could write down, but the callback function can be generic over `F`.

## Useful tools
| Tool | Use |
|---|---|
| `NonNull::new(ptr)` | `None` if the pointer is null |
| `NonNull::as_ptr()` | back to `*mut T` |
| `ptr.cast::<U>()` | change the pointee type |
| `ptr.add(n)` | pointer arithmetic, in elements |
| `std::slice::from_raw_parts_mut(ptr, len)` | pointer and length to a slice |
| `bool::then_some(value)` | `Some(value)` if true, otherwise `None` |

## Further reading
[Book ch. 20.1](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html), [Nomicon: FFI](https://doc.rust-lang.org/nomicon/ffi.html)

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
