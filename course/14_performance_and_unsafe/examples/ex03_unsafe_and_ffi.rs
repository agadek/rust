//! Worked example 03: what `unsafe` is, and calling C.
//!
//! Run it:   cargo run -p step14_performance_and_unsafe --example ex03_unsafe_and_ffi
//!
//! `unsafe` does NOT turn off the borrow checker or type checking. It
//! unlocks exactly five extra abilities:
//!   1. dereference a raw pointer (`*const T`, `*mut T`)
//!   2. call an `unsafe fn` (including foreign functions)
//!   3. access or modify a `static mut`
//!   4. implement an `unsafe trait` (e.g. `Send`/`Sync` by hand)
//!   5. access fields of a `union`
//!
//! Inside `unsafe { }` YOU promise the invariants the compiler can't check.
//! The idiom: keep unsafe blocks tiny, wrap them in a safe API, and document
//! each with a `// SAFETY:` comment. Most application code never needs it.

use std::ffi::{CStr, CString, c_char, c_int};

// Foreign functions from the C standard library (linked by default).
unsafe extern "C" {
    fn abs(x: c_int) -> c_int;
    fn atoi(s: *const c_char) -> c_int;
}

/// Safe wrapper: `CStr` guarantees a valid NUL-terminated string.
fn parse_with_c(s: &CStr) -> i32 {
    // SAFETY: `s.as_ptr()` is a valid NUL-terminated C string for the
    // duration of the call, and atoi doesn't retain the pointer.
    unsafe { atoi(s.as_ptr()) }
}

/// A safe function built on raw pointers: swap the first and last elements.
fn swap_ends<T>(xs: &mut [T]) {
    if xs.len() < 2 {
        return;
    }
    let p = xs.as_mut_ptr();
    // SAFETY: len >= 2, so index 0 and len-1 are distinct, in-bounds elements.
    unsafe { std::ptr::swap(p, p.add(xs.len() - 1)) };
}

fn main() {
    // Raw pointers can be created in safe code; only dereferencing is unsafe.
    let mut x = 10;
    let r = &mut x as *mut i32;
    // SAFETY: `r` comes from a live, exclusive reference to `x`.
    unsafe {
        *r += 1;
    }
    println!("x = {x}");

    // SAFETY: abs has no preconditions for this input.
    println!("abs(-5) = {}", unsafe { abs(-5) });
    let owned = CString::new("1234").expect("no interior NUL");
    println!("atoi = {}", parse_with_c(&owned));
    println!("atoi on a literal = {}", parse_with_c(c"-77"));

    let mut v = vec!['a', 'b', 'c'];
    swap_ends(&mut v);
    println!("{v:?}");

    // Tools that check unsafe code:
    // - Miri (`cargo +nightly miri test`) interprets your program and
    //   detects undefined behaviour: out-of-bounds, use-after-free, aliasing.
    // - clippy's `undocumented_unsafe_blocks` lint enforces SAFETY comments.
    //
    // For bigger FFI: `bindgen` generates Rust declarations from C headers,
    // `cbindgen` goes the other way, `cxx` handles C++, and `jni` / `PyO3`
    // let you call Rust from the JVM or Python.
}
