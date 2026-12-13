# Rust for a Scala Developer: a step-by-step program

This program assumes you already think in ADTs, pattern matching, typeclasses,
`Option`/`Either`, immutable collections and `Future`s. It skips what you
already know and spends its time on what Rust does differently: **ownership,
borrowing, lifetimes, no GC, `Send`/`Sync`, macros and cargo**.

Plan on roughly **8 to 10 weeks at 5 to 8 hours a week**. Each step has:

- **Goals**: what you should be able to do afterwards.
- **Scala → Rust**: the mapping, including where the analogy breaks.
- **Read**: the minimum reading, in order.
- **Package**: a numbered cargo package in [`course/`](course/) with worked examples, implementation exercises and debugging exercises (details below).
- **Milestone**: one more piece of the running project, `kvs` (below).

## How to work through it

Every step is its own cargo package in the [`course/`](course/) workspace,
named after its order number and topic:

```text
course/
  00_toolchain_and_cargo/        package step00_toolchain_and_cargo
  01_syntax_and_structs/         package step01_syntax_and_structs
  ...
  14_performance_and_unsafe/     package step14_performance_and_unsafe
```

Each package has the same layout:

```text
NN_topic/
  README.md            goals, Scala → Rust table, reading list, hints
  examples/exNN_*.rs   worked examples: runnable, heavily commented
  src/exercises.rs     implementation exercises: replace todo!() until the tests pass
  src/bugs/bugNN_*.rs  debugging exercises: broken code behind a cargo feature
```

For each step:

1. Read the package `README.md`, then the reading list.
2. Read and run the worked examples. Change them, break them, read the errors.
   ```bash
   cd course
   cargo run -p step03_ownership_and_moves --example ex01_moves_and_copies
   ```
3. Implement the exercises until the tests are green, then make clippy happy:
   ```bash
   cargo test -p step03_ownership_and_moves
   cargo clippy -p step03_ownership_and_moves
   ```
4. Fix the three bugs. Each is behind a feature so the rest of the workspace
   keeps compiling. Some don't compile (read the error), some compile and fail
   a test, some panic or hang:
   ```bash
   cargo test -p step03_ownership_and_moves --features bug01
   ```
   Hints are folded at the bottom of each README.
5. Add the step's milestone to your own `kvs` crate.

Unimplemented stubs produce some compiler warnings (unused imports and
parameters); they disappear as you implement. Don't fight the borrow checker
with `.clone()` everywhere; when you add a clone, be able to say why it's
needed. Reference solutions for every exercise and bug are on the
**`solutions`** branch: `git diff main solutions -- course/03_ownership_and_moves`
shows them for one step. Look only after you've made the tests pass, or when
you've been stuck for a while.

## The running project: `kvs`, a key-value store

You will grow one project across the program, in a new crate next to
`hello/` (`cargo new kvs`). It ends as an async, persistent, networked
key-value store, which touches nearly every topic here.

| Milestone | After step | What `kvs` gains |
|---|---|---|
| M1 | 2 | `Command` enum (`Get`/`Set`/`Remove`) and a parser from `&str` |
| M2 | 4 | In-memory `KvStore` backed by `HashMap<String, String>` |
| M3 | 5 | A proper `KvsError` type and `Result<T>` alias, with `?` everywhere |
| M4 | 6 | `trait KvsEngine` with two implementations |
| M5 | 7 | Log-structured persistence: append commands to a file, rebuild the index on startup, compaction |
| M6 | 8 | Zero-copy command parsing that borrows from the input buffer |
| M7 | 10 | `kvs-client` / `kvs-server` binaries with `clap`, integration tests in `tests/` |
| M8 | 11 | Multi-threaded TCP server: a thread pool you write yourself, then `rayon` |
| M9 | 12 | Rewrite the server on `tokio` |
| M10 | 13 | A `macro_rules!` DSL for tests, and `serde` derive for the wire format |
| M11 | 14 | Benchmarks with `criterion`, a profile, and one optimization |

Milestones M1, M2, M3, M4, M6, M9 and M10 have a starter version among the step's exercises; move it into `kvs` and extend it.

