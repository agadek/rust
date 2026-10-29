//! Worked example 03: the std traits you'll implement or derive most.
//!
//! Run it:   cargo run -p step06_traits_and_generics --example ex03_std_traits
//!
//! | Scala                      | Rust                                        |
//! |----------------------------|---------------------------------------------|
//! | `toString`                 | `Display` (manual), `Debug` (derive)        |
//! | `equals`/`hashCode`        | `PartialEq`/`Eq`, `Hash` (derive)           |
//! | `Ordering[A]` / `Ordered`  | `PartialOrd`/`Ord`                          |
//! | `clone()` / case class copy| `Clone`, `Copy`                             |
//! | default constructor values | `Default`                                   |
//! | implicit conversions       | `From`/`Into`, `TryFrom`/`TryInto`          |
//! | `+` method                 | `std::ops::Add` and friends                 |
//! | `Iterator[A]`              | `Iterator` with `type Item` (assoc. type)   |

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::fmt;
use std::ops::Add;

// Deriving gives field-by-field implementations, in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}.{}.{}", self.major, self.minor, self.patch)
    }
}

// From<T>: infallible conversion. Implementing From gives you Into for free.
impl From<(u32, u32, u32)> for Version {
    fn from((major, minor, patch): (u32, u32, u32)) -> Self {
        Version { major, minor, patch }
    }
}

// A custom ordering: by length, then alphabetically.
#[derive(Debug, PartialEq, Eq)]
struct ByLength(String);
impl Ord for ByLength {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.cmp(&other.0))
    }
}
impl PartialOrd for ByLength {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Operator overloading with an associated `Output` type.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);
impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}
// `Sum` lets `iter.sum::<Money>()` work.
impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money(0), Add::add)
    }
}

// Implementing Iterator: one method, ~70 adapters for free.
struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32; // associated type, like a Scala type member
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
}

fn main() {
    let v1 = Version { major: 1, minor: 2, patch: 3 };
    let v2: Version = (1, 10, 0).into();
    println!("{v1} < {v2}? {}", v1 < v2); // derived Ord: compares fields in order
    println!("default: {}", Version::default());
    println!("debug: {v1:?}");

    let set: HashSet<Version> = [v1, v2, v1].into_iter().collect(); // needs Hash + Eq
    println!("unique versions: {}", set.len());

    let mut words: Vec<ByLength> = ["pear", "fig", "apple", "kiwi"].iter().map(|w| ByLength(w.to_string())).collect();
    words.sort();
    println!("{:?}", words.iter().map(|w| w.0.as_str()).collect::<Vec<_>>());
    let sorted: BTreeSet<ByLength> = words.into_iter().collect();
    println!("smallest: {:?}", sorted.first());

    // Sorting by a key without a newtype: sort_by_key / sort_by.
    let mut vs = vec![v2, v1];
    vs.sort_by_key(|v| std::cmp::Reverse(v.minor));
    println!("{vs:?}");

    let total: Money = vec![Money(5), Money(7)].into_iter().sum();
    println!("{total:?}");

    println!("{:?}", Countdown(3).collect::<Vec<_>>());
    println!("{}", Countdown(5).filter(|n| n % 2 == 1).map(|n| n * 10).sum::<u32>());
}
