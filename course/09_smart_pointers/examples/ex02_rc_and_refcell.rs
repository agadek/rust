//! Worked example 02: shared ownership (`Rc`) and interior mutability (`RefCell`).
//!
//! Run it:   cargo run -p step09_smart_pointers --example ex02_rc_and_refcell
//!
//! | Need                                  | Type              |
//! |---------------------------------------|-------------------|
//! | several owners, one thread            | `Rc<T>`           |
//! | several owners, many threads          | `Arc<T>` (step 11)|
//! | mutate through `&` (Copy values)      | `Cell<T>`         |
//! | mutate through `&` (any value)        | `RefCell<T>`      |
//! | shared AND mutable, one thread        | `Rc<RefCell<T>>`  |
//! | back-pointer that doesn't keep alive  | `Weak<T>`         |
//!
//! These are the closest thing to "normal JVM references", and they cost
//! something (counters, runtime checks). Reach for them when ownership is
//! genuinely shared, not to dodge the borrow checker.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Config {
    name: String,
}

#[derive(Debug)]
struct Service {
    config: Rc<Config>, // several services share one config
}

#[derive(Debug)]
struct TreeNode {
    value: i32,
    parent: RefCell<Weak<TreeNode>>,      // doesn't keep the parent alive
    children: RefCell<Vec<Rc<TreeNode>>>, // owns the children
}

fn main() {
    // --- Rc: shared, read-only ownership --------------------------------------
    let cfg = Rc::new(Config { name: "prod".into() });
    let a = Service { config: Rc::clone(&cfg) }; // clones the pointer, bumps the count
    let b = Service { config: Rc::clone(&cfg) };
    println!("{} {} count={}", a.config.name, b.config.name, Rc::strong_count(&cfg));
    drop(a);
    println!("after drop(a): count={}", Rc::strong_count(&cfg));
    // cfg.name = "x".into(); // ERROR: Rc gives shared (&) access only

    // --- Cell: swap Copy values in and out through & ---------------------------
    let hits = Cell::new(0);
    let record = || hits.set(hits.get() + 1); // closure only needs &hits
    record();
    record();
    println!("hits = {}", hits.get());

    // --- RefCell: runtime-checked borrow rules ---------------------------------
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other_handle = Rc::clone(&shared);
    other_handle.borrow_mut().push(3); // mutable borrow via a shared handle
    println!("{:?}", shared.borrow());
    {
        let r1 = shared.borrow();
        let r2 = shared.borrow(); // many readers: fine
        println!("{} {}", r1.len(), r2.len());
        // let w = shared.borrow_mut(); // would PANIC: already borrowed
        println!("try_borrow_mut while reading: {:?}", shared.try_borrow_mut().is_err());
    }

    // --- Weak: parent pointers without cycles ------------------------------------
    let leaf = Rc::new(TreeNode { value: 3, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]) });
    {
        let branch = Rc::new(TreeNode {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        let parent_value = leaf.parent.borrow().upgrade().map(|p| p.value);
        println!(
            "leaf {} parent = {parent_value:?}; branch strong={}, weak={}",
            leaf.value,
            Rc::strong_count(&branch),
            Rc::weak_count(&branch)
        );
        println!("branch has {} children", branch.children.borrow().len());
    } // branch dropped here: the Weak didn't keep it alive
    println!("after branch scope, parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
}
