# Step 12: Async Rust with tokio

**Time:** 3 to 4 days · **Package:** `step12_async`

## Goals

- Understand that Rust futures are lazy, poll-based state machines.
- Run work concurrently with `join!`, `spawn`, `JoinSet`, and limit it with `Semaphore`.
- Use `timeout`, `select!` and cancellation-by-drop.
- Build an actor with `mpsc` + `oneshot`, and an async TCP server.
- Avoid the classic pitfalls: un-awaited futures, blocking the runtime, non-`Send` state across `.await`.

## Scala → Rust

Rust's `Future` is closer to **cats-effect `IO` / ZIO** than to `scala.concurrent.Future`.

| Scala | Rust |
|---|---|
| `Future { .. }` starts eagerly | an `async fn` call does nothing until `.await`ed or spawned |
| `ExecutionContext` / `IORuntime` | a runtime crate: `tokio` (`#[tokio::main]`, `#[tokio::test]`) |
| for-comprehension over `IO` | `async { let a = f().await?; .. }` |
| `IO.start` / fibers | `tokio::spawn` (needs `Send + 'static`) |
| `parMapN`, `IO.race` | `tokio::join!`, `tokio::select!` |
| fiber interruption | dropping a future cancels it at its current `.await` |
| `IO.blocking` | `tokio::task::spawn_blocking` |
| `Semaphore`, `Queue`, `Deferred` | `tokio::sync::{Semaphore, mpsc, oneshot}` |
| Akka actor with ask | task + `mpsc` + `oneshot` reply |
| fs2 / ZStream / Akka Streams | `Stream` (`futures`, `tokio-stream`) |

You'll see `Pin` in error messages. It means "this value must not move in
memory" (async state machines can point into themselves). `Box::pin(fut)`
fixes most cases; read the async book's chapter when you need more.

## Read

1. [The Tokio tutorial](https://tokio.rs/tokio/tutorial): all of it. It builds a mini-Redis, very close to `kvs`.
2. The Book, chapter 17 ("Fundamentals of Asynchronous Programming").
3. [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/), chapters 1 to 4 (how futures and polling work).
4. Alice Ryhl, ["Actors with Tokio"](https://ryhl.io/blog/actors-with-tokio/): the pattern used in exercise 2.

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_async_basics` | laziness, sequential vs `join!` vs `spawn`, `async move`, `?` across awaits |
| `ex02_select_timeout_cancel` | `timeout`, `select!`, a shutdown loop, `JoinSet`, `abort`, cancellation-by-drop |
| `ex03_channels_and_blocking` | `mpsc` backpressure, `broadcast`, `watch`, `spawn_blocking` |

## Exercises (implementation)

`src/exercises.rs`:

1. `fetch_all`, `fetch_with_timeout`, `race`, `fetch_limited` (Semaphore).
2. `CounterHandle`: an actor with tell (`add`) and ask (`get`).
3. **Milestone M9 core:** `execute`, `handle_client`, `serve`: an async line-protocol KV server. The test runs a real TCP session against it.

## Debugging

```bash
cargo test -p step12_async --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_future_not_awaited` | warning "unused implementer of `Future`"; nothing is recorded |
| `bug02_blocking_in_async` | "concurrent" calls take 3x as long |
| `bug03_guard_across_await` | "future cannot be sent between threads safely" |

<details><summary>Hints</summary>

- **bug01:** add `.await`.
- **bug02:** `tokio::time::sleep(..).await` instead of `std::thread::sleep`.
- **bug03:** put the locking in its own block that ends before the `.await`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- **Milestone M9** (your `kvs` crate): port `kvs-server` to tokio using what you built here; compare throughput with your M8 thread-pool version.
