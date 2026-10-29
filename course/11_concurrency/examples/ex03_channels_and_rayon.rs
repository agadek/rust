//! Worked example 03: message passing with channels, and rayon.
//!
//! Run it:   cargo run --release -p step11_concurrency --example ex03_channels_and_rayon
//!
//! "Do not communicate by sharing memory; share memory by communicating."
//! Channels are Rust's closest built-in to Akka actors' mailboxes:
//! `mpsc` = multi-producer, single-consumer. Sending MOVES the value, so the
//! receiver owns it and no locking is needed. (For multi-consumer channels,
//! use `crossbeam-channel` or `flume`.)

use rayon::prelude::*;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
enum Msg {
    Work { id: u32, payload: String },
    Shutdown,
}

fn main() {
    // --- A worker with a mailbox -----------------------------------------------
    let (tx, rx) = mpsc::channel::<Msg>();
    let (result_tx, result_rx) = mpsc::channel::<String>();
    let worker = thread::spawn(move || {
        // `for msg in rx` would also end when all senders are dropped
        while let Ok(msg) = rx.recv() {
            match msg {
                Msg::Work { id, payload } => result_tx.send(format!("#{id}: {}", payload.to_uppercase())).unwrap(),
                Msg::Shutdown => break,
            }
        }
    });

    // Multiple producers: clone the sender.
    let producers: Vec<_> = (0..3)
        .map(|p| {
            let tx = tx.clone();
            thread::spawn(move || {
                tx.send(Msg::Work { id: p, payload: format!("hello from {p}") }).unwrap();
            })
        })
        .collect();
    for p in producers {
        p.join().unwrap();
    }
    tx.send(Msg::Shutdown).unwrap();
    worker.join().unwrap();
    let mut results: Vec<String> = result_rx.iter().collect(); // ends: result_tx dropped with the worker
    results.sort();
    println!("{results:#?}");

    // Bounded channel = backpressure: `send` blocks when 2 messages are queued.
    let (btx, brx) = mpsc::sync_channel::<u32>(2);
    let producer = thread::spawn(move || {
        for i in 0..5 {
            btx.send(i).unwrap();
        }
    });
    thread::sleep(Duration::from_millis(20));
    println!("bounded: {:?}", brx.iter().collect::<Vec<_>>());
    producer.join().unwrap();

    // --- rayon: parallel iterators (Scala's `.par`) --------------------------
    let n = 3_000_000u64;
    let t = Instant::now();
    let seq: u64 = (0..n).map(|x| (x * x) % 7).sum();
    let seq_time = t.elapsed();
    let t = Instant::now();
    let par: u64 = (0..n).into_par_iter().map(|x| (x * x) % 7).sum();
    let par_time = t.elapsed();
    println!("sequential {seq} in {seq_time:?}, parallel {par} in {par_time:?}");

    let mut words = vec!["delta", "alpha", "charlie", "bravo"];
    words.par_sort(); // parallel sort
    println!("{words:?}");
}
