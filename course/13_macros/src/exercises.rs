//! Implementation exercises for step 13: declarative macros and serde derive.
//!
//! Each `macro_rules!` stub below accepts anything and expands to `todo!()`.
//! Replace it with real rules. Tip: `cargo expand` (install with
//! `cargo install cargo-expand`) shows what your macros expand to.

// The macros are only used by the tests below.
#![allow(unused_macros)]

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// 1. hashmap!{ "a" => 1, "b" => 2 }
//
// Builds a `std::collections::HashMap`. Support a trailing comma and the
// empty case `hashmap!{}`. Use the full path `::std::collections::HashMap`
// in the expansion so callers don't need an import.
// ---------------------------------------------------------------------------

macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)] // `hashmap!{}` never inserts
        let mut m = ::std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

// ---------------------------------------------------------------------------
// 2. max!(a, b, c, ...)
//
// One or more arguments. Recursive: `max!(x)` is `x`; `max!(x, rest...)` is
// the larger of `x` and `max!(rest...)`. Evaluate each argument once.
// ---------------------------------------------------------------------------

macro_rules! max {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a >= b { a } else { b }
    }};
}

// ---------------------------------------------------------------------------
// 3. assert_approx!(a, b) and assert_approx!(a, b, eps)
//
// Two rules: the two-argument form uses eps = 1e-9. On failure, panic with
// a message containing "not approximately equal" and both values.
// ---------------------------------------------------------------------------

macro_rules! assert_approx {
    ($a:expr, $b:expr) => {
        assert_approx!($a, $b, 1e-9)
    };
    ($a:expr, $b:expr, $eps:expr) => {{
        let (a, b, eps): (f64, f64, f64) = ($a, $b, $eps);
        if (a - b).abs() > eps {
            panic!("{} and {} are not approximately equal (eps {})", a, b, eps);
        }
    }};
}

// ---------------------------------------------------------------------------
// 4. newtype!(Name, Inner)
//
// Generates a newtype with derives, `Display` (shows the inner value) and
// `From<Inner>`. The skeleton is given; fill in the two method bodies.
// ---------------------------------------------------------------------------

macro_rules! newtype {
    ($name:ident, $inner:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub $inner);

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl ::std::convert::From<$inner> for $name {
            fn from(v: $inner) -> Self {
                $name(v)
            }
        }
    };
}

newtype!(UserId, u64);
newtype!(OrderId, u64);

// ---------------------------------------------------------------------------
// 5. Milestone M10: a command DSL.
//
//   cmds![ set "a" "1", get "a", rm "a" ]
//
// expands to a `Vec<Command>`. Use an internal rule (`@one`) to translate a
// single command, and a top-level rule that repeats over comma-separated
// commands. Matching `set`/`get`/`rm` as literal tokens in the pattern is
// how a macro_rules! DSL defines keywords.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    Get { key: String },
    Set { key: String, value: String },
    Remove { key: String },
}

macro_rules! cmds {
    (@one set $k:literal $v:literal) => {
        Command::Set { key: $k.to_string(), value: $v.to_string() }
    };
    (@one get $k:literal) => {
        Command::Get { key: $k.to_string() }
    };
    (@one rm $k:literal) => {
        Command::Remove { key: $k.to_string() }
    };
    [$($verb:ident $($arg:literal)+),* $(,)?] => {
        vec![$( cmds!(@one $verb $($arg)+) ),*]
    };
}

// ---------------------------------------------------------------------------
// 6. serde derive: make the JSON shape match a given API.
//
// The API sends:   {"serviceName": "kvs", "port": 4000, "tags": ["a"]}
// - field names are camelCase on the wire
// - `tags` may be missing (then empty)
// - `debug_token` is never sent or expected (skip it entirely)
// - `owner` is omitted from output when it's None
//
// Add serde attributes (`#[serde(rename_all = ..)]`, `#[serde(default)]`,
// `#[serde(skip)]`, `#[serde(skip_serializing_if = "Option::is_none")]`)
// until the tests pass.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceConfig {
    pub service_name: String,
    pub port: u16,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip)]
    pub debug_token: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn hashmap_macro() {
        let m: HashMap<&str, i32> = hashmap! { "a" => 1, "b" => 2, };
        assert_eq!(m.len(), 2);
        assert_eq!(m["b"], 2);
        let empty: HashMap<String, u8> = hashmap! {};
        assert!(empty.is_empty());
    }

    #[test]
    fn max_macro() {
        let one: i32 = max!(7);
        let many: i32 = max!(3, 9, 2, 8);
        let floats: f64 = max!(1.5, -2.0);
        assert_eq!((one, many, floats), (7, 9, 1.5));
        let mut calls = 0;
        let mut f = || {
            calls += 1;
            calls
        };
        let r: i32 = max!(f(), 0);
        assert_eq!((r, calls), (1, 1), "each argument must be evaluated once");
    }

    #[test]
    fn approx_passes() {
        assert_approx!(0.1 + 0.2, 0.3);
        assert_approx!(1.0, 1.05, 0.1);
    }

    #[test]
    #[should_panic(expected = "not approximately equal")]
    fn approx_fails() {
        assert_approx!(1.0, 2.0);
    }

    #[test]
    fn newtypes() {
        let u: UserId = 42.into();
        assert_eq!(u.to_string(), "42");
        assert_eq!(u, UserId(42));
        let o = OrderId::from(7);
        assert!(OrderId(1) < o);
        // let wrong: UserId = o; // doesn't compile: distinct types, same representation
    }

    #[test]
    fn command_dsl() {
        let script: Vec<Command> = cmds![set "a" "1", get "a", rm "a"];
        assert_eq!(
            script,
            vec![
                Command::Set { key: "a".into(), value: "1".into() },
                Command::Get { key: "a".into() },
                Command::Remove { key: "a".into() },
            ]
        );
    }

    #[test]
    fn serde_shape() {
        let json = r#"{"serviceName": "kvs", "port": 4000}"#;
        let cfg: ServiceConfig = serde_json::from_str(json).expect("must parse camelCase, tags optional");
        assert_eq!(cfg.service_name, "kvs");
        assert!(cfg.tags.is_empty());

        let mut cfg = cfg;
        cfg.debug_token = Some("secret".into());
        let out = serde_json::to_string(&cfg).unwrap();
        assert_eq!(out, r#"{"serviceName":"kvs","port":4000,"tags":[]}"#);

        cfg.owner = Some("ada".into());
        let v: serde_json::Value = serde_json::to_value(&cfg).unwrap();
        assert_eq!(v["owner"], "ada");
    }

    #[test]
    fn commands_round_trip_as_json() {
        let c = Command::Set { key: "k".into(), value: "v".into() };
        let s = serde_json::to_string(&c).unwrap();
        assert_eq!(s, r#"{"Set":{"key":"k","value":"v"}}"#);
        assert_eq!(serde_json::from_str::<Command>(&s).unwrap(), c);
    }
}
