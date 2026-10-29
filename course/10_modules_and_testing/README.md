# Step 10: Modules, crates and testing

**Time:** 1 to 2 days · **Package:** `step10_modules_and_testing`

## Goals

- Structure a crate into modules and files; control visibility with `pub`, `pub(crate)`, `pub(super)`.
- Write `use` paths with `crate::`, `super::`, `self::`; re-export with `pub use`.
- Write unit tests, integration tests (`tests/`) and doc tests, and know what each can see.
- Build a CLI with `clap`.

## Scala → Rust

| Scala | Rust |
|---|---|
| packages, loosely tied to directories | modules, declared explicitly with `mod x;` |
| public by default | **private** by default |
| `private[pkg]`, `protected` | `pub(crate)`, `pub(super)`; no `protected` (no inheritance) |
| `import a.b.{C, D => E}` | `use a::b::{C, D as E};` |
| package object exports | `pub use` re-exports |
| sbt subprojects | workspace members (this `course/` folder) |
| `src/test/scala` | `#[cfg(test)] mod tests` in the same file + `tests/*.rs` |
| scaladoc | `///` doc comments; code blocks in them run as tests |
| `intercept[E]` | `#[should_panic(expected = "..")]` or assert on a `Result` |
| scopt / decline | `clap` with `#[derive(Parser)]` |
| sbt settings per config | cargo features (`[features]`) and `#[cfg(..)]` |

## Read

1. The Book, chapters 7 ("Packages, Crates, and Modules"), 11 ("Writing Automated Tests") and 12 (a small CLI project: **do it**, it's the classic `minigrep`).
2. [Command Line Applications in Rust](https://rust-cli.github.io/book/).
3. [clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html).

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_modules` | a module tree in one file: private consts, private fields, `super::`, `pub(crate)`, re-exports |
| `ex02_testing_tour` | assertions, `should_panic`, `Result` tests, `#[ignore]`, table tests, useful flags. Run its tests with `cargo test -p step10_modules_and_testing --example ex02_testing_tour` |
| `ex03_cli_with_clap` | a `kvs-client`-shaped CLI with subcommands |

## Exercises (implementation)

This package's layout is itself part of the exercise. Look at how
`src/lib.rs`, `src/exercises/mod.rs`, `bank.rs`, `text.rs` and
`tests/public_api.rs` fit together.

1. `bank.rs`: implement `validate` (private), `deposit`, `withdraw`, `transfer`.
2. `bank.rs`: **write two tests yourself** (marked `// YOUR TEST`).
3. `text.rs`: `slugify` and `wrap` (their doc tests check them), `truncate`, then write `truncate`'s doc test.
4. `tests/public_api.rs` must pass too: it uses only the public API.

```bash
cargo test -p step10_modules_and_testing              # unit + integration + doc tests
cargo test -p step10_modules_and_testing --doc        # doc tests only
cargo test -p step10_modules_and_testing --test public_api
```

## Debugging

```bash
cargo test -p step10_modules_and_testing --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_private_item` | E0603 / E0616: private function and field |
| `bug02_unresolved_import` | E0432 / E0433: unresolved imports |
| `bug03_flaky_order` | test fails because it depends on `HashMap` iteration order |

<details><summary>Hints</summary>

- **bug01:** make `apply_discount` `pub(crate)` and add a `cents()` getter rather than a `pub` field.
- **bug02:** inside `area`, the sibling is `super::shapes`. At file level, `geometry` lives in `self::`, not `crate::`.
- **bug03:** `BTreeMap` iterates in key order.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You've done the Book's chapter 12 `minigrep` project.
- **Milestone M7** (your `kvs` crate): `lib.rs` + `src/bin/kvs-server.rs` + `src/bin/kvs-client.rs` with clap, and integration tests in `tests/` that run the binaries (with [`assert_cmd`](https://docs.rs/assert_cmd)).
