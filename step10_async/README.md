# Step 10: Async with Tokio

**Topic:** `async`/`await`, futures, tasks, `tokio::select!`, shared state, external crates.

## Coming from C++
- An `async fn` returns a future that does nothing until it is awaited or spawned. Think of a lazy C++20 coroutine.
- The language has no built-in runtime. `tokio` provides the executor, timers and sockets.
- `tokio::spawn` runs a task on the thread pool, so its captures must be `Send + 'static`.
- Dropping a future cancels it at its current `.await`. `select!` relies on that.
- Do not hold a `std::sync::MutexGuard` across an `.await`.

Read: [Book ch. 17](https://doc.rust-lang.org/book/ch17-00-async-await.html), [Tokio tutorial](https://tokio.rs/tokio/tutorial)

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
