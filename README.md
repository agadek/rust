# Rust learning workspace

A step-by-step Rust program for an experienced Scala developer. Start with
**[PROGRAM.md](PROGRAM.md)**: it explains the plan, the Scala → Rust mapping
for each topic, the reading list and the running `kvs` project.

## Layout

- `PROGRAM.md`: the program, step by step.
- `course/`: a cargo workspace with one numbered package per step
  (`00_toolchain_and_cargo` … `14_performance_and_unsafe`). Each has a
  README, worked examples, implementation exercises and debugging exercises.
- `hello/`: the default "Hello, world!" project, to check that the toolchain works.
- `kvs/` (you create it with `cargo new kvs`): the key-value store you grow
  across the program's milestones.

Reference solutions live on the `solutions` branch.

## Quick start

```bash
cd course
cargo run  -p step00_toolchain_and_cargo --example ex01_hello_cargo   # a worked example
cargo test -p step00_toolchain_and_cargo                               # exercises (red until you implement them)
cargo test -p step00_toolchain_and_cargo --features bug01              # a debugging exercise
```

Useful references: [The Rust Book](https://doc.rust-lang.org/book/), [Rust by Example](https://doc.rust-lang.org/rust-by-example/), [Rustlings](https://github.com/rust-lang/rustlings).
