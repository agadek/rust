//! Worked example 01: declarative macros with `macro_rules!`.
//!
//! Run it:   cargo run -p step13_macros --example ex01_macro_rules
//!
//! A `macro_rules!` macro pattern-matches on *tokens* (not values, not
//! types) and expands to new code before type checking. Think of `match`
//! over syntax. Scala 3's closest equivalent is `inline` + quotes/splices,
//! but macro_rules! is far simpler and used much more often in everyday Rust.
//!
//! Fragment specifiers (what `$x:___` can match):
//!   expr  ident  ty  pat  literal  block  stmt  path  tt (any single token tree)  item  lifetime  vis  meta
//! Repetitions:  $( ... ),*   (zero or more, comma-separated)
//!               $( ... );+   (one or more, semicolon-separated)
//!               $( ... )?    (optional)

// Teaching versions of std macros; clippy would point at the std ones.
#![allow(clippy::vec_init_then_push, clippy::manual_swap)]

// 1. The simplest macro: no arguments.
macro_rules! hello {
    () => {
        println!("hello from a macro")
    };
}

// 2. Multiple rules, tried top to bottom (like match arms).
macro_rules! describe {
    ($x:literal) => {
        format!("literal {}", $x)
    };
    ($x:ident) => {
        format!("variable `{}` = {:?}", stringify!($x), $x)
    };
    ($x:expr) => {
        format!("expression `{}` = {:?}", stringify!($x), $x)
    };
}

// 3. Repetition: a tiny `vec!` clone.
macro_rules! my_vec {
    () => { Vec::new() };
    ($($x:expr),+ $(,)?) => {{                // `{{ }}`: expand to a block expression
        let mut v = Vec::new();
        $( v.push($x); )+                     // repeat this statement per argument
        v
    }};
}

// 4. Generating items: a struct and an impl from one declaration.
macro_rules! point_type {
    ($name:ident { $($field:ident),+ }) => {
        #[derive(Debug, Default)]
        struct $name { $($field: f64),+ }

        impl $name {
            fn norm(&self) -> f64 {
                (0.0 $(+ self.$field * self.$field)+).sqrt()
            }
        }
    };
}
point_type!(Point3 { x, y, z });

// 5. Recursion: count arguments at compile time.
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

// 6. Hygiene: `tmp` inside the macro can't collide with the caller's `tmp`.
macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

fn main() {
    hello!();
    let answer = 42;
    println!("{}", describe!(7));
    println!("{}", describe!(answer));
    println!("{}", describe!(answer * 2 + 1));

    let v: Vec<i32> = my_vec![1, 2, 3,];
    let empty: Vec<i32> = my_vec![];
    println!("{v:?} {empty:?}");

    let p = Point3 { x: 1.0, y: 2.0, z: 2.0 };
    println!("{p:?} norm={}", p.norm());
    println!("{:?}", Point3::default());

    println!("count = {}", count!(a b c d));

    let tmp = "caller's tmp";
    let (mut l, mut r) = (1, 2);
    swap!(l, r);
    println!("l={l} r={r}, tmp is still {tmp:?}");

    // Built-in macros worth knowing:
    println!("{} {} {}", file!(), line!(), stringify!(1 + 1));
    let name = concat!("ste", "p13");
    println!("{name}");
    debug_assert!(l == 2, "only checked in debug builds");
    // todo!(), unimplemented!(), unreachable!(), matches!(), assert!(), write!(), format!(), dbg!()
}
