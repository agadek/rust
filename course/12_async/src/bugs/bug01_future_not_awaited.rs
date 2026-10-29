//! Bug 01: compiles with a warning ("unused implementer of `Future` that
//! must be used"), and the test fails.
//!
//! Scala's `Future { .. }` starts running as soon as it's created. A Rust
//! future is an inert value, like a cats-effect `IO`: calling an `async fn`
//! only *builds* it. Nothing happens until it is `.await`ed (or spawned).

use std::sync::Arc;
use tokio::sync::Mutex;

pub async fn record(log: Arc<Mutex<Vec<String>>>, entry: &str) {
    log.lock().await.push(entry.to_string());
}

pub async fn audit(log: Arc<Mutex<Vec<String>>>) {
    record(log.clone(), "login").await;
    record(log.clone(), "logout").await;
}

#[tokio::test]
async fn audits() {
    let log = Arc::new(Mutex::new(Vec::new()));
    audit(log.clone()).await;
    assert_eq!(*log.lock().await, vec!["login", "logout"]);
}
