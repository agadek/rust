//! Worked example 03: everything you can put in a pattern.
//!
//! Run it:   cargo run -p step02_enums_and_pattern_matching --example ex03_patterns

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

fn handle(msg: &Message) -> String {
    match msg {
        Message::Quit => "quit".into(),
        // destructure struct-like variants by field name; rename with `x: col`
        Message::Move { x: 0, y } => format!("vertical move by {y}"),
        Message::Move { x: col, y: 0 } => format!("horizontal move by {col}"),
        Message::Move { x, y } => format!("move to {x},{y}"),
        // guards, like Scala's `case Write(s) if s.isEmpty =>`
        Message::Write(s) if s.is_empty() => "empty write".into(),
        Message::Write(s) => format!("write {s:?}"),
        // `|` alternatives
        Message::Color(0, 0, 0) | Message::Color(255, 255, 255) => "black or white".into(),
        // `@` binds the whole value while also testing it (Scala: `n @ ...`)
        Message::Color(r @ 200..=255, _, _) => format!("very red ({r})"),
        Message::Color(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
    }
}

fn main() {
    let msgs = [
        Message::Quit,
        Message::Move { x: 0, y: 5 },
        Message::Move { x: 3, y: 0 },
        Message::Move { x: 1, y: 2 },
        Message::Write(String::new()),
        Message::Write("hi".into()),
        Message::Color(250, 0, 0),
        Message::Color(0, 0, 0),
        Message::Color(18, 52, 86),
    ];
    for m in &msgs {
        println!("{m:?} -> {}", handle(m));
    }

    // `if let`: match one pattern, ignore the rest (Scala: `opt.foreach` / partial match)
    let config_port: Option<u16> = Some(8080);
    if let Some(port) = config_port {
        println!("listening on {port}");
    }

    // `let else`: destructure or bail out. Great for early returns.
    fn first_word_len(s: &str) -> usize {
        let Some(word) = s.split_whitespace().next() else {
            return 0;
        };
        word.len()
    }
    println!("{} {}", first_word_len("hello world"), first_word_len("   "));

    // `matches!` turns a pattern into a bool.
    let is_move = |m: &Message| matches!(m, Message::Move { .. });
    println!("moves: {}", msgs.iter().filter(|m| is_move(m)).count());

    // Patterns work in `let`, function parameters and `for` too.
    let (a, (b, c)) = (1, (2, 3));
    let points = [(0, 0), (3, 4)];
    for &(x, y) in &points {
        println!("({x}, {y}) is {} from origin", ((x * x + y * y) as f64).sqrt());
    }
    println!("{a}{b}{c}");
}
