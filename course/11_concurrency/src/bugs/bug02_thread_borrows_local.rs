//! Bug 02: error[E0373]: closure may outlive the current function, but it
//! borrows `data`.
//!
//! `thread::spawn` requires a `'static` closure: the new thread may run
//! longer than this function, so it can't hold references to its locals.
//! Two fixes: `move` the data into the thread (and give each thread its own
//! copy or `Arc`), or use `thread::scope`, which guarantees all threads end
//! before the scope does, so borrowing is fine. Prefer `scope` here.

use std::thread;

pub fn sum_halves(data: Vec<u64>) -> (u64, u64) {
    let mid = data.len() / 2;
    thread::scope(|s| {
        let left = s.spawn(|| data[..mid].iter().sum::<u64>());
        let right = s.spawn(|| data[mid..].iter().sum::<u64>());
        (left.join().unwrap(), right.join().unwrap())
    })
}

#[test]
fn halves() {
    assert_eq!(sum_halves(vec![1, 2, 3, 4]), (3, 7));
}
