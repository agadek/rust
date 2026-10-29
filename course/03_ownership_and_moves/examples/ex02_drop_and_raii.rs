//! Worked example 02: Drop and RAII: deterministic cleanup instead of GC.
//!
//! Run it:   cargo run -p step03_ownership_and_moves --example ex02_drop_and_raii
//!
//! Scala: `Using(resource) { r => .. }` or `try .. finally r.close()`.
//! Rust: the owner going out of scope *is* the `finally`. Files, sockets,
//! locks and database transactions all clean up this way.

struct Resource {
    name: String,
}

impl Resource {
    fn new(name: &str) -> Self {
        println!("  acquire {name}");
        Resource { name: name.to_string() }
    }
}

// `Drop` is Rust's destructor. You rarely implement it yourself; types like
// File, MutexGuard and Vec already do. You can never call `.drop()` directly.
impl Drop for Resource {
    fn drop(&mut self) {
        println!("  release {}", self.name);
    }
}

fn make_and_return() -> Resource {
    let temp = Resource::new("temp");
    let keep = Resource::new("keep");
    let _ = temp.name.len();
    keep // moved out to the caller; `temp` is dropped at the end of this fn
}

fn main() {
    println!("1. scope end drops in reverse declaration order:");
    {
        let _a = Resource::new("a");
        let _b = Resource::new("b");
    }

    println!("2. moving out of a function keeps the value alive:");
    let kept = make_and_return();
    println!("  still have {}", kept.name);

    println!("3. drop early with std::mem::drop (it just takes ownership):");
    let early = Resource::new("early");
    drop(early);
    println!("  after drop(early)");

    println!("4. `let _ = expr` drops immediately; `let _x = expr` does not:");
    let _ = Resource::new("underscore");
    let _named = Resource::new("named");
    println!("  end of main");

    println!("5. reassigning drops the old value:");
    let mut slot = Resource::new("old");
    println!("  slot is {}", slot.name);
    slot = Resource::new("new");
    println!("  slot is now {}", slot.name);

    // 6. Take a value out of a `&mut` place by swapping a replacement in.
    let mut v = vec![1, 2, 3];
    let taken = std::mem::take(&mut v); // v becomes Vec::default() (empty)
    println!("6. taken = {taken:?}, v = {v:?}");
    let mut opt = Some(String::from("x"));
    let inner = opt.take(); // opt becomes None
    println!("   inner = {inner:?}, opt = {opt:?}");
} // here: slot("new"), _named, kept are dropped, in that order
