//! Bug 02: error[E0425]: cannot find value `total` in this scope.
//!
//! `macro_rules!` is *hygienic*: identifiers written inside the macro
//! definition live in the macro's own syntax context and can't see (or
//! clobber) variables at the call site, even if the names match. That's a
//! feature (no accidental capture, unlike C macros). If the macro should
//! touch a caller's variable, take its name as an `$x:ident` parameter.

macro_rules! add_to_total {
    ($total:ident, $amount:expr) => {
        $total += $amount;
    };
}

pub fn checkout(prices: &[u32]) -> u32 {
    let mut total = 0;
    for p in prices {
        add_to_total!(total, *p);
    }
    total
}

#[test]
fn totals() {
    assert_eq!(checkout(&[5, 7]), 12);
}
