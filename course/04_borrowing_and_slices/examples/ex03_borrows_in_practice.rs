//! Worked example 03: patterns that keep the borrow checker happy.
//!
//! Run it:   cargo run -p step04_borrowing_and_slices --example ex03_borrows_in_practice

use std::collections::HashMap;

#[derive(Debug, Default)]
struct Inventory {
    items: HashMap<String, u32>,
}

impl Inventory {
    // &self: read-only, can be called while other readers exist
    fn count(&self, name: &str) -> u32 {
        self.items.get(name).copied().unwrap_or(0)
    }

    // &mut self: exclusive access for the duration of the call
    fn add(&mut self, name: &str, n: u32) {
        // The entry API does "get or insert, then update" with ONE lookup and
        // without fighting the borrow checker (no get-then-insert).
        *self.items.entry(name.to_string()).or_insert(0) += n;
    }

    // Returning a reference into self ties the result to the borrow of self.
    fn most_stocked(&self) -> Option<(&str, u32)> {
        self.items.iter().max_by_key(|(_, n)| **n).map(|(k, n)| (k.as_str(), *n))
    }
}

fn main() {
    let mut inv = Inventory::default();
    inv.add("apple", 3);
    inv.add("pear", 5);
    inv.add("apple", 4);
    println!("apples: {}", inv.count("apple"));

    // Pattern 1: finish reading before you start writing.
    // let best = inv.most_stocked();      // borrows `inv` immutably...
    // inv.add("plum", 1);                 // ERROR: ...while we try to mutate
    // println!("{best:?}");
    // Fix: copy out what you need (here: an owned String) so the borrow ends.
    let best_name = inv.most_stocked().map(|(name, _)| name.to_string());
    inv.add("plum", 1);
    println!("best was {best_name:?}");

    // Pattern 2: compute, then mutate. Don't mutate a collection while iterating it.
    let mut v = vec![1, 2, 3];
    let to_add: Vec<i32> = v.iter().map(|x| x * 10).collect();
    v.extend(to_add);
    println!("{v:?}");
    // ...or use the methods designed for in-place edits:
    v.retain(|x| x % 2 == 1);
    println!("{v:?}");

    // Pattern 3: index-based updates when you need two elements.
    let mut scores = vec![5, 9, 2];
    scores.swap(0, 2);
    let (a, b) = scores.split_at_mut(1);
    a[0] += b[0];
    println!("{scores:?}");

    // Pattern 4: borrow individual fields, not the whole struct.
    struct Game {
        players: Vec<String>,
        log: Vec<String>,
    }
    let mut g = Game { players: vec!["ann".into(), "bob".into()], log: vec![] };
    for p in &g.players {
        g.log.push(format!("{p} joined")); // OK: different fields, disjoint borrows
    }
    println!("{:?}", g.log);
    // Note: this only works with direct field access. Calling a `&mut self`
    // method inside the loop would borrow *all* of `g` and fail.
}
