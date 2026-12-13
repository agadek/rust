# Step 09: Smart pointers and interior mutability

**Time:** 2 days · **Package:** `step09_smart_pointers`

## Goals

- Know when to use `Box`, `Rc`, `Weak`, `Cell`, `RefCell` (and, in step 11, `Arc`/`Mutex`).
- Build recursive data structures (lists, trees) with `Box` and `Rc`.
- Understand `RefCell`'s runtime borrow checks and how they panic.
- Avoid `Rc` cycles with `Weak`, or avoid pointers altogether with the arena/index pattern.

## Scala → Rust

| Need | Scala / JVM | Rust |
|---|---|---|
| heap allocation, one owner | every object | `Box<T>` |
| recursive ADT | `case class Node(l: Tree, r: Tree)` | `Node(Box<Tree>, Box<Tree>)` |
| shared ownership, one thread | references + GC | `Rc<T>` |
| shared ownership, many threads | references + GC | `Arc<T>` |
| a `var` inside a shared object | just mutate it | `Cell<T>` / `RefCell<T>` |
| persistent `List` with shared tails | `x :: xs` | `Rc`-linked nodes (exercise 1) |
| object graphs with cycles | just do it | indices into a `Vec` (arena), or `Rc` + `Weak` |
| GC collects cycles | yes | `Rc` cycles leak: use `Weak` for back-pointers |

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
