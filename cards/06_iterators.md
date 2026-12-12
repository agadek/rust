# Deck 06: Iterators and closures

Cards 27–31. Goes with Step 7 of `PROGRAM.md`.

---

## Card 27: Iterators are lazy

**Idea.** `map`, `filter` and friends build an iterator but do no work. Work
happens only when something consumes it: `collect`, `sum`, `count`, a `for`
loop. The compiler fuses the chain into one tight loop.

**Scala lens.** Like `.view` or `LazyList` in Scala, not like eager `List.map`.
Forget the consumer and nothing runs (the compiler warns you).

```rust
fn main() {
    let xs = vec![1, 2, 3, 4, 5];
    let evens_squared: Vec<i32> = xs
        .iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .collect();
    println!("{evens_squared:?}");   // [4, 16]
}
```

**Check.** What does `xs.iter().map(|x| println!("{x}"));` print?

<details><summary>Answer</summary>

Nothing. No one consumes the iterator, so the closure never runs. The compiler
warns `unused Map that must be used`. Use a `for` loop for side effects.
</details>

---

## Card 28: `iter`, `iter_mut`, `into_iter`

**Idea.** Three ways to iterate a collection, matching the three ways to hold
a value: `iter()` yields `&T`, `iter_mut()` yields `&mut T`, `into_iter()`
yields `T` and consumes the collection.

**Scala lens.** Scala has one `iterator`, since the GC takes care of who owns
what. In Rust you choose: look, modify in place, or take ownership.

```rust
fn main() {
    let mut names = vec!["ann".to_string(), "bob".to_string()];

    for n in names.iter() { print!("{n} "); }          // &String
    for n in names.iter_mut() { n.push('!'); }         // &mut String
    let owned: Vec<String> = names.into_iter().collect(); // String
    // names is moved now
    println!("{owned:?}");
}
```

**Check.** What does `for n in names { ... }` (no method call) use?

<details><summary>Answer</summary>

`into_iter()`, so `names` is moved and unusable afterwards. `for n in &names`
uses `iter()`, and `for n in &mut names` uses `iter_mut()`.
</details>

---

## Card 29: `collect` builds whatever you ask for

**Idea.** `collect()` turns an iterator into any collection that implements
`FromIterator`: `Vec`, `HashMap`, `String`, and even `Result<Vec<_>, E>`, which
stops at the first error. You pick the target with a type annotation.

**Scala lens.** Like `.to(Map)` or `.toMap`, but driven by the expected type.
Collecting into `Result` is `traverse`/`sequence` built in.

```rust
use std::collections::HashMap;

fn main() {
    let words = ["apple", "bob", "cat"];
    let lens: HashMap<&str, usize> =
        words.iter().map(|w| (*w, w.len())).collect();
    let initials: String =
        words.iter().map(|w| w.chars().next().unwrap()).collect();

    let nums: Result<Vec<i32>, _> =
        ["1", "2", "x"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{lens:?} {initials} {}", nums.is_err());
}
```

**Check.** What is the "turbofish" way to write `let v: Vec<i32> = it.collect();`
without annotating `v`?

<details><summary>Answer</summary>

`let v = it.collect::<Vec<i32>>();` or `it.collect::<Vec<_>>()` when the
element type can be inferred.
</details>

---

## Card 30: Closures capture their environment

**Idea.** `|args| body` is a closure. It captures variables from the
surrounding scope in the least demanding way that works: by `&`, by `&mut`, or
by value. `move` forces capture by value.

**Scala lens.** Scala lambdas just hold references, and the GC keeps the
captured objects alive. A Rust closure is a struct holding its captures, so
the borrow rules apply to it too.

```rust
fn main() {
    let factor = 3;
    let times = |x: i32| x * factor;        // borrows factor

    let mut count = 0;
    let mut tick = || count += 1;           // borrows count mutably
    tick();
    tick();

    let name = String::from("kvs");
    let greet = move || format!("hi {name}"); // takes ownership of name
    println!("{} {count} {}", times(2), greet());
}
```

**Check.** Why must `tick` be declared `let mut`?

<details><summary>Answer</summary>

Calling it changes its captured state (`count` through a `&mut`), so calling it
needs mutable access to the closure itself.
</details>

---

## Card 31: `Fn`, `FnMut`, `FnOnce`

**Idea.** Closures implement one or more of three traits. `FnOnce` can be
called once (it may consume captures). `FnMut` can be called repeatedly and
may mutate. `Fn` only reads. Accept the most permissive bound your code can.

**Scala lens.** Scala has one `Function1[A, B]`. Rust splits it by what the
closure does to its captures, which the borrow checker needs to know.

```rust
fn apply_twice<F: FnMut()>(mut f: F) { f(); f(); }
fn run_once<F: FnOnce() -> String>(f: F) -> String { f() }

fn main() {
    let mut hits = 0;
    apply_twice(|| hits += 1);

    let s = String::from("bye");
    let out = run_once(move || s);   // gives s away: only FnOnce
    println!("{hits} {out}");
}
```

**Check.** Would `apply_twice(move || s)` (returning the `String`) compile if
`apply_twice` took `F: FnMut() -> String`?

<details><summary>Answer</summary>

No. Returning `s` moves it out of the closure, so it can only run once: it's
`FnOnce`, not `FnMut`. The error is E0507, `cannot move out of s, a captured
variable in an FnMut closure`.
</details>
