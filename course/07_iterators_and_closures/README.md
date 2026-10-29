# Step 07: Iterators, closures and collections

**Time:** 2 to 3 days · **Package:** `step07_iterators_and_closures`

## Goals

- Translate any Scala collection pipeline into an iterator chain.
- Know `iter()` (`&T`), `iter_mut()` (`&mut T`), `into_iter()` (`T`).
- Implement `Iterator` for your own type.
- Know `Fn`, `FnMut`, `FnOnce` and `move`; accept and return closures.
- Pick the right std collection; use the entry API.

## Scala → Rust

| Scala | Rust |
|---|---|
| strict `list.map(f).filter(p)` | lazy `v.iter().map(f).filter(p).collect::<Vec<_>>()` |
| `foldLeft` / `reduce` / `scanLeft` | `fold` / `reduce` / `scan` |
| `flatMap` / `collect { case }` | `flat_map` / `filter_map` |
| `zipWithIndex` | `enumerate()` (index first) |
| `groupBy` | fold into a `HashMap`/`BTreeMap` via `entry` |
| `sliding(n)` / `grouped(n)` | `windows(n)` / `chunks(n)` on slices |
| `traverse` / `sequence` | `collect::<Result<Vec<_>, _>>()` / `collect::<Option<Vec<_>>>()` |
| `A => B` | `impl Fn(A) -> B`, `Box<dyn Fn(A) -> B>`, `fn(A) -> B` |
| closures capture by reference (GC) | closures capture by `&`, `&mut`, or by value with `move` |
| `Iterator[A]` with `hasNext`/`next` | `Iterator` with `type Item` and `fn next(&mut self) -> Option<Item>` |

## Read

1. The Book, chapter 13 ("Functional Language Features: Iterators and Closures").
2. Rust by Example: "Functions → Closures", "Iterator::any", "Iterator::find".
3. Browse the [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html) end to end once. You'll find most Scala methods.
4. Rustlings: `iterators`, `hashmaps`.
5. Optional: the [`itertools`](https://docs.rs/itertools) crate for `group_by`, `join`, `sorted`, ...

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_iterator_adapters` | ~30 Scala collection methods side by side with Rust; laziness demo; `collect` into different types |
| `ex02_closures` | `Fn`/`FnMut`/`FnOnce`, `move`, returning `impl Fn` vs `Box<dyn Fn>`, fn items, closures in structs |
| `ex03_collections` | `Vec`, `HashMap` + entry API, `BTreeMap` ranges, sets, `VecDeque`, `BinaryHeap` |

## Exercises (implementation)

`src/exercises.rs`:

1. Pipelines: `word_frequencies`, `group_by_len`, `parse_all`, `difference`, `deltas`, `top_n_by`.
2. `Fibonacci` as an infinite `Iterator`, and `even_fib_sum` as one chain.
3. Closures: `make_counter` (`FnMut`), `compose`, `apply_n`, and an `EventBus` of boxed handlers.

## Debugging

```bash
cargo test -p step07_iterators_and_closures --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_lazy_iterator` | warning "unused `Map` that must be used", and nothing happens |
| `bug02_closure_borrow` | E0503/E0502: variable borrowed by a closure is read in between |
| `bug03_iter_vs_into_iter` | E0507: cannot move out of a shared reference |

<details><summary>Hints</summary>

- **bug01:** use a `for` loop for side effects.
- **bug02:** finish using the closure before reading `total`, or keep a separate running sum.
- **bug03:** the function owns `people`: `into_iter()`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean (clippy has many iterator suggestions: read them).
- **Milestone M5** (in your own `kvs` crate): persist commands to a log file and rebuild the index on startup. See `PROGRAM.md`.
