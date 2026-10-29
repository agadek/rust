//! Bug 02: compiles, test fails: the "concurrent" calls take 3x as long.
//!
//! An async runtime runs many tasks on few threads, switching only at
//! `.await` points (cooperative scheduling, like fibers in cats-effect/ZIO).
//! `std::thread::sleep` (or any blocking I/O, or heavy CPU work) blocks the
//! whole thread and every task on it. Use `tokio::time::sleep`, async I/O,
//! or `tokio::task::spawn_blocking` for blocking work.

use std::time::Duration;

pub async fn slow_lookup(id: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(200)).await;
    id * 10
}

// A single-threaded runtime makes the problem deterministic.
#[tokio::test(flavor = "current_thread")]
async fn lookups_overlap() {
    let start = std::time::Instant::now();
    let (a, b, c) = tokio::join!(slow_lookup(1), slow_lookup(2), slow_lookup(3));
    assert_eq!((a, b, c), (10, 20, 30));
    assert!(
        start.elapsed() < Duration::from_millis(400),
        "took {:?}: the lookups ran one after another",
        start.elapsed()
    );
}
