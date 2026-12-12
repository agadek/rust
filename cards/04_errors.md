# Deck 04: Error handling

Cards 17–21. Goes with Step 5 of `PROGRAM.md`.

---

## Card 17: `panic!` vs `Result`

**Idea.** Rust has two kinds of failure. A `panic!` is for bugs (broken
invariants): it unwinds the thread and usually ends the program. Expected
failures, such as a missing file or bad input, are values of type
`Result<T, E>` that the caller must handle.

**Scala lens.** `Result` ≈ `Either[E, T]` (right-biased, but with the type
parameters in the opposite order). There are no exceptions: a function's
signature tells you everything that can go wrong.

```rust
fn parse_port(s: &str) -> Result<u16, String> {
    s.parse::<u16>()
        .map_err(|e| format!("bad port {s:?}: {e}"))
}

fn main() {
    match parse_port("80x") {
        Ok(p) => println!("port {p}"),
        Err(e) => println!("error: {e}"),
    }
}
```

**Check.** A function indexes `v[10]` on a 3-element `Vec`. Does it return an
`Err`?

<details><summary>Answer</summary>

No, it panics: an out-of-bounds index is treated as a bug. Use `v.get(10)`,
which returns `Option<&T>`, when a missing element is an expected case.
</details>

---

## Card 18: `unwrap` and `expect`

**Idea.** `.unwrap()` takes the value out of `Ok`/`Some`, or panics.
`.expect("msg")` does the same with your message in the panic. They're fine in
tests, prototypes and truly impossible cases; in library code prefer `?`.

**Scala lens.** `unwrap` ≈ `Option.get` / `Either.toTry.get`: convenient and
dangerous. Clippy can be configured to flag it (`clippy::unwrap_used`).

```rust
fn main() {
    let n: i32 = "42".parse().unwrap();
    let home = std::env::var("HOME")
        .expect("HOME must be set");
    let fallback = "x".parse::<i32>().unwrap_or(0);   // no panic
    println!("{n} {home} {fallback}");
}
```

**Check.** Why is `expect` usually better than `unwrap` when you do want to
panic?

<details><summary>Answer</summary>

The panic message says *why* the value had to be there ("HOME must be set"),
so whoever reads the crash log doesn't have to open the source to find out.
</details>

---

## Card 19: The `?` operator

**Idea.** `expr?` unwraps an `Ok` (or `Some`), or returns the `Err` (or `None`)
from the current function straight away. It keeps the happy path flat.

**Scala lens.** Like one step of a `for`-comprehension over `Either`, without
the `for`. Each `?` is a `flatMap` that short-circuits on the left side.

```rust
use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // returns Err early if it fails
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", add("2", "3"));   // Ok(5)
    println!("{:?}", add("2", "z"));   // Err(...)
}
```

**Check.** Can you use `?` inside `fn main()` as written above?

<details><summary>Answer</summary>

Not with `fn main()` returning `()`. Declare it as
`fn main() -> Result<(), Box<dyn std::error::Error>>` and `?` works there too.
</details>

---

## Card 20: Your own error type

**Idea.** For a library or a bigger program, define an `enum` with one variant
per failure. Implement `From<OtherError>` for it, and `?` converts the
underlying errors for you.

**Scala lens.** A `sealed trait AppError` with case classes. The `From` impls
play the role of the implicit conversions you'd write to lift lower-level
errors into it. (The `thiserror` crate generates this boilerplate.)

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    BadNumber(ParseIntError),
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e)
    }
}

fn threads(raw: Option<&str>) -> Result<u32, ConfigError> {
    let s = raw.ok_or(ConfigError::Missing("threads"))?;
    Ok(s.parse()?)   // ParseIntError -> ConfigError via From
}

fn main() {
    println!("{:?}", threads(Some("8")));
    println!("{:?}", threads(None));
    println!("{:?}", threads(Some("eight")));
}
```

**Check.** What does `ok_or` do here?

<details><summary>Answer</summary>

It turns an `Option<T>` into a `Result<T, E>`: `Some(v)` becomes `Ok(v)` and
`None` becomes `Err(the error you passed)`. Then `?` can return it early.
</details>

---

## Card 21: `Box<dyn Error>` for applications

**Idea.** When you only need to report errors, not match on them, return
`Result<T, Box<dyn std::error::Error>>`. Any error type converts into it via
`?`. The `anyhow` crate is a popular, richer version of the same idea.

**Scala lens.** Like returning `Either[Throwable, T]`: easy, but callers lose
the precise type. Rule of thumb: libraries define an error enum (Card 20),
binaries use `Box<dyn Error>` or `anyhow`.

```rust
use std::error::Error;

fn run() -> Result<i32, Box<dyn Error>> {
    let n: i32 = "7".parse()?;                      // ParseIntError
    let text = std::fs::read_to_string("Cargo.toml")
        .unwrap_or_default();                       // ignore io::Error here
    if text.len() > 1_000_000 {
        return Err("file too big".into());          // &str -> Box<dyn Error>
    }
    Ok(n)
}

fn main() {
    match run() {
        Ok(n) => println!("ok {n}"),
        Err(e) => println!("failed: {e}"),
    }
}
```

**Check.** Your `kvs` library's callers need to tell "key not found" apart from
an I/O error. Error enum or `Box<dyn Error>`?

<details><summary>Answer</summary>

An error enum, so callers can `match` on `KvsError::KeyNotFound`. That's
milestone M3 in `PROGRAM.md`.
</details>
