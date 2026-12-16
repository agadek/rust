//! Bug 01: compile error E0004 "non-exhaustive patterns".
//!
//! Someone added the `Refunded` variant to `PaymentStatus`. Exhaustiveness
//! checking is the compiler's way of showing you every place that must now
//! handle it, exactly like a `sealed trait` in Scala (but it's an error here,
//! not a warning). Don't fix it with a `_ =>` arm: that would silence the
//! compiler the next time a variant is added too.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaymentStatus {
    Pending,
    Paid { amount_cents: u64 },
    Failed { retryable: bool },
    Refunded { amount_cents: u64 },
}

/// Amount that counts towards revenue.
pub fn revenue(status: PaymentStatus) -> i64 {
    match status {
        PaymentStatus::Pending => 0,
        PaymentStatus::Paid { amount_cents } => amount_cents as i64,
        PaymentStatus::Failed { .. } => 0,
        PaymentStatus::Refunded { amount_cents } => -(amount_cents as i64),
    }
}

#[test]
fn refunds_are_negative_revenue() {
    let all = [
        PaymentStatus::Paid { amount_cents: 1000 },
        PaymentStatus::Refunded { amount_cents: 300 },
        PaymentStatus::Pending,
        PaymentStatus::Failed { retryable: true },
    ];
    assert_eq!(all.into_iter().map(revenue).sum::<i64>(), 700);
}
