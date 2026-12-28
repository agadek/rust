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

| Scala | Rust | What it means |
|---|---|---|
| `Future { .. }` starts eagerly | an `async fn` call does nothing until `.await`ed or spawned | A future only describes work; nothing runs until it is awaited or handed to the runtime. |
| `ExecutionContext` / `IORuntime` | a runtime crate: `tokio` (`#[tokio::main]`, `#[tokio::test]`) | The language has no built-in executor. `tokio` supplies one, and its attribute macros start it for `main` and for tests. |
| for-comprehension over `IO` | `async { let a = f().await?; .. }` | `.await` waits for each step in order, and `?` still returns early on an error. |
| `IO.start` / fibers | `tokio::spawn` (needs `Send + 'static`) | Runs the future as an independent task. It must own its data (`'static`) and be safe to move between threads (`Send`). |
| `parMapN`, `IO.race` | `tokio::join!`, `tokio::select!` | `join!` waits for all futures together; `select!` takes whichever finishes first and drops the rest. |
| fiber interruption | dropping a future cancels it at its current `.await` | Dropping a future stops it at the `.await` where it was paused, so cleanup belongs in `Drop`, not in code after the await. |
| `IO.blocking` | `tokio::task::spawn_blocking` | Moves blocking or CPU-heavy work to a separate thread pool so it doesn't stall the threads that run async tasks. |
| `Semaphore`, `Queue`, `Deferred` | `tokio::sync::{Semaphore, mpsc, oneshot}` | Async versions of the classic primitives: `mpsc` is a queue with many senders, `oneshot` carries a single reply value. |
| Akka actor with ask | task + `mpsc` + `oneshot` reply | An actor is a task that owns its state and reads messages from an `mpsc`; a request carries a `oneshot` sender for the reply. |
| fs2 / ZStream / Akka Streams | `Stream` (`futures`, `tokio-stream`) | The async version of `Iterator`: it yields items over time, read with `while let Some(x) = s.next().await`. |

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
