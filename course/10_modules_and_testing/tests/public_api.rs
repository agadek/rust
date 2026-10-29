//! Integration test: compiled as a *separate crate* that depends on
//! `step10_modules_and_testing`. It can only use `pub` items, exactly like a
//! real user of your library. Put end-to-end scenarios here.

use step10_modules_and_testing::Account;
use step10_modules_and_testing::exercises::bank::BankError;
use step10_modules_and_testing::exercises::text::{slugify, wrap};

#[test]
fn a_day_at_the_bank() {
    let mut alice = Account::new("alice");
    let mut bob = Account::new("bob");
    alice.deposit(500).unwrap();
    Account::transfer(&mut alice, &mut bob, 200).unwrap();
    assert_eq!(bob.withdraw(300), Err(BankError::InsufficientFunds { needed: 300, available: 200 }));
    assert_eq!(alice.balance() + bob.balance(), 500);
    assert_eq!(alice.owner(), "alice");
    // alice.balance = 1_000_000; // doesn't compile here: the field is private
}

#[test]
fn text_helpers_compose() {
    let lines = wrap("Learning Rust as a Scala developer", 12);
    let slugs: Vec<String> = lines.iter().map(|l| slugify(l)).collect();
    assert_eq!(slugs, vec!["learning", "rust-as-a", "scala", "developer"]);
}
