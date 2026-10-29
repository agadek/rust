//! Implementation exercises for step 08: lifetime annotations, structs that
//! borrow, zero-copy parsing (milestone M6), and `Cow`.
//!
//! The signatures are given. Your job is the bodies, and to understand why
//! each signature says what it says.

use std::borrow::Cow;

// ---------------------------------------------------------------------------
// 1. Reading annotations.
//
// Before implementing each function, delete its lifetime annotations, read
// the compiler error (E0106), and put them back. Then ask: what would break
// for the caller if the annotations were different?
// ---------------------------------------------------------------------------

/// Returns the longer of two strings (the first on ties).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

/// Returns the first word in `words` longer than `min_len` characters.
/// The result borrows from the strings, not from the slice that holds them:
/// note `&[&'a str] -> Option<&'a str>`. The caller may drop the Vec and keep
/// the result.
pub fn first_longer_than<'a>(words: &[&'a str], min_len: usize) -> Option<&'a str> {
    words.iter().copied().find(|w| w.chars().count() > min_len)
}

/// Splits `key=value` into trimmed parts. No annotations needed: with one
/// input reference, elision gives every output its lifetime.
pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

// ---------------------------------------------------------------------------
// 2. A zero-copy tokenizer: a struct that borrows its input.
// ---------------------------------------------------------------------------

/// Splits an expression into tokens: runs of alphanumeric chars are one
/// token, each other non-whitespace char is its own token, whitespace is
/// skipped. `"x1 + foo*(2)"` → `["x1", "+", "foo", "*", "(", "2", ")"]`.
///
/// Every token is a slice of the input: no allocation at all.
pub struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Tokenizer { rest: input }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    // The items live as long as the *input*, not as long as the tokenizer.
    // That's what lets you collect tokens and drop the tokenizer.
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.rest = self.rest.trim_start();
        let first = self.rest.chars().next()?;
        let end = if first.is_alphanumeric() {
            self.rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(self.rest.len())
        } else {
            first.len_utf8()
        };
        let (token, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some(token)
    }
}

// ---------------------------------------------------------------------------
// 3. Two independent lifetimes.
// ---------------------------------------------------------------------------

/// Holds a borrowed keyword list (lifetime `'k`). `highlight` borrows a text
/// with a *different* lifetime `'t`, and its result borrows only from the text.
pub struct Highlighter<'k> {
    keywords: &'k [&'k str],
}

impl<'k> Highlighter<'k> {
    pub fn new(keywords: &'k [&'k str]) -> Self {
        Highlighter { keywords }
    }

    /// Splits `text` on whitespace and marks keywords:
    /// `"let x = 5"` with keywords `["let"]` → `[("let", true), ("x", false), ("=", false), ("5", false)]`.
    pub fn highlight<'t>(&self, text: &'t str) -> Vec<(&'t str, bool)> {
        text.split_whitespace().map(|w| (w, self.keywords.contains(&w))).collect()
    }
}

// ---------------------------------------------------------------------------
// 4. Milestone M6: borrowed commands, converted to owned only when stored.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandRef<'a> {
    Get { key: &'a str },
    Set { key: &'a str, value: &'a str },
    Remove { key: &'a str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Get { key: String },
    Set { key: String, value: String },
    Remove { key: String },
}

/// Parses `get k`, `set k v`, `rm k` without allocating. The value of `set`
/// is everything after the key, trimmed, and may contain spaces.
/// `'_` means "the lifetime of the input"; elision fills it in.
pub fn parse_ref(line: &str) -> Option<CommandRef<'_>> {
    let line = line.trim();
    let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest = rest.trim();
    match verb {
        "get" if !rest.is_empty() && !rest.contains(char::is_whitespace) => Some(CommandRef::Get { key: rest }),
        "rm" if !rest.is_empty() && !rest.contains(char::is_whitespace) => Some(CommandRef::Remove { key: rest }),
        "set" => {
            let (key, value) = rest.split_once(char::is_whitespace)?;
            Some(CommandRef::Set { key, value: value.trim() })
        }
        _ => None,
    }
}

