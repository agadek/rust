//! Bug 01: error[E0603]: function `apply_discount` is private, and
//! error[E0616]: field `cents` of struct `Price` is private.
//!
//! Everything in Rust is private to its module by default (the opposite of
//! Scala's public default). Decide what should be part of the module's API:
//! `pub` for everyone, `pub(crate)` for this crate only, `pub(super)` for
//! the parent module. Expose as little as possible: a getter is often
//! better than a public field.

mod pricing {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Price {
        cents: u64,
    }

    impl Price {
        pub fn new(cents: u64) -> Self {
            Price { cents }
        }
        pub fn cents(&self) -> u64 {
            self.cents
        }
    }

    pub(crate) fn apply_discount(p: Price, percent: u64) -> Price {
        Price { cents: p.cents * (100 - percent) / 100 }
    }
}

pub fn sale_price(cents: u64) -> u64 {
    let p = pricing::apply_discount(pricing::Price::new(cents), 20);
    p.cents()
}

#[test]
fn twenty_percent_off() {
    assert_eq!(sale_price(1000), 800);
}
