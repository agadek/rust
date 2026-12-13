//! Worked example 01: spawning threads, `move`, joining, scoped threads.
//!
//! Run it:   cargo run -p step11_concurrency --example ex01_threads
//!
//! Rust threads are OS threads, like `new Thread(..)` on the JVM (not
//! virtual threads or fibers). For many concurrent I/O tasks, see step 12.

use std::thread;
use std::time::Duration;

fn main() {
    // spawn + join. The closure must be `'static` (own everything it uses)
    // because the thread could outlive main's stack frame.
    let name = String::from("worker");
    let handle = thread::spawn(move || {
        // `move` transfers `name` into the thread
        for i in 0..3 {
            println!("{name}: step {i}");
            thread::sleep(Duration::from_millis(10));
        }
        name.len() // a thread can return a value
    });
    let len = handle.join().expect("thread panicked"); // join returns Result: Err if it panicked
    println!("worker returned {len}");

    // A panic in a thread doesn't crash the program; join reports it.
    let bad = thread::spawn(|| panic!("boom"));
    println!("panicked thread joined with error: {}", bad.join().is_err());

    // Scoped threads (Rust 1.63+): all threads end before `scope` returns,
    // so they may BORROW local data. No Arc, no move, no 'static.
    let mut numbers = vec![1, 2, 3, 4, 5, 6];
    let total: i32 = thread::scope(|s| {
        let (left, right) = numbers.split_at(3);
        let h1 = s.spawn(|| left.iter().sum::<i32>());
        let h2 = s.spawn(|| right.iter().sum::<i32>());
        h1.join().unwrap() + h2.join().unwrap()
    });
    println!("total = {total}");

    // Mutable borrows work too, as long as they don't overlap:
    thread::scope(|s| {
        for chunk in numbers.chunks_mut(2) {
            s.spawn(move || {
                for x in chunk {
                    *x *= 10;
                }
            });
        }
    });
    println!("{numbers:?}");

    // Thread names and sizing:
    let cores = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let named =
        thread::Builder::new().name("custom".into()).spawn(|| thread::current().name().map(String::from)).unwrap();
    println!("{cores} cores; thread name {:?}", named.join().unwrap());
}
