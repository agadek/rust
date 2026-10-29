//! Worked example 03: async channels, shared state, and blocking work.
//!
//! Run it:   cargo run -p step12_async --example ex03_channels_and_blocking
//!
//! tokio::sync has async versions of the step 11 tools:
//! - `mpsc`      : multi-producer queue (bounded: backpressure via `.await`)
//! - `oneshot`   : a single reply value (the "ask" pattern)
//! - `broadcast` : every receiver gets every message (pub/sub)
//! - `watch`     : receivers see the latest value (config reloads)
//! - `Mutex`     : a lock you may hold across `.await` (prefer std's when you don't)
//! - `Semaphore` : limit concurrency

use std::time::Duration;
use tokio::sync::{broadcast, mpsc, watch};

fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

#[tokio::main]
async fn main() {
    // mpsc producer/consumer with backpressure (capacity 2).
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let producer = tokio::spawn(async move {
        for i in 0..5 {
            tx.send(i).await.unwrap(); // waits (without blocking a thread) when full
        }
    });
    while let Some(v) = rx.recv().await {
        print!("got {v} ");
    }
    producer.await.unwrap();
    println!();

    // broadcast: fan-out to all subscribers.
    let (btx, _) = broadcast::channel::<String>(16);
    let mut subs = Vec::new();
    for id in 0..2 {
        let mut rx = btx.subscribe();
        subs.push(tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                println!("  subscriber {id}: {msg}");
            }
        }));
    }
    btx.send("deploy started".into()).unwrap();
    btx.send("deploy finished".into()).unwrap();
    drop(btx); // closes the channel; subscribers' loops end
    for s in subs {
        s.await.unwrap();
    }

    // watch: latest-value cell.
    let (wtx, mut wrx) = watch::channel("v1");
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(20)).await;
        wtx.send("v2").unwrap();
    });
    wrx.changed().await.unwrap();
    println!("config is now {}", *wrx.borrow());

    // CPU-heavy or blocking work: move it off the async worker threads.
    // (Scala: `IO.blocking` / a dedicated ExecutionContext.)
    let heavy = tokio::task::spawn_blocking(|| fib(32));
    let ticker = async {
        for i in 0..3 {
            tokio::time::sleep(Duration::from_millis(10)).await;
            println!("  still responsive: tick {i}");
        }
    };
    let (result, _) = tokio::join!(heavy, ticker);
    println!("fib(32) = {}", result.unwrap());
}
