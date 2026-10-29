//! Worked example 02: slices, the borrowed view of a sequence.
//!
//! Run it:   cargo run -p step04_borrowing_and_slices --example ex02_slices
//!
//! `&[T]` is a (pointer, length) pair into someone else's contiguous memory:
//! a Vec, an array, or part of either. `&str` is the same thing for UTF-8.
//! Taking `&[T]` instead of `&Vec<T>` is like taking `Seq` instead of
//! `ArrayBuffer`: callers can pass more things.

fn sum(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

fn zero_out(xs: &mut [i32]) {
    for x in xs {
        *x = 0;
    }
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6];
    let arr = [10, 20, 30];

    // One function, many callers:
    println!("{} {} {}", sum(&v), sum(&arr), sum(&v[1..3]));

    // Range syntax for slicing:
    println!("{:?} {:?} {:?} {:?}", &v[..2], &v[4..], &v[1..=2], &v[..]);
    // Out-of-range slicing panics. For a non-panicking version use `get`:
    println!("{:?} {:?}", v.get(10), v.get(1..3));

    // Mutable slices let a function change part of a collection in place.
    let mut w = v.clone();
    zero_out(&mut w[2..4]);
    println!("{w:?}");

    // Two non-overlapping mutable views at once: split_at_mut.
    let (left, right) = w.split_at_mut(3);
    left[0] = right[0] * 100;
    println!("{w:?}");

    // Lots of useful slice methods: you'll use these instead of index loops.
    println!("windows: {:?}", v.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>());
    println!("chunks:  {:?}", v.chunks(4).collect::<Vec<_>>());
    println!("contains 3? {}  starts with [1,2]? {}", v.contains(&3), v.starts_with(&[1, 2]));
    println!("binary search 4: {:?}", v.binary_search(&4));
    if let [first, .., last] = v.as_slice() {
        println!("first {first}, last {last}");
    }
    if let Some((head, tail)) = v.split_first() {
        println!("head {head}, tail {tail:?}");
    }

    // String slices: byte ranges, must land on char boundaries.
    let s = "zażółć gęślą jaźń";
    let first_word = &s[..s.find(' ').unwrap_or(s.len())];
    println!("first word: {first_word} ({} bytes)", first_word.len());
    // &s[0..3] would panic here: byte 3 is inside 'ż'. Prefer char-aware
    // methods: split_whitespace, char_indices, find, strip_prefix...
    println!("{:?}", s.char_indices().nth(2));
}
