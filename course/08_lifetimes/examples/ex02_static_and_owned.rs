//! Worked example 02: `'static`, `T: 'static`, and when to stop borrowing.
//!
//! Run it:   cargo run -p step08_lifetimes --example ex02_static_and_owned

use std::borrow::Cow;
use std::fmt::Debug;

// `&'static str`: a reference valid for the whole program. String literals
// are stored in the binary, so they have this type.
const GREETING: &str = "hello"; // consts and statics are implicitly 'static

// `T: 'static` is a BOUND, and a commonly misunderstood one. It means "T
// contains no borrowed data that could expire", NOT "T lives forever".
// `String`, `Vec<u8>`, `i32` are all 'static. `&'a str` is not (unless 'a is 'static).
// You'll meet this bound on `std::thread::spawn` and `tokio::spawn`.
fn keep_for_later<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    Box::new(value)
}

// When borrowing gets painful, own the data instead. This struct is easy to
// store, return, send to threads, put in a HashMap...
#[derive(Debug, Clone)]
struct OwnedRecord {
    name: String,
    tags: Vec<String>,
}

// ...while this one is cheaper to create but ties every user to `text`.
#[derive(Debug)]
struct BorrowedRecord<'a> {
    name: &'a str,
    tags: Vec<&'a str>,
}

fn parse_borrowed(line: &str) -> BorrowedRecord<'_> {
    let mut parts = line.split(',');
    BorrowedRecord { name: parts.next().unwrap_or(""), tags: parts.collect() }
}

impl BorrowedRecord<'_> {
    fn to_owned_record(&self) -> OwnedRecord {
        OwnedRecord { name: self.name.to_string(), tags: self.tags.iter().map(|t| t.to_string()).collect() }
    }
}

// Cow (clone-on-write): "borrowed if I could, owned if I had to".
fn escape_html(s: &str) -> Cow<'_, str> {
    if s.contains(['<', '>', '&']) {
        Cow::Owned(s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
    } else {
        Cow::Borrowed(s)
    }
}

fn main() {
    println!("{GREETING}");

    let owned = String::from("I am 'static as a type");
    let boxed = keep_for_later(owned); // fine: String owns its data
    println!("{boxed:?}");
    // let local = String::from("x");
    // keep_for_later(&local); // ERROR: `local` does not live long enough,
    //                         // because &String is not 'static

    let line = String::from("ferris,crab,rust");
    let rec = parse_borrowed(&line);
    println!("{rec:?}");
    let stored: OwnedRecord = rec.to_owned_record(); // detach from `line`
    drop(line);
    println!("{stored:?} (line is gone, stored is fine)");

    for s in ["plain text", "<b>bold</b>"] {
        match escape_html(s) {
            Cow::Borrowed(b) => println!("borrowed: {b}"),
            Cow::Owned(o) => println!("allocated: {o}"),
        }
    }

    // Rule of thumb for application code: own data in long-lived structs
    // (String, Vec), borrow in function parameters (&str, &[T]), and use
    // lifetimes in structs only for short-lived views like parsers/iterators.
}
