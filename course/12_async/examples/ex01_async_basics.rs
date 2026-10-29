//! Worked example 01: async/await basics on tokio.
//!
//! Run it:   cargo run -p step12_async --example ex01_async_basics
//!
//! | Scala                                   | Rust (tokio)                            |
//! |-----------------------------------------|-----------------------------------------|
//! | `Future { .. }` runs eagerly            | `async { .. }` does NOTHING until awaited/spawned |
//! | cats-effect `IO` / ZIO (lazy)           | closest analogy for Rust futures        |
//! | `ExecutionContext` / `IORuntime`        | the tokio runtime (`#[tokio::main]`)    |
//! | `for { a <- fa; b <- fb } yield`        | `let a = fa.await; let b = fb.await;`   |
//! | `(fa, fb).parTupled` / `Future.sequence`| `tokio::join!(fa, fb)` / `JoinSet`      |
//! | `IO.start` / `Future.apply`             | `tokio::spawn(fut)` → `JoinHandle`      |
//! | `IO.sleep`                              | `tokio::time::sleep(d).await`           |

use std::time::{Duration, Instant};

async fn step(name: &str, ms: u64) -> String {
    println!("  start {name}");
    tokio::time::sleep(Duration::from_millis(ms)).await; // yields to other tasks
    println!("  end   {name}");
    format!("{name} done")
}

// `#[tokio::main]` builds a multi-threaded runtime and blocks on this future.
#[tokio::main]
async fn main() {
    // 1. Futures are lazy.
    let fut = step("lazy", 10); // nothing printed yet
    println!("created the future, nothing ran");
    let r = fut.await; // now it runs
    println!("{r}");

    // 2. Sequential: one after the other (~200ms).
    let t = Instant::now();
    let a = step("seq-a", 100).await;
    let b = step("seq-b", 100).await;
    println!("{a}, {b} in {:?}", t.elapsed());

    // 3. Concurrent on the same task with join! (~100ms). No threads needed:
    //    both futures make progress while the other is waiting.
    let t = Instant::now();
    let (a, b) = tokio::join!(step("join-a", 100), step("join-b", 100));
    println!("{a}, {b} in {:?}", t.elapsed());

    // 4. Spawned tasks: independent, may run on other worker threads.
    //    The future must be 'static + Send (own its data).
    let t = Instant::now();
    let handles: Vec<_> = (0..5).map(|i| tokio::spawn(async move { step(&format!("task{i}"), 50).await })).collect();
    for h in handles {
        let out = h.await.expect("task panicked"); // JoinHandle resolves to Result
        print!("{out}; ");
    }
    println!("\nspawned 5 in {:?}", t.elapsed());

    // 5. async blocks capture like closures; `async move` takes ownership.
    let name = String::from("captured");
    let block = async move { format!("{name} inside an async block") };
    println!("{}", block.await);

    // 6. Errors: async fns return Result as usual, and `?` works across awaits.
    async fn parse_later(s: &str) -> Result<i32, std::num::ParseIntError> {
        tokio::time::sleep(Duration::from_millis(1)).await;
        s.parse()
    }
    async fn sum_later() -> Result<i32, std::num::ParseIntError> {
        Ok(parse_later("40").await? + parse_later("2").await?)
    }
    println!("{:?}", sum_later().await);
}
