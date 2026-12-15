//! Implementation exercises for step 01: structs, `impl` blocks, traits from
//! std (`Display`), and expression-oriented control flow.

use std::fmt;
// ---------------------------------------------------------------------------
// 1. Money: a struct with an invariant, a constructor and checked arithmetic.
// ---------------------------------------------------------------------------

/// An amount of money in a single currency, stored as whole cents.
/// (In Scala you might write `final case class Money(cents: Long)`.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    cents: i64,
}

impl Money {
    /// Builds a value from units and cents, e.g. `Money::new(12, 34)` is 12.34.
    /// `cents` must be in `0..100`; return `None` otherwise.
    pub fn new(units: i64, cents: i64) -> Option<Money> {
        if (0..100).contains(&cents) { Some(Money { cents: units * 100 + (cents * units.signum()) }) } else { None }
    }

    pub fn from_cents(cents: i64) -> Money {
        Money { cents }
    }

    pub fn cents(&self) -> i64 {
        self.cents
    }

    /// Adds two amounts, returning `None` on overflow.
    /// Hint: look at `i64::checked_add`.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.cents.checked_add(other.cents).map(Money::from_cents)
    }

    /// Splits the amount into `n` parts that differ by at most one cent and sum
    /// to the original, larger parts first. `split(Money 10.00, 3)` gives
    /// `[3.34, 3.33, 3.33]`. Assume `n > 0` and a non-negative amount.
    pub fn split(self, n: usize) -> Vec<Money> {
        let mains = self.cents / n as i64;
        let remainder = self.cents % n as i64;
        let mut parts = Vec::with_capacity(n);
        for i in 0..n {
            let rest = if i < remainder as usize { 1 } else { 0 };
            parts.push(Money::from_cents(mains + rest));
        }
        parts
    }
}
/// Formats as `12.34`, `-0.05`, `0.00`.
/// Hint: `{:02}` pads with zeros; mind the sign of values between -1 and 0.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}

// ---------------------------------------------------------------------------
// 2. Rectangle: methods taking `&self`, an associated function, a tuple struct.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self {
        Rectangle { width, height }
    }

    /// An associated function (no `self`), like a companion object method.
    pub fn square(size: u32) -> Self {
        Rectangle::new(size, size)
    }

    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    /// True if `other` fits inside `self` without rotating.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        (self.width > other.width && self.height > other.height)
            || self.width > other.height && self.height > other.width
    }

    /// Returns a copy scaled by `factor`. `self` is still usable afterwards
    /// because `Rectangle` is `Copy` (step 03 explains what that means).
    pub fn scaled(&self, factor: u32) -> Rectangle {
        Rectangle::new(self.width * factor, self.height * factor)
    }

    /// Returns a copy with a different height, using struct update syntax:
    /// `Rectangle { height, ..self }` (Scala's `copy(height = h)`).
    pub fn with_height(self, height: u32) -> Rectangle {
        Rectangle { height: height, ..self }
    }
}

// ---------------------------------------------------------------------------
// 3. Control flow as expressions.
// ---------------------------------------------------------------------------

/// Classic FizzBuzz for one number, written as a single `match` on the tuple
/// `(n % 3, n % 5)`. No `return`, no `if`.
pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

/// Number of steps the Collatz sequence takes to reach 1 from `n` (n >= 1).
/// Use `loop` with `break value` (a loop is an expression too).
pub fn collatz_steps(n: u64) -> u32 {
    fn step(n: u64) -> u64 {
        if n.is_multiple_of(2) { n / 2 } else { n * 3 + 1 }
    }
    let mut attempts = 0;
    let mut state = n;
    if n == 1 {
        attempts
    } else {
        loop {
            attempts += 1;
            state = step(state);
            if state == 1 {
                break attempts;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. A mutable counter: `&mut self` methods.
// ---------------------------------------------------------------------------

/// Counts events and remembers the maximum count seen between resets.
#[derive(Debug, Default)]
pub struct Counter {
    current: u32,
    best: u32,
}

impl Counter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment(&mut self) {
        self.current += 1;
        self.best = self.current.max(self.best);
    }

    pub fn reset(&mut self) {
        self.current = 0;
    }

    pub fn current(&self) -> u32 {
        self.current
    }

    pub fn best(&self) -> u32 {
        self.best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_new_validates_cents() {
        assert_eq!(Money::new(12, 34).map(|m| m.cents()), Some(1234));
        assert_eq!(Money::new(1, 100), None);
        assert_eq!(Money::new(1, -1), None);
        assert_eq!(Money::new(-1, 5).map(|m| m.cents), Some(-105));
    }

    #[test]
    fn money_add() {
        let a = Money::from_cents(150);
        let b = Money::from_cents(275);
        assert_eq!(a.checked_add(b), Some(Money::from_cents(425)));
        assert_eq!(Money::from_cents(i64::MAX).checked_add(a), None);
    }

    #[test]
    fn money_display() {
        assert_eq!(Money::from_cents(1234).to_string(), "12.34");
        assert_eq!(Money::from_cents(5).to_string(), "0.05");
        assert_eq!(Money::from_cents(-5).to_string(), "-0.05");
        assert_eq!(Money::from_cents(-1234).to_string(), "-12.34");
        assert_eq!(Money::from_cents(0).to_string(), "0.00");
    }

    #[test]
    fn money_split() {
        let parts: Vec<String> = Money::from_cents(1000).split(3).iter().map(|m| m.to_string()).collect();
        assert_eq!(parts, vec!["3.34", "3.33", "3.33"]);
        assert_eq!(Money::from_cents(7).split(1), vec![Money::from_cents(7)]);
    }

    #[test]
    fn rectangles() {
        let big = Rectangle { width: 10, height: 8 };
        let small = Rectangle::square(5);
        assert_eq!(small.area(), 25);
        assert!(big.can_hold(&small));
        assert!(!small.can_hold(&big));
        assert_eq!(small.scaled(3), Rectangle { width: 15, height: 15 });
        assert_eq!(small.with_height(1), Rectangle { width: 5, height: 1 });
    }

    #[test]
    fn fizzbuzz_values() {
        let got: Vec<String> = (1..=15).map(fizzbuzz).collect();
        assert_eq!(got[2], "Fizz");
        assert_eq!(got[4], "Buzz");
        assert_eq!(got[14], "FizzBuzz");
        assert_eq!(got[6], "7");
    }

    #[test]
    fn collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn counter() {
        let mut c = Counter::new();
        c.increment();
        c.increment();
        c.increment();
        c.reset();
        c.increment();
        assert_eq!(c.current(), 1);
        assert_eq!(c.best(), 3);
    }
}
