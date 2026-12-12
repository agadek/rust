# Deck 03: Borrowing

Cards 12–16. Goes with Step 4 of `PROGRAM.md`.

---

## Card 12: `&` borrows without taking ownership

**Idea.** `&x` creates a shared reference: you can read through it, the owner
keeps ownership, and nothing is freed when the reference goes away. You can
have as many shared references as you like.

**Scala lens.** Closest to passing a reference to an immutable object in Scala,
except the compiler also guarantees the owner can't change or free the value
while you hold the reference.

```rust
fn total_len(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).sum()
}

fn main() {
    let words = vec![String::from("a"), String::from("bc")];
    let r1 = &words;
    let r2 = &words;                 // many readers: fine
    println!("{} {}", total_len(r1), r2.len());
    println!("{words:?}");           // still owned and usable
}
```

**Check.** Does `total_len` free the `Vec` when it returns?

<details><summary>Answer</summary>

No. It only borrowed it. The `Vec` is freed when its owner, `words`, goes out
of scope at the end of `main`.
</details>

---

## Card 13: `&mut` is exclusive

**Idea.** `&mut x` lets you modify through the reference. The rule: at any
moment you may have **either** many `&` **or** exactly one `&mut`, never both.
A borrow lasts until its last use, not until the end of the block.

**Scala lens.** There is no Scala equivalent. This rule is what rules out data
races and "collection modified during iteration" at compile time.

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];       // shared borrow
    v.push(4);               // ❌ does not compile: v is borrowed as shared
    println!("{first}");
}
```

Move the `println!` above the `push` and it compiles: the shared borrow ends
at its last use.

**Check.** Why is `push` dangerous while `first` exists, even single-threaded?

<details><summary>Answer</summary>

`push` may reallocate the buffer to grow it, which would leave `first`
pointing at freed memory. The borrow checker rejects it instead of letting it
crash at runtime.
</details>

---

## Card 14: `String` vs `&str`

**Idea.** `String` is an owned, growable, heap-allocated UTF-8 buffer. `&str`
is a borrowed view into UTF-8 bytes owned by someone else (a `String`, or the
binary itself for literals). Take `&str` in parameters; return or store `String`.

**Scala lens.** Scala has one `String`. Rust splits "owns the text" from
"looks at the text". A `&String` converts to `&str` automatically, so `&str`
parameters accept both.

```rust
fn greet(name: &str) -> String {
    format!("Hello, {name}!")   // builds a new owned String
}

fn main() {
    let owned: String = String::from("Ferris");
    let literal: &str = "world";        // lives in the binary
    println!("{}", greet(&owned));      // &String -> &str
    println!("{}", greet(literal));
}
```

**Check.** You are writing `fn is_valid(email: ???) -> bool`. `String`,
`&String` or `&str`?

<details><summary>Answer</summary>

`&str`. You only read the text, and `&str` accepts literals, `&String` and
slices of other strings. `String` would force callers to give up (or clone)
their value; `&String` is needlessly narrow.
</details>

---

## Card 15: Slices `&[T]` are views into a sequence

**Idea.** `&v[1..3]` borrows part of a `Vec`, array or string without copying.
A slice is a pointer plus a length. `&[T]` is to `Vec<T>` what `&str` is to
`String`.

**Scala lens.** Like `xs.slice(1, 3)` but with no allocation: it is a window
onto the original data, and the borrow rules keep that data alive and
unchanged while the window exists.

```rust
fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn main() {
    let v = vec![10, 20, 30, 40];
    let arr = [1, 2, 3];
    println!("{}", sum(&v[1..3]));   // 20 + 30
    println!("{}", sum(&v));         // &Vec<i32> -> &[i32]
    println!("{}", sum(&arr));       // arrays too
}
```

**Check.** What does `&"héllo"[0..2]` do?

<details><summary>Answer</summary>

It panics at runtime: byte index 2 falls inside the two-byte `é`, and string
slices must land on UTF-8 character boundaries. Use `.chars()` or
`.char_indices()` when you mean characters, not bytes.
</details>

---

## Card 16: A reference can't outlive its owner

**Idea.** The compiler checks that every reference is used only while the
value it points to is alive. Returning a reference to a local variable is
rejected. This is what lifetimes (Step 8) describe.

**Scala lens.** On the JVM the GC keeps an object alive as long as anything
points to it. Rust has no GC, so instead it refuses to compile code where a
pointer could outlive its target.

```rust
fn longest_word() -> &str {        // ❌ does not compile: missing lifetime
    let text = String::from("borrow checker");
    text.split(' ').next().unwrap() // would point into `text`, freed at `}`
}

fn main() {
    println!("{}", longest_word());
}
```

The fix is to return an owned `String` (`.to_string()`), or to take the text as
a parameter so the caller owns it: `fn first_word(text: &str) -> &str`.

**Check.** Why does `fn first_word(text: &str) -> &str` compile without any
lifetime annotation?

<details><summary>Answer</summary>

Lifetime elision: with exactly one reference parameter, the compiler assumes
the returned reference borrows from it. The caller owns `text`, so the result
stays valid as long as the caller's string does.
</details>
