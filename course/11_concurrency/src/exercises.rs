//! Implementation exercises for step 11: scoped threads, shared state,
//! channels, a thread pool (milestone M8's building block), and rayon.

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

// ---------------------------------------------------------------------------
// 1. Data parallelism with scoped threads.
// ---------------------------------------------------------------------------

/// Sums `xs` using `threads` threads (each sums one chunk). Use
/// `thread::scope` so the threads can borrow `xs` directly.
/// `threads` is at least 1; handle an empty slice.
pub fn parallel_sum(xs: &[u64], threads: usize) -> u64 {
    todo!("implement me")
}

/// Counts words (split on whitespace, lower-cased) across all texts, using
/// one scoped thread per text. Each thread builds its own local `HashMap`;
/// merge them at the end. No locks needed. (Map-reduce, like Spark.)
pub fn parallel_word_count(texts: &[&str]) -> HashMap<String, usize> {
    todo!("implement me")
}

// ---------------------------------------------------------------------------
// 2. Shared state: a thread-safe key-value store (milestone M8 prep).
//
// `Clone` gives each thread its own handle to the same data, like passing
// one Scala object reference to several actors, but proven race-free.
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct SharedKv {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl SharedKv {
    pub fn new() -> Self {
        Self::default()
    }

    /// Many readers can hold `read()` at once.
    pub fn get(&self, key: &str) -> Option<String> {
        todo!("implement me")
    }

    /// Writers need exclusive `write()` access.
    pub fn set(&self, key: String, value: String) {
        todo!("implement me")
    }

    /// Atomically appends to the value (missing key = empty). Do the read and
    /// the write under ONE write lock: get-then-set would race.
    pub fn append(&self, key: &str, suffix: &str) {
        todo!("implement me")
    }

    pub fn len(&self) -> usize {
        self.inner.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// ---------------------------------------------------------------------------
// 3. Channels: a two-stage pipeline.
// ---------------------------------------------------------------------------

/// Stage 1 (its own thread) squares each input and sends it on.
/// Stage 2 (its own thread) keeps only even squares and sends them on.
/// The caller collects stage 2's output. Order must be preserved.
///
/// Wire it with two `mpsc::channel()`s. A stage ends when its input
/// channel closes, which happens when every Sender is dropped.
pub fn square_evens_pipeline(inputs: Vec<u64>) -> Vec<u64> {
    todo!("implement me")
}

// ---------------------------------------------------------------------------
// 4. A thread pool (The Book, chapter 21, condensed). You'll use it in M8.
// ---------------------------------------------------------------------------

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    /// Starts `size` worker threads. They share ONE receiver
    /// (`Arc<Mutex<mpsc::Receiver<Job>>>`), each looping: lock, `recv()`, unlock,
    /// run the job. `recv()` returning `Err` means the pool is shutting down.
    ///
    /// Careful: don't hold the lock while running the job, or the workers
    /// will run one at a time. `let job = rx.lock().unwrap().recv();` drops
    /// the guard at the end of the statement.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        todo!("implement me")
    }

    /// Queues a job. Why `Send + 'static`? The closure moves to another
    /// thread (`Send`) that may outlive the caller (`'static`).
    pub fn execute<F: FnOnce() + Send + 'static>(&self, f: F) {
        todo!("implement me")
    }
}

/// Graceful shutdown: drop the sender (closing the channel, so workers'
/// `recv()` fails once the queue is drained), then join every worker.
impl Drop for ThreadPool {
    fn drop(&mut self) {
        todo!("implement me")
    }
}

// ---------------------------------------------------------------------------
// 5. rayon: the easy way to do data parallelism.
// ---------------------------------------------------------------------------

pub fn is_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
}

/// Counts primes below `limit` in parallel. With rayon this is the
/// sequential version with `into_par_iter()` instead of `into_iter()`.
pub fn count_primes_parallel(limit: u64) -> usize {
    use rayon::prelude::*;
    todo!("implement me")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    #[test]
    fn sums_in_parallel() {
        let xs: Vec<u64> = (1..=1000).collect();
        for threads in [1, 3, 8, 2000] {
            assert_eq!(parallel_sum(&xs, threads), 500_500, "threads = {threads}");
        }
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn counts_words_in_parallel() {
        let counts = parallel_word_count(&["the cat", "The dog", "a cat"]);
        assert_eq!(counts["the"], 2);
        assert_eq!(counts["cat"], 2);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn shared_kv_from_many_threads() {
        let kv = SharedKv::new();
        thread::scope(|s| {
            for i in 0..8 {
                let kv = kv.clone();
                s.spawn(move || {
                    kv.set(format!("k{i}"), i.to_string());
                    for _ in 0..100 {
                        kv.append("log", "x");
                    }
                });
            }
        });
        assert_eq!(kv.len(), 9);
        assert_eq!(kv.get("k3").as_deref(), Some("3"));
        assert_eq!(kv.get("log").map(|s| s.len()), Some(800), "lost updates: append isn't atomic");
    }

    #[test]
    fn pipeline() {
        assert_eq!(square_evens_pipeline((1..=10).collect()), vec![4, 16, 36, 64, 100]);
        assert!(square_evens_pipeline(vec![]).is_empty());
    }

    #[test]
    fn pool_runs_everything_before_drop_returns() {
        let counter = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(4);
            for _ in 0..100 {
                let c = Arc::clone(&counter);
                pool.execute(move || {
                    c.fetch_add(1, Ordering::SeqCst);
                });
            }
        } // drop joins the workers
        assert_eq!(counter.load(Ordering::SeqCst), 100);
    }

    #[test]
    fn pool_runs_jobs_concurrently() {
        let pool = ThreadPool::new(4);
        let start = Instant::now();
        for _ in 0..4 {
            pool.execute(|| thread::sleep(Duration::from_millis(200)));
        }
        drop(pool);
        assert!(
            start.elapsed() < Duration::from_millis(600),
            "jobs ran one at a time: is a worker holding the lock while running?"
        );
    }

    #[test]
    fn primes() {
        assert_eq!(count_primes_parallel(100), 25);
        assert_eq!(count_primes_parallel(100_000), 9592);
    }
}
