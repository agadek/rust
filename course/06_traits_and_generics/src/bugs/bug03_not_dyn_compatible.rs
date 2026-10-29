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
