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

| Scala | Rust | What it means |
|---|---|---|
| `trait Show[A] { def show(a: A): String }` | `trait Show { fn show(&self) -> String; }` | The trait declares methods; `&self` is the value itself, so there is no separate type parameter as in a typeclass. |
| `given Show[Int] with ..` | `impl Show for i32 { .. }` | An instance: implements the trait for a type, even one you didn't write, separately from the type's definition. |
| `def f[A: Show](a: A)` / `(using Show[A])` | `fn f<A: Show>(a: A)` / `fn f(a: impl Show)` | `A: Show` requires the type to implement `Show`. `impl Show` in argument position is shorthand for the same thing. |
| `given [A: Show]: Show[List[A]]` | `impl<T: Show> Show for Vec<T>` | One impl that covers every `Vec<T>` whose `T` implements `Show`, like a given derived from another given. |
| implicit scope, priorities | **coherence**: one impl per (trait, type), globally | There is at most one impl of a trait for a type in the whole program, so there are no priorities or imports to get right. |
| orphan instances | **orphan rule**: trait or type must be local; else a newtype | You may implement a trait only if the trait or the type is defined in your crate. Otherwise wrap the type in a newtype first. |
| type member `type T` | associated type `type Item;` | A type chosen once by each impl, such as `Iterator`'s `Item`. |
| `Monoid[A].empty` | associated fn `T::empty()` / const `T::NAME` | Functions and constants that belong to the type rather than to a value, called as `T::empty()` with no `self`. |
| `List[Animal]` (subtyping) | `Vec<Box<dyn Animal>>` (trait objects) | There is no subtyping. `dyn Animal` is a trait object: any type implementing `Animal`, behind a pointer, with methods called through a vtable. |
| `Ordering[A]` | `Ord` / `PartialOrd` | `Ord` is a total order; `PartialOrd` allows values that can't be compared, like float `NaN`. `sort` needs `Ord`. |
| `def +(o: Money)` | `impl Add for Money` | Operators are traits: implementing `Add` for `Money` makes `a + b` work on `Money`. |
| implicit conversions | explicit `From`/`Into`, `TryFrom` | No conversion ever happens silently. `From` defines one that always works, `TryFrom` one that can fail, and you call them explicitly. |
| higher-kinded `F[_]` | not available: don't port cats/ZIO abstractions | Traits can't abstract over type constructors like `F[_]`, so Functor and Monad style libraries don't carry over: write concrete code. |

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
