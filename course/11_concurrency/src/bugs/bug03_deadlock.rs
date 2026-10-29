//! Bug 03: compiles, then hangs. The test gives up after 3 seconds.
//!
//! Rust prevents data races, not deadlocks. Thread 1 transfers a→b and
//! locks `a` then `b`; thread 2 transfers b→a and locks `b` then `a`. Each
//! holds one lock and waits forever for the other. Classic fix: always
//! acquire locks in a global order (here: by account id).

use std::sync::Mutex;
#[cfg(test)]
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

pub struct Account {
    pub id: u32,
    pub balance: Mutex<i64>,
}

pub fn transfer(from: &Account, to: &Account, amount: i64) {
    // Lock in id order, whichever direction the money moves.
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut g1 = first.balance.lock().unwrap();
    thread::sleep(Duration::from_millis(50));
    let mut g2 = second.balance.lock().unwrap();
    let (f, t) = if from.id < to.id { (&mut *g1, &mut *g2) } else { (&mut *g2, &mut *g1) };
    *f -= amount;
    *t += amount;
}

#[test]
fn opposite_transfers_finish() {
    let a = Arc::new(Account { id: 1, balance: Mutex::new(100) });
    let b = Arc::new(Account { id: 2, balance: Mutex::new(100) });
    let (done_tx, done_rx) = mpsc::channel();
    for (from, to) in [(Arc::clone(&a), Arc::clone(&b)), (Arc::clone(&b), Arc::clone(&a))] {
        let done = done_tx.clone();
        thread::spawn(move || {
            transfer(&from, &to, 10);
            done.send(()).unwrap();
        });
    }
    for _ in 0..2 {
        done_rx.recv_timeout(Duration::from_secs(3)).expect("deadlock: transfers never finished");
    }
    assert_eq!(*a.balance.lock().unwrap() + *b.balance.lock().unwrap(), 200);
}
