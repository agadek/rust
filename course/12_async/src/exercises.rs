//! Implementation exercises for step 12: concurrency with `join`, `spawn`,
//! timeouts, `select!`, semaphores, the actor pattern, and an async TCP
//! server (milestone M9's core).
//!
//! Tests use `#[tokio::test]`, which wraps each test in a runtime.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Semaphore, mpsc, oneshot};
use tokio::task::JoinSet;

/// A pretend HTTP call: waits `delay_ms`, then returns `"<url>: ok"`.
pub async fn fake_fetch(url: &str, delay_ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    format!("{url}: ok")
}

// ---------------------------------------------------------------------------
// 1. Running futures concurrently.
// ---------------------------------------------------------------------------

/// Fetches all urls concurrently (each with its delay), results in input
/// order. Total time ≈ the slowest one, not the sum.
///
/// Spawn one task per url with `tokio::spawn` (or use a `JoinSet`), then
/// await the handles in order. Spawned futures must be `'static`, so give
/// each task an owned `String`.
pub async fn fetch_all(urls: &[(&str, u64)]) -> Vec<String> {
    let handles: Vec<_> = urls
        .iter()
        .map(|(url, delay)| {
            let url = url.to_string();
            let delay = *delay;
            tokio::spawn(async move { fake_fetch(&url, delay).await })
        })
        .collect();
    let mut out = Vec::with_capacity(handles.len());
    for h in handles {
        out.push(h.await.expect("task panicked"));
    }
    out
}

/// Like `fake_fetch`, but gives up after `limit`, returning `None`.
/// Hint: `tokio::time::timeout(limit, fut).await` returns a `Result`.
pub async fn fetch_with_timeout(url: &str, delay_ms: u64, limit: Duration) -> Option<String> {
    tokio::time::timeout(limit, fake_fetch(url, delay_ms)).await.ok()
}

/// Returns whichever fetch finishes first. The loser is cancelled simply by
/// being dropped. Use `tokio::select!`.
pub async fn race(a: (&str, u64), b: (&str, u64)) -> String {
    tokio::select! {
        r = fake_fetch(a.0, a.1) => r,
        r = fake_fetch(b.0, b.1) => r,
    }
}

/// Fetches all urls with at most `max_in_flight` running at once, results in
/// input order. Use an `Arc<Semaphore>` and `acquire_owned()` inside each
/// task; the permit is released when dropped. `in_flight` is a probe for the
/// tests: increment it when a fetch starts and decrement when it ends.
pub async fn fetch_limited(
    urls: &[(&str, u64)],
    max_in_flight: usize,
    in_flight: Arc<std::sync::atomic::AtomicUsize>,
    peak: Arc<std::sync::atomic::AtomicUsize>,
) -> Vec<String> {
    use std::sync::atomic::Ordering::SeqCst;
    let sem = Arc::new(Semaphore::new(max_in_flight));
    let mut set = JoinSet::new();
    for (i, (url, delay)) in urls.iter().enumerate() {
        let (url, delay) = (url.to_string(), *delay);
        let (sem, in_flight, peak) = (sem.clone(), in_flight.clone(), peak.clone());
        set.spawn(async move {
            let _permit = sem.acquire_owned().await.expect("semaphore closed");
            let now = in_flight.fetch_add(1, SeqCst) + 1;
            peak.fetch_max(now, SeqCst);
            let r = fake_fetch(&url, delay).await;
            in_flight.fetch_sub(1, SeqCst);
            (i, r)
        });
    }
    let mut out = vec![String::new(); urls.len()];
    while let Some(res) = set.join_next().await {
        let (i, r) = res.expect("task panicked");
        out[i] = r;
    }
    out
}

// ---------------------------------------------------------------------------
// 2. The actor pattern: a task that owns state, and a cloneable handle.
//
// Like an Akka actor with typed ask: messages go over an mpsc channel, and
// replies come back on a oneshot channel sent along with the request.
// ---------------------------------------------------------------------------

enum CounterMsg {
    Add(u64),
    Get { reply: oneshot::Sender<u64> },
}

#[derive(Clone)]
pub struct CounterHandle {
    tx: mpsc::Sender<CounterMsg>,
}

impl CounterHandle {
    /// Spawns the actor task and returns a handle to it. The task owns a
    /// plain `u64` (no locks) and loops on `rx.recv().await`, ending when
    /// every handle has been dropped.
    pub fn spawn() -> CounterHandle {
        let (tx, mut rx) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut total: u64 = 0;
            while let Some(msg) = rx.recv().await {
                match msg {
                    CounterMsg::Add(n) => total += n,
                    CounterMsg::Get { reply } => {
                        let _ = reply.send(total);
                    }
                }
            }
        });
        CounterHandle { tx }
    }

    pub async fn add(&self, n: u64) {
        self.tx.send(CounterMsg::Add(n)).await.expect("actor stopped");
    }

    /// "Ask" pattern: send a oneshot sender, await the reply.
    pub async fn get(&self) -> u64 {
        let (reply, rx) = oneshot::channel();
        self.tx.send(CounterMsg::Get { reply }).await.expect("actor stopped");
        rx.await.expect("actor dropped the reply")
    }
}

