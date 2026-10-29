//! Bug 01: error[E0277]: `Rc<RefCell<Vec<u32>>>` cannot be sent between
//! threads safely.
//!
//! This is the compiler proving thread safety. `Rc`'s counter isn't atomic,
//! and `RefCell`'s borrow flag isn't either, so neither implements `Send`
//! (`Rc`) or `Sync` (`RefCell`). The thread-safe equivalents are `Arc` and
//! `Mutex` (or `RwLock`). On the JVM this code would compile and corrupt
//! data at runtime, sometimes.

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

pub fn collect_from_threads(n: u32) -> Vec<u32> {
    let results = Rc::new(RefCell::new(Vec::new()));
    let mut handles = Vec::new();
    for i in 0..n {
        let results = Rc::clone(&results);
        handles.push(thread::spawn(move || {
            results.borrow_mut().push(i * i);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let mut v = results.borrow().clone();
    v.sort();
    v
}

#[test]
fn squares() {
    assert_eq!(collect_from_threads(4), vec![0, 1, 4, 9]);
}
