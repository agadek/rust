# Step 08: Lifetimes

**Time:** 2 to 3 days · **Package:** `step08_lifetimes`

## Goals

- Read and write lifetime annotations; know the three elision rules.
- Put references in structs (`struct Parser<'a>`) and implement `Iterator` for them.
- Know what `'static` and `T: 'static` mean, and what they don't.
- Use `Cow` to borrow when possible and allocate only when needed.
- Recognize when to stop borrowing and own the data instead.

## Scala → Rust

No analogy: on the JVM the GC keeps anything reachable alive, so the
question never comes up. A lifetime is the compiler's name for "where this
reference is valid". Annotations *describe relationships*; they never
extend or shorten how long anything lives.

| Situation | Rust | What it means |
|---|---|---|
| result borrows from one of several inputs | `fn f<'a>(x: &'a str, y: &str) -> &'a str` | Says the result borrows from `x`, so the caller knows it is `x` (not `y`) that must stay alive while the result is used. |
| one input reference | elided: `fn f(x: &str) -> &str` | With a single input reference the compiler assumes the output borrows from it, so you write no annotation. |
| method returning a view of `self` | elided: `fn f(&self) -> &str` | In a method the output is assumed to borrow from `self`. |
| struct holding a view | `struct Excerpt<'a> { part: &'a str }` | The struct holds a reference, so it can't outlive the text it points into; `'a` names how long that text lives. |
| iterator yielding views of its input | `impl<'a> Iterator for Tok<'a> { type Item = &'a str; }` | Each item borrows from the original input, not from the iterator, so items can be kept after the iterator is gone. |
| "maybe allocated" result | `Cow<'a, str>` | Either a borrowed `&str` or an owned `String`, decided at run time, so you allocate only when you actually have to change something. |
| "no expiring borrows inside" | `T: 'static` (e.g. `String` qualifies) | The type holds no references that could expire, so the value can be kept as long as you like. Owned types like `String` qualify. |

## Read

1. The Book, chapter 10.3 ("Validating References with Lifetimes").
2. Rust by Example: "Scoping rules → Lifetimes".
3. **[Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)**. Essential; read it after the exercises too.
4. Rustlings: `lifetimes`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_lifetime_annotations` | what `'a` means, weaker vs stronger signatures, elision, structs with references, returning `&'a` from `&self` |
| `ex02_static_and_owned` | `'static` vs `T: 'static`, owned vs borrowed records, `Cow` |
| `ex03_zero_copy_parsing` | an HTTP request parser whose output points into the input buffer |

## Exercises (implementation)

`src/exercises.rs`:

1. `longest`, `first_longer_than`, `split_key_value`: read the annotations, delete them, see the error, put them back.
2. `Tokenizer<'a>`: a zero-allocation `Iterator<Item = &'a str>`.
3. `Highlighter<'k>::highlight<'t>`: two independent lifetimes.
4. **Milestone M6:** `CommandRef<'a>` + `parse_ref`, converted to an owned `Command` only when stored.
5. `normalize_whitespace` returning `Cow<str>`.

## Debugging

```bash
cargo test -p step08_lifetimes --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_missing_lifetime` | E0106: missing lifetime specifier |
| `bug02_does_not_live_long_enough` | E0597: a borrowed `String` dies at the end of a loop iteration |
| `bug03_over_constrained` | E0515 in the *caller*, caused by a too-strict signature |

<details><summary>Hints</summary>

- **bug01:** only `text` can be returned: `fn strip<'a>(text: &'a str, prefix: &str) -> &'a str`.
- **bug02:** count inside the loop while `lowered` is alive.
- **bug03:** `key: &str` (its own lifetime), so the result is tied only to `map`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You've read "Common Rust Lifetime Misconceptions" and can explain misconception #2 (`T: 'static`) to someone.
