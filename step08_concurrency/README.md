# Step 8: Threads and Concurrency

**Topic:** threads, scoped threads, channels, `Arc<Mutex<T>>`, `Send` and `Sync`.

## Coming from C++
- Data races are compile errors. `Send` (may move to another thread) and `Sync` (may be shared) are checked for every type.
- `Mutex<T>` owns its data. You cannot reach the data without locking.
- A detached thread may not borrow local variables. `thread::scope` allows it, because it joins before returning.
- Dropping a `JoinHandle` detaches the thread. It neither joins nor terminates.

Read: [Book ch. 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html), [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [ch. 21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html) (thread pool; try it yourself first)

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