This mirrors the well-known [PingCAP talent-plan "Practical Networked
Applications in Rust"](https://github.com/pingcap/talent-plan/tree/master/courses/rust)
course; use its project descriptions if you want more detailed specs.

---

## Step 0: Toolchain and cargo (half a day)

**Goals.** Install the toolchain, set up an editor, and know cargo the way you
know sbt.

**Scala → Rust.**

| Scala | Rust |
|---|---|
| sbt / Mill / scala-cli | `cargo` (build, test, run, deps, docs, publishing in one tool) |
| `build.sbt` | `Cargo.toml` (declarative TOML, no code in the build) |
| multi-project build | cargo workspace (`[workspace] members = [...]`) |
| Maven Central | crates.io; API docs on docs.rs |
| scalafmt / scalafix / WartRemover | `rustfmt` / `cargo clippy` |
| Metals | rust-analyzer |
| `sbt ~test` | `cargo watch -x test` (or `bacon`) |
| ScalaTest / MUnit | built-in `#[test]`, plus doc tests |

**Read.**
- [The Rust Book](https://doc.rust-lang.org/book/), chapters 1 and 14.
- [The Cargo Book](https://doc.rust-lang.org/cargo/), "Getting Started" and "Cargo Guide".

**Setup.** Install `rustup`, `rust-analyzer` in your editor, and
`cargo install cargo-watch`. Then run `cargo test` in `course/` and watch
everything fail with `not yet implemented`. Install
[Rustlings](https://github.com/rust-lang/rustlings) too
(`cargo install rustlings && rustlings init`): you'll do small batches of it
alongside the steps below.

**Package.** [`course/00_toolchain_and_cargo`](course/00_toolchain_and_cargo/): examples: a commented tour of a program, an sbt → cargo cheat sheet. Exercises: five small functions, including writing your first doc test. Bugs: a missing `mut`, an overflow panic, integer division.

---

## Step 1: Syntax, expressions, structs (1 to 2 days)

**Goals.** Write plain functions, structs and `impl` blocks without looking
things up. Understand that `let` is immutable by default and `mut` is opt-in.

**Scala → Rust.**

| Scala | Rust | Note |
|---|---|---|
| `val x = 1` | `let x = 1;` | |
| `var x = 1` | `let mut x = 1;` | `mut` is about the *binding*, and it also gates mutation through it |
| `case class P(x: Int, y: Int)` | `#[derive(Debug, Clone, PartialEq)] struct P { x: i32, y: i32 }` | equality, copy and printing are opt-in via `derive` |
| companion `apply` | `impl P { fn new(..) -> Self }` | a convention, not a language feature |
| methods in the class body | methods in a separate `impl` block, `&self` is explicit | |
| `p.copy(x = 3)` | `P { x: 3, ..p }` | |
| everything is an expression | same: `if`, `match`, blocks all return values | the trailing expression *without* `;` is the value |
| `Unit` / `()` | `()` | |
| `Int`, `Long` | `i32`, `i64`, `usize` for sizes and indices | no implicit widening: use `as` or `From`/`TryFrom` |
| `String` | `String` (owned) and `&str` (borrowed slice) | step 3 explains why there are two |
| shadowing is discouraged | shadowing is idiomatic | `let s = s.trim();` |

**Read.** Book chapters 3 and 5. Rust by Example: "Primitives", "Custom Types",
"Variable Bindings", "Flow of Control".
Rustlings: `variables`, `functions`, `if`, `primitive_types`, `structs`.

**Package.** [`course/01_syntax_and_structs`](course/01_syntax_and_structs/): examples: bindings and numeric types, structs and `impl`, control flow as expressions. Exercises: a `Money` type with checked arithmetic and `Display`, `Rectangle`, FizzBuzz as one `match`, Collatz with `loop`/`break value`, a `Counter`. Bugs: a missing derive, a stray semicolon, shadowing in a loop.

---

## Step 2: Enums and pattern matching (1 to 2 days)

**Goals.** Model a domain with enums. Use `match`, `if let`, `let else` and
`matches!`. Trust exhaustiveness checking like you do in Scala 3.

**Scala → Rust.** This is home turf.

| Scala | Rust |
|---|---|
| `sealed trait Shape` + `case class`es / Scala 3 `enum` | `enum Shape { Circle { r: f64 }, Rect { w: f64, h: f64 } }` |
| `x match { case ... }` | `match x { ... }` |
| guards `case n if n > 0 =>` | `n if n > 0 =>` |
| binder `case p @ Point(_, _)` | `p @ Point { .. }` |
| `Option[A]` | `Option<T>` (`Some`/`None`) |
| `Either[E, A]` | `Result<T, E>` (note the order: **success first**) |
| `opt.map(..).getOrElse(..)` | `opt.map(..).unwrap_or(..)` |
| recursive ADT `case class Add(l: Expr, r: Expr)` | `Add(Box<Expr>, Box<Expr>)`: a recursive enum needs indirection because Rust must know every type's size |

Where the analogy breaks: enum variants are not types of their own. You
can't write a function that takes "only a `Circle`". If you need that, make
`Circle` its own struct and wrap it: `enum Shape { Circle(Circle), .. }`.

**Read.** Book chapters 6 and 18. Rust by Example: "Enums", "match".
Rustlings: `enums`, `options`.

**Package.** [`course/02_enums_and_pattern_matching`](course/02_enums_and_pattern_matching/): examples: ADTs, an `Option`/`Result` combinator cheat sheet, every kind of pattern. Exercises: an `Expr` language (`eval`, `simplify`, `Display`), a door state machine, slice patterns, and **M1** (`Command` + `parse`). Bugs: a non-exhaustive match after a new variant, arm order, a binding that should have been a constant.

**Milestone M1.** In `kvs`, define `enum Command { Get { key: String }, Set { key: String, value: String }, Remove { key: String } }` and `fn parse(line: &str) -> Option<Command>`.

---

## Step 3: Ownership and moves (3 to 4 days: the core step)

**Goals.** Predict when a value is moved, copied or dropped. Read borrow
checker errors calmly. Know when `Clone` is the right answer.

**Scala → Rust.** There is no direct analogy, and that is the point. In Scala
every object lives on a GC heap and any number of references can share it.
In Rust:

1. Every value has exactly **one owner**.
2. Assigning or passing by value **moves** ownership; the old name becomes unusable.
3. When the owner goes out of scope, the value is **dropped** immediately (deterministic, like a `try/finally` everywhere; this is called RAII).
4. Types that are cheap bit-copies (`i32`, `bool`, `char`, `&T`, tuples of these) implement `Copy` and are copied instead of moved.
5. `.clone()` is an explicit deep copy. It's what Scala does implicitly by sharing immutable data, except you pay for it, so it's visible.

The mental shift for a Scala developer: you're used to immutability making
sharing safe. Rust makes sharing safe by **controlling who can access a
value**, so mutation becomes safe again. Idiomatic Rust uses local mutation
freely.

| Scala habit | Rust equivalent |
|---|---|
| pass a `List` to a function and keep using it | pass `&Vec<T>` (or better `&[T]`) to borrow, or `.clone()` if the callee must own it |
| `String` concatenation creates new strings | `s1 + &s2` *moves* `s1` and reuses its buffer |
| `try { } finally { close() }` / `Using` | nothing: `Drop` runs at end of scope |
| GC pauses | none; memory is freed at the drop point |

**Read.** Book chapter 4 (read it twice). Rust by Example: "Scoping rules"
(RAII, ownership and moves). Rustlings: `move_semantics`, `strings`.
Then watch "Rust: A Language for the Next 40 Years" or Jon Gjengset's
"Crust of Rust" episodes if video helps you.

**Package.** [`course/03_ownership_and_moves`](course/03_ownership_and_moves/): examples: moves vs copies vs clones (with `// ERROR` lines to un-comment), `Drop` and RAII, `String` vs `&str`. Exercises: moving in and out of functions without cloning, `mem::take`/`Option::take`, building strings, and a drop-order quiz. Bugs: use after move, moving out of an index, moving in a loop.

---

## Step 4: Borrowing and slices (2 to 3 days)

**Goals.** Choose between `T`, `&T` and `&mut T` for every parameter. Know the
rule "many readers **or** one writer". Prefer slices (`&str`, `&[T]`) in
function arguments.

**Scala → Rust.**

| Concept | Rust |
|---|---|
| read-only view | `&T` (shared borrow, any number at once) |
| mutable access | `&mut T` (exclusive borrow, exactly one, and no `&T` at the same time) |
| `Seq[A]` parameter | `&[T]`: accepts `&Vec<T>`, arrays and sub-slices |
| `String` parameter | `&str`: accepts `&String`, literals and substrings |
| `ConcurrentModificationException` | a compile error: you can't push to a `Vec` while iterating it |

This "aliasing XOR mutability" rule is what later makes threads safe
(step 11) with no extra concepts.

**Read.** Book chapter 4.2 and 4.3 again, then chapter 8 (collections).
Rustlings: `vecs`, `hashmaps`, `borrow`-related exercises in `move_semantics`.

**Package.** [`course/04_borrowing_and_slices`](course/04_borrowing_and_slices/): examples: the borrow rules, slices, borrow-checker-friendly patterns. Exercises: returning sub-slices, in-place algorithms on `&mut [T]` (`rotate_left` via triple reverse, `split_at_mut`), and **M2** (`KvStore`). Bugs: mutating while iterating, returning a reference to a local, two `&mut` into one slice.

**Milestone M2.** `struct KvStore { map: HashMap<String, String> }` with
`set(&mut self, String, String)`, `get(&self, &str) -> Option<&String>` (or `Option<String>`: decide and justify), `remove(&mut self, &str)`.

---

## Step 5: Error handling (1 to 2 days)

**Goals.** Use `Result` and `?` fluently. Write your own error enum. Know when
to use `thiserror` (libraries) vs `anyhow` (applications), and that `panic!`
is for bugs, not for expected failures.

**Scala → Rust.**

| Scala | Rust |
|---|---|
| `Either[E, A]` / `Try[A]` | `Result<T, E>` |
| `for { a <- fa; b <- fb(a) } yield ..` | `let a = fa?; let b = fb(a)?;` (`?` is early return on `Err`/`None`) |
| `sealed trait AppError` | `enum AppError { .. }` + `impl std::error::Error` (or `#[derive(thiserror::Error)]`) |
| `leftMap` to convert errors | `impl From<io::Error> for AppError`; `?` calls `From::from` automatically |
| `Throwable` / exceptions | `panic!` (unwinds the thread; not meant to be caught) |
| `.get` on `Option` | `.unwrap()` / `.expect("why this can't fail")`: fine in tests and prototypes, a smell elsewhere |
| `Option` ↔ `Either` | `opt.ok_or(err)`, `res.ok()` |

**Read.** Book chapter 9. Rust by Example: "Error handling" (the whole
section, it is very good). Docs for [`thiserror`](https://docs.rs/thiserror)
and [`anyhow`](https://docs.rs/anyhow). Rustlings: `error_handling`.

**Package.** [`course/05_error_handling`](course/05_error_handling/): examples: `?` and `Result`, a hand-written error enum vs thiserror, anyhow and panics. Exercises: collecting `Result`s, a config parser with a hand-written `ConfigError`, **M3** (`KvsError` with thiserror), and anyhow context. Bugs: `?` in the wrong function, a missing `From`, an `unwrap` in library code.

**Milestone M3.** `KvsError` enum (`KeyNotFound`, `Io(io::Error)`,
`Serde(..)`, `UnknownCommand`) and `pub type Result<T> = std::result::Result<T, KvsError>;`.

---

## Step 6: Traits and generics: typeclasses without implicits (3 days)

**Goals.** Define and implement traits, write generic code with trait
bounds, choose between static (`impl Trait`, generics) and dynamic
(`dyn Trait`) dispatch, and understand the orphan rule.

**Scala → Rust.** Rust traits are closer to **typeclasses** than to Scala
traits: you implement them for types after the fact, separately from the
type definition.

| Scala | Rust |
|---|---|
| `trait Show[A] { def show(a: A): String }` | `trait Show { fn show(&self) -> String; }` |
| `given Show[Int] with ...` / `implicit object` | `impl Show for i32 { ... }` |
| `def f[A: Show](a: A)` / `(using Show[A])` | `fn f<A: Show>(a: A)` or `fn f(a: impl Show)` |
| implicit resolution, priorities, imports | **coherence**: at most one impl per (trait, type), globally. No scoping tricks. |
| orphan instances | **orphan rule**: you can implement a trait for a type only if your crate owns the trait or the type. Use a newtype wrapper otherwise. |
| type members `type T` | associated types `type Item;` |
| `Monoid[A].empty` (static member) | associated functions/consts `fn empty() -> Self` |
| subtype polymorphism `List[Animal]` | trait objects `Vec<Box<dyn Animal>>` |
| `Ordering`, `Numeric`, `Equiv` | `Ord`, `PartialOrd`, `Eq`, `PartialEq`, `Hash`, `Add`/`Mul` (operator overloading) |
| `toString` | `impl Display`, then `.to_string()` comes free |
| conversions via implicits | explicit `From`/`Into`, `TryFrom`, `AsRef` |
| higher-kinded types (`F[_]`) | **not available**. Generic associated types (GATs) cover some cases. Don't try to port cats. |

Generics are monomorphized (like `@specialized` for everything): zero cost at
runtime, at some cost in compile time and binary size. `dyn Trait` uses a
vtable, as on the JVM.

**Read.** Book chapters 10 and 17 (and 19.2/20.2 "Advanced Traits").
Rust by Example: "Traits", "Generics". Rustlings: `traits`, `generics`.

**Package.** [`course/06_traits_and_generics`](course/06_traits_and_generics/): examples: traits as typeclasses, static vs dynamic dispatch, the std traits you'll implement most. Exercises: a `Monoid` typeclass with conditional instances and a newtype, `Shape` with `dyn` and generics, operator overloading, `From`/`TryFrom`, a conditional `Display`, and **M4** (`KvsEngine` with two engines). Bugs: a missing trait bound, the orphan rule, a trait that isn't dyn compatible.

**Milestone M4.** `trait KvsEngine { fn set(..) -> Result<()>; fn get(..) -> Result<Option<String>>; fn remove(..) -> Result<()>; }`, implemented by your `KvStore` and by a second engine (for example one wrapping the [`sled`](https://docs.rs/sled) crate, or a trivial `BTreeMap` one).

---

## Step 7: Iterators, closures and collections (2 to 3 days)

**Goals.** Write collection pipelines in Rust style. Know `iter` /
`iter_mut` / `into_iter`. Know the three closure traits.

**Scala → Rust.**

| Scala | Rust |
|---|---|
| `xs.map(f).filter(p)` on a strict `List` | `xs.iter().map(f).filter(p).collect::<Vec<_>>()`: Rust iterators are **lazy**, like `.view` / `Iterator` |
| `foldLeft` | `fold` |
| `flatMap` | `flat_map` |
| `zipWithIndex` | `enumerate` (index comes first) |
| `groupBy` | no built-in: fold into a `HashMap` with the `entry` API, or `itertools::into_group_map` |
| `collect { case .. }` | `filter_map` |
| `xs.sum` | `xs.iter().sum::<i64>()` |
| `Seq` traversal of `Option`s/`Either`s (`sequence`) | `collect::<Option<Vec<_>>>()` / `collect::<Result<Vec<_>, _>>()` |
| `A => B` | `Fn(A) -> B`; `FnMut` if it mutates captured state; `FnOnce` if it consumes it |
| implementing `Iterator[A]` | `impl Iterator for X { type Item = A; fn next(&mut self) -> Option<A> }`, and you get ~70 adapter methods free |

`iter()` yields `&T`, `iter_mut()` yields `&mut T`, `into_iter()` yields `T`
and consumes the collection. That's ownership again.

**Read.** Book chapter 13. Rust by Example: "Closures", "Iterator::any/find".
Browse the [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html) once, end to end. Rustlings: `iterators`.

**Package.** [`course/07_iterators_and_closures`](course/07_iterators_and_closures/): examples: ~30 Scala collection methods translated, closures and the `Fn` traits, the std collections. Exercises: word frequencies, grouping, `traverse`-style parsing, `top_n_by`, an infinite `Fibonacci` iterator, a counter closure, `compose`, an event bus of boxed closures. Bugs: a lazy iterator that never runs, a closure borrow conflict, `iter()` vs `into_iter()`.

**Milestone M5.** Persist `kvs`: on `set`/`remove`, append the serialized
command (use `serde_json` for now) to a log file. On open, replay the log to
rebuild an in-memory index of `key -> file offset`. Add compaction when the
log grows past a threshold.

---

## Step 8: Lifetimes (2 to 3 days)

**Goals.** Read and write lifetime annotations, understand elision, put
references in structs, and know what `'static` means (and doesn't).

**Scala → Rust.** No analogy; the JVM's GC makes this question disappear.
A lifetime is the compiler's name for "the region of code where this borrow
is valid". You never *choose* how long something lives with annotations; you
only *describe relationships* so the compiler can check them.

- `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`: the result borrows from one of the inputs, so it can't outlive either.
- Elision rules mean you write these rarely: one input reference, or `&self`, and the output lifetime is inferred.
- `struct Parser<'a> { input: &'a str }`: the struct can't outlive the string it points into. This is how zero-copy parsers work.
- `T: 'static` means "contains no non-static borrows", **not** "lives forever". `String` is `'static`; `&'a str` is not.
- If lifetimes spread through your whole codebase, step back: own the data (`String`) instead of borrowing it (`&str`).

**Read.** Book chapter 10.3. Rust by Example: "Lifetimes".
[Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md) (essential).
Rustlings: `lifetimes`.

**Package.** [`course/08_lifetimes`](course/08_lifetimes/): examples: what annotations mean, `'static` and owning vs borrowing, a zero-copy HTTP parser. Exercises: reading annotations, a zero-allocation `Tokenizer<'a>`, two independent lifetimes, **M6** (`CommandRef<'a>`), and `Cow`. Bugs: a missing lifetime, a value that doesn't live long enough, an over-constrained signature.

**Milestone M6.** Change your command parser to `fn parse(line: &str) -> Result<CommandRef<'_>>`
where `CommandRef<'a>` holds `&'a str` slices into the line. Convert to the owned `Command` only when storing.

---

## Step 9: Smart pointers and interior mutability (2 days)

**Goals.** Know when to reach for `Box`, `Rc`, `Arc`, `RefCell`, `Cell`,
`Mutex`, and why `Rc<RefCell<T>>` is a smell when overused.

**Scala → Rust.**

| Need | Scala | Rust |
|---|---|---|
| heap allocation, single owner | every object | `Box<T>` |
| shared ownership, one thread | normal references + GC | `Rc<T>` (reference counted; leaks on cycles, break them with `Weak`) |
| shared ownership, many threads | normal references + GC | `Arc<T>` |
| mutate through a shared reference | `var` in a shared object | `Cell<T>` / `RefCell<T>` (borrow rules checked at runtime, panics on violation) |
| ...across threads | `AtomicReference`, `synchronized` | `Mutex<T>`, `RwLock<T>`, atomics |
| graphs and doubly linked structures | just do it | indices into a `Vec` (arena), or `Rc` + `Weak` |

**Read.** Book chapter 15. [Learning Rust With Entirely Too Many Linked
Lists](https://rust-unofficial.github.io/too-many-lists/), chapters 1 to 4.
Rustlings: `smart_pointers`.

**Package.** [`course/09_smart_pointers`](course/09_smart_pointers/): examples: `Box` and recursive types, `Rc`/`RefCell`/`Weak`, arenas with indices. Exercises: a persistent Scala-style `List` with shared tails, a BST, a shared logger, an arena graph with BFS. Bugs: an infinitely sized type, a `RefCell` double borrow, an `Rc` cycle leak.

---

## Step 10: Modules, crates, testing and docs (1 to 2 days)

**Goals.** Structure a multi-file crate, control visibility, write unit,
integration and doc tests, and build a CLI.

**Scala → Rust.**

| Scala | Rust |
|---|---|
| packages (follow directories loosely) | modules (`mod foo;` loads `foo.rs` or `foo/mod.rs`; tree is explicit) |
| `private[pkg]`, `protected` | `pub`, `pub(crate)`, `pub(super)`; private by default |
| `import a.b.{C, D}` | `use a::b::{C, D};` |
| sbt subprojects | workspace members, each a crate |
| test in `src/test/scala` | unit tests in a `#[cfg(test)] mod tests` in the same file; integration tests in `tests/` |
| scaladoc | `///` doc comments, and the code in them runs as tests |
| `scopt` / `decline` | [`clap`](https://docs.rs/clap) with `#[derive(Parser)]` |
| sbt plugins / compiler flags | cargo features (`[features]`) and `#[cfg(...)]` |

**Read.** Book chapters 7, 11 and 12 (chapter 12 is a small CLI project:
do it). [Command Line Applications in Rust](https://rust-cli.github.io/book/).

**Package.** [`course/10_modules_and_testing`](course/10_modules_and_testing/): examples: a module tree with visibility, a tour of testing features, a clap CLI shaped like `kvs-client`. Exercises: a bank module with private invariants, two tests you write yourself, doc-tested text utilities, an integration test in `tests/`. Bugs: private items, unresolved imports, a test that depends on `HashMap` order. Also do the Book's chapter 12 `minigrep`.

**Milestone M7.** Split `kvs` into `lib.rs` + `bin/kvs-server.rs` +
`bin/kvs-client.rs`, use `clap` derive for arguments, and add integration
tests in `tests/` that run the binaries (with `assert_cmd`).

---

## Step 11: Fearless concurrency: threads, Send and Sync (3 days)

**Goals.** Spawn threads, share state with `Arc<Mutex<_>>`, use channels,
and understand `Send` and `Sync` as compile-time thread-safety proofs.

**Scala → Rust.**

| Scala / JVM | Rust |
|---|---|
| `new Thread`, `ExecutorService` | `std::thread::spawn`, `std::thread::scope` (borrows from the stack safely) |
| `synchronized`, `ReentrantLock` | `Mutex<T>`: the lock **owns the data**; you can't touch it without the guard |
| `@volatile`, `AtomicInteger` | `AtomicUsize` etc. with explicit `Ordering` |
| `BlockingQueue`, Akka mailboxes | `std::sync::mpsc`, `crossbeam-channel` |
| parallel collections `.par` | [`rayon`](https://docs.rs/rayon): `.par_iter()` |
| data races are possible, found in prod | data races are **compile errors** |

- `Send`: safe to *move* to another thread. `Rc` isn't `Send`; `Arc` is.
- `Sync`: safe to *share* (`&T`) between threads. `RefCell` isn't `Sync`; `Mutex` is.
- Both are auto-traits: the compiler derives them from a type's fields.
- Deadlocks and logic races are still possible. Rust prevents data races, not every concurrency bug.

**Read.** Book chapter 16. [Rust Atomics and Locks](https://marabos.nl/atomics/) by Mara Bos,
chapters 1 to 3 (free online). Rustlings: `threads`.

**Package.** [`course/11_concurrency`](course/11_concurrency/): examples: threads and scoped threads, shared state and `Send`/`Sync`, channels and rayon. Exercises: map-reduce with scoped threads, a thread-safe KV handle, a channel pipeline, a `ThreadPool` with graceful shutdown, rayon. Bugs: `Rc` across threads, a thread borrowing a local, a lock-ordering deadlock.

**Milestone M8.** `kvs-server` accepts TCP connections and handles each on
your `ThreadPool`. `KvsEngine` must now be `Clone + Send + 'static`;
work out what that does to your store (hint: `Arc<Mutex<..>>` first, then try
an `RwLock` or a lock-free reader design).

---

## Step 12: Async Rust (3 to 4 days)

**Goals.** Write async code on `tokio`, understand that futures are lazy and
poll-based, and know the main pitfalls (blocking in async, `Send` bounds,
cancellation).

**Scala → Rust.** Careful: Rust's `Future` resembles **cats-effect `IO` / ZIO
more than `scala.concurrent.Future`**.

| Scala | Rust |
|---|---|
| `Future { .. }` starts eagerly on an `ExecutionContext` | an `async fn` call does **nothing** until `.await`ed or spawned |
| `ExecutionContext` / `IORuntime` | a runtime crate, almost always [`tokio`](https://tokio.rs) (`#[tokio::main]`) |
| `for`-comprehension over `Future`/`IO` | `async { let a = f().await?; .. }` |
| `IO.start` / fibers | `tokio::spawn` (requires `Send + 'static` futures) |
| `IO.race`, `parMapN` | `tokio::select!`, `tokio::join!`, `futures::future::join_all` |
| fiber cancellation | dropping a future cancels it, at any `.await` point |
| `IO.blocking` | `tokio::task::spawn_blocking` |
| fs2 / ZStream / Akka Streams | `Stream` (`futures`/`tokio-stream`) |

`Pin` will show up in error messages. Read enough to know it means "this
value must not move in memory because it may contain self-references", and
that `Box::pin` usually solves it.

**Read.** [The Tokio tutorial](https://tokio.rs/tokio/tutorial) (all of it).
[Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/), chapters 1 to 4.
Book chapter 17 ("Async and Await").

**Package.** [`course/12_async`](course/12_async/): examples: laziness and `join!`/`spawn`, `select!`/timeouts/cancellation, async channels and `spawn_blocking`. Exercises: concurrent fetches, timeouts, races, a semaphore limit, an actor with ask, and the **M9** core: an async TCP key-value server tested end to end. Bugs: an un-awaited future, blocking the runtime, a `MutexGuard` held across `.await`.

**Milestone M9.** Port `kvs-server` to `tokio`: `TcpListener`, one task per
connection, and an async engine trait. Compare throughput with the M8
version.

---

## Step 13: Macros (1 to 2 days)

**Goals.** Use and write declarative macros (`macro_rules!`); know what
procedural macros (`derive`, attribute, function-like) are and when they're
worth it.

**Scala → Rust.**

| Scala | Rust |
|---|---|
| Scala 3 `inline` / quotes and splices | `macro_rules!`: pattern-matching on token trees, hygienic |
| Scala 2 def macros, compiler plugins | procedural macros: a separate crate that takes a `TokenStream` and returns one (`syn` + `quote`) |
| circe `deriveCodec`, Magnolia | `#[derive(Serialize, Deserialize)]` from [`serde`](https://serde.rs) |
| string interpolators `s"..."` | `format!`, `println!` (macros, which is why they can type-check the format string) |

**Read.** Book chapter 20.5 ("Macros"). [The Little Book of Rust
Macros](https://veykril.github.io/tlborm/). Rustlings: `macros`.
Optional: the [proc-macro workshop](https://github.com/dtolnay/proc-macro-workshop) (`derive(Builder)` project).

**Package.** [`course/13_macros`](course/13_macros/): examples: `macro_rules!` from scratch, serde derive in depth, what common macros expand to. Exercises: `hashmap!`, `max!`, `assert_approx!`, `newtype!`, the **M10** `cmds![..]` DSL, and serde attributes to match a JSON shape. Bugs: a wrong separator, hygiene, double evaluation.

**Milestone M10.** Switch `kvs`'s wire and log format to `serde` derive
(try `bincode` alongside JSON), and write a `kv_test!` macro that cuts
boilerplate in your integration tests.

---

## Step 14: Performance, unsafe and the ecosystem (ongoing)

**Goals.** Measure before optimizing, read a profile, know what `unsafe`
does and doesn't allow, and know the go-to crates.

- **Benchmarks**: [`criterion`](https://docs.rs/criterion) (think JMH). Always benchmark `--release`; debug builds can be 10 to 50 times slower.
- **Profiling**: `cargo flamegraph`, `samply`. There's no JIT warmup to worry about.
- **Allocation awareness**: `&str` vs `String`, `Vec::with_capacity`, `Cow<'_, str>`, avoiding needless `clone`.
- **`unsafe`**: it unlocks five things (raw pointer dereference, calling unsafe fns, `static mut`, unsafe traits, union fields). It does not turn off the borrow checker. Read [the Rustonomicon](https://doc.rust-lang.org/nomicon/) intro only when you need it.
- **Crates to know**: `serde`, `tokio`, `axum` (HTTP, think http4s), `reqwest`, `sqlx`, `tracing` (logging), `clap`, `anyhow`/`thiserror`, `rayon`, `itertools`, `proptest` (think ScalaCheck).

**Package.** [`course/14_performance_and_unsafe`](course/14_performance_and_unsafe/): examples: measuring (debug vs release), allocation-aware habits, `unsafe` and FFI. Exercises with **allocation-counting tests**, a const-generic ring buffer, `split_at_mut` with raw pointers, calling C's `strlen`; plus a criterion benchmark. Bugs: an unsafe call without `unsafe`, hidden allocations, a truncating cast.

**Milestone M11.** Add `criterion` benchmarks comparing your two engines,
profile one hot path, make one measured improvement, and write down the
numbers.

---

## Scala habits to unlearn

1. **Reaching for immutability to make sharing safe.** In Rust, local `mut` is fine; the borrow checker already guarantees nobody else sees the mutation.
2. **Deep generic abstraction.** No HKTs, no implicit derivation chains. Concrete types and small traits read better and compile faster.
3. **Long method chains on owned collections.** Iterators are lazy and borrow; end them with `collect`, and mind whether you used `iter` or `into_iter`.
4. **Cyclic object graphs.** Model with IDs into a `Vec` or `HashMap` instead of references pointing at each other.
5. **Exceptions for control flow.** `Result` everywhere; `panic!` means a bug.
6. **`Future` is eager.** In Rust it isn't; nothing happens until it's awaited or spawned.
7. **Cloning to silence the compiler.** Fine to unblock yourself, but come back and ask whether a borrow would do.

## Weekly rhythm (suggested)

| Week | Steps | Milestones |
|---|---|---|
| 1 | 0, 1, 2 | M1 |
| 2 | 3 | |
| 3 | 4, 5 | M2, M3 |
| 4 | 6 | M4 |
| 5 | 7, 8 | M5, M6 |
| 6 | 9, 10 | M7 |
| 7 | 11 | M8 |
| 8 | 12 | M9 |
| 9 | 13, 14 | M10, M11 |

After this, good next projects: an HTTP API with `axum` + `sqlx` (compare it
to a http4s + doobie service you've written), [Advent of Code](https://adventofcode.com)
in Rust, or contributing to a crate you used along the way.

## Reference shelf

- [The Rust Programming Language](https://doc.rust-lang.org/book/) ("the Book")
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)
- [Rust for Rustaceans](https://rust-for-rustaceans.com/) by Jon Gjengset: the best second book, read after step 9
- [Programming Rust, 2nd ed.](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/) (O'Reilly): deep, systematic
- [Effective Rust](https://effective-rust.com/): Scott Meyers-style items
- [The Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [std docs](https://doc.rust-lang.org/std/) and [docs.rs](https://docs.rs)
- [Rust Playground](https://play.rust-lang.org/) for quick experiments
- Jon Gjengset's "Crust of Rust" videos on YouTube