impl CommandRef<'_> {
    /// Copies the borrowed parts into an owned `Command`.
    pub fn to_owned_command(&self) -> Command {
        match *self {
            CommandRef::Get { key } => Command::Get { key: key.to_string() },
            CommandRef::Set { key, value } => Command::Set { key: key.to_string(), value: value.to_string() },
            CommandRef::Remove { key } => Command::Remove { key: key.to_string() },
        }
    }
}

// ---------------------------------------------------------------------------
// 5. Cow: borrow when you can, own when you must.
// ---------------------------------------------------------------------------

/// Collapses runs of whitespace into a single space and trims the ends.
/// If the input is already normalized, return it *borrowed* (no allocation):
/// `Cow::Borrowed(s)`; otherwise build a new `String`: `Cow::Owned(..)`.
pub fn normalize_whitespace(s: &str) -> Cow<'_, str> {
    let normalized = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized == s { Cow::Borrowed(s) } else { Cow::Owned(normalized) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_works() {
        let a = String::from("short");
        let result;
        {
            let b = String::from("much longer");
            result = longest(&a, &b).to_string();
        }
        assert_eq!(result, "much longer");
        assert_eq!(longest("ab", "cd"), "ab");
    }

    #[test]
    fn first_longer_outlives_the_vec() {
        let text = String::from("a bb ccc dddd");
        let found = {
            let words: Vec<&str> = text.split(' ').collect();
            first_longer_than(&words, 2)
        }; // `words` dropped here; `found` still points into `text`
        assert_eq!(found, Some("ccc"));
    }

    #[test]
    fn key_values() {
        assert_eq!(split_key_value(" port = 80 "), Some(("port", "80")));
        assert_eq!(split_key_value("nope"), None);
    }

    #[test]
    fn tokenizes_without_allocating() {
        let input = String::from("x1 + foo*(2)  ");
        let tokens: Vec<&str> = Tokenizer::new(&input).collect();
        assert_eq!(tokens, vec!["x1", "+", "foo", "*", "(", "2", ")"]);
        let start = input.as_ptr() as usize;
        for t in &tokens {
            let p = t.as_ptr() as usize;
            assert!(p >= start && p < start + input.len(), "token {t:?} is not a slice of the input");
        }
        assert_eq!(Tokenizer::new("żółw→1").collect::<Vec<_>>(), vec!["żółw", "→", "1"]);
        assert_eq!(Tokenizer::new("   ").count(), 0);
    }

    #[test]
    fn highlights() {
        let kws = ["let", "fn"];
        let h = Highlighter::new(&kws);
        let out = {
            let text = String::from("let x = 5");
            h.highlight(&text).iter().map(|(w, k)| format!("{w}:{k}")).collect::<Vec<_>>()
        };
        assert_eq!(out, vec!["let:true", "x:false", "=:false", "5:false"]);
    }

    #[test]
    fn parses_borrowed_commands() {
        assert_eq!(parse_ref("get a"), Some(CommandRef::Get { key: "a" }));
        assert_eq!(parse_ref("set a  hello world "), Some(CommandRef::Set { key: "a", value: "hello world" }));
        assert_eq!(parse_ref("rm a"), Some(CommandRef::Remove { key: "a" }));
        assert_eq!(parse_ref("get"), None);
        assert_eq!(parse_ref("get a b"), None);
        assert_eq!(parse_ref("set a"), None);
        assert_eq!(parse_ref("nope x"), None);

        let owned = {
            let line = String::from("set k v");
            parse_ref(&line).unwrap().to_owned_command()
        };
        assert_eq!(owned, Command::Set { key: "k".into(), value: "v".into() });
    }

    #[test]
    fn cow() {
        let clean = "already clean";
        assert!(matches!(normalize_whitespace(clean), Cow::Borrowed(_)));
        let messy = "  too   many\tspaces ";
        let n = normalize_whitespace(messy);
        assert!(matches!(n, Cow::Owned(_)));
        assert_eq!(n, "too many spaces");
    }
}
