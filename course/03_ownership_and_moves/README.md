# Step 03: Ownership and moves

**Time:** 3 to 4 days · **Package:** `step03_ownership_and_moves` · **This is the core step: don't rush it.**

## Goals

- Predict, for any line, whether a value is moved, copied or dropped.
- Read E0382 ("use of moved value") and E0507 ("cannot move out of") errors and fix them properly.
- Know when `.clone()` is the right answer and when it's hiding a design problem.
- Use `std::mem::take`/`replace` and `Option::take` to move out of a `&mut`.
- Understand `String` vs `&str` as "owner vs viewer".

## Scala → Rust

There is no direct analogy, and that's the point. On the JVM every object
lives on a GC heap and any number of references can share it. In Rust:

1. Every value has exactly **one owner**.
2. Assignment and pass-by-value **move** ownership. The old name becomes unusable.
3. When the owner goes out of scope the value is **dropped** right there (RAII).
4. Cheap stack types implement **`Copy`** and are copied instead of moved.
5. **`.clone()`** is an explicit deep copy: visible, because it costs something.

| Scala habit | Rust | What it means |
|---|---|---|
| pass a collection and keep using it | pass `&v` / `&[T]` (borrow: step 04) or clone | Passing by value moves it into the function and you lose it. Lend it with `&` instead, or `.clone()` if the callee must keep its own copy. |
| `try { } finally { close() }`, `Using` | nothing to write: `Drop` runs at scope end | `Drop` runs automatically when the owner goes out of scope, so files, locks and sockets close themselves. |
| `a + b` on strings | `a + &b` moves `a` and reuses its buffer | `+` takes ownership of the left string and appends to its buffer, so `a` is unusable afterwards. `format!` leaves both untouched. |
| `val x = obj.field` (shares) | `let x = obj.field;` **moves** the field out (or copies if `Copy`) | Reading a field by value moves it out of the struct (unless it is `Copy`), leaving the struct partly moved. Use `&obj.field` to just look at it. |
| immutability makes sharing safe | single ownership makes mutation safe | Mutation is allowed because only one owner (or one `&mut`) can reach a value at a time, so nobody else sees it change under them. |
| GC pauses | none: memory is freed at the drop point | Memory is freed at a point you can see in the code, where the owner's scope ends, with no collector running in the background. |

## Read

1. The Book, chapter 4.1 ("What is Ownership?"). Read it twice.
2. Rust by Example: "Scoping rules" → "RAII", "Ownership and moves".
3. Rustlings: `move_semantics`, `strings`.
4. Optional video: Jon Gjengset, "Crust of Rust" (any early episode) to watch someone reason about ownership live.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_moves_and_copies` | moves, `Copy`, `Clone`, moves into collections, conditional and partial moves. Un-comment the `// ERROR` lines one at a time. |
| `ex02_drop_and_raii` | `Drop`, drop order, `drop()`, `let _` vs `let _x`, `mem::take`, `Option::take` |
| `ex03_string_vs_str` | owner vs view, conversions, `+` vs `format!`, signature rules of thumb |

```bash
cargo run -p step03_ownership_and_moves --example ex02_drop_and_raii
```

## Exercises (implementation)

`src/exercises.rs`. **No `.clone()` unless a doc comment allows it.**

1. `push_and_return`: ownership in and out.
2. `take_longest`: move an element out of a `Vec` without cloning.
3. `split_owned`: reuse a `String`'s buffer with `split_off`/`truncate`.
4. `Inbox`: `mem::take`, `Option::replace`, `Option::take` through `&mut self`.
5. `build_sentence`: `String::with_capacity`, `push_str`, `push`.
6. **Drop order quiz:** predict the order `scenario()` drops its values.

## Debugging

```bash
cargo test -p step03_ownership_and_moves --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_use_after_move` | E0382: borrow of moved value |
| `bug02_move_out_of_index` | E0507: cannot move out of index of `Vec<String>` |
| `bug03_move_in_loop` | E0382: value moved in previous iteration of loop |

<details><summary>Hints</summary>

- **bug01:** `total_length` only reads. Change it to borrow (`&[String]`) and pass `&words`.
- **bug02:** you own the `Vec`, so consume it: `let mut it = names.into_iter();`, then `next()` and `last()`.
- **bug03:** each push needs its own `String`. Create it inside the loop.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You got the drop order quiz right, or understand exactly why you didn't.
- You can explain why `let first = v[0];` compiles for `Vec<i32>` but not `Vec<String>`.
