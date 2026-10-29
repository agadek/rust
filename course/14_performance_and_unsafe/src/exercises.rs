//! Implementation exercises for step 14: allocation-aware code, const
//! generics, a safe abstraction over `unsafe`, and FFI.
//!
//! Several tests count heap allocations (see `alloc_counter` in lib.rs), so
//! "works" isn't enough: it must also not allocate more than allowed.

use std::collections::HashSet;
use std::ffi::{CStr, c_char};
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. Allocation-aware code.
// ---------------------------------------------------------------------------

/// Number of distinct words (split on whitespace, case-sensitive).
/// Allowed: at most 1 allocation for 1000 words. Borrow the words
/// (`HashSet<&str>`) and size the set up front with `with_capacity`.
pub fn count_distinct_words(text: &str) -> usize {
    let mut seen: HashSet<&str> = HashSet::with_capacity(text.len() / 2 + 1);
    for w in text.split_whitespace() {
        seen.insert(w);
    }
    seen.len()
}

/// Joins numbers with commas: `[1, 20, 300]` → `"1,20,300"`.
/// Allowed: exactly 1 allocation. Compute the final length first (count each
/// number's digits), `String::with_capacity`, then `write!` into it.
/// (`xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")`
/// allocates n + 2 times.)
pub fn join_numbers(xs: &[u32]) -> String {
    let digits = |x: u32| x.checked_ilog10().unwrap_or(0) as usize + 1;
    let len = xs.iter().map(|&x| digits(x)).sum::<usize>() + xs.len().saturating_sub(1);
    let mut out = String::with_capacity(len);
    for (i, x) in xs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(out, "{x}").expect("writing to a String can't fail");
    }
    out
}

/// Returns the longest line of `text`, borrowed (zero allocations).
pub fn longest_line(text: &str) -> Option<&str> {
    text.lines().reduce(|best, l| if l.len() > best.len() { l } else { best })
}

// ---------------------------------------------------------------------------
// 2. Const generics: a fixed-size ring buffer that never allocates.
// ---------------------------------------------------------------------------

/// Keeps the last `N` values pushed. Storage is an inline array, so creating
/// and using it never touches the heap (`T: Copy + Default` keeps it simple).
pub struct RingBuffer<T: Copy + Default, const N: usize> {
    items: [T; N],
    start: usize,
    len: usize,
}

impl<T: Copy + Default, const N: usize> RingBuffer<T, N> {
    pub fn new() -> Self {
        RingBuffer { items: [T::default(); N], start: 0, len: 0 }
    }

    /// Adds a value, overwriting the oldest one when full.
    pub fn push(&mut self, value: T) {
        if N == 0 {
            return;
        }
        let end = (self.start + self.len) % N;
        self.items[end] = value;
        if self.len < N {
            self.len += 1;
        } else {
            self.start = (self.start + 1) % N;
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Oldest to newest, without allocating.
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        (0..self.len).map(move |i| self.items[(self.start + i) % N])
    }
}

impl<T: Copy + Default, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// 3. A safe API over unsafe code.
//
// `split_at_mut` can't be written with safe code: the borrow checker can't
// see that the two halves don't overlap. std implements it with raw
// pointers. Do the same: `xs.as_mut_ptr()`, `ptr.add(mid)`, and
// `std::slice::from_raw_parts_mut`. Check `mid <= len` first (panic
// otherwise), and write a `// SAFETY:` comment on the unsafe block.
// ---------------------------------------------------------------------------

pub fn my_split_at_mut(xs: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = xs.len();
    assert!(mid <= len, "mid {mid} out of bounds for length {len}");
    let ptr = xs.as_mut_ptr();
    // SAFETY: `mid <= len`, so both ranges are inside the original slice and
    // they don't overlap. The returned slices borrow `xs` mutably for their
    // whole lifetime, so nothing else can access the memory meanwhile.
    unsafe { (std::slice::from_raw_parts_mut(ptr, mid), std::slice::from_raw_parts_mut(ptr.add(mid), len - mid)) }
}

// ---------------------------------------------------------------------------
// 4. FFI: calling a C function.
//
// `strlen` from the C standard library is already linked into every Rust
// program on Linux and macOS. Declare it in an `unsafe extern "C"` block and
// call it from a safe wrapper. (Like JNI, minus the ceremony.)
// ---------------------------------------------------------------------------

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

/// Length of a C string, computed by C's `strlen`.
/// `CStr` guarantees a valid, NUL-terminated pointer, which is exactly
/// `strlen`'s precondition. Say so in a `// SAFETY:` comment.
pub fn c_strlen(s: &CStr) -> usize {
    // SAFETY: `CStr` guarantees `as_ptr` is valid and NUL-terminated for the
    // lifetime of `s`, which outlives this call.
    unsafe { strlen(s.as_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alloc_counter::count;

    #[test]
    fn distinct_words_allocate_once() {
        let text: String = (0..1000).map(|i| format!("w{} ", i % 300)).collect();
        let (n, allocs) = count(|| count_distinct_words(&text));
        assert_eq!(n, 300);
        assert!(allocs <= 1, "{allocs} allocations");
    }

    #[test]
    fn join_allocates_once() {
        let xs = [0, 1, 20, 300, 4000, u32::MAX];
        let (s, allocs) = count(|| join_numbers(&xs));
        assert_eq!(s, "0,1,20,300,4000,4294967295");
        assert_eq!(allocs, 1, "{allocs} allocations");
        assert_eq!(join_numbers(&[]), "");
    }

    #[test]
    fn longest_line_borrows() {
        let text = "short\nthe longest one\nmid size";
        let (l, allocs) = count(|| longest_line(text));
        assert_eq!(l, Some("the longest one"));
        assert_eq!(allocs, 0);
        assert_eq!(longest_line(""), None);
    }

    #[test]
    fn ring_buffer() {
        let ((), allocs) = count(|| {
            let mut rb: RingBuffer<u32, 3> = RingBuffer::new();
            assert!(rb.is_empty());
            for i in 1..=5 {
                rb.push(i);
            }
            assert_eq!(rb.len(), 3);
            let mut it = rb.iter();
            assert_eq!((it.next(), it.next(), it.next(), it.next()), (Some(3), Some(4), Some(5), None));
        });
        assert_eq!(allocs, 0);
        let mut small: RingBuffer<char, 2> = RingBuffer::default();
        small.push('a');
        assert_eq!(small.iter().collect::<String>(), "a");
    }

    #[test]
    fn split_at_mut_works() {
        let mut v = [1, 2, 3, 4, 5];
        let (a, b) = my_split_at_mut(&mut v, 2);
        a[0] = 10;
        b[0] = 30;
        assert_eq!((a.len(), b.len()), (2, 3));
        assert_eq!(v, [10, 2, 30, 4, 5]);
        let (a, b) = my_split_at_mut(&mut v, 5);
        assert_eq!((a.len(), b.len()), (5, 0));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn split_at_mut_checks_bounds() {
        my_split_at_mut(&mut [1, 2], 3);
    }

    #[test]
    fn ffi_strlen() {
        assert_eq!(c_strlen(c"hello"), 5);
        assert_eq!(c_strlen(c""), 0);
        assert_eq!(c_strlen(c"zażółć"), "zażółć".len());
    }
}
