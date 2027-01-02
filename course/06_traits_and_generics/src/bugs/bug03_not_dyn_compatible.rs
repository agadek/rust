//! Bug 03: error[E0038]: the trait `Animal` is not dyn compatible.
//!
//! A `dyn Animal` is a pointer plus a vtable. A method returning `Self`
//! can't go in a vtable: the caller wouldn't know the size of the result.
//! Either exclude that method from the vtable with `where Self: Sized`, or
//! redesign it to return `Box<dyn Animal>`.

pub trait Animal {
    fn name(&self) -> String;
    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }
    /// Fix A (applied here): `where Self: Sized` keeps this one method out
    /// of the vtable.
    ///
    /// Why the original failed: `Box<dyn Animal>` is a data pointer plus a
    /// vtable pointer, and a call through it jumps to the vtable entry
    /// without knowing the concrete type. `name`/`speak` work because their
    /// signatures are the same for every implementer (`&self` is always a
    /// pointer; `String` has one size). `-> Self` doesn't: it's a 0-byte
    /// `Dog` or a 1-byte `Cat`, so a caller holding a `dyn Animal` couldn't
    /// reserve stack space for the result. One such method makes the whole
    /// trait unusable as `dyn` (E0038).
    ///
    /// `dyn Animal` is unsized, so `Self: Sized` is false for it: the method
    /// exists only on concrete types. `Cat { .. }.duplicate()` (what the test
    /// does) still works; `some_dyn_animal.duplicate()` doesn't compile.
    /// Pick this when you only ever duplicate values whose type you know.
    fn duplicate(&self) -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
pub struct Dog;
#[derive(Clone)]
pub struct Cat {
    pub lives: u8,
}

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".into()
    }
    fn speak(&self) -> String {
        "woof".into()
    }
    fn duplicate(&self) -> Self {
        self.clone()
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        format!("cat with {} lives", self.lives)
    }
    fn duplicate(&self) -> Self {
        Cat { lives: self.lives - 1 }
    }
}

pub fn chorus(animals: &[Box<dyn Animal>]) -> Vec<String> {
    animals.iter().map(|a| a.speak()).collect()
}

#[test]
fn sings() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { lives: 9 }.duplicate())];
    assert_eq!(chorus(&zoo), vec!["woof", "cat with 8 lives makes a sound"]);
}

/// Fix B: change the return type to one whose size doesn't depend on the
/// implementer. `Box<dyn Animal>` is always two pointers, so `duplicate` fits
/// in the vtable and *can* be called through `dyn Animal`.
///
/// Its own copy of the trait, since both fixes can't be on one trait.
///
/// Trade-offs compared with fix A:
/// - Works on a `dyn Animal` you got from somewhere (cloning a
///   heterogeneous zoo, as `duplicate_all` does).
/// - Always heap-allocates, and a concrete caller loses its type:
///   `Cat { .. }.duplicate()` is a `Box<dyn Animal>`, not a `Cat`, so you can
///   no longer read `.lives` on the result.
/// - It already returns a `Box`, so the original test's
///   `Box::new(cat.duplicate())` would double-box; push it directly.
///
/// This is the usual "clone a trait object" pattern (the `dyn-clone` crate
/// generates it). Pick this when you need to duplicate values you only
/// know as `dyn Animal`.
pub mod boxed_duplicate {
    use super::{Cat, Dog};

    pub trait Animal {
        fn name(&self) -> String;
        fn speak(&self) -> String {
            format!("{} makes a sound", self.name())
        }
        fn duplicate(&self) -> Box<dyn Animal>;
    }

    impl Animal for Dog {
        fn name(&self) -> String {
            "dog".into()
        }
        fn speak(&self) -> String {
            "woof".into()
        }
        fn duplicate(&self) -> Box<dyn Animal> {
            Box::new(self.clone())
        }
    }

    impl Animal for Cat {
        fn name(&self) -> String {
            format!("cat with {} lives", self.lives)
        }
        fn duplicate(&self) -> Box<dyn Animal> {
            Box::new(Cat { lives: self.lives - 1 })
        }
    }

    pub fn chorus(animals: &[Box<dyn Animal>]) -> Vec<String> {
        animals.iter().map(|a| a.speak()).collect()
    }

    /// Only possible with fix B: `duplicate` called through `dyn Animal`.
    pub fn duplicate_all(animals: &[Box<dyn Animal>]) -> Vec<Box<dyn Animal>> {
        animals.iter().map(|a| a.duplicate()).collect()
    }

    #[test]
    fn sings() {
        let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Cat { lives: 9 }.duplicate()];
        assert_eq!(chorus(&zoo), vec!["woof", "cat with 8 lives makes a sound"]);
    }

    #[test]
    fn duplicates_through_dyn() {
        let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { lives: 9 })];
        let copies = duplicate_all(&zoo);
        assert_eq!(chorus(&copies), vec!["woof", "cat with 8 lives makes a sound"]);
    }
}
