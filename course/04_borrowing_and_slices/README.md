# Step 04: Borrowing and slices

**Time:** 2 to 3 days · **Package:** `step04_borrowing_and_slices`

## Goals

- Choose between `T`, `&T` and `&mut T` for every parameter and return value.
- Apply "many readers **or** one writer" and know why it exists.
- Prefer slices (`&[T]`, `&mut [T]`, `&str`) in signatures.
- Recognize and fix E0502, E0499 and E0515.

## Scala → Rust

| Concept | Rust | What it means |
|---|---|---|
| read-only view of a value | `&T`: shared borrow, any number at once | A read-only reference. Many can exist at once, and the value can't change while any of them is in use. |
| mutable access | `&mut T`: exclusive, exactly one, no readers meanwhile | A reference that may change the value. While it is in use, no other reference to that value may be used. |
| `Seq[A]` parameter | `&[T]`: accepts `&Vec<T>`, arrays, sub-slices | A slice is a pointer plus a length over elements stored side by side. Taking `&[T]` lets callers pass any of these without copying. |
| `String` parameter | `&str`: accepts `&String`, literals, substrings | A borrowed view of UTF-8 text. Taking `&str` accepts every kind of string, so it is the usual parameter type. |
| `ConcurrentModificationException` | compile error E0502 | Changing a collection while you iterate over it, or hold a reference into it, is rejected at compile time instead of failing at run time. |
| `map.getOrElseUpdate(k, ..)` | `map.entry(k).or_insert(..)` | Looks the key up once and returns a handle to insert or update in place: one lookup, and no clash between a read borrow and a write borrow. |
| `buf.slice(a, b)` (copies) | `&v[a..b]` (a view, no copy) | Borrows part of the vector without copying anything; it panics if the range is out of bounds. |
| returning a new collection | return an owned `Vec`/`String`; you can't return a reference to a local | A local is dropped when the function returns, so a reference to it would dangle. Return the owned value and the caller becomes its owner. |

## Read

1. The Book, chapter 4.2 ("References and Borrowing") and 4.3 ("The Slice Type"), then chapter 8 ("Common Collections").
2. Rust by Example: "Scoping rules → Borrowing".
3. [`slice` docs](https://doc.rust-lang.org/std/primitive.slice.html): skim the method list; most index loops have a method.
4. Rustlings: `vecs`, `hashmaps`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_borrow_rules` | `&` vs `&mut`, borrows ending at last use, auto-borrow on method calls, `*`, reborrowing, three ways to iterate |
| `ex02_slices` | `&[T]`/`&mut [T]`, range slicing, `get`, `split_at_mut`, `windows`/`chunks`, slice patterns, UTF-8 boundaries |
| `ex03_borrows_in_practice` | entry API, "read then write", compute-then-mutate, `retain`, disjoint field borrows |

## Exercises (implementation)

`src/exercises.rs`:

1. `first_word`, `longest_run`, `split_at_first_negative`: return sub-slices of the input.
2. `normalize`, `reverse_in_place`, `rotate_left`, `fold_halves`: in-place work on `&mut [T]`.
3. **Milestone M2:** `KvStore` with `set`/`get`/`remove`/`append`/`keys_sorted`. Note how `get` returns `Option<&str>` borrowed from the store.

## Debugging

```bash
cargo test -p step04_borrowing_and_slices --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_mutate_while_iterating` | E0502: mutable borrow while an immutable one is alive |
| `bug02_reference_to_local` | E0106 / E0515: returning a reference to a local value |
| `bug03_two_mutable_borrows` | E0499: two `&mut` into the same slice |

<details><summary>Hints</summary>

- **bug01:** collect the new elements into a separate `Vec`, then `extend`.
- **bug02:** the function creates the string, so it must return it owned: `-> String`.
- **bug03:** `let (head, tail) = xs.split_at_mut(max_i);` then swap `head[0]` and `tail[0]`. Or just `xs.swap(0, max_i)`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- Your M2 `KvStore` is ready to copy into your own `kvs` crate.
