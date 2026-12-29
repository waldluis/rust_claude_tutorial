# Step 8: Threads and Concurrency

**Topic:** threads, scoped threads, channels, `Arc<Mutex<T>>`, `Send` and `Sync`.

## Coming from C++
- Data races are compile errors. `Send` (may move to another thread) and `Sync` (may be shared) are checked for every type.
- `Mutex<T>` owns its data. You cannot reach the data without locking.
- A detached thread may not borrow local variables. `thread::scope` allows it, because it joins before returning.
- Dropping a `JoinHandle` detaches the thread. It neither joins nor terminates.

## Concepts

### Threads and `move`
A spawned thread may outlive the function that started it. It therefore must not borrow local variables, and `move` gives it ownership of what it captures:

```rust
use std::thread;

let data = vec![1, 2, 3];
let handle = thread::spawn(move || data.iter().sum::<i32>());
assert_eq!(handle.join().unwrap(), 6);
```

`join` returns the result of the closure, or an `Err` if the thread panicked.

### Scoped threads
`thread::scope` joins all its threads before it returns, so they may borrow:

```rust
use std::thread;

let text = String::from("hello");
let (upper, len) = thread::scope(|s| {
    let a = s.spawn(|| text.to_uppercase());
    let b = s.spawn(|| text.len());
    (a.join().unwrap(), b.join().unwrap())
});
assert_eq!((upper.as_str(), len), ("HELLO", 5));
```

Start all threads before joining the first one. With a lazy iterator, `spawn` and `join` in the same chain would run them one after the other.

### Shared state
`Arc` shares ownership between threads. `Mutex` gives exclusive access. The lock is released when the guard is dropped, as with `std::lock_guard`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let count = Arc::new(Mutex::new(0));
let handles: Vec<_> = (0..4)
    .map(|_| {
        let count = Arc::clone(&count);     // one owner per thread
        thread::spawn(move || *count.lock().unwrap() += 1)
    })
    .collect();
for handle in handles {
    handle.join().unwrap();
}
assert_eq!(*count.lock().unwrap(), 4);
```

`lock()` returns an `Err` if another thread panicked while holding the lock. `unwrap()` is the usual answer.

### Channels
A channel transports values from many senders to one receiver. Receiving ends once *all* senders are dropped:

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(id * 10).unwrap());
}
drop(tx);                                   // otherwise the next line never ends
let mut received: Vec<i32> = rx.iter().collect();
received.sort();
assert_eq!(received, [0, 10, 20]);
```

### `Send` and `Sync`
The compiler works these out for every type. `Rc` is not `Send`, because its counter is not atomic, so moving one into a thread does not compile. This is why the bounds appear in the signatures of this step.

### Two traps in the thread pool
- A channel has only one `Receiver`, so the workers have to share it through a mutex. In `while let Ok(job) = rx.lock().unwrap().recv() { job() }`, the lock is held *while the job runs*, so only one job runs at a time. Fetch the job in its own statement.
- The workers only stop once the channel is closed. The sender therefore has to go before you join. Fields are dropped only *after* your `drop` function has run, hence the `Option` around the sender.

## Useful tools
| Tool | Use |
|---|---|
| `slice::chunks(n)` | split into parts of up to `n` elements; `n` must not be 0 |
| `usize::div_ceil` | division, rounded up |
| `Iterator::reduce(f)` | combine all items; `None` if there are none |
| `Option::take()` | move the value out and leave `None` |
| `Vec::drain(..)` | move all elements out through `&mut` |
| `std::cmp::Reverse` | flip the order in a comparison |

## Further reading
[Book ch. 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html), [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [ch. 21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html) (thread pool; try it yourself first)

## Exercise
A Collatz step turns `n` into `n / 2` if even, otherwise into `3n + 1`. `collatz_steps` counts the steps until 1. The input has one number per line.

- `par_map_reduce`: split the slice among scoped threads. Keep the order when reducing. Empty input gives `None`.
- `Pool`: a fixed number of threads takes jobs from a shared channel. Dropping the pool finishes all queued jobs and joins the threads.

Use only `std`.

**Part 1:** total steps of all numbers, using `par_map_reduce`.

**Part 2:** the number with the most steps, using `Pool` and a channel for the results. On a tie, the smallest number.

Example:
```text
6
7
27
1
97
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `253` | `1385306` |
| Part 2 | `97` | `157093547707` |
