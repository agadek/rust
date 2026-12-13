//! Worked example 03: anyhow for applications, and when to panic.
//!
//! Run it:   cargo run -p step05_error_handling --example ex03_anyhow_and_panics
//!
//! Rule of thumb:
//! - **library code**: concrete error enums (thiserror), so callers can match.
//! - **application code** (main, CLI handlers): `anyhow::Result<T>`, which
//!   wraps any error and lets you attach context, like a stack of messages.
//! - **panic!**: a bug or a broken invariant, not an expected failure. It
//!   unwinds the thread. Don't use it for control flow (unlike exceptions).

use anyhow::{Context, Result, anyhow, bail, ensure};

fn read_port(path: &str) -> Result<u16> {
    let text = std::fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?;
    let port: u16 = text.trim().parse().context("port must be a number from 0 to 65535")?;
    ensure!(port >= 1024, "port {port} is privileged"); // early return with a message
    Ok(port)
}

fn pick_mode(name: &str) -> Result<&'static str> {
    match name {
        "fast" => Ok("FAST"),
        "safe" => Ok("SAFE"),
        other => bail!("unknown mode {other:?}"), // bail! = return Err(anyhow!(..))
    }
}

fn main() {
    let tmp = std::env::temp_dir().join("step05_port.txt");
    for content in ["8080", "80", "http"] {
        std::fs::write(&tmp, content).unwrap();
        match read_port(tmp.to_str().unwrap()) {
            Ok(p) => println!("port {p}"),
            // `{:#}` prints the whole context chain on one line
            Err(e) => println!("error: {e:#}"),
        }
    }
    if let Err(e) = read_port("/no/such/file") {
        // `{:?}` prints the chain on separate lines, like a stack of causes
        println!("debug format:\n{e:?}");
    }
    println!("{:?} {:?}", pick_mode("fast"), pick_mode("turbo").map_err(|e| e.to_string()));
    let custom = anyhow!("built from a string, code {}", 42);
    println!("{custom}");

    // unwrap / expect: acceptable when failure is a bug, in tests, and in
    // quick prototypes. `expect` documents *why* it can't fail.
    let n: u32 = "42".parse().expect("literal is a valid number");
    println!("{n}");

    // Panics can be caught (catch_unwind) but that's for FFI boundaries and
    // thread pools, not error handling. Here only to show the message.
    let result = std::panic::catch_unwind(|| {
        let v: Vec<i32> = Vec::new();
        v[0] // index out of bounds -> panic
    });
    println!("caught a panic: {}", result.is_err());
}
