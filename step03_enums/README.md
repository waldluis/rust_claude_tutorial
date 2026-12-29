# Step 3: Enums and Pattern Matching

**Topic:** enums with data, `match`, `Option`, `if let`, `let else`, slice patterns.

## Coming from C++
- An `enum` is a tagged union, like `std::variant`, but with named cases and language support.
- `match` is exhaustive: add a variant and the compiler lists every place to update.
- There is no `nullptr`. "Maybe a value" is `Option<T>`, and you must unpack it to use it.
- `?` works on `Option` too: it returns `None` early.

Read: [Book ch. 6](https://doc.rust-lang.org/book/ch06-00-enums.html), [ch. 19](https://doc.rust-lang.org/book/ch19-00-patterns.html)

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
