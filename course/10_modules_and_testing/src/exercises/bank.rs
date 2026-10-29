//! A tiny bank: private fields, a public API, and an error type.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankError {
    /// Amounts must be positive.
    InvalidAmount,
    InsufficientFunds {
        needed: u64,
        available: u64,
    },
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BankError::InvalidAmount => write!(f, "amount must be positive"),
            BankError::InsufficientFunds { needed, available } => {
                write!(f, "insufficient funds: needed {needed}, available {available}")
            }
        }
    }
}

impl std::error::Error for BankError {}

/// A bank account. The balance is private: the only way to change it is
/// through methods that keep it valid (an invariant, like a Scala class with
/// a private constructor and smart methods).
///
/// ```
/// use step10_modules_and_testing::Account;
///
/// let mut acc = Account::new("ada");
/// acc.deposit(100).unwrap();
/// acc.withdraw(30).unwrap();
/// assert_eq!(acc.balance(), 70);
/// assert!(acc.withdraw(1000).is_err());
/// ```
#[derive(Debug)]
pub struct Account {
    owner: String,
    balance: u64,
    history: Vec<i64>,
}

/// Private helper: visible in this module (and its `tests` child) only.
fn validate(amount: u64) -> Result<u64, BankError> {
    if amount == 0 { Err(BankError::InvalidAmount) } else { Ok(amount) }
}

impl Account {
    pub fn new(owner: &str) -> Self {
        Account { owner: owner.to_string(), balance: 0, history: Vec::new() }
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    /// Every successful operation, as signed amounts: deposits positive,
    /// withdrawals negative.
    pub fn history(&self) -> &[i64] {
        &self.history
    }

    pub fn deposit(&mut self, amount: u64) -> Result<(), BankError> {
        let amount = validate(amount)?;
        self.balance += amount;
        self.history.push(amount as i64);
        Ok(())
    }

    pub fn withdraw(&mut self, amount: u64) -> Result<(), BankError> {
        let amount = validate(amount)?;
        if amount > self.balance {
            return Err(BankError::InsufficientFunds { needed: amount, available: self.balance });
        }
        self.balance -= amount;
        self.history.push(-(amount as i64));
        Ok(())
    }

    /// Moves money between accounts. Either both sides change or neither does.
    pub fn transfer(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), BankError> {
        from.withdraw(amount)?;
        to.deposit(amount).expect("withdraw already validated the amount");
        Ok(())
    }
}

// Unit tests live next to the code, in a child module compiled only for
// `cargo test`. Being a child, it can see private items like `validate`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rejects_zero() {
        assert_eq!(validate(0), Err(BankError::InvalidAmount));
        assert_eq!(validate(5), Ok(5));
    }

    #[test]
    fn deposit_and_withdraw() {
        let mut a = Account::new("ada");
        a.deposit(50).unwrap();
        a.withdraw(20).unwrap();
        assert_eq!(a.balance(), 30);
        assert_eq!(a.history(), &[50, -20]);
    }

    // A test can return Result and use `?`: an Err fails the test.
    #[test]
    fn transfer_moves_money() -> Result<(), BankError> {
        let mut a = Account::new("a");
        let mut b = Account::new("b");
        a.deposit(100)?;
        Account::transfer(&mut a, &mut b, 40)?;
        assert_eq!((a.balance(), b.balance()), (60, 40));
        Ok(())
    }

    // YOUR TEST: a failed transfer (insufficient funds) must leave BOTH
    // accounts and BOTH histories unchanged, and return the right error.
    #[test]
    fn failed_transfer_changes_nothing() {
        let mut a = Account::new("a");
        let mut b = Account::new("b");
        a.deposit(10).unwrap();
        let err = Account::transfer(&mut a, &mut b, 25).unwrap_err();
        assert_eq!(err, BankError::InsufficientFunds { needed: 25, available: 10 });
        assert_eq!((a.balance(), b.balance()), (10, 0));
        assert_eq!(a.history(), &[10]);
        assert!(b.history().is_empty());
    }

    // YOUR TEST: use `#[should_panic(expected = "...")]` to check that
    // unwrapping the result of `withdraw(0)` panics with a message containing
    // "InvalidAmount".
    #[test]
    #[should_panic(expected = "InvalidAmount")]
    fn zero_withdrawal_panics_when_unwrapped() {
        let mut a = Account::new("a");
        a.withdraw(0).unwrap();
    }
}
