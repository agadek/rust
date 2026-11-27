# Handover

Where this repo stands, so a new session (or person) can pick up without
re-asking. Last updated 2026-11-27.

## Purpose

A Rust learning workspace for an experienced Scala developer. The course
skips what a Scala dev already knows (ADTs, pattern matching, typeclasses,
`Option`/`Either`, futures) and spends its time on what Rust does differently:
ownership, borrowing, lifetimes, no GC, `Send`/`Sync`, macros and cargo.
Planned pace: 8 to 10 weeks at 5 to 8 hours a week.

## Branches

| Branch | What's on it | State |
|---|---|---|
| `main` | `README.md`, `hello/` (toolchain check) | the only branch in the local clone |
| `claude/rust-learning-program` | `PROGRAM.md` + the `course/` workspace | **PR #1, open, not merged** |
| `solutions` | PR #1 plus reference solutions for every exercise and bug | built on top of PR #1 |

Until PR #1 is merged, `PROGRAM.md` and `course/` are not on `main`.

## Layout (once PR #1 is merged)

```text
README.md        entry point, quick start
PROGRAM.md       the program: per step goals, Scala → Rust table, reading, package, milestone
HANDOVER.md      this file
hello/           cargo "Hello, world!" to check the toolchain
course/          cargo workspace, one package per step (edition 2024)
  00_toolchain_and_cargo/        package step00_toolchain_and_cargo
  01_syntax_and_structs/
  02_enums_and_pattern_matching/
  03_ownership_and_moves/        the core step
  04_borrowing_and_slices/
  05_error_handling/
  06_traits_and_generics/
  07_iterators_and_closures/
  08_lifetimes/
  09_smart_pointers/
  10_modules_and_testing/
  11_concurrency/
  12_async/
  13_macros/
  14_performance_and_unsafe/
kvs/             not created yet: the running project, `cargo new kvs`
```

Each step package has:

- `README.md`: goals, Scala → Rust table, reading list, folded hints.
- `examples/exNN_*.rs`: worked, commented, runnable examples.
- `src/exercises.rs`: implementation exercises; replace `todo!()` until tests pass.
- `src/bugs/bugNN_*.rs`: three debugging exercises per step, each behind a
  cargo feature (`bug01`..`bug03`) so the rest of the workspace still builds.

## How to run things

```bash
cd course
cargo run    -p step03_ownership_and_moves --example ex01_moves_and_copies   # worked example
cargo test   -p step03_ownership_and_moves                                   # exercises
cargo clippy -p step03_ownership_and_moves
cargo test   -p step03_ownership_and_moves --features bug01                  # a debugging exercise
```

Reference solutions for one step: `git diff main solutions -- course/03_ownership_and_moves`.
(Before PR #1 is merged this diff shows whole files, not just the solutions;
use `git diff origin/claude/rust-learning-program solutions -- …` instead.)

Unimplemented stubs cause some unused-import warnings; they go away as you
implement. Rustlings is suggested alongside the steps.

## The running project: `kvs`

A key-value store grown across 11 milestones (M1 after step 2 … M11 after
step 14): command parser, in-memory store, error type, engine trait,
log-structured persistence, zero-copy parsing, client/server CLIs, threaded
TCP server, tokio rewrite, serde wire format, criterion benchmarks. Full table
in `PROGRAM.md`. Modelled on PingCAP talent-plan "Practical Networked
Applications in Rust".

## Current status

Inferred from git history and the local clone (`~/workspace/rust`) on 2026-11-27:

- 2026-10-29: workspace set up (`hello/`), program and course written (PR #1),
  solutions branch added.
- No commits since. PR #1 has not been merged, the local clone has only
  `main`, and `kvs/` does not exist yet.
- So the course has **not started yet** (or work is happening somewhere not
  pushed). Next step is Step 0.

## Next steps

1. Review and merge PR #1, then `git pull` locally.
2. Optionally add `.idea/` to `.gitignore` (it shows up untracked locally).
3. Step 0: install `rustup`, rust-analyzer, `cargo install cargo-watch`, run
   `cargo test` in `course/` and see everything fail with `not yet implemented`.
4. Work through steps in order following the weekly rhythm in `PROGRAM.md`
   (week 1: steps 0 to 2 and milestone M1).
5. Keep this file's "Current status" up to date: which step, which milestone,
   anything that was confusing.
