# Deck 05: Traits and generics

Cards 22–26. Goes with Step 6 of `PROGRAM.md`.

---

## Card 22: Traits are typeclasses

**Idea.** A `trait` declares behaviour. You implement it for a type in a
separate `impl Trait for Type` block, even for types you didn't write (as long
as either the trait or the type is yours).

**Scala lens.** Closer to a Scala typeclass with `given` instances than to a
Java interface: implementations live outside the type. The "trait or type must
be local" rule (the orphan rule) is what keeps instances coherent, with no
implicit scope puzzles.

```rust
trait Describe {
    fn describe(&self) -> String;
    fn shout(&self) -> String {               // default method
        self.describe().to_uppercase()
    }
}

impl Describe for i32 {                       // a type you didn't write
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}

fn main() {
    println!("{}", 7.describe());
    println!("{}", 7.shout());
}
```

**Check.** Can you write `impl std::fmt::Display for Vec<i32>`?

<details><summary>Answer</summary>

No. Both `Display` and `Vec` come from the standard library, so the orphan rule
forbids it. Wrap it in your own type instead: `struct Numbers(Vec<i32>);`
(the "newtype" pattern).
</details>

---

## Card 23: Generics with trait bounds

**Idea.** `fn f<T: Trait>(x: T)` works for any `T` that implements `Trait`.
The compiler generates a specialised copy for each concrete type it's used
with (monomorphisation), so there's no runtime cost.

**Scala lens.** `T: Trait` ≈ a context bound `[T: Ordering]`, but resolved by
the compiler with no dictionary passed at runtime. Use `where` clauses when
the bounds get long.

```rust
use std::fmt::Display;

fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut best = xs[0];
    for &x in xs {
        if x > best { best = x; }
    }
    best
}

fn show_all<T>(xs: &[T]) where T: Display {
    for x in xs { print!("{x} "); }
    println!();
}

fn main() {
    println!("{}", largest(&[3, 9, 2]));
    println!("{}", largest(&[1.5, 0.2]));
    show_all(&["a", "b"]);
}
```

**Check.** Why does `largest` need the `Copy` bound?

<details><summary>Answer</summary>

`let mut best = xs[0];` moves the element out of the slice, and you can't move
out of a borrowed slice. With `Copy` it's a copy. Alternative: return `&T`
instead, and drop the bound.
</details>

---

## Card 24: `derive` gives you the boilerplate

**Idea.** `#[derive(...)]` generates standard trait impls: `Debug` (`{:?}`),
`Clone`, `Copy`, `PartialEq`/`Eq`, `PartialOrd`/`Ord`, `Hash`, `Default`.
Nothing is derived unless you ask.

**Scala lens.** A `case class` gives you `equals`, `hashCode`, `toString` and
`copy` for free. In Rust you list exactly what you want, which keeps "this
type can be compared/hashed/copied" an explicit decision.

```rust
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct User {
    name: String,
    age: u32,
}

fn main() {
    let a = User { name: "Ann".into(), age: 30 };
    let b = a.clone();
    let mut set = HashSet::new();
    set.insert(a);
    println!("{} {:?}", set.contains(&b), User::default());
}
```

**Check.** Remove `Hash` from the derive list. What breaks?

<details><summary>Answer</summary>

`set.insert(a)`: `HashSet<T>` requires `T: Eq + Hash`. The error says the trait
bound `User: Hash` is not satisfied.
</details>

---

## Card 25: `impl Trait` vs `dyn Trait`

**Idea.** `impl Trait` means "one concrete type, picked at compile time"
(static dispatch). `dyn Trait` means "any type, picked at runtime" through a
vtable, always behind a pointer such as `&dyn` or `Box<dyn>`.

**Scala lens.** `Vec<Box<dyn Shape>>` is the Rust spelling of
`List[Shape]` holding different subclasses. `impl Trait` has no direct Scala
equivalent: it's a generic whose type the compiler infers for you.

```rust
trait Shape { fn area(&self) -> f64; }
struct Sq(f64);
struct Circle(f64);
impl Shape for Sq {
    fn area(&self) -> f64 { self.0 * self.0 }
}
impl Shape for Circle {
    fn area(&self) -> f64 { 3.14 * self.0 * self.0 }
}

fn print_area(s: &impl Shape) { println!("{}", s.area()); } // static

fn main() {
    print_area(&Sq(2.0));
    let shapes: Vec<Box<dyn Shape>> =
        vec![Box::new(Sq(1.0)), Box::new(Circle(1.0))];
    // dynamic dispatch through the vtable:
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("{total}");
}
```

**Check.** Why can't you write `Vec<impl Shape>` holding both a `Sq` and a
`Circle`?

<details><summary>Answer</summary>

`impl Shape` stands for a single concrete type, and a `Vec` holds elements of
one size and type. Mixing types needs `dyn Shape` behind a `Box`.
</details>

---

## Card 26: Operator traits and `From`/`Into`

**Idea.** Operators are traits: `+` is `Add`, `==` is `PartialEq`, `[]` is
`Index`. Conversions use `From`: implement `From<A> for B` and you get
`a.into()` for free.

**Scala lens.** Instead of defining a method called `+`, you implement
`std::ops::Add`. `From` replaces implicit conversions with an explicit
`.into()` at the call site.

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl From<i64> for Money {
    fn from(cents: i64) -> Self { Money(cents) }
}

fn main() {
    let total = Money(250) + Money::from(100);
    let m: Money = 50.into();          // From gives you Into
    println!("{:?} {:?}", total, m);
}
```

**Check.** You implemented `From<i64> for Money`. Do you also need to write
`impl Into<Money> for i64`?

<details><summary>Answer</summary>

No. The standard library has a blanket impl: whenever `B: From<A>`, then
`A: Into<B>`. Always implement `From`.
</details>
