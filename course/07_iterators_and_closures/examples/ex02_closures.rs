//! Worked example 02: closures and the three Fn traits.
//!
//! Run it:   cargo run -p step07_iterators_and_closures --example ex02_closures
//!
//! A Scala function value `A => B` is an object with an `apply` method. A
//! Rust closure is an anonymous struct holding its captured variables, plus
//! an implementation of one or more of:
//!
//! - `Fn`     : can be called many times, only reads its captures (&self)
//! - `FnMut`  : can be called many times, mutates its captures (&mut self)
//! - `FnOnce` : can be called once, may consume its captures (self)
//!
//! Every Fn is also FnMut and FnOnce. The compiler picks the most permissive
//! trait the body allows. As a function parameter, ask for the *least*
//! demanding trait you need: FnOnce if you call it once, etc.

fn call_twice<F: Fn() -> String>(f: F) -> String {
    format!("{} {}", f(), f())
}

fn call_n_times<F: FnMut()>(mut f: F, n: usize) {
    for _ in 0..n {
        f();
    }
}

fn call_once<F: FnOnce() -> Vec<String>>(f: F) -> Vec<String> {
    f()
}

// Returning closures: `impl Fn` when there's one concrete closure type...
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // `move`: the closure takes ownership of `n` (a copy here)
}

// ...`Box<dyn Fn>` when different branches return different closures.
fn operation(name: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match name {
        "add" => Box::new(|a, b| a + b),
        "mul" => Box::new(|a, b| a * b),
        _ => Box::new(|_, _| 0),
    }
}

fn main() {
    // Capture by shared reference (Fn):
    let greeting = String::from("hi");
    let say = || greeting.clone();
    println!("{}", call_twice(say));
    println!("greeting is still ours: {greeting}");

    // Capture by mutable reference (FnMut):
    let mut counter = 0;
    call_n_times(|| counter += 1, 3);
    println!("counter = {counter}");

    // Capture by value and consume it (FnOnce):
    let names = vec![String::from("a"), String::from("b")];
    let consume = move || names; // moves `names` into the closure, returns it
    println!("{:?}", call_once(consume));
    // println!("{names:?}"); // ERROR: moved into the closure

    // `move` is required when the closure outlives the current scope:
    // returning it, storing it, or sending it to another thread (step 11).
    let add5 = adder(5);
    println!("{}", add5(10));
    println!("{} {}", operation("add")(2, 3), operation("mul")(2, 3));

    // Functions are values too: pass `fn` items where a closure is expected.
    fn square(x: i32) -> i32 {
        x * x
    }
    let squares: Vec<i32> = [1, 2, 3].into_iter().map(square).collect();
    println!("{squares:?}");
    // Methods too: `String::len`, `str::trim`, `Option::is_some`...
    let lens: Vec<usize> = ["a", "abc"].iter().map(|s| s.len()).collect();
    println!("{lens:?}");

    // Storing closures in a struct: generic (static) or boxed (dynamic).
    struct Cache<F: Fn(u64) -> u64> {
        compute: F,
        memo: std::collections::HashMap<u64, u64>,
    }
    impl<F: Fn(u64) -> u64> Cache<F> {
        fn get(&mut self, k: u64) -> u64 {
            *self.memo.entry(k).or_insert_with(|| (self.compute)(k))
        }
    }
    let mut c = Cache {
        compute: |k| {
            println!("  computing {k}");
            k * k
        },
        memo: Default::default(),
    };
    println!("{} {} {}", c.get(4), c.get(4), c.get(5));
}
