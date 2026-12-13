//! Worked example 02: timeouts, select!, cancellation, JoinSet.
//!
//! Run it:   cargo run -p step12_async --example ex02_select_timeout_cancel
//!
//! Cancellation in Rust async is simple and sharp: DROPPING a future cancels
//! it at its current `.await` point. No interruption flags, no fiber
//! interrupt semantics. Code after an `.await` may simply never run, so keep
//! state consistent across awaits ("cancel safety").

use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  dropped {} (cancelled or finished)", self.0);
    }
}

async fn slow(name: &'static str, ms: u64) -> &'static str {
    let _guard = Noisy(name);
    sleep(Duration::from_millis(ms)).await;
    name
}

#[tokio::main]
async fn main() {
    // timeout: wraps a future; Err(Elapsed) if it takes too long.
    match timeout(Duration::from_millis(50), slow("too-slow", 500)).await {
        Ok(v) => println!("finished: {v}"),
        Err(_) => println!("timed out (the inner future was dropped)"),
    }

    // select!: wait for the FIRST of several futures; the others are dropped.
    // (Scala: `IO.race`, `Future.firstCompletedOf`)
    tokio::select! {
        v = slow("fast", 20) => println!("winner: {v}"),
        v = slow("slow", 200) => println!("winner: {v}"),
    }

    // select! in a loop with a shutdown signal: a common server pattern.
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        sleep(Duration::from_millis(120)).await;
        let _ = stop_tx.send(());
    });
    let mut ticks = 0;
    let mut interval = tokio::time::interval(Duration::from_millis(30));
    loop {
        tokio::select! {
            _ = interval.tick() => { ticks += 1; }
            _ = &mut stop_rx => { println!("stop signal after {ticks} ticks"); break; }
        }
    }

    // JoinSet: a dynamic set of spawned tasks; results arrive as they finish.
    let mut set = JoinSet::new();
    for (name, ms) in [("c", 60), ("a", 20), ("b", 40)] {
        set.spawn(slow(name, ms));
    }
    while let Some(res) = set.join_next().await {
        println!("joinset: {} finished", res.unwrap());
    }

    // Aborting a spawned task explicitly:
    let handle = tokio::spawn(slow("aborted", 10_000));
    sleep(Duration::from_millis(10)).await;
    handle.abort();
    println!("abort -> {:?}", handle.await.map_err(|e| e.is_cancelled()));
}
