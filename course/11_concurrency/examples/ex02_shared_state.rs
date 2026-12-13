//! Worked example 02: sharing state between threads; Send and Sync.
//!
//! Run it:   cargo run -p step11_concurrency --example ex02_shared_state
//!
//! The two marker traits behind "fearless concurrency":
//! - `Send`: a value of this type can be MOVED to another thread.
//! - `Sync`: a `&T` can be SHARED between threads (i.e. `&T` is Send).
//!
//! They're auto-implemented from a type's fields. `Rc` is neither (its
//! counter isn't atomic); `RefCell` is Send but not Sync; `Arc<Mutex<T>>`
//! is both. `thread::spawn` requires `F: Send`, so the compiler rejects
//! data races before the program runs. The JVM equivalent would be a
//! compiler that knows which classes are thread-safe.
//!
//! | JVM                         | Rust                                   |
//! |-----------------------------|----------------------------------------|
//! | `synchronized` / `Lock`     | `Mutex<T>`: the lock OWNS the data     |
//! | `ReadWriteLock`             | `RwLock<T>`                            |
//! | `AtomicInteger`             | `AtomicUsize`, `AtomicBool`, ... (with explicit `Ordering`) |
//! | `ConcurrentHashMap`         | `Mutex<HashMap>` / `RwLock<HashMap>`, or the `dashmap` crate |
//! | `@volatile`                 | atomics                                |
//! | `lazy val` / holder idiom   | `std::sync::OnceLock` / `LazyLock`     |

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};
use std::thread;

// A global, lazily initialized, thread-safe value (like a Scala `object` with a lazy val).
static CONFIG: LazyLock<HashMap<&'static str, u32>> = LazyLock::new(|| {
    println!("  (initializing CONFIG once)");
    HashMap::from([("workers", 4), ("retries", 3)])
});

fn main() {
    // --- Arc<Mutex<T>>: shared, mutable --------------------------------------
    let counter = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let counter = Arc::clone(&counter); // each thread gets its own Arc handle
            thread::spawn(move || {
                for _ in 0..1000 {
                    // lock() returns a guard; the lock is released when the guard drops
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("mutex counter = {}", *counter.lock().unwrap());

    // You CAN'T forget to lock: the data is only reachable through the guard.
    // `lock()` returns Err if another thread panicked while holding it ("poisoned").

    // --- Atomics: lock-free counters and flags ----------------------------------
    let hits = Arc::new(AtomicU64::new(0));
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1000 {
                    hits.fetch_add(1, Ordering::Relaxed); // Relaxed is enough for a pure counter
                }
            });
        }
    });
    println!("atomic counter = {}", hits.load(Ordering::Relaxed));

    // --- RwLock: many readers or one writer, at runtime ---------------------------
    let cache = Arc::new(RwLock::new(HashMap::new()));
    cache.write().unwrap().insert("a", 1);
    thread::scope(|s| {
        for i in 0..3 {
            let cache = &cache;
            s.spawn(move || {
                let r = cache.read().unwrap(); // concurrent reads
                println!("  reader {i} sees a={:?}", r.get("a"));
            });
        }
    });

    // --- Keep critical sections short --------------------------------------
    let data = Mutex::new(vec![1, 2, 3]);
    let snapshot = data.lock().unwrap().clone(); // guard dropped at end of statement
    let expensive: i32 = snapshot.iter().map(|x| x * x).sum(); // no lock held here
    data.lock().unwrap().push(expensive);
    println!("{:?}", data.lock().unwrap());

    println!("workers = {}", CONFIG["workers"]);
    println!("retries = {}", CONFIG["retries"]);
}
