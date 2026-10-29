//! Worked example 01: Scala collection operations, translated.
//!
//! Run it:   cargo run -p step07_iterators_and_closures --example ex01_iterator_adapters
//!
//! Key difference: Rust iterators are LAZY, like Scala's `Iterator` / `.view`.
//! `v.iter().map(f)` does nothing until a consumer (`collect`, `sum`, `for`,
//! `count`, `fold`, ...) pulls values through. No intermediate collections
//! are allocated between steps.

// Some lines are deliberately spelled the long way to mirror Scala.
#![allow(clippy::unnecessary_fold, clippy::manual_contains)]

fn main() {
    let xs = vec![3, 1, 4, 1, 5, 9, 2, 6];

    // Scala                                   Rust
    // xs.map(_ * 2)                           xs.iter().map(|x| x * 2).collect::<Vec<_>>()
    let doubled: Vec<i32> = xs.iter().map(|x| x * 2).collect();
    // xs.filter(_ > 2)
    let big: Vec<&i32> = xs.iter().filter(|x| **x > 2).collect(); // note: Vec<&i32>
    let big_owned: Vec<i32> = xs.iter().filter(|x| **x > 2).copied().collect();
    // xs.collect { case x if x % 2 == 0 => x * 10 }
    let evens10: Vec<i32> = xs.iter().filter_map(|&x| (x % 2 == 0).then_some(x * 10)).collect();
    // xs.flatMap(x => List(x, x))
    let twice: Vec<i32> = xs.iter().flat_map(|&x| [x, x]).collect();
    // xs.foldLeft(0)(_ + _), xs.sum, xs.product, xs.max
    let sum: i32 = xs.iter().sum();
    let folded = xs.iter().fold(0, |acc, x| acc + x);
    let max = xs.iter().max(); // Option<&i32>: empty collections have no max
    // xs.zipWithIndex      (Rust puts the index first)
    let indexed: Vec<(usize, &i32)> = xs.iter().enumerate().collect();
    // xs.zip(ys)
    let pairs: Vec<(&i32, char)> = xs.iter().zip("abc".chars()).collect();
    // xs.take(3), drop(3), takeWhile, dropWhile
    let head3: Vec<_> = xs.iter().take(3).collect();
    let after: Vec<_> = xs.iter().skip_while(|x| **x < 5).collect();
    // xs.find(_ > 4), exists, forall, count
    let first_big = xs.iter().find(|x| **x > 4);
    let any_nine = xs.iter().any(|x| *x == 9);
    let all_pos = xs.iter().all(|x| *x > 0);
    let ones = xs.iter().filter(|x| **x == 1).count();
    // xs.mkString(", ")
    let joined = xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    // xs.sliding(2), grouped(3)    (on slices)
    let windows: Vec<&[i32]> = xs.windows(2).take(3).collect();
    let chunks: Vec<&[i32]> = xs.chunks(3).collect();
    // xs.sorted, distinct, reverse    (in place, on a Vec you own)
    let mut sorted = xs.clone();
    sorted.sort();
    sorted.dedup(); // removes *consecutive* duplicates, so sort first
    // xs.partition(_ % 2 == 0)
    let (even, odd): (Vec<i32>, Vec<i32>) = xs.iter().partition(|x| *x % 2 == 0);
    // xs.scanLeft(0)(_ + _)
    let running: Vec<i32> = xs
        .iter()
        .scan(0, |acc, x| {
            *acc += x;
            Some(*acc)
        })
        .collect();
    // xs.minBy(f), maxBy(f)
    let closest_to_5 = xs.iter().min_by_key(|x| (*x - 5).abs());
    // xs.reduce(_ max _)
    let reduced = xs.iter().copied().reduce(i32::max);

    println!("{doubled:?}\n{big:?} {big_owned:?}\n{evens10:?}\n{twice:?}");
    println!("sum={sum} folded={folded} max={max:?}");
    println!("{indexed:?}\n{pairs:?}\n{head3:?} {after:?}");
    println!("{first_big:?} {any_nine} {all_pos} {ones}");
    println!("{joined}\n{windows:?} {chunks:?}\n{sorted:?}");
    println!("{even:?} {odd:?}\n{running:?} {closest_to_5:?} {reduced:?}");

    // Laziness in action: this prints only for the elements actually needed.
    let found = (1..)
        .map(|n| {
            println!("  computing square of {n}");
            n * n
        })
        .find(|sq| *sq > 10);
    println!("first square > 10: {found:?}");

    // `collect` is driven by the target type: Vec, String, HashMap, HashSet,
    // Result<Vec<_>, _>, Option<Vec<_>>, ...
    let s: String = vec!['r', 'u', 's', 't'].into_iter().collect();
    let m: std::collections::HashMap<&str, usize> = ["a", "bb"].iter().map(|w| (*w, w.len())).collect();
    println!("{s} {m:?}");

    // iter() / iter_mut() / into_iter():  &T  /  &mut T  /  T
    let mut v = vec![1, 2, 3];
    v.iter_mut().for_each(|x| *x *= 100);
    let owned: Vec<String> = v.into_iter().map(|x| x.to_string()).collect(); // v consumed
    println!("{owned:?}");
}
