# Step 01: Syntax, expressions and structs

**Time:** 1 to 2 days · **Package:** `step01_syntax_and_structs`

## Goals

- Write functions, structs and `impl` blocks without looking things up.
- Know `let` vs `let mut`, and why shadowing is idiomatic.
- Pick numeric types and convert between them explicitly.
- Treat `if`, `match`, `loop` and blocks as expressions.

## Scala → Rust

| Scala | Rust | What it means |
|---|---|---|
| `val x = 1` | `let x = 1;` | An immutable binding, the default: the compiler rejects any later assignment to `x`. |
| `var x = 1` | `let mut x = 1;` | A binding you may reassign and mutate through. Mutability is chosen per binding, not per type. |
| `final case class P(x: Int, y: Int)` | `#[derive(Debug, Clone, PartialEq)] struct P { x: i32, y: i32 }` | Equality, copying and printing are opt-in: each derive generates that trait's code for the struct. |
| companion `apply` | `impl P { fn new(..) -> Self }` | There are no constructors. `new` is an ordinary associated function that returns `Self`, by convention only. |
| methods in the class body | methods in an `impl` block; receiver is explicit: `&self`, `&mut self`, `self` | Data and methods are declared apart. The receiver says how a method uses the value: `&self` reads it, `&mut self` changes it, `self` consumes it. |
| `p.copy(x = 3)` | `P { x: 3, ..p }` | Builds a new struct with `x` set and every other field taken from `p`. Fields that aren't `Copy` are moved out of `p`. |
| `override def toString` | `impl fmt::Display for P` | Implementing `Display` defines the user-facing text; then `{}` formatting and `.to_string()` come free. |
| value class / opaque type | tuple struct newtype `struct Meters(f64);` | A wrapper with one unnamed field: a distinct type at zero runtime cost, so `Meters` and a bare `f64` can't be mixed up. |
| `Unit` | `()` | The unit type, a value meaning "nothing interesting". A trailing `;` turns an expression into a statement whose value is `()`. |
| `Int`, `Long` | `i32`, `i64`; `usize` for lengths and indices | Sizes are explicit, `usize` is the pointer-sized type for lengths and indices, and numbers never widen implicitly: convert with `From`, `TryFrom` or `as`. |
| `1 to 5`, `1 until 5` | `1..=5`, `1..5` | `a..b` excludes the end, `a..=b` includes it. Ranges are values you can iterate over or slice with. |
| `while`, `breakable` | `while`, `loop`, `break value`, labeled `break 'outer` | `loop` repeats forever until a `break`, which can hand back a value; a label like `'outer` lets you break out of an enclosing loop. |

## Read

1. The Book, chapters 3 ("Common Programming Concepts") and 5 ("Structs").
2. Rust by Example: "Primitives", "Custom Types → Structures", "Variable Bindings", "Flow of Control".
3. Rustlings: `variables`, `functions`, `if`, `primitive_types`, `structs`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_bindings_and_types` | `mut`, shadowing, integer types, `From`/`TryFrom`/`as`, checked/wrapping/saturating math, tuples, arrays, UTF-8 strings |
| `ex02_structs_and_impl` | struct, `impl`, associated functions, `&self`/`&mut self`/`self`, struct update, `Display`, newtype |
| `ex03_control_flow` | `if` as expression, ranges, `for`, `loop` with value, labeled break, `while let` |

```bash
cargo run -p step01_syntax_and_structs --example ex02_structs_and_impl
```

## Exercises (implementation)

`src/exercises.rs`:

1. `Money`: validating constructor, `checked_add`, `split` without losing cents, `Display`.
2. `Rectangle`: `square`, `area`, `can_hold`, `scaled`, `with_height`.
3. `fizzbuzz` as a single `match` on a tuple.
4. `collatz_steps` with `loop` / `break value`.
5. `Counter` with `&mut self` methods.

```bash
cargo test -p step01_syntax_and_structs
```

## Debugging

```bash
cargo test -p step01_syntax_and_structs --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_missing_derive` | compile error: `==` and `{:?}`/copy not available |
| `bug02_stray_semicolon` | compile error: expected `u64`, found `()` |
| `bug03_shadowing` | compiler warning, then a failing test |

<details><summary>Hints</summary>

- **bug01:** `assert_eq!` needs `PartialEq` and `Debug`; using `p` after passing it by value needs `Copy` (or pass a clone).
- **bug02:** remove one character.
- **bug03:** the warning says ``unused variable: `total` ``. You want to *assign*, not declare.

</details>

## Done when

- Tests and all `bugNN` features are green, and `cargo clippy` is clean.
- You can explain when to take `&self` vs `&mut self` vs `self`.
