# Step 00: Toolchain and cargo

**Time:** half a day · **Package:** `step00_toolchain_and_cargo`

## Goals

- Have `rustup`, `cargo`, `clippy`, `rustfmt` and rust-analyzer working.
- Use cargo the way you use sbt: build, run, test one package, filter tests.
- Know the edit → `cargo test` → read the error loop, and doc tests.

## Scala → Rust

| Scala | Rust |
|---|---|
| sbt / Mill / scala-cli | `cargo` |
| `build.sbt` | `Cargo.toml` (declarative, no code in the build) |
| multi-project build | cargo workspace (this `course/` folder is one) |
| Maven Central / javadoc.io | crates.io / docs.rs |
| scalafmt / scalafix | `cargo fmt` / `cargo clippy` |
| Metals | rust-analyzer |
| ScalaTest / MUnit | built-in `#[test]` and doc tests |
| `case class` `toString` | `#[derive(Debug)]` + `{:?}` |
| `println(s"..$x")` | `println!("..{x}")` |

## Read

1. [The Book](https://doc.rust-lang.org/book/), chapter 1 ("Getting Started") and chapter 3.1 to 3.3.
2. [The Cargo Book](https://doc.rust-lang.org/cargo/guide/), "Cargo Guide".
3. Install [Rustlings](https://github.com/rust-lang/rustlings) (`cargo install rustlings && rustlings init`) and do `intro` and `variables`.

## Worked examples

```bash
cargo run -p step00_toolchain_and_cargo --example ex01_hello_cargo
cargo run -p step00_toolchain_and_cargo --example ex02_cargo_tour -- a b c
cargo run -p step00_toolchain_and_cargo --example ex03_debug_fields
```

| Example | What it shows |
|---|---|
| `ex01_hello_cargo` | `main`, `let`, `println!`/`dbg!`, `Debug` vs `Display`, blocks as expressions, no implicit widening |
| `ex02_cargo_tour` | sbt → cargo cheat sheet, compile-time env vars, debug vs release |
| `ex03_debug_fields` | why `derive(Debug)` fails with E0277 when a field isn't `Debug`, and three fixes: derive on the inner type, a hand-written `impl fmt::Debug` that redacts a field, a newtype for a foreign type (orphan rule); `Wrapper<T>` is only `Debug` when `T: Debug` |

Read the source of each example top to bottom before running it.

## Exercises (implementation)

In `src/exercises.rs`. Replace every `todo!()` until this is green:

```bash
cargo test -p step00_toolchain_and_cargo
cargo test -p step00_toolchain_and_cargo leap     # just one test
```

1. `celsius_to_fahrenheit`
2. `is_leap_year`
3. `greet` (`format!`, `String` vs `&str`, previewing step 03)
4. `digit_sum` (loops, `%`, `/`, `mut`)
5. `max_of`, plus write its doc test yourself

## Debugging

Each bug is behind a cargo feature. Turn one on, fix it, move on:

```bash
cargo test -p step00_toolchain_and_cargo --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_missing_mut` | compile error |
| `bug02_overflow` | test panics |
| `bug03_integer_division` | test fails with a wrong value |

<details><summary>Hints</summary>

- **bug01:** bindings are immutable by default; the error's `help:` line has the fix.
- **bug02:** `u8` holds 0 to 255. Accumulate in a wider type: `u32::from(r)`.
- **bug03:** `1 / 3 == 0` in integer math. Convert to `f64` *before* dividing.

</details>

## Done when

- `cargo test -p step00_toolchain_and_cargo` is green.
- All three `--features bugNN` runs are green.
- `cargo clippy -p step00_toolchain_and_cargo` prints no warnings.
