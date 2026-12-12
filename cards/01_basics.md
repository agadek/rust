# Deck 01: Basics

Cards 1–6. Goes with Steps 0–2 of `PROGRAM.md`.

---

## Card 1: cargo is your sbt

**Idea.** `cargo` builds, tests, runs, fetches dependencies and generates docs.
The build file, `Cargo.toml`, is plain data: no code runs in it.

**Scala lens.** `cargo` ≈ sbt, `Cargo.toml` ≈ `build.sbt` without the Scala DSL,
crates.io ≈ Maven Central. Tests are built in, so there is no ScalaTest to add.

```toml
# Cargo.toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.9"   # like libraryDependencies += ...
```

```text
cargo new hello     # sbt new
cargo run           # sbt run
cargo test          # sbt test
cargo check         # type-check only, much faster than build
cargo clippy        # linter, like scalafix + WartRemover
```

**Check.** You want the fastest feedback loop while editing: which command
tells you whether the code type-checks, without producing a binary?

<details><summary>Answer</summary>

`cargo check`. It runs the compiler front end (including the borrow checker)
but skips code generation. `cargo watch -x check` reruns it on every save.
</details>

---

## Card 2: `let` is `val`, `let mut` is `var`

**Idea.** Bindings are immutable by default. Add `mut` to allow reassignment
*and* mutation through that binding.

**Scala lens.** `let` ≈ `val`, `let mut` ≈ `var`. The difference: in Scala a
`val` can still point to a mutable object (`val buf = ArrayBuffer()`). In Rust,
without `mut` you cannot change the value at all, not even push to a `Vec`.

```rust
fn main() {
    let xs = vec![1, 2];
    // xs.push(3);        // error: cannot borrow `xs` as mutable
    let mut ys = vec![1, 2];
    ys.push(3);           // fine
    println!("{xs:?} {ys:?}");
}
```

**Check.** In Scala, `val m = scala.collection.mutable.Map[Int, Int](); m(1) = 2`
compiles. Does the Rust equivalent with `let m = HashMap::new(); m.insert(1, 2);` compile?

<details><summary>Answer</summary>

No. `insert` needs `&mut self`, and you can only take a mutable borrow of a
`mut` binding. Mutability in Rust belongs to the binding (and the borrow), not
to the type: there is no separate "mutable `HashMap`" class.
</details>

---

## Card 3: Shadowing

**Idea.** You can declare a new variable with the same name. The old one is
hidden, and the new one may have a different type.

**Scala lens.** Scala forbids redeclaring a `val` in the same scope. Rust
encourages it for "transform and keep the name" steps, instead of inventing
`input`, `inputTrimmed`, `inputParsed`.

```rust
fn main() {
    let port = "8080";                   // &str
    let port: u16 = port.parse().unwrap(); // now a u16
    let port = port + 1;                 // still immutable
    println!("{port}");
}
```

**Check.** Is shadowing the same as `let mut`?

<details><summary>Answer</summary>

No. Shadowing creates a *new* binding (it can change type, and each one stays
immutable). `let mut` keeps one binding whose value changes but whose type
cannot.
</details>

---

## Card 4: Almost everything is an expression

**Idea.** Blocks, `if` and `match` produce values. The last expression in a
block, *without* a semicolon, is the block's value. Adding `;` turns it into a
statement whose value is `()`.

**Scala lens.** Same as Scala, where the last expression is the result. The
twist is the semicolon: in Rust it is meaningful, and a stray one changes the
type to `()` (Rust's `Unit`).

```rust
fn double(x: i32) -> i32 {
    x * 2           // no `return`, no `;`
}

fn main() {
    let sign = if double(-3) < 0 { "neg" } else { "pos" };
    let y = {
        let a = 10;
        a + 1       // block value: 11
    };
    println!("{sign} {y}");
}
```

**Check.** What does the compiler say if you write `x * 2;` in `double`?

<details><summary>Answer</summary>

`mismatched types: expected i32, found ()`. The body now ends in a statement,
so it evaluates to `()`. The compiler even suggests removing the semicolon.
</details>

---

## Card 5: Structs and `impl` blocks

**Idea.** A `struct` holds data. Behaviour lives in a separate `impl` block.
Methods take `self` explicitly, in one of three forms: `&self` (read),
`&mut self` (modify) or `self` (consume).

**Scala lens.** Like a `case class` without the free `equals`/`toString`:
you opt in with `#[derive(Debug, Clone, PartialEq)]`. An associated function
without `self` (such as `new`) plays the role of a companion object `apply`.

```rust
#[derive(Debug)]
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Self { Counter { count: 0 } }      // "companion apply"
    fn get(&self) -> u32 { self.count }            // read
    fn bump(&mut self) { self.count += 1; }        // modify
}

fn main() {
    let mut c = Counter::new();
    c.bump();
    println!("{} {:?}", c.get(), c);
}
```

**Check.** Why must `c` be declared `let mut` here, even though `Counter` has
no "mutable" marker?

<details><summary>Answer</summary>

`bump` takes `&mut self`, and you can only take a mutable borrow of a `mut`
binding (Card 2). Mutability is decided at the use site, not in the type.
</details>

---

## Card 6: Enums are sealed traits; `match` is exhaustive

**Idea.** An `enum` is a sum type whose variants can carry data. `match` must
cover every variant. `if let` handles the one case you care about.

**Scala lens.** `enum` ≈ Scala 3 `enum` or a `sealed trait` with case classes.
`Option<T>` and `Result<T, E>` are ordinary enums. There is no `null`, so no
`NullPointerException`.

```rust
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle { r } => 3.14 * r * r,
        Shape::Rect { w, h } => w * h,
    }
}

fn main() {
    let s = Shape::Rect { w: 2.0, h: 3.0 };
    if let Shape::Rect { w, .. } = &s {
        println!("width {w}");
    }
    println!("area {}", area(&s));
}
```

**Check.** You add a `Triangle` variant. What happens to `area`?

<details><summary>Answer</summary>

It stops compiling with error E0004, `non-exhaustive patterns: &Shape::Triangle not covered`.
In Scala this is a warning; in Rust it is an error. The compiler lists every
`match` you need to update.
</details>
