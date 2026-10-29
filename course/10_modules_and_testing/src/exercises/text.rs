//! Text utilities, documented with doc tests. Doc tests are compiled and run
//! by `cargo test`, so your documentation can't silently go stale.

/// Turns a title into a URL slug: lower-case ASCII letters and digits, words
/// joined by single `-`, everything else dropped.
///
/// ```
/// use step10_modules_and_testing::exercises::text::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugify("  Rust   for Scala devs 2026 "), "rust-for-scala-devs-2026");
/// ```
pub fn slugify(title: &str) -> String {
    title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Greedy word wrap: packs words into lines of at most `width` characters
/// (a word longer than `width` gets a line of its own).
///
/// ```
/// use step10_modules_and_testing::exercises::text::wrap;
///
/// assert_eq!(wrap("the quick brown fox", 10), vec!["the quick", "brown fox"]);
/// assert_eq!(wrap("a verylongword b", 4), vec!["a", "verylongword", "b"]);
/// assert!(wrap("", 5).is_empty());
/// ```
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Truncates to at most `max_chars` characters, adding `…` if anything was
/// cut (the ellipsis counts towards the limit). Must not split a UTF-8 char.
///
/// Write the doc test for this function yourself, with at least one example
/// using a non-ASCII string. (No test checks this; `cargo test` will run it.)
pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = s.chars().take(keep).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 6), "hello…");
        assert_eq!(truncate("zażółć", 4), "zaż…");
    }
}
