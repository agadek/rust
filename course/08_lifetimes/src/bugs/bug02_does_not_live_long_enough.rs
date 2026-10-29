//! Bug 02: error[E0597]: `lowered` does not live long enough.
//!
//! `Words<'a>` borrows the string it iterates over. Each `lowered` string is
//! dropped at the end of its loop iteration, but the `Words` borrowing it is
//! kept in a Vec beyond that. In Scala the GC would keep the string alive.
//! Here, either finish using the borrow inside the iteration, or keep the
//! owned strings alive somewhere for longer.

pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(s: &'a str) -> Self {
        Words { rest: s }
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

/// Counts the occurrences of `needle` (case-insensitive) across all lines.
pub fn count_word(lines: &[&str], needle: &str) -> usize {
    let mut iterators = Vec::new();
    for line in lines {
        let lowered = line.to_lowercase();
        iterators.push(Words::new(&lowered));
    }
    iterators.into_iter().flatten().filter(|w| *w == needle).count()
}

#[test]
fn counts() {
    assert_eq!(count_word(&["The cat", "the THE end"], "the"), 3);
}
