//! Bug 02: compiles, then panics: "RefCell already borrowed" (BorrowMutError).
//!
//! `RefCell` moves the borrow rules from compile time to run time. A
//! `borrow()` guard lives until the end of its scope (or statement), and
//! `borrow_mut()` while it's alive panics. Shorten the shared borrow: copy
//! out what you need first.

use std::cell::RefCell;
use std::rc::Rc;

pub struct Account {
    pub balance: Rc<RefCell<i64>>,
}

impl Account {
    /// Adds 10% interest (rounded down).
    pub fn add_interest(&self) {
        let current = *self.balance.borrow(); // copy the i64 out; guard dropped at `;`
        *self.balance.borrow_mut() += current / 10;
    }
}

#[test]
fn interest() {
    let acc = Account { balance: Rc::new(RefCell::new(1000)) };
    acc.add_interest();
    assert_eq!(*acc.balance.borrow(), 1100);
}
