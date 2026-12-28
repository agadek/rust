# Step 05: Error handling

**Time:** 1 to 2 days · **Package:** `step05_error_handling`

## Goals

- Use `Result` and `?` fluently, including in `main`.
- Write an error enum by hand (`Display`, `Error::source`, `From`), then with `thiserror`.
- Use `anyhow` with `.context(..)` in application code.
- Know that `panic!` is for bugs, and treat `unwrap` in library code as a smell.

## Scala → Rust

| Scala | Rust | What it means |
|---|---|---|
| `Either[E, A]` / `Try[A]` | `Result<T, E>` | The one type for an operation that can fail: `Ok(value)` or `Err(error)`. Errors are values you return, never thrown. |
| `for { a <- fa; b <- fb(a) } yield ..` | `let a = fa?; let b = fb(a)?;` | `?` unwraps `Ok`, or returns the `Err` from the current function at once. It replaces the for-comprehension. |
| `sealed trait AppError` | `enum AppError` + `Display` + `Error` (or `#[derive(thiserror::Error)]`) | A closed set of failure cases. `Display` gives the message and the `Error` trait makes it a standard error; `thiserror` writes both for you. |
| `leftMap(toAppError)` | `impl From<E> for AppError`; `?` converts automatically | Tells `?` how to turn a library's error into yours, so the conversion happens by itself at every `?`. |
| `xs.traverse(parse)` | `xs.iter().map(parse).collect::<Result<Vec<_>, _>>()` | `collect` turns many results into one: `Ok` with all the values, or the first `Err`, stopping there. |
| `Throwable.getCause` | `Error::source()` | Returns the lower-level error that caused this one, so you can walk the chain of causes. |
| `throw` / exceptions | `panic!`: unrecoverable, for bugs | A panic unwinds and ends the thread (usually the program). It is for bugs and broken invariants, not for failures you expect. |
| `.get` on `Option`/`Try` | `.unwrap()` / `.expect("reason")` | Takes the value out or panics. `expect` does the same with your message, which should say why you believed it couldn't fail. |
| ZIO/cats error context | `anyhow::Context::context` / `with_context` | `anyhow::Error` holds any error, and `context` adds a line of explanation as it travels up. Good for applications, less so for libraries. |

## Read

1. The Book, chapter 9 ("Error Handling").
2. Rust by Example: the whole "Error handling" section (it's very good).
3. [`thiserror`](https://docs.rs/thiserror) and [`anyhow`](https://docs.rs/anyhow) READMEs.
4. Rustlings: `error_handling`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_result_and_question_mark` | `?` vs explicit `match`, combinators, `Box<dyn Error>`, collecting `Result`s, `main` returning `Result` |
| `ex02_custom_errors` | a hand-written error enum, walking `source()` chains, then the thiserror equivalent |
| `ex03_anyhow_and_panics` | `context`, `bail!`, `ensure!`, `{:#}` formatting, `expect`, what a panic is |

## Exercises (implementation)

`src/exercises.rs`:

1. `sum_all`: collect over `Result`s.
2. `ConfigError` (`Display` + `source`) and `parse_config`: a hand-written error type and `?` everywhere.
3. **Milestone M3:** `KvsError` with thiserror, `type Result<T>`, `KvStore::get_required`, `apply`, `load`.
4. `port_from_file`: anyhow with context.

## Debugging

```bash
cargo test -p step05_error_handling --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_question_mark_in_wrong_fn` | E0277: `?` used in a function that doesn't return `Result` |
| `bug02_missing_from` | E0277: `?` couldn't convert the error |
| `bug03_unwrap_in_library` | test panics on `unwrap()` of `None` |

<details><summary>Hints</summary>

- **bug01:** return `Result<i64, ParseIntError>` and wrap the success in `Ok(..)`.
- **bug02:** add `impl From<ParseIntError> for AppError`.
- **bug03:** `split_once(':').ok_or(HeaderError::MissingColon)?`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- No `unwrap()` in your non-test code.
