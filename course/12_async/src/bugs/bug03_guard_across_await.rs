//! Bug 03: error: future cannot be sent between threads safely
//! (`MutexGuard<..>` is not `Send`, held across an `.await`).
//!
//! `tokio::spawn` may move a task between worker threads at any `.await`.
//! Everything alive across an `.await` becomes part of the future's state,
//! so it must be `Send`. A `std::sync::MutexGuard` isn't (and holding a
//! blocking lock while suspended is a deadlock risk anyway). Fix: release
//! the guard before awaiting (end its scope), or use `tokio::sync::Mutex`
//! when you really must hold a lock across an await.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub async fn bump(counts: Arc<Mutex<HashMap<String, u32>>>, key: String) -> u32 {
    let n = {
        let mut map = counts.lock().unwrap();
        let n = map.entry(key).or_insert(0);
        *n += 1;
        *n
    }; // guard dropped here, before the await
    tokio::time::sleep(Duration::from_millis(1)).await;
    n
}

#[tokio::test]
async fn bumps_from_tasks() {
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let mut handles = Vec::new();
    for _ in 0..10 {
        handles.push(tokio::spawn(bump(counts.clone(), "k".to_string())));
    }
    for h in handles {
        h.await.unwrap();
    }
    assert_eq!(counts.lock().unwrap()["k"], 10);
}
