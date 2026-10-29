//! Worked example 02: structs, impl blocks, derive, and the Display trait.
//!
//! Run it:   cargo run -p step01_syntax_and_structs --example ex02_structs_and_impl
//!
//! Scala:
//! ```scala
//! final case class User(name: String, age: Int) {
//!   def isAdult: Boolean = age >= 18
//!   def birthday: User = copy(age = age + 1)
//! }
//! object User { def guest: User = User("guest", 0) }
//! ```

use std::fmt;

// Derives are opt-in. Debug -> {:?}, Clone -> .clone(), PartialEq -> ==.
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
}

// Methods live in a separate `impl` block. You can have several of them.
impl User {
    // An "associated function": no `self`, called as `User::new(..)`.
    // `new` is just a convention, not a keyword.
    fn new(name: &str, age: u32) -> Self {
        // Field init shorthand: `age` means `age: age`.
        Self { name: name.to_string(), age }
    }

    fn guest() -> Self {
        Self::new("guest", 0)
    }

    // `&self`: borrows the receiver read-only. Like a normal Scala method.
    fn is_adult(&self) -> bool {
        self.age >= 18
    }

    // `&mut self`: needs a mutable receiver; mutates in place.
    fn have_birthday(&mut self) {
        self.age += 1;
    }

    // `self`: takes ownership of the receiver, consuming it (step 03).
    // This is the Scala `copy` style: return a new value.
    fn renamed(self, name: &str) -> Self {
        Self { name: name.to_string(), ..self } // struct update syntax
    }
}

// Display is what `{}` and `.to_string()` use. You implement it yourself.
impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.age)
    }
}

// A tuple struct with one field is the "newtype" pattern, like a Scala 3
// opaque type or a value class: zero cost, but a distinct type.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

// A unit struct has no fields; useful as a marker or trait implementor.
#[derive(Debug)]
struct Marker;

fn main() {
    let mut u = User::new("Ada", 17);
    println!("{u} adult? {}", u.is_adult());
    u.have_birthday(); // auto-borrows `&mut u` for you
    println!("{u} adult? {}", u.is_adult());

    let g = User::guest();
    let alice = g.clone().renamed("Alice");
    println!("debug: {alice:?}, guest still here: {g}");
    println!("equal? {}", alice == g);

    let d = Meters(3.5);
    println!("{:?} -> inner value {}", d, d.0);
    println!("{:?}", Marker);
}
