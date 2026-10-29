//! Bug 02: error[E0502]/E0499: cannot borrow `total` because it is already
//! borrowed by a closure.
//!
//! A closure that mutates a captured variable holds a `&mut` borrow of it
//! for as long as the closure is alive (until its last use). In between, you
//! can't read the variable directly. Reorder so the closure's uses come
//! first, or read the value through the closure, or pass the state in.

pub fn checkout(prices: &[u32]) -> (u32, Vec<String>) {
    let mut total = 0;
    let mut receipt = Vec::new();
    let mut add = |p: u32| total += p;
    for p in prices {
        add(*p);
    }
    let mut running = 0;
    for p in prices {
        running += p;
        receipt.push(format!("+{p} = {running}"));
    }
    (total, receipt)
}

#[test]
fn receipt() {
    let (total, lines) = checkout(&[3, 4]);
    assert_eq!(total, 7);
    assert_eq!(lines, vec!["+3 = 3", "+4 = 7"]);
}
