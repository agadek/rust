//! Implementation exercises for step 06: traits as typeclasses, generic
//! functions with bounds, trait objects, operator overloading, conversions,
//! and milestone M4 (a `KvsEngine` trait with two implementations).

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::ops::{Add, Mul, Neg};

// ---------------------------------------------------------------------------
// 1. Monoid: a typeclass, Rust style.
//
// Scala (cats):
//   trait Monoid[A] { def empty: A; def combine(x: A, y: A): A }
//   given Monoid[Int] with { ... }
//   def combineAll[A: Monoid](as: List[A]): A = as.foldLeft(Monoid[A].empty)(_ |+| _)
// ---------------------------------------------------------------------------

pub trait Monoid {
    /// An associated function: no `self`, called as `M::empty()`.
    fn empty() -> Self;
    fn combine(self, other: Self) -> Self;
}

impl Monoid for i64 {
    fn empty() -> Self {
        todo!("implement me")
    }
    fn combine(self, other: Self) -> Self {
        todo!("implement me")
    }
}

impl Monoid for String {
    fn empty() -> Self {
        todo!("implement me")
    }
    fn combine(mut self, other: Self) -> Self {
        todo!("implement me")
    }
}

/// Any `Vec<T>` is a monoid under concatenation (a generic impl).
impl<T> Monoid for Vec<T> {
    fn empty() -> Self {
        todo!("implement me")
    }
    fn combine(mut self, other: Self) -> Self {
        todo!("implement me")
    }
}

/// `Option<M>` is a monoid whenever `M` is: `None` is the identity, and two
/// `Some`s combine their contents. A *conditional* impl, like
/// `given [A: Monoid]: Monoid[Option[A]]`.
impl<M: Monoid> Monoid for Option<M> {
    fn empty() -> Self {
        todo!("implement me")
    }
    fn combine(self, other: Self) -> Self {
        todo!("implement me")
    }
}

/// Newtype to get a *second* monoid for i64 (coherence allows only one
/// `impl Monoid for i64`). Same trick as cats' `Max` / tagged types.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Max(pub i64);

impl Monoid for Max {
    fn empty() -> Self {
        todo!("implement me")
    }
    fn combine(self, other: Self) -> Self {
        todo!("implement me")
    }
}

/// Folds any iterable of monoids. `I: IntoIterator<Item = M>` accepts a
/// `Vec<M>`, an array, or any iterator.
pub fn combine_all<M: Monoid, I: IntoIterator<Item = M>>(items: I) -> M {
    todo!("implement me")
}

// ---------------------------------------------------------------------------
// 2. Static vs dynamic dispatch.
// ---------------------------------------------------------------------------

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
    /// A default method, like a concrete method in a Scala trait.
    fn describe(&self) -> String {
        format!("{} with area {:.1}", self.name(), self.area())
    }
}

pub struct Circle {
    pub r: f64,
}
pub struct Square {
    pub side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!("implement me")
    }
    fn name(&self) -> String {
        todo!("implement me")
    }
}

/// Override `describe` here: squares describe themselves as `square 2x2`.
impl Shape for Square {
    fn area(&self) -> f64 {
        todo!("implement me")
    }
    fn name(&self) -> String {
        todo!("implement me")
    }
    fn describe(&self) -> String {
        todo!("implement me")
    }
}

/// Dynamic dispatch: a heterogeneous list, like `List[Shape]` in Scala.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!("implement me")
}

/// Static dispatch: one concrete `S` per call site, monomorphized.
/// Returns the shape with the largest area.
pub fn largest<S: Shape>(shapes: &[S]) -> Option<&S> {
    todo!("implement me")
}

// ---------------------------------------------------------------------------
// 3. Operator overloading via std::ops traits.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        todo!("implement me")
    }
}

/// Scalar multiplication: `Vec2 * f64`.
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        todo!("implement me")
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        todo!("implement me")
    }
}

/// Formats as `(x, y)`.
impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("implement me")
    }
}

// ---------------------------------------------------------------------------
// 4. Conversions: From and TryFrom instead of implicit conversions.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// `(255, 0, 0).into()` → `Rgb(255, 0, 0)`.
impl From<(u8, u8, u8)> for Rgb {
    fn from(t: (u8, u8, u8)) -> Self {
        todo!("implement me")
    }
}

/// Parses `"#ff8000"` (lower or upper case). Anything else → `Err(())`.
/// Hint: `strip_prefix('#')`, check the length, `u8::from_str_radix(&s[0..2], 16)`.
impl TryFrom<&str> for Rgb {
    type Error = ();
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        todo!("implement me")
    }
}

// ---------------------------------------------------------------------------
// 5. Generic struct with a conditional trait impl.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }
    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }
}

