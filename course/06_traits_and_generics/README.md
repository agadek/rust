# Step 06: Traits and generics

**Time:** 3 days · **Package:** `step06_traits_and_generics`

## Goals

- Define and implement traits, including for types you don't own.
- Write generic functions and structs with trait bounds (`T: A + B`, `where`).
- Choose static (`impl Trait`, generics) or dynamic (`dyn Trait`) dispatch.
- Implement the common std traits: `Display`, `From`/`TryFrom`, `Ord`, `Add`, `Iterator`.
- Understand coherence and the orphan rule, and use newtypes to work around them.

## Scala → Rust

Rust traits are closer to **typeclasses** than to Scala traits: you implement
them for a type separately from its definition.

| Scala | Rust |
|---|---|
| `trait Show[A] { def show(a: A): String }` | `trait Show { fn show(&self) -> String; }` |
| `given Show[Int] with ..` | `impl Show for i32 { .. }` |
| `def f[A: Show](a: A)` / `(using Show[A])` | `fn f<A: Show>(a: A)` / `fn f(a: impl Show)` |
| `given [A: Show]: Show[List[A]]` | `impl<T: Show> Show for Vec<T>` |
| implicit scope, priorities | **coherence**: one impl per (trait, type), globally |
| orphan instances | **orphan rule**: trait or type must be local; else a newtype |
| type member `type T` | associated type `type Item;` |
| `Monoid[A].empty` | associated fn `T::empty()` / const `T::NAME` |
| `List[Animal]` (subtyping) | `Vec<Box<dyn Animal>>` (trait objects) |
| `Ordering[A]` | `Ord` / `PartialOrd` |
| `def +(o: Money)` | `impl Add for Money` |
| implicit conversions | explicit `From`/`Into`, `TryFrom` |
| higher-kinded `F[_]` | not available: don't port cats/ZIO abstractions |

## Read

1. The Book, chapters 10.1 and 10.2 ("Generic Types", "Traits"), 18 ("Object-Oriented Features": trait objects) and 20.2 ("Advanced Traits").
2. Rust by Example: "Traits", "Generics".
3. Rustlings: `traits`, `generics`.
4. Later, as reference: [Rust API Guidelines, interoperability](https://rust-lang.github.io/api-guidelines/interoperability.html) (which std traits to implement).

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_traits_as_typeclasses` | instances for foreign types, generic impls, bounds, blanket impls, associated fns/consts, turbofish |
| `ex02_static_vs_dynamic_dispatch` | generics vs `dyn`, `impl Trait` returns, `Box<dyn Trait>`, fat pointers |
| `ex03_std_traits` | derives, `Display`, `From`, custom `Ord`, `Add` + `Sum`, implementing `Iterator` |

## Exercises (implementation)

`src/exercises.rs`:

1. `Monoid` with instances for `i64`, `String`, `Vec<T>`, `Option<M: Monoid>`, a `Max` newtype, and `combine_all`.
2. `Shape` for `Circle`/`Square` (with an overridden default method), `total_area` (dyn) and `largest` (generic).
3. `Vec2` operators: `Add`, `Mul<f64>`, `Neg`, `Display`.
4. `Rgb` conversions: `From<(u8, u8, u8)>`, `TryFrom<&str>`.
5. `Stack<T>` with a conditional `Display` impl.
6. **Milestone M4:** `KvsEngine` trait, `HashEngine` and `SortedEngine`, and a generic `run_script`.

## Debugging

```bash
cargo test -p step06_traits_and_generics --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_missing_bound` | E0369: `>` can't be applied to `&T` |
| `bug02_orphan_rule` | E0117: implementing a foreign trait for a foreign type |
| `bug03_not_dyn_compatible` | E0038: trait is not dyn compatible |

<details><summary>Hints</summary>

- **bug01:** `T: PartialOrd`.
- **bug02:** `pub struct Path(pub Vec<Point>);` and implement `Display` for `Path`.
- **bug03:** add `where Self: Sized` to `duplicate`, so it's not part of the vtable.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- You can say when you'd use `fn f(x: &dyn T)` instead of `fn f<X: T>(x: &X)`.
