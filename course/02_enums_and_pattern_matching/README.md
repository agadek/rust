# Step 02: Enums and pattern matching

**Time:** 1 to 2 days · **Package:** `step02_enums_and_pattern_matching`

## Goals

- Model a domain with `enum` (sum types) and `struct` (product types).
- Use `match`, guards, `@` bindings, or-patterns, slice patterns, `if let`, `let else`, `matches!`.
- Use `Option`/`Result` combinators fluently.
- Let exhaustiveness checking drive changes, as with `sealed` in Scala.

## Scala → Rust

| Scala | Rust |
|---|---|
| `sealed trait` + `case class`es / Scala 3 `enum` | `enum` with tuple-like or struct-like variants |
| `x match { case P(a) if a > 0 => }` | `match x { P(a) if a > 0 => }` |
| `case p @ Point(_, _)` | `p @ Point { .. }` |
| `case _: Foo` (type test) | no equivalent: variants are not types |
| `case limit =>` / `` case `limit` => `` | binding / `const LIMIT` or a guard (see bug03) |
| `Option[A]` | `Option<T>` |
| `Either[E, A]` | `Result<T, E>` (success first) |
| `flatMap` / `getOrElse` / `fold` | `and_then` / `unwrap_or` / `map_or` |
| for-comprehension over `Option` | `?` in a function returning `Option` |
| recursive `case class Add(l: Expr, r: Expr)` | `Add(Box<Expr>, Box<Expr>)` |
| non-exhaustive match: warning | non-exhaustive match: **error** |

## Read

1. The Book, chapter 6 ("Enums and Pattern Matching") and chapter 19 ("Patterns and Matching").
2. Rust by Example: "Custom Types → Enums", "Flow of Control → match".
3. [`Option` docs](https://doc.rust-lang.org/std/option/enum.Option.html): skim the method list once.
4. Rustlings: `enums`, `options`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_adts` | enums with data, methods on enums, variants are not types, C-like enums |
| `ex02_option_and_result` | combinator cheat sheet vs Scala, `?` on `Option`, `as_ref`/`as_deref` |
| `ex03_patterns` | destructuring, guards, `@`, `|`, `if let`, `let else`, `matches!`, patterns in `let`/`for` |

```bash
cargo run -p step02_enums_and_pattern_matching --example ex03_patterns
```

## Exercises (implementation)

`src/exercises.rs`:

1. `Expr`: `eval` (with `?` on `Option`), `simplify` (bottom-up rewriting), `Display`.
2. `Door` state machine: `transition` as one `match` on `(state, action)`.
3. `describe`: slice patterns.
4. **Milestone M1:** `parse` a kvs `Command` from a line of text.

## Debugging

```bash
cargo test -p step02_enums_and_pattern_matching --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_non_exhaustive` | compile error E0004 after a new variant was added |
| `bug02_arm_order` | `unreachable pattern` warnings, wrong results |
| `bug03_binding_not_constant` | `unreachable pattern` warning, a lower-case name that matches everything |

<details><summary>Hints</summary>

- **bug01:** handle `Refunded` explicitly. Think about what its revenue should be; the test tells you.
- **bug02:** the most general range must come after the specific ones.
- **bug03:** use a `const LIMIT: u32 = 50;` (upper-case consts are compared, not bound) and a guard `s if s > LIMIT`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You have written M1 (`Command` + `parse`) and could move it into your own `kvs` crate.
