//! Worked example 01: traits are typeclasses (mostly).
//!
//! Run it:   cargo run -p step06_traits_and_generics --example ex01_traits_as_typeclasses
//!
//! Scala 3:
//! ```scala
//! trait Show[A]:
//!   extension (a: A) def show: String
//!   def showAll(as: List[A]): String = as.map(_.show).mkString(", ")
//! given Show[Int] with
//!   extension (a: Int) def show = s"Int($a)"
//! def printIt[A: Show](a: A): Unit = println(a.show)
//! ```

use std::fmt::Debug;

// The trait. `Self` is the implementing type (Scala's `A`).
trait Show {
    fn show(&self) -> String;

    // Default method: available to every implementor, overridable.
    fn show_twice(&self) -> String {
        format!("{} {}", self.show(), self.show())
    }
}

// Implement for a type you don't own (i32 is from std): allowed because the
// *trait* is ours. This is the typeclass-instance move.
impl Show for i32 {
    fn show(&self) -> String {
        format!("Int({self})")
    }
}

impl Show for String {
    fn show(&self) -> String {
        format!("{self:?}")
    }
}

// A generic impl: Vec<T> is Show whenever T is. (Scala: given [A: Show]: Show[List[A]])
impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let inner: Vec<String> = self.iter().map(|x| x.show()).collect();
        format!("[{}]", inner.join(", "))
    }
}

// Our own type.
#[derive(Debug)]
struct User {
    name: String,
}
impl Show for User {
    fn show(&self) -> String {
        format!("User({})", self.name)
    }
}

// Generic function with a trait bound. Three equivalent spellings:
fn print_it<T: Show>(x: &T) {
    println!("{}", x.show());
}
fn print_it2(x: &impl Show) {
    println!("{}", x.show());
}
fn print_both<A, B>(a: &A, b: &B)
where
    A: Show + Debug, // multiple bounds with `+`
    B: Show,
{
    println!("{} / {:?} / {}", a.show(), a, b.show());
}

// A "blanket impl": implement a trait for every type that meets a bound.
// std does this a lot: e.g. every `T: Display` gets `ToString`.
trait Loud {
    fn loud(&self) -> String;
}
impl<T: Show> Loud for T {
    fn loud(&self) -> String {
        self.show().to_uppercase()
    }
}

// Associated functions and constants: the "static members" of a typeclass,
// like `Monoid[A].empty`. You call them on the type: `T::zero()`.
trait Zero {
    const NAME: &'static str;
    fn zero() -> Self;
}
impl Zero for i64 {
    const NAME: &'static str = "i64";
    fn zero() -> Self {
        0
    }
}
fn zero_of<T: Zero + Debug>() -> String {
    format!("{} zero is {:?}", T::NAME, T::zero())
}

fn main() {
    print_it(&42);
    print_it2(&"hello".to_string());
    print_it(&vec![1, 2, 3]);
    print_it(&vec![vec![1], vec![2, 3]]);
    print_both(&User { name: "ada".into() }, &7);
    println!("{}", 5.show_twice());
    println!("{}", User { name: "bob".into() }.loud());
    println!("{}", zero_of::<i64>()); // `::<>` is the "turbofish": explicit type args

    // Differences from Scala implicits worth remembering:
    // - There is exactly one impl per (trait, type) in the whole program.
    //   No local givens, no priorities, no imports changing behaviour.
    // - You can only `impl ForeignTrait for ForeignType` via a local newtype
    //   (the orphan rule, see bug02).
    // - The trait must be in scope (`use`) to call its methods, a bit like
    //   importing extension methods.
}
