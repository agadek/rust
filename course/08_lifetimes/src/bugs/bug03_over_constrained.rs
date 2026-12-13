//! Bug 03: error[E0515]: cannot return value referencing local variable `key`.
//!
//! `get_or_default` compiles. Its *caller* `lookup_all` fails. The signature claims the
//! result may borrow from `key` as well as from `map` (they share `'a`), so
//! the result can't outlive the short-lived `key`. But the result never
//! comes from `key`. Lifetimes in a signature are a contract: promise only
//! what's true, and the caller gets more freedom.

use std::collections::HashMap;

pub fn get_or_default<'a>(map: &'a HashMap<String, String>, key: &'a str) -> &'a str {
    map.get(key).map(String::as_str).unwrap_or("<none>")
}

pub fn lookup_all<'m>(map: &'m HashMap<String, String>, ids: &[u32]) -> Vec<&'m str> {
    let mut out = Vec::new();
    for id in ids {
        let key = format!("user:{id}");
        out.push(get_or_default(map, &key));
    }
    out
}

#[test]
fn looks_up() {
    let mut m = HashMap::new();
    m.insert("user:1".to_string(), "ada".to_string());
    assert_eq!(lookup_all(&m, &[1, 2]), vec!["ada", "<none>"]);
}
