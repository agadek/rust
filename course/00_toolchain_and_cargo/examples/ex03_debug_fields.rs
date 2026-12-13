//! Worked example 03: what `#[derive(Debug)]` needs from the fields inside.
//!
//! Run it:   cargo run -p step00_toolchain_and_cargo --example ex03_debug_fields
//!
//! Things to notice:
//! - `#[derive(Debug)]` only works if *every* field is `Debug` too. Think of a
//!   derived `Show` in Scala (e.g. cats `Show` via kittens): it needs
//!   a `Show` instance for each field, or the derivation fails to compile.
//! - When a field is not `Debug`, you have three ways out (below).
//! - Generic types get a *conditional* impl: `Wrapper<T>` is `Debug` only when
//!   `T: Debug`, like `implicit def show[T: Show]: Show[Wrapper[T]]`.

use std::fmt;

// --- The problem ------------------------------------------------------------
// Uncomment these lines and run `cargo check` to see the error:
//
// struct Secret(String); // no Debug
//
// #[derive(Debug)]
// struct Login {
//     user: String,
//     password: Secret,
// }
//
// error[E0277]: `Secret` doesn't implement `Debug`
//   = note: add `#[derive(Debug)]` to `Secret` or manually `impl Debug for Secret`

// --- Fix 1: derive Debug on the inner type too -------------------------------
// The usual answer when you own the type.
#[derive(Debug)]
struct Address {
    city: String,
}

#[derive(Debug)]
struct Customer {
    name: String,
    address: Address, // fine now: Address is Debug
}

// --- Fix 2: write the Debug impl by hand --------------------------------------
// Use this to hide or reshape a field. `debug_struct` builds the same
// `Name { field: value }` output that derive would, so `{:#?}` still works.
struct Password(String); // deliberately NOT Debug: we never want it printed

struct Login {
    user: String,
    password: Password,
    attempts: u32,
}

impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("user", &self.user)
            .field("password", &"<redacted>") // print a placeholder instead
            .finish_non_exhaustive() // prints `..`: "there are more fields"
    }
}

// --- Fix 3: a newtype around a type you don't own -----------------------------
// Pretend `ForeignClient` comes from another crate and has no Debug impl.
// You cannot write `impl Debug for ForeignClient` here: the orphan rule says
// you may only implement a trait if you own the trait or the type.
// (Scala lets you put an instance anywhere; Rust does not, so that two crates
// can never provide clashing impls.) Wrap it in a type you do own instead.
mod other_crate {
    pub struct ForeignClient {
        pub endpoint: String,
    }
}

struct Client(other_crate::ForeignClient); // a newtype: zero-cost wrapper

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Client").field(&self.0.endpoint).finish()
    }
}

// --- Generics: Debug only when T is Debug -------------------------------------
// derive generates `impl<T: Debug> Debug for Wrapper<T>`.
#[derive(Debug)]
struct Wrapper<T> {
    inner: T,
}

fn main() {
    let c = Customer { name: "Ada".to_string(), address: Address { city: "London".to_string() } };
    println!("{c:?}");
    println!("{c:#?}");

    let login = Login { user: "ada".to_string(), password: Password("hunter2".to_string()), attempts: 3 };
    println!("{login:?}"); // Login { user: "ada", password: "<redacted>", .. }
    let _ = (&login.password.0, login.attempts); // the fields are still there, just not printed

    let client = Client(other_crate::ForeignClient { endpoint: "https://example.com".to_string() });
    println!("{client:?}");

    let ok = Wrapper { inner: 42 };
    println!("{ok:?}");

    // `Password` is not Debug, so neither is `Wrapper<Password>`.
    // The struct itself compiles fine; only *printing* it fails:
    let hidden = Wrapper { inner: Password("x".to_string()) };
    // println!("{hidden:?}"); // error[E0277]: `Password` doesn't implement `Debug`
    let _ = hidden.inner.0;
}
