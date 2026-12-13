# Step 11: Fearless concurrency: threads, Send and Sync

**Time:** 3 days · **Package:** `step11_concurrency`

## Goals

- Spawn threads with `move`, join them, and borrow safely with `thread::scope`.
- Share state with `Arc<Mutex<T>>` / `Arc<RwLock<T>>` and atomics.
- Pass messages with `mpsc` channels; build a pipeline and a thread pool.
- Explain `Send` and `Sync`, and read their compiler errors.
- Use `rayon` for data parallelism.

## Scala → Rust

| Scala / JVM | Rust |
|---|---|
| `new Thread`, `ExecutorService` | `thread::spawn`, `thread::scope`, your own pool, rayon |
| `synchronized`, `ReentrantLock` | `Mutex<T>`: the lock owns the data |
| `ReadWriteLock` | `RwLock<T>` |
| `AtomicInteger`, `@volatile` | `AtomicUsize` etc. with an explicit `Ordering` |
| `BlockingQueue`, Akka mailbox | `mpsc::channel`, `sync_channel` (bounded), `crossbeam-channel` |
| parallel collections `.par` | rayon `.par_iter()` |
| `lazy val` / holder idiom | `LazyLock`, `OnceLock` |
| data races: possible, found in production | data races: **compile errors** (`Send`/`Sync`) |
| deadlocks: possible | deadlocks: still possible (see bug03) |

## Read

1. The Book, chapter 16 ("Fearless Concurrency") and chapter 21 (the final project: multithreaded web server with a thread pool).
2. [Rust Atomics and Locks](https://marabos.nl/atomics/) by Mara Bos, chapters 1 to 3 (free online). Excellent, and familiar ground if you know the Java Memory Model.
3. [rayon README](https://docs.rs/rayon).
4. Rustlings: `threads`.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_threads` | `spawn`/`join`/`move`, panics in threads, scoped threads borrowing (also mutably) |
| `ex02_shared_state` | `Send`/`Sync`, `Arc<Mutex>`, atomics, `RwLock`, short critical sections, `LazyLock` |
| `ex03_channels_and_rayon` | an actor-like worker, multiple producers, bounded channels, rayon (run with `--release`) |

## Exercises (implementation)

`src/exercises.rs`:

1. `parallel_sum` and `parallel_word_count` with scoped threads (map-reduce, no locks).
2. `SharedKv`: `Arc<RwLock<HashMap>>` with an atomic `append`.
3. `square_evens_pipeline`: two stages connected by channels.
4. `ThreadPool` with graceful shutdown in `Drop` (you'll reuse it in M8).
5. `count_primes_parallel` with rayon.

## Debugging

```bash
cargo test -p step11_concurrency --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_rc_is_not_send` | E0277: `Rc<..>` cannot be sent between threads safely |
| `bug02_thread_borrows_local` | E0373: closure may outlive the current function |
| `bug03_deadlock` | hangs; the test times out after 3 s with "deadlock" |

<details><summary>Hints</summary>

- **bug01:** `Rc` → `Arc`, `RefCell` → `Mutex`, `borrow_mut()` → `lock().unwrap()`.
- **bug02:** wrap the spawns in `thread::scope(|s| { .. s.spawn(..) .. })`.
- **bug03:** lock the account with the smaller `id` first, regardless of transfer direction.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- **Milestone M8** (your `kvs` crate): `kvs-server` accepts TCP connections (`std::net::TcpListener`) and handles each on your `ThreadPool`. Make your engine `Clone + Send + 'static`.
