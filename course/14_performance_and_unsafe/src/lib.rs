//! # Step 14: Performance, unsafe and FFI
//!
//! Start with `README.md` in this folder. Then:
//!
//! - run the worked examples: `cargo run --release -p step14_performance_and_unsafe --example ex01_measuring`
//! - make the exercises pass: `cargo test -p step14_performance_and_unsafe`
//! - fix the bugs one by one: `cargo test -p step14_performance_and_unsafe --features bug01`
//! - run the benchmark: `cargo bench -p step14_performance_and_unsafe`

mod bugs;
pub mod exercises;

/// Test-only allocation counter, so tests can assert "this allocates at
/// most N times". It wraps the system allocator and counts per thread.
#[cfg(test)]
pub(crate) mod alloc_counter {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    thread_local! {
        static COUNT: Cell<usize> = const { Cell::new(0) };
    }

    pub struct Counting;

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
            // SAFETY: forwarding the caller's contract to the system allocator.
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: same as above.
            unsafe { System.dealloc(ptr, layout) }
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
            // SAFETY: same as above.
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    #[global_allocator]
    static GLOBAL: Counting = Counting;

    /// Runs `f` and returns its result plus the number of allocations and
    /// reallocations it made on this thread.
    pub fn count<R>(f: impl FnOnce() -> R) -> (R, usize) {
        let before = COUNT.with(Cell::get);
        let r = f();
        let after = COUNT.with(Cell::get);
        (r, after - before)
    }
}
