//! Worked example 01: `Box<T>`, a single owner on the heap.
//!
//! Run it:   cargo run -p step09_smart_pointers --example ex01_box_and_recursion
//!
//! On the JVM every object is heap-allocated and accessed by pointer. In
//! Rust values live inline (on the stack or inside their owner) unless you
//! ask for the heap. `Box<T>` is the simplest way to ask: one owner, freed
//! when the box is dropped. You need it for:
//!   1. recursive types (their size must be finite),
//!   2. trait objects of unknown size (`Box<dyn Trait>`),
//!   3. moving a large value cheaply (only the pointer moves).

use std::mem::size_of;

// A Scala `sealed trait Json` translated. `Vec` and `String` already store
// their contents on the heap, so only direct recursion needs Box.
#[derive(Debug)]
enum Json {
    Null,
    Num(f64),
    Str(String),
    Arr(Vec<Json>), // Vec is already a pointer: no Box needed
    Obj(Vec<(String, Json)>),
    Tagged(String, Box<Json>), // direct recursion: Box needed
}

fn depth(j: &Json) -> usize {
    match j {
        Json::Arr(items) => 1 + items.iter().map(depth).max().unwrap_or(0),
        Json::Obj(fields) => 1 + fields.iter().map(|(_, v)| depth(v)).max().unwrap_or(0),
        Json::Tagged(_, inner) => 1 + depth(inner), // auto-deref: &Box<Json> -> &Json
        _ => 0,
    }
}

fn main() {
    let doc = Json::Obj(vec![
        ("name".into(), Json::Str("ferris".into())),
        ("tags".into(), Json::Arr(vec![Json::Num(1.0), Json::Null])),
        ("wrapped".into(), Json::Tagged("v1".into(), Box::new(Json::Arr(vec![Json::Arr(vec![])])))),
    ]);
    println!("depth = {}", depth(&doc));
    println!("{doc:?}");

    // Box is just a pointer: 8 bytes, whatever it points to.
    println!("size_of::<[u8; 1024]>() = {}", size_of::<[u8; 1024]>());
    println!("size_of::<Box<[u8; 1024]>>() = {}", size_of::<Box<[u8; 1024]>>());

    // Deref: use a Box like the value inside it.
    let b = Box::new(41);
    let n: i32 = *b + 1;
    println!("{n}");

    // Moving out of a box:
    let boxed_name = Box::new(String::from("moved out"));
    let name: String = *boxed_name; // Box is the only smart pointer that allows this
    println!("{name}");

    // Box<dyn Trait> for runtime polymorphism (seen in step 06):
    let printers: Vec<Box<dyn Fn() -> String>> = vec![Box::new(|| "one".into()), Box::new(|| "two".into())];
    for p in &printers {
        println!("{}", p());
    }
}
