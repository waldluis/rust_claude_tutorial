# Step 7: Smart Pointers and Interior Mutability

**Topic:** `Box`, `Rc`, `Weak`, `Cell`, `RefCell`, `Drop`, reference cycles.

## Coming from C++
- `Box<T>` is `unique_ptr`, but never null. `Rc<T>` is `shared_ptr` with a non-atomic counter. `Arc<T>` is the atomic one. `Weak<T>` is `weak_ptr`.
- `Rc` only gives out `&T`. To change the content you need interior mutability, comparable to `mutable` members.
- `RefCell` moves the borrow rules to run time: a second conflicting borrow panics. Keep borrows short.
- Leaks through cycles are still possible, and count as safe.

Read: [Book ch. 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)

## Exercise
Build a file tree in which children know their parent. The root has the name `""` and the path `/`.

| Command | Effect |
|---|---|
| `add <path> <size>` | create a file and any missing directories, or update its size |
| `rm <path>` | remove a file or a whole directory; ignore unknown paths |

- `total`: own size plus everything below.
- A directory is a node with at least one child.
- Dropping the root must free the whole tree.

**Part 1:** total size of the tree after all commands.

**Part 2:** path of the smallest directory with a total of at least 50,000.

Example:
```text
add /var/log/boot 30000
add /var/log/kernel 25000
add /var/cache 90000
add /var/lock 5
add /home/me/notes 10
add /home/me/notes 20
rm /var/cache
rm /no/such/file
```

## Goal
| | Example | `input.txt` |
|---|---|---|
| Part 1 | `55025` | `1982620` |
| Part 2 | `/var/log` | `/usr/lib` |
