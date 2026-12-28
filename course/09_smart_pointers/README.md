# Step 09: Smart pointers and interior mutability

**Time:** 2 days · **Package:** `step09_smart_pointers`

## Goals

- Know when to use `Box`, `Rc`, `Weak`, `Cell`, `RefCell` (and, in step 11, `Arc`/`Mutex`).
- Build recursive data structures (lists, trees) with `Box` and `Rc`.
- Understand `RefCell`'s runtime borrow checks and how they panic.
- Avoid `Rc` cycles with `Weak`, or avoid pointers altogether with the arena/index pattern.

## Scala → Rust

| Need | Scala / JVM | Rust | What it means |
|---|---|---|---|
| heap allocation, one owner | every object | `Box<T>` | Puts one value on the heap with a single owner; it is freed when the `Box` is dropped. |
| recursive ADT | `case class Node(l: Tree, r: Tree)` | `Node(Box<Tree>, Box<Tree>)` | A type can't contain itself directly (its size would be infinite), so `Box` puts the inner part behind a pointer. |
| shared ownership, one thread | references + GC | `Rc<T>` | Reference counted: clones share one value, which is freed when the last `Rc` goes. Not thread-safe, which makes it cheaper. |
| shared ownership, many threads | references + GC | `Arc<T>` | Atomically reference counted: the same as `Rc`, but safe to share between threads. |
| a `var` inside a shared object | just mutate it | `Cell<T>` / `RefCell<T>` | Interior mutability: change a value through a shared reference. `RefCell` checks the borrow rules at run time and panics if they are broken. |
| persistent `List` with shared tails | `x :: xs` | `Rc`-linked nodes (exercise 1) | Several lists share one tail through `Rc`, just as `x :: xs` shares `xs`. |
| object graphs with cycles | just do it | indices into a `Vec` (arena), or `Rc` + `Weak` | Ownership must form a tree, so a graph with cycles is stored as a `Vec` of nodes that refer to each other by index, or uses `Weak` back-links. |
| GC collects cycles | yes | `Rc` cycles leak: use `Weak` for back-pointers | A cycle of `Rc`s never drops to a count of zero, so it is never freed. `Weak` is a pointer that doesn't keep its target alive, which breaks the cycle. |

## Read

1. The Book, chapter 15 ("Smart Pointers").
2. [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/), chapters 1 to 4. Fun, and the best explanation of why linked structures are hard in Rust.
3. Rustlings: `smart_pointers`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_box_and_recursion` | a recursive `Json` enum, why `Vec` doesn't need `Box`, `Box` size, deref, moving out of a box |
| `ex02_rc_and_refcell` | `Rc` counts, `Cell`, `RefCell` borrows and `try_borrow_mut`, a tree with `Weak` parent pointers |
| `ex03_arenas_and_indices` | an org chart as a `Vec` + typed indices instead of pointers |

## Exercises (implementation)

`src/exercises.rs`:

1. `PList<T>`: a persistent list with shared tails (`Rc`), plus its iterator.
2. `Bst`: insert with a `&mut Option<Box<_>>` cursor, `contains`, `in_order`, `height`.
3. `SharedLog`: `Rc<RefCell<Vec<String>>>` behind a `&self` API.
4. `Graph`: an arena with `NodeId` indices, `bfs` and `distance` (cycles are fine).

## Debugging

```bash
cargo test -p step09_smart_pointers --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_infinite_size` | E0072: recursive type has infinite size |
| `bug02_refcell_double_borrow` | runtime panic: `RefCell` already borrowed |
| `bug03_rc_cycle_leak` | test fails: a parent/child `Rc` cycle is never freed |

<details><summary>Hints</summary>

- **bug01:** `Node(Box<Tree>, Box<Tree>)`, and `Box::new(..)` at construction.
- **bug02:** `let current = *self.balance.borrow();` copies the value and drops the guard immediately.
- **bug03:** `parent: RefCell<Option<Weak<Folder>>>`, `Rc::downgrade(parent)`, and `upgrade()` when reading.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You can explain why `Rc<RefCell<T>>` everywhere is a smell, and what you'd do instead.
