# Deck 02: Ownership

Cards 7–11. Goes with Step 3 of `PROGRAM.md`, the core of the course.

---

## Card 7: Every value has exactly one owner

**Idea.** Each value is owned by one variable. When the owner goes out of
scope, the value is dropped (its memory freed) right there, at the closing
brace. No garbage collector, no `free()`.

**Scala lens.** On the JVM the GC decides when objects die and many references
can share one object. In Rust, ownership answers "who frees this?" at compile
time, so cleanup is deterministic and costs nothing at runtime.

```rust
fn main() {
    {
        let s = String::from("hello"); // s owns a heap buffer
        println!("{s}");
    } // <- s goes out of scope: buffer freed here
    // println!("{s}"); // error: cannot find value `s` in this scope
}
```

**Check.** When exactly is the `String`'s heap memory freed?

<details><summary>Answer</summary>

At the `}` that ends the inner block, where `s` goes out of scope. Rust inserts
the call to `drop` there at compile time.
</details>

---

## Card 8: Assignment moves

**Idea.** `let b = a;` *moves* ownership from `a` to `b` for types that own
resources (like `String` or `Vec`). After the move, `a` can no longer be used.

**Scala lens.** In Scala `val b = a` copies a reference and both names stay
valid. In Rust there can only be one owner, so the old name is invalidated.
Nothing is copied on the heap: only the small pointer/len/capacity header moves.

```rust
fn main() {
    let a = String::from("hi");
    let b = a;           // ownership moves to b
    println!("{a}");     // ❌ does not compile: borrow of moved value `a`
    println!("{b}");
}
```

**Check.** Why doesn't Rust just let both `a` and `b` point to the same buffer?

<details><summary>Answer</summary>

Both would try to free it when they go out of scope: a double free. With one
owner, exactly one `drop` runs.
</details>

---

## Card 9: `Copy` vs `Clone`

**Idea.** Small, plain values (integers, `bool`, `char`, `f64`, tuples of
those) are `Copy`: assignment duplicates them and the original stays usable.
Everything else needs an explicit `.clone()` for a deep copy.

**Scala lens.** `Copy` types behave like Scala primitives. `.clone()` is an
explicit, possibly expensive deep copy; Rust makes you write it so the cost is
visible in the code.

```rust
fn main() {
    let x = 5;
    let y = x;              // Copy: both usable
    println!("{x} {y}");

    let s = String::from("hi");
    let t = s.clone();      // explicit deep copy of the heap data
    println!("{s} {t}");
}
```

**Check.** Can a struct holding a `String` field derive `Copy`?

<details><summary>Answer</summary>

No. `Copy` requires every field to be `Copy`, and `String` owns heap memory.
It can derive `Clone`. Rule of thumb from `PROGRAM.md`: when you add a
`.clone()`, be able to say why it's needed.
</details>

---

## Card 10: Passing to a function moves too

**Idea.** Passing a value to a function by value moves it into the function's
parameter. Returning a value moves it back out to the caller.

**Scala lens.** In Scala, passing an object to a method never invalidates your
reference. In Rust, `fn eat(s: String)` takes ownership: the caller loses `s`.
To only look at it, take a reference instead (next deck).

```rust
fn eat(s: String) -> usize {
    s.len()
} // s dropped here

fn shout(mut s: String) -> String {
    s.push('!');
    s // ownership moves back to the caller
}

fn main() {
    let a = String::from("hi");
    let n = eat(a);
    // println!("{a}");  // error: value moved into `eat`
    let b = shout(String::from("hey"));
    println!("{n} {b}");
}
```

**Check.** Which signature lets the caller keep using its `String` afterwards:
`fn len(s: String)` or `fn len(s: &String)`?

<details><summary>Answer</summary>

`fn len(s: &String)`: it borrows instead of taking ownership. (Even better is
`&str`, see Card 14.)
</details>

---

## Card 11: `Drop` is a destructor you can rely on

**Idea.** Implement the `Drop` trait to run code when a value goes out of
scope. Files, sockets and locks close themselves this way. Values are dropped
in reverse order of declaration.

**Scala lens.** Replaces `try`/`finally` and `Using.resource(...)`. Unlike JVM
finalizers, `drop` runs at a known point, every time.

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    println!("end of main");
}
```

**Check.** What does this print, in order?

<details><summary>Answer</summary>

```text
end of main
drop b
drop a
```

Reverse declaration order, like a stack. Call `drop(x)` to drop something early.
</details>
