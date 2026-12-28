# Step 14: Performance, unsafe and FFI

**Time:** ongoing · **Package:** `step14_performance_and_unsafe`

## Goals

- Measure before optimizing: release builds, `black_box`, criterion, a profiler.
- Write allocation-aware code: borrow, pre-size, reuse buffers, `Cow`, no needless `clone`.
- Use const generics for fixed-size, allocation-free types.
- Know exactly what `unsafe` allows, write a safe API over it, and document `// SAFETY:` invariants.
- Call a C function through FFI.

## Scala → Rust

| JVM | Rust | What it means |
|---|---|---|
| JIT, warmup | ahead-of-time LLVM; no warmup, but always benchmark `--release` | Code is fully optimized at compile time, so it is fast from the first call, but debug builds are slow: always measure with `--release`. |
| JMH | criterion (`cargo bench`) | Runs a benchmark many times and reports statistics, and how much it changed since the last run. |
| async-profiler, JFR | `cargo flamegraph`, `samply`, `perf`, Instruments | Sampling profilers that show where the time goes; a flamegraph draws that as a chart. |
| cheap allocation + GC | each allocation is an allocator call; count them in hot paths | Allocation is not almost free as on the JVM; avoiding allocations in hot loops (reuse buffers, borrow instead of copy) often matters most. |
| boxed `Option`, boxed generics | zero-cost `Option` (niche optimization), monomorphized generics | `Option` of a reference or `Box` takes no extra space (the null value stands for `None`), and generics are compiled per type with no boxing. |
| `sun.misc.Unsafe`, JNI | `unsafe` blocks, `extern "C"`, `bindgen`, `jni` crate | `unsafe` allows a few extra operations, such as dereferencing raw pointers and calling C; you promise the rules hold where the compiler can't check them. |

## Read

1. [The Rust Performance Book](https://nnethercote.github.io/perf-book/) (short, practical).
2. The Book, chapter 20.1 ("Unsafe Rust").
3. [The Rustonomicon](https://doc.rust-lang.org/nomicon/): introduction and "Meet Safe and Unsafe" only, until you need more.
4. [criterion user guide](https://bheisler.github.io/criterion.rs/book/).
5. After this step: [Rust for Rustaceans](https://rust-for-rustaceans.com/) by Jon Gjengset, the best "second book".

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_measuring` | debug vs release, `black_box`, iterators as zero-cost abstraction, `Vec` vs `LinkedList` |
| `ex02_allocation_aware` | six habits that remove allocations, type sizes and the niche optimization |
| `ex03_unsafe_and_ffi` | the five unsafe superpowers, raw pointers, safe wrappers, calling `atoi`/`abs`, Miri |

Run the examples with `--release`. Benchmark: `cargo bench -p step14_performance_and_unsafe`.

## Exercises (implementation)

`src/exercises.rs`. Some tests **count heap allocations** (a counting global allocator in `src/lib.rs`):

1. `count_distinct_words` (≤ 1 allocation), `join_numbers` (exactly 1), `longest_line` (0).
2. `RingBuffer<T, N>` with const generics (0 allocations).
3. `my_split_at_mut` with raw pointers and a `// SAFETY:` comment.
4. `c_strlen` via FFI to C's `strlen`.

Then run the benchmark and compare your `count_distinct_words` with the naive version.

## Debugging

```bash
cargo test -p step14_performance_and_unsafe --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_unsafe_call` | E0133: call to unsafe function requires an unsafe block |
| `bug02_hidden_allocations` | test fails: a lookup allocates a `String` every time |
| `bug03_truncating_cast` | test fails: `as u8` silently truncates a length |

<details><summary>Hints</summary>

- **bug01:** wrap the call in `unsafe { }` with a `// SAFETY:` comment saying why `i` is in bounds.
- **bug02:** `known.contains_key(*w)`: `HashMap<String, _>` accepts `&str` keys.
- **bug03:** `u16::try_from(payload.len()).ok()?` and `to_be_bytes()`.

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- **Milestone M11** (your `kvs` crate): criterion benchmarks comparing your two engines, one profile, one measured improvement, numbers written down.
