//! Worked example 03: the standard collections, with Scala equivalents.
//!
//! Run it:   cargo run -p step07_iterators_and_closures --example ex03_collections
//!
//! | Scala (mutable)        | Rust                | Notes                         |
//! |------------------------|---------------------|-------------------------------|
//! | `ArrayBuffer`          | `Vec<T>`            | the default; use it 90% of the time |
//! | `ArrayDeque` / `Queue` | `VecDeque<T>`       | ring buffer                   |
//! | `HashMap`              | `HashMap<K, V>`     | iteration order is random     |
//! | `TreeMap`              | `BTreeMap<K, V>`    | sorted keys                   |
//! | `HashSet` / `TreeSet`  | `HashSet` / `BTreeSet` |                            |
//! | `PriorityQueue`        | `BinaryHeap<T>`     | max-heap                      |
//!
//! There are no persistent immutable collections in std (see the `im` crate).
//! Immutability is controlled by `mut` on the binding instead.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    // Vec
    let mut v: Vec<i32> = Vec::with_capacity(4);
    v.extend([5, 3, 8]);
    v.push(1);
    v.insert(0, 42);
    v.retain(|x| *x != 3);
    v.sort_unstable();
    println!("vec {v:?}, contains 8? {}, position of 8: {:?}", v.contains(&8), v.iter().position(|x| *x == 8));
    let last = v.pop();
    println!("popped {last:?}, first {:?}", v.first());

    // HashMap and the entry API
    let mut stock: HashMap<&str, u32> = HashMap::new();
    stock.insert("apple", 3);
    *stock.entry("apple").or_insert(0) += 2;
    stock.entry("pear").or_insert(7);
    stock.entry("plum").and_modify(|n| *n += 1).or_insert(1);
    if let Some(n) = stock.get_mut("pear") {
        *n -= 1;
    }
    let mut items: Vec<_> = stock.iter().collect();
    items.sort();
    println!("stock {items:?}, apples={}", stock["apple"]); // [] panics if missing; get() doesn't

    // BTreeMap: sorted keys, range queries
    let mut scores = BTreeMap::new();
    for (name, s) in [("eve", 70), ("bob", 90), ("ann", 85)] {
        scores.insert(name, s);
    }
    println!("sorted: {scores:?}");
    println!("from 'b': {:?}", scores.range("b"..).collect::<Vec<_>>());
    println!("first: {:?}", scores.first_key_value());

    // Sets
    let a: HashSet<i32> = [1, 2, 3].into();
    let b: HashSet<i32> = [2, 3, 4].into();
    let mut inter: Vec<_> = a.intersection(&b).collect();
    inter.sort();
    println!("intersection {inter:?}, is 1 in a? {}", a.contains(&1));

    // VecDeque as a queue
    let mut q = VecDeque::from([1, 2]);
    q.push_back(3);
    q.push_front(0);
    println!("queue {q:?}, pop_front {:?}", q.pop_front());

    // BinaryHeap: max-heap; wrap in Reverse for a min-heap
    let mut heap = BinaryHeap::new();
    for x in [5, 1, 8, 3] {
        heap.push(Reverse(x));
    }
    let smallest_two: Vec<i32> = (0..2).filter_map(|_| heap.pop().map(|Reverse(x)| x)).collect();
    println!("two smallest {smallest_two:?}");
}