// ---------------------------------------------------------------------------
// 3. Milestone M9 core: an async key-value server over TCP.
//
// Line protocol, one command per line, one response line per command:
//   SET <key> <value>  ->  OK
//   GET <key>          ->  VALUE <value>   or   NOT_FOUND
//   RM <key>           ->  OK              or   NOT_FOUND
//   anything else      ->  ERR unknown command
// ---------------------------------------------------------------------------

pub type Store = Arc<Mutex<HashMap<String, String>>>;

/// Executes one command against the store and returns the response line
/// (without the trailing newline).
pub async fn execute(store: &Store, line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut map = store.lock().await;
    match words.as_slice() {
        ["SET", k, v] => {
            map.insert(k.to_string(), v.to_string());
            "OK".into()
        }
        ["GET", k] => map.get(*k).map_or_else(|| "NOT_FOUND".into(), |v| format!("VALUE {v}")),
        ["RM", k] => map.remove(*k).map_or_else(|| "NOT_FOUND".into(), |_| "OK".into()),
        _ => "ERR unknown command".into(),
    }
}

/// Serves one client until it disconnects: read lines with
/// `BufReader::new(stream).lines()` (split the stream first with
/// `stream.into_split()` so you can read and write), `execute` each,
/// write the response plus `\n`.
pub async fn handle_client(stream: TcpStream, store: Store) -> std::io::Result<()> {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    while let Some(line) = lines.next_line().await? {
        let response = execute(&store, &line).await;
        write.write_all(response.as_bytes()).await?;
        write.write_all(b"\n").await?;
    }
    Ok(())
}

/// Accepts connections forever, spawning one task per client, all sharing
/// one store.
pub async fn serve(listener: TcpListener, store: Store) -> std::io::Result<()> {
    loop {
        let (stream, _addr) = listener.accept().await?;
        let store = store.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, store).await {
                eprintln!("client error: {e}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    #[tokio::test]
    async fn fetches_concurrently() {
        let start = Instant::now();
        let got = fetch_all(&[("a", 200), ("b", 100), ("c", 200)]).await;
        assert_eq!(got, vec!["a: ok", "b: ok", "c: ok"]);
        assert!(start.elapsed() < Duration::from_millis(400), "took {:?}", start.elapsed());
    }

    #[tokio::test]
    async fn timeouts() {
        assert_eq!(fetch_with_timeout("x", 10, Duration::from_millis(200)).await.as_deref(), Some("x: ok"));
        assert_eq!(fetch_with_timeout("x", 500, Duration::from_millis(50)).await, None);
    }

    #[tokio::test]
    async fn races() {
        assert_eq!(race(("slow", 300), ("fast", 10)).await, "fast: ok");
        let start = Instant::now();
        race(("a", 20), ("b", 1000)).await;
        assert!(start.elapsed() < Duration::from_millis(500), "the loser must be cancelled, not awaited");
    }

    #[tokio::test]
    async fn limits_concurrency() {
        let in_flight = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let urls: Vec<(String, u64)> = (0..10).map(|i| (format!("u{i}"), 30)).collect();
        let refs: Vec<(&str, u64)> = urls.iter().map(|(u, d)| (u.as_str(), *d)).collect();
        let got = fetch_limited(&refs, 3, in_flight.clone(), peak.clone()).await;
        assert_eq!(got.len(), 10);
        assert_eq!(got[7], "u7: ok");
        assert!(peak.load(Ordering::SeqCst) <= 3, "peak was {}", peak.load(Ordering::SeqCst));
        assert!(peak.load(Ordering::SeqCst) >= 2, "no concurrency at all");
    }

    #[tokio::test]
    async fn counter_actor() {
        let counter = CounterHandle::spawn();
        let mut tasks = JoinSet::new();
        for i in 1..=10 {
            let c = counter.clone();
            tasks.spawn(async move { c.add(i).await });
        }
        while tasks.join_next().await.is_some() {}
        assert_eq!(counter.get().await, 55);
    }

    #[tokio::test]
    async fn execute_commands() {
        let store: Store = Default::default();
        assert_eq!(execute(&store, "SET a 1").await, "OK");
        assert_eq!(execute(&store, "GET a").await, "VALUE 1");
        assert_eq!(execute(&store, "RM a").await, "OK");
        assert_eq!(execute(&store, "GET a").await, "NOT_FOUND");
        assert_eq!(execute(&store, "RM a").await, "NOT_FOUND");
        assert_eq!(execute(&store, "FLY away").await, "ERR unknown command");
    }

    #[tokio::test]
    async fn tcp_server_end_to_end() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(serve(listener, Default::default()));

        async fn session(addr: std::net::SocketAddr, cmds: &[&str]) -> Vec<String> {
            let stream = TcpStream::connect(addr).await.unwrap();
            let (r, mut w) = stream.into_split();
            let mut lines = BufReader::new(r).lines();
            let mut out = Vec::new();
            for c in cmds {
                w.write_all(format!("{c}\n").as_bytes()).await.unwrap();
                out.push(lines.next_line().await.unwrap().unwrap());
            }
            out
        }

        assert_eq!(session(addr, &["SET k v", "GET k"]).await, vec!["OK", "VALUE v"]);
        // a second client sees the first one's data
        assert_eq!(session(addr, &["GET k", "RM k", "GET k"]).await, vec!["VALUE v", "OK", "NOT_FOUND"]);
    }
}
