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
        0
    }
    fn combine(self, other: Self) -> Self {
        self + other
    }
}

impl Monoid for String {
    fn empty() -> Self {
        String::new()
    }
    fn combine(mut self, other: Self) -> Self {
        self.push_str(&other);
        self
    }
}

/// Any `Vec<T>` is a monoid under concatenation (a generic impl).
impl<T> Monoid for Vec<T> {
    fn empty() -> Self {
        Vec::<T>::new()
    }
    fn combine(mut self, other: Self) -> Self {
        self.extend(other);
        self
    }
}

/// `Option<M>` is a monoid whenever `M` is: `None` is the identity, and two
/// `Some`s combine their contents. A *conditional* impl, like
/// `given [A: Monoid]: Monoid[Option[A]]`.
impl<M: Monoid> Monoid for Option<M> {
    fn empty() -> Self {
        None
    }
    fn combine(self, other: Self) -> Self {
        match (self, other) {
            (None, other) => other,
            (a, None) => a,
            (Some(a), Some(b)) => Some(a.combine(b)),
        }
    }
}

/// Newtype to get a *second* monoid for i64 (coherence allows only one
/// `impl Monoid for i64`). Same trick as cats' `Max` / tagged types.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Max(pub i64);

impl Monoid for Max {
    fn empty() -> Self {
        Max(i64::MIN)
    }
    fn combine(self, other: Self) -> Self {
        Max(self.0.max(other.0))
    }
}

/// Folds any iterable of monoids. `I: IntoIterator<Item = M>` accepts a
/// `Vec<M>`, an array, or any iterator.
pub fn combine_all<M: Monoid, I: IntoIterator<Item = M>>(items: I) -> M {
    // items.into_iter().reduce(|m, n| m.combine(n)).unwrap_or(M::empty())
    items.into_iter().fold(M::empty(), M::combine)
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
        std::f64::consts::PI * self.r.powf(2.0)
    }
    fn name(&self) -> String {
        String::from("circle")
    }
}

/// Override `describe` here: squares describe themselves as `square 2x2`.
impl Shape for Square {
    fn area(&self) -> f64 {
        self.side.powf(2.0)
    }
    fn name(&self) -> String {
        String::from("square")
    }
    fn describe(&self) -> String {
        format!("{} {}x{}", self.name(), self.side, self.side)
    }
}

/// Dynamic dispatch: a heterogeneous list, like `List[Shape]` in Scala.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Static dispatch: one concrete `S` per call site, monomorphized.
/// Returns the shape with the largest area.
pub fn largest<S: Shape>(shapes: &[S]) -> Option<&S> {
    shapes.iter().max_by(|a, b| a.area().total_cmp(&b.area()))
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
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

/// Scalar multiplication: `Vec2 * f64`.
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 { x: self.x * k, y: self.y * k }
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2 { x: -self.x, y: -self.y }
    }
}

/// Formats as `(x, y)`.
impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        format!("({}, {})", self.x, self.y).fmt(f)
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
        Rgb(t.0, t.1, t.2)
    }
}

/// Parses `"#ff8000"` (lower or upper case). Anything else → `Err(())`.
/// Hint: `strip_prefix('#')`, check the length, `u8::from_str_radix(&s[0..2], 16)`.
impl TryFrom<&str> for Rgb {
    type Error = ();
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if !s.starts_with("#") || !s.is_ascii() {
            return Err(());
        }
        let s = s.strip_prefix('#').unwrap_or(s);
        if s.len() != 6 {
            return Err(());
        }
        let a = u8::from_str_radix(&s[0..=1], 16).map_err(|_| ())?;
        let b = u8::from_str_radix(&s[2..=3], 16).map_err(|_| ())?;
        let c = u8::from_str_radix(&s[4..=5], 16).map_err(|_| ())?;
        Ok(Rgb(a, b, c))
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
        write!(f, "[")?;
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", item)?;
        }
        write!(f, ">")
    }
}

impl<T: fmt::Display> Stack<T> {
    /// `fmt_alt`: the loop as a fold. The accumulator is the *separator* to
    /// print before the next item: `""` for the first, `", "` after that, so
    /// no index or `if i > 0` is needed.
    ///
    /// `try_fold`, not `fold`: each `write!` returns `fmt::Result`, and
    /// `try_fold` stops at the first `Err` (like `?` in the loop). Plain
    /// `fold` would have to thread a `Result` through and keep iterating:
    /// `fold(Ok(""), |acc, x| acc.and_then(|sep| write!(..).map(|()| ", ")))`.
    /// Scala: `items.foldLeft("")((sep, x) => { out.append(sep + x); ", " })`.
    ///
    /// (A type can only have one `Display` impl, so this is a plain method;
    /// see the `stacks_fmt_alt` test for how to call it.)
    pub fn fmt_alt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        self.items.iter().try_fold("", |sep, item| write!(f, "{sep}{item}").map(|()| ", "))?;
        write!(f, ">")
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
        self.map.insert(key, value);
    }
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }
    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }
    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect::<Vec<String>>()
    }
}

impl KvsEngine for SortedEngine {
    fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }
    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }
    fn remove(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }
    fn keys(&self) -> Vec<String> {
        self.map.keys().cloned().collect::<Vec<String>>()
    }
}

/// Runs a script of `set k v` / `get k` / `rm k` lines against any engine and
/// returns the result of every `get` in order. Works with both engines
/// without knowing which one it has. (Ignore malformed lines.)
pub fn run_script<E: KvsEngine>(engine: &mut E, script: &str) -> Vec<Option<String>> {
    let script = script
        .lines()
        .map(|l| l.trim().split(' ').collect::<Vec<_>>())
        .filter(|elem| elem.len() >= 2)
        .collect::<Vec<_>>();
    println!("Running script:{:?}", script);

    let mut result = Vec::new();

    script.into_iter().for_each(|line| match line[..] {
        ["get", key] => result.push(engine.get(key)),
        ["set", key, value] => engine.set(key.to_string(), value.to_string()),
        ["rm", key] => {
            engine.remove(key);
        }
        _ => println!("malformed line: {:?}", line),
    });

    result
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
    fn stacks_fmt_alt() {
        // `fmt_alt` needs a `Formatter`, which only the formatting machinery
        // creates, so wrap the stack in a type whose `Display` calls it.
        struct Alt<'a>(&'a Stack<i32>);
        impl fmt::Display for Alt<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt_alt(f)
            }
        }

        let mut s = Stack::new();
        assert_eq!(Alt(&s).to_string(), "[>");
        s.push(1);
        assert_eq!(Alt(&s).to_string(), "[1>");
        s.push(2);
        s.push(3);
        assert_eq!(Alt(&s).to_string(), "[1, 2, 3>");
        assert_eq!(Alt(&s).to_string(), s.to_string());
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