/// Only stacks of displayable things are displayable: `[1, 2, 3>` (top on
/// the right). This impl exists for `Stack<i32>` but not `Stack<Vec<i32>>`.
impl<T: fmt::Display> fmt::Display for Stack<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("implement me")
    }
}

// ---------------------------------------------------------------------------
// 6. Milestone M4: a storage engine abstraction.
// ---------------------------------------------------------------------------

pub trait KvsEngine {
    fn set(&mut self, key: String, value: String);
    fn get(&self, key: &str) -> Option<String>;
    fn remove(&mut self, key: &str) -> bool;
    /// All keys. Order is engine-specific.
    fn keys(&self) -> Vec<String>;
}

#[derive(Default)]
pub struct HashEngine {
    map: HashMap<String, String>,
}

/// Keeps keys sorted, so `keys()` is ordered.
#[derive(Default)]
pub struct SortedEngine {
    map: BTreeMap<String, String>,
}

impl KvsEngine for HashEngine {
    fn set(&mut self, key: String, value: String) {
        todo!("implement me")
    }
    fn get(&self, key: &str) -> Option<String> {
        todo!("implement me")
    }
    fn remove(&mut self, key: &str) -> bool {
        todo!("implement me")
    }
    fn keys(&self) -> Vec<String> {
        todo!("implement me")
    }
}

impl KvsEngine for SortedEngine {
    fn set(&mut self, key: String, value: String) {
        todo!("implement me")
    }
    fn get(&self, key: &str) -> Option<String> {
        todo!("implement me")
    }
    fn remove(&mut self, key: &str) -> bool {
        todo!("implement me")
    }
    fn keys(&self) -> Vec<String> {
        todo!("implement me")
    }
}

/// Runs a script of `set k v` / `get k` / `rm k` lines against any engine and
/// returns the result of every `get` in order. Works with both engines
/// without knowing which one it has. (Ignore malformed lines.)
pub fn run_script<E: KvsEngine>(engine: &mut E, script: &str) -> Vec<Option<String>> {
    todo!("implement me")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monoids() {
        assert_eq!(combine_all(vec![1_i64, 2, 3]), 6);
        assert_eq!(combine_all(["a".to_string(), "b".into(), "c".into()]), "abc");
        assert_eq!(combine_all(vec![vec![1], vec![2, 3]]), vec![1, 2, 3]);
        assert_eq!(combine_all(vec![Some(2_i64), None, Some(5)]), Some(7));
        assert_eq!(combine_all(Vec::<Option<i64>>::new()), None);
        assert_eq!(combine_all([Max(3), Max(-1), Max(8)]), Max(8));
    }

    #[test]
    fn shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle { r: 1.0 }), Box::new(Square { side: 2.0 })];
        assert!((total_area(&shapes) - (std::f64::consts::PI + 4.0)).abs() < 1e-9);
        assert_eq!(shapes[0].describe(), "circle with area 3.1");
        assert_eq!(shapes[1].describe(), "square 2x2");
        let squares = [Square { side: 1.0 }, Square { side: 3.0 }, Square { side: 2.0 }];
        assert_eq!(largest(&squares).map(|s| s.side), Some(3.0));
    }

    #[test]
    fn vectors() {
        let a = Vec2 { x: 1.0, y: 2.0 };
        let b = Vec2 { x: 0.5, y: -1.0 };
        assert_eq!(a + b, Vec2 { x: 1.5, y: 1.0 });
        assert_eq!(a * 2.0, Vec2 { x: 2.0, y: 4.0 });
        assert_eq!(-a, Vec2 { x: -1.0, y: -2.0 });
        assert_eq!((a + b * 2.0).to_string(), "(2, 0)");
    }

    #[test]
    fn colors() {
        let red: Rgb = (255, 0, 0).into();
        assert_eq!(red, Rgb(255, 0, 0));
        assert_eq!(Rgb::try_from("#FF8000"), Ok(Rgb(255, 128, 0)));
        assert_eq!(Rgb::try_from("ff8000"), Err(()));
        assert_eq!(Rgb::try_from("#ff80"), Err(()));
        assert_eq!(Rgb::try_from("#gg0000"), Err(()));
        assert_eq!(Rgb::try_from("#żż00"), Err(()));
    }

    #[test]
    fn stacks() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.to_string(), "[1, 2, 3>");
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.peek(), Some(&2));
    }

    #[test]
    fn engines() {
        let script = "set b 2\nset a 1\nget a\nrm a\nget a\nset c 3\nget c\nbogus";
        let mut h = HashEngine::default();
        let mut s = SortedEngine::default();
        let expected = vec![Some("1".to_string()), None, Some("3".to_string())];
        assert_eq!(run_script(&mut h, script), expected);
        assert_eq!(run_script(&mut s, script), expected);
        assert_eq!(s.keys(), vec!["b", "c"]);
        let mut hk = h.keys();
        hk.sort();
        assert_eq!(hk, vec!["b", "c"]);
    }
}
