//! Worked example 01: what lifetime annotations mean.
//!
//! Run it:   cargo run -p step08_lifetimes --example ex01_lifetime_annotations
//!
//! A lifetime is the compiler's name for "the region of code where this
//! reference is valid". Annotations never change how long anything lives.
//! They only *describe relationships* between references, so the compiler
//! can check every caller and every implementation separately.
//!
//! The JVM has no equivalent because the GC keeps anything reachable alive.

// "The returned reference is valid as long as BOTH inputs are."
// Concretely: 'a becomes the shorter of the two lifetimes at each call site.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// The result only ever comes from `x`, so only `x` shares its lifetime.
// `y` gets its own (elided) lifetime. This is a *weaker* promise for us and
// a *stronger* guarantee for callers: `y` may die early.
fn first_or<'a>(x: &'a [i32], y: &[i32]) -> &'a [i32] {
    if !x.is_empty() || y.is_empty() { x } else { &x[..0] }
}

// Elision rules: you write annotations far less often than you'd think.
//   1. each elided input reference gets its own lifetime;
//   2. if there is exactly one input lifetime, outputs get it;
//   3. if there's `&self` / `&mut self`, outputs get self's lifetime.
fn first_char(s: &str) -> &str {
    // rule 2: means fn first_char<'a>(s: &'a str) -> &'a str
    &s[..s.chars().next().map_or(0, char::len_utf8)]
}

// A struct that holds a reference must name the lifetime: the struct can't
// outlive what it borrows.
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    // rule 3: the result borrows from self (so it's tied to 'a's container).
    fn first_word(&self) -> &str {
        self.part.split_whitespace().next().unwrap_or("")
    }

    // Explicit: the result lives as long as the *original text* ('a),
    // not just as long as this Excerpt. Callers can drop the Excerpt and
    // keep the result.
    fn part(&self) -> &'a str {
        self.part
    }
}

fn main() {
    let a = String::from("a long string");
    {
        let b = String::from("short");
        let r = longest(&a, &b);
        println!("longest: {r}"); // fine: used while both a and b live
    }

    // This would NOT compile: `r` might point into `b`, which dies first.
    // let r;
    // {
    //     let b = String::from("xyz");
    //     r = longest(&a, &b);
    // }
    // println!("{r}"); // ERROR E0597: `b` does not live long enough

    let kept;
    {
        let temp = vec![9, 9];
        kept = first_or(&[1, 2, 3], &temp);
    } // temp dropped, but `kept` doesn't borrow from it, per the signature
    println!("kept: {kept:?}");

    println!("first char: {}", first_char("żółw"));

    let novel = String::from("Call me Ishmael. Some years ago...");
    let sentence_end = novel.find('.').unwrap_or(novel.len());
    let part;
    {
        let ex = Excerpt { part: &novel[..sentence_end] };
        println!("{ex:?}, first word {:?}", ex.first_word());
        part = ex.part(); // outlives `ex`: thanks to the `&'a str` return type
    }
    println!("part still valid: {part}");
}
