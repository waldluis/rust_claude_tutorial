# Step 10: Async with Tokio

**Topic:** `async`/`await`, futures, tasks, `tokio::select!`, shared state, external crates.

## Coming from C++
- An `async fn` returns a future that does nothing until it is awaited or spawned. Think of a lazy C++20 coroutine.
- The language has no built-in runtime. `tokio` provides the executor, timers and sockets.
- `tokio::spawn` runs a task on the thread pool, so its captures must be `Send + 'static`.
- Dropping a future cancels it at its current `.await`. `select!` relies on that.
- Do not hold a `std::sync::MutexGuard` across an `.await`.

## Concepts

### Futures
Calling an `async fn` only creates a future. `.await` runs it and lets other tasks use the thread while it waits:

```rust
async fn answer() -> i32 {
    42
}

#[tokio::main]
async fn main() {
    let future = answer();      // nothing has happened yet
    assert_eq!(future.await, 42);
}
```

`#[tokio::main]` starts the runtime and runs `main` on it. `#[tokio::test]` does the same for tests.

Tasks only switch at an `.await`. Long calculations or `std::thread::sleep` therefore block everyone else on that thread. Use `tokio::time::sleep`.

### Tasks
`.await` alone runs things one after the other. `tokio::spawn` starts a task that runs on its own, much like a very cheap thread:

```rust
#[tokio::main]
async fn main() {
    let handles: Vec<_> = (1..=3)
        .map(|n| tokio::spawn(async move { n * 10 }))
        .collect();

    let mut sum = 0;
    for handle in handles {
        sum += handle.await.unwrap();
    }
    assert_eq!(sum, 60);
}
```

Awaiting the handle gives a `Result`, with an `Err` if the task panicked. If the task itself returns a `Result`, you get two layers: `handle.await.unwrap()?`.

### Waiting for several things
`tokio::select!` waits for several futures and continues with the first one to finish. The others are dropped, which cancels them:

```rust
use std::time::Duration;
use tokio::sync::oneshot;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = oneshot::channel::<()>();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        tx.send(()).unwrap();
    });

    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(10)) => ticks += 1,
            _ = &mut rx => break,       // by reference, to reuse it in each round
        }
    }
    assert!(ticks > 0);
}
```

A `oneshot` channel carries a single value. Receiving also ends, with an `Err`, if the sender is dropped. So keep the sender alive for as long as the server should run.

### Shared state
`Arc<Mutex<T>>` works as in step 8. The mutex from `std` is fine as long as you release it before the next `.await`. If a guard lives across an `.await`, the future is not `Send`, and `tokio::spawn` rejects it. The error message is long, but it names the guard.

### Reading and writing
TCP is a stream of bytes without message boundaries, so this protocol ends each message with `\n`. `BufStream` adds buffers in both directions:

- `read_line` *appends* to the string, including the `\n`. Clear it before reading the next line. A result of 0 bytes means the other side has closed the connection.
- Written data stays in the buffer until you call `flush()`. If you forget it, both sides wait forever.

## Useful tools
| Tool | Use |
|---|---|
| `TcpListener::bind("127.0.0.1:0")` | port 0 lets the system pick a free port |
| `listener.local_addr()` | find out which one |
| `listener.accept()` | wait for the next client |
| `tokio::task::JoinSet` | manage a group of tasks |
| `str::split_once(' ')` | separate the client name from the command |
| `str::strip_prefix("VALUE ")` | the rest, as an `Option` |

## Further reading
[Book ch. 17](https://doc.rust-lang.org/book/ch17-00-async-await.html), [Tokio tutorial](https://tokio.rs/tokio/tutorial)

## Exercise
Build a small key-value server over TCP, and a client for it. One command per line, one reply per line:

| Command | Reply |
|---|---|
| `SET <key> <n>` | `OK` |
| `GET <key>` | `VALUE <n>` or `NIL` |
| `INCR <key> <n>` | `VALUE <new>`; missing keys count as 0 |
| `DEL <key>` | `OK` or `NIL` |
| anything else | `ERR` |

- `serve` handles every connection in its own task. It returns once `shutdown` fires.
- `request` sends one command and returns the reply without the line break.

Each input line is a client name followed by a command. Start a fresh server for each part, on `127.0.0.1:0`.

**Part 1:** send all commands in order over a *single* connection, ignoring the client names. Add up the values from all `GET` replies.

**Part 2:** use only the `INCR` commands. Each client gets its own connection and task, all running at the same time. The answer is the highest value stored at the end.

Example:
```text
c1 SET fuel 40
c2 INCR ore 5
c1 INCR fuel 2
c2 GET fuel
c3 GET gold
c3 INCR ore 6
c1 GET ore
c2 DEL ore
c2 GET ore
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `53` | `201484` |
| Part 2 | `11` | `4655` |
