//! Implementation exercises for step 05: `Result`, `?`, custom error types,
//! `From` conversions, `thiserror` and `anyhow`, and milestone M3.

use anyhow::Context;
use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;
use std::ops::Deref;
use std::path::Path;
// ---------------------------------------------------------------------------
// 1. Collecting Results (Scala: `traverse` / `sequence`).
// ---------------------------------------------------------------------------

/// Parses every string as `i64` and sums them. The first failure wins.
/// One line is enough: `collect::<Result<Vec<_>, _>>()` or `.sum()` directly
/// on an iterator of `Result`s.
pub fn sum_all(xs: &[&str]) -> Result<i64, ParseIntError> {
    let z = xs.iter().map(|s| s.trim().parse::<i64>()).collect::<Result<Vec<_>, _>>()?;
    Ok(z.iter().sum())
}

/// Alternative to `sum_all`.
///
/// Better: `Sum` is implemented for `Result<i64, E>`, so `.sum()` stops at the
/// first `Err` by itself. There's no intermediate `Vec` (no allocation) and no
/// `?` + `Ok(..)` re-wrapping.
pub fn sum_all_alt(xs: &[&str]) -> Result<i64, ParseIntError> {
    xs.iter().map(|s| s.trim().parse::<i64>()).sum()
}

// ---------------------------------------------------------------------------
// 2. A hand-written error type, the long way (so you know what thiserror does).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub workers: u8,
    pub debug: bool,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// A non-empty, non-comment line without `=`. Line numbers start at 1.
    BadLine { line_no: usize },
    /// A required key never appeared.
    Missing(&'static str),
    /// A numeric field didn't parse.
    BadNumber { key: String, source: ParseIntError },
    /// `debug` must be `true` or `false`.
    BadBool { value: String },
}

/// Messages (the tests check them):
/// - `line 3: expected key=value`
/// - `missing key: port`
/// - `invalid number for workers: <the ParseIntError's message>`
/// - `invalid bool: yes`
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::BadLine { line_no } => write!(f, "line {}: expected key=value", line_no),
            ConfigError::Missing(key) => write!(f, "missing key: {}", key),
            ConfigError::BadNumber { key, source } => write!(f, "invalid number for {}: {}", key, source),
            ConfigError::BadBool { value } => write!(f, "invalid bool: {}", value),
        }
    }
}

/// Implement `source()` so callers can walk the error chain: return the
/// inner `ParseIntError` for `BadNumber`, `None` otherwise.
impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Parses a config file:
///
/// ```text
/// # comment
/// host = example.com
/// port = 8080
/// workers = 4      (optional, default 1)
/// debug = false    (optional, default false)
/// ```
///
/// `host` and `port` are required. Unknown keys are ignored. Blank lines and
/// lines starting with `#` are skipped. Keys and values are trimmed.
///
/// Hint: parse into `Option`s first, then use `ok_or(ConfigError::Missing(..))?`.
/// For numbers, `map_err(|source| ConfigError::BadNumber { key: .., source })?`.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    fn read_line(text: &str, line_number: usize) -> Result<(&str, &str), ConfigError> {
        let z: Vec<&str> = text.split("=").collect();
        println!("{:?}", z);
        match z.as_slice() {
            [key, value] if !value.is_empty() => Ok(((*key).trim(), (*value).trim())),
            e => Err(ConfigError::BadLine { line_no: line_number }),
        }
    }

    let splited = text
        .split('\n')
        .enumerate()
        .filter(|(s, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(index, line)| read_line(line, index + 1))
        .collect::<Result<Vec<_>, _>>()?;

    fn lookup<'a>(pairs: &[(&str, &'a str)], key: &str) -> Option<&'a str> {
        pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    let host = lookup(&splited, "host").ok_or(ConfigError::Missing("host"))?;
    let port = lookup(&splited, "port").ok_or(ConfigError::Missing("port"))?;
    let port = port.parse::<u16>().map_err(|source| ConfigError::BadNumber { key: "port".into(), source })?;
    let x = "42".parse::<u8>().ok();
    let workers = lookup(&splited, "workers");
    let workers = workers.map_or_else(
        || Ok(1),
        |m| m.parse::<u8>().map_err(|e| ConfigError::BadNumber { key: "workers".into(), source: e }),
    )?;
    let debug = lookup(&splited, "debug");
    let debug =
        debug.map_or_else(|| Ok(false), |m| m.parse::<bool>().map_err(|e| ConfigError::BadBool { value: m.into() }))?;
    Ok(Config { host: host.to_string(), port: port, workers: workers, debug: debug })
}

/// Alternative to `parse_config`.
///
/// What's better than your version:
/// - `split_once('=')` splits at the first `=` only and returns an `Option`, so
///   `ok_or(BadLine)?` replaces the `Vec` + slice pattern. `host = a=b` gives the
///   value `a=b` instead of `BadLine`, and `key=` (empty value) isn't a `BadLine`.
/// - `lines()` instead of `split('\n')` also handles `\r\n` files.
/// - Trimming before the blank/comment check skips lines of only spaces and
///   indented `#` comments (yours reports them as `BadLine`).
/// - One pass with `match key` into `Option`s instead of a `Vec` of pairs plus a
///   linear `lookup` per key.
/// - `opt.map(parse).transpose()?.unwrap_or(default)` is the idiomatic
///   "missing → default, present but bad → error" (your `map_or_else` is correct,
///   just less common). `transpose` is cats' `sequence`: `Option<Result<T, E>>`
///   to `Result<Option<T>, E>`.
/// - A small generic `number` helper builds `BadNumber` once for both `port` and
///   `workers`, and field init shorthand (`Config { host, port, .. }`) keeps
///   clippy quiet.
/// - No leftover `println!` or unused `let x`.
///
/// One behaviour difference: if a key appears twice, the last one wins here
/// (yours takes the first).
pub fn parse_config_alt(text: &str) -> Result<Config, ConfigError> {
    fn number<T>(key: &str, value: &str) -> Result<T, ConfigError>
    where
        T: std::str::FromStr<Err = ParseIntError>,
    {
        value.parse().map_err(|source| ConfigError::BadNumber { key: key.to_string(), source })
    }

    let (mut host, mut port, mut workers, mut debug) = (None, None, None, None);

    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(ConfigError::BadLine { line_no: i + 1 })?;
        let value = value.trim();
        match key.trim() {
            "host" => host = Some(value),
            "port" => port = Some(value),
            "workers" => workers = Some(value),
            "debug" => debug = Some(value),
            _ => {} // unknown keys are ignored
        }
    }

    let host = host.ok_or(ConfigError::Missing("host"))?.to_string();
    let port = number("port", port.ok_or(ConfigError::Missing("port"))?)?;
    let workers = workers.map(|v| number("workers", v)).transpose()?.unwrap_or(1);
    let debug = debug
        .map(|v| v.parse::<bool>().map_err(|_| ConfigError::BadBool { value: v.to_string() }))
        .transpose()?
        .unwrap_or(false);
    Ok(Config { host, port, workers, debug })
}

// ---------------------------------------------------------------------------
// 3. Milestone M3: the kvs error type, the short way, with `thiserror`.
// ---------------------------------------------------------------------------

/// Compare this with the hand-written `ConfigError` above: thiserror generates
/// `Display` from `#[error("...")]`, `Error::source` and `From` from `#[from]`.
/// Your job is the methods on `KvStore` below.
#[derive(Debug, thiserror::Error)]
pub enum KvsError {
    #[error("key not found: {0}")]
    KeyNotFound(String),
    #[error("unknown command: {0}")]
    UnknownCommand(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// The crate-wide alias. In your own `kvs` crate, name it plain `Result<T>`
/// (as `std::io::Result` does); here it would clash with the other exercises.
pub type KvsResult<T> = std::result::Result<T, KvsError>;

#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    /// Like a real `get`, but missing keys are an error.
    pub fn get_required(&self, key: &str) -> KvsResult<&str> {
        match self.map.get(key).ok_or(KvsError::KeyNotFound(key.into())) {
            Ok(value) => Ok(value),
            Err(err) => Err(err),
        }
    }

    /// Applies one command line: `set k v` or `rm k`. Anything else is
    /// `UnknownCommand(line)`. Removing a missing key is `KeyNotFound`.
    pub fn apply(&mut self, line: &str) -> KvsResult<()> {
        let splited: Vec<&str> = line.split_whitespace().collect::<Vec<_>>();
        match splited.as_slice() {
            ["set", key, value] => {
                self.map.insert(key.to_string(), value.to_string());
                Ok(())
            }
            ["rm", key] => {
                self.map.remove(<&str>::deref(key)).map(|_| Ok(())).unwrap_or(Err(KvsError::KeyNotFound((*key).into())))
            }
            [] => Ok(()),
            _ => Err(KvsError::UnknownCommand(line.into())),
        }
    }

    /// Reads a file of command lines and applies them all, stopping at the
    /// first error. `std::fs::read_to_string(path)?` converts `io::Error`
    /// into `KvsError::Io` automatically thanks to `#[from]`.
    pub fn load(path: &Path) -> KvsResult<KvStore> {
        let mut kv = KvStore::default();
        let text = std::fs::read_to_string(path)?;
        let _ = text.lines().try_for_each(|line| kv.apply(line));
        KvsResult::Ok(kv)
    }

    /// Alternative to `get_required`.
    ///
    /// Better: your `match` maps `Ok(v)` to `Ok(v)` and `Err(e)` to `Err(e)`, so
    /// it does nothing and can go. `map(String::as_str)` turns `&String` into
    /// `&str` explicitly, and `ok_or_else` builds the error (a `String`
    /// allocation) only when the key is missing. `ok_or(..)` allocates on every
    /// call, hits included.
    pub fn get_required_alt(&self, key: &str) -> KvsResult<&str> {
        self.map.get(key).map(String::as_str).ok_or_else(|| KvsError::KeyNotFound(key.to_string()))
    }

    /// Alternative to `apply`.
    ///
    /// Better, in the `rm` arm only (the rest matches yours):
    /// - `key` is a `&&str` there, and `*key` is all `remove` needs. No
    ///   `<&str>::deref(key)` or `use std::ops::Deref`.
    /// - `.map(|_| ()).ok_or_else(..)` turns `Option<String>` into
    ///   `Result<(), _>` directly. Your `.map(|_| Ok(())).unwrap_or(Err(..))`
    ///   builds a `Result` inside an `Option` and allocates the error even on success.
    pub fn apply_alt(&mut self, line: &str) -> KvsResult<()> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["set", key, value] => {
                self.map.insert(key.to_string(), value.to_string());
                Ok(())
            }
            ["rm", key] => self.map.remove(*key).map(|_| ()).ok_or_else(|| KvsError::KeyNotFound(key.to_string())),
            [] => Ok(()),
            _ => Err(KvsError::UnknownCommand(line.to_string())),
        }
    }

    /// Alternative to `load`.
    ///
    /// Better: this one is a real fix. `let _ = ..try_for_each(..)` throws the
    /// error away, so your `load` returns `Ok` even when a line fails (see the
    /// `load_stops_at_first_error` test). Putting `?` on `try_for_each` returns the
    /// first error, as the doc comment asks. Rule of thumb: `let _ =` on a
    /// `Result` is "I'm ignoring this failure on purpose", so treat it as a red flag.
    /// A plain `for line in text.lines() { kv.apply_alt(line)?; }` works too.
    pub fn load_alt(path: &Path) -> KvsResult<KvStore> {
        let text = std::fs::read_to_string(path)?;
        let mut kv = KvStore::default();
        text.lines().try_for_each(|line| kv.apply_alt(line))?;
        Ok(kv)
    }
}

// ---------------------------------------------------------------------------
// 4. Applications: anyhow + context.
// ---------------------------------------------------------------------------

/// Reads a config file and returns its port. Errors must carry context:
/// reading failures say `reading config <path>`, and parse failures say
/// `parsing config <path>`. Use `anyhow::Context`:
/// `std::fs::read_to_string(path).with_context(|| format!(..))?`.
pub fn port_from_file(path: &Path) -> anyhow::Result<u16> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading config {}", path.display()))?;
    let cfg = parse_config(&text).with_context(|| format!("parsing config {}", path.display()))?;
    Ok(cfg.port)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    fn temp_file(name: &str, content: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("step05_{}_{name}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn sums() {
        assert_eq!(sum_all(&["1", " 2", "3 "]), Ok(6));
        assert!(sum_all(&["1", "two"]).is_err());
        assert_eq!(sum_all(&[]), Ok(0));
    }

    #[test]
    fn parses_full_config() {
        let text = "# demo\nhost = example.com\n\nport=8080\nworkers = 4\ndebug = true\ncolor = blue\n";
        let cfg = parse_config(text).unwrap();
        assert_eq!(cfg, Config { host: "example.com".into(), port: 8080, workers: 4, debug: true });
    }

    #[test]
    fn config_defaults() {
        let cfg = parse_config("host=a\nport=1").unwrap();
        assert_eq!((cfg.workers, cfg.debug), (1, false));
    }

    #[test]
    fn config_errors() {
        assert_eq!(parse_config("host=a\nport=1\noops"), Err(ConfigError::BadLine { line_no: 3 }));
        assert_eq!(parse_config("host=a"), Err(ConfigError::Missing("port")));
        assert_eq!(parse_config("port=1"), Err(ConfigError::Missing("host")));
        assert_eq!(parse_config("host=a\nport=1\ndebug=yes"), Err(ConfigError::BadBool { value: "yes".into() }));
        let err = parse_config("host=a\nport=1\nworkers=999").unwrap_err();
        assert!(matches!(err, ConfigError::BadNumber { ref key, .. } if key == "workers"));
    }

    #[test]
    fn config_error_messages() {
        assert_eq!(ConfigError::BadLine { line_no: 3 }.to_string(), "line 3: expected key=value");
        assert_eq!(ConfigError::Missing("port").to_string(), "missing key: port");
        assert_eq!(ConfigError::BadBool { value: "yes".into() }.to_string(), "invalid bool: yes");
        let err = parse_config("host=a\nport=x").unwrap_err();
        assert_eq!(err.to_string(), "invalid number for port: invalid digit found in string");
        assert!(err.source().is_some());
        assert!(ConfigError::Missing("x").source().is_none());
    }

    #[test]
    fn kvs_errors() {
        let mut kv = KvStore::default();
        kv.apply("set a 1").unwrap();
        assert_eq!(kv.get_required("a").unwrap(), "1");
        assert!(matches!(kv.get_required("b"), Err(KvsError::KeyNotFound(k)) if k == "b"));
        assert!(matches!(kv.apply("rm b"), Err(KvsError::KeyNotFound(_))));
        let err = kv.apply("drop a").unwrap_err();
        assert_eq!(err.to_string(), "unknown command: drop a");
        kv.apply("rm a").unwrap();
        assert!(kv.get_required("a").is_err());
    }

    #[test]
    fn kvs_load() {
        let path = temp_file("cmds", "set a 1\nset b 2\n\nrm a\n");
        let kv = KvStore::load(&path).unwrap();
        assert_eq!(kv.get_required("b").unwrap(), "2");
        assert!(kv.get_required("a").is_err());
        let missing = KvStore::load(Path::new("/definitely/not/here"));
        assert!(matches!(missing, Err(KvsError::Io(_))));
    }

    #[test]
    fn anyhow_context() {
        let good = temp_file("good.conf", "host=a\nport=9000");
        assert_eq!(port_from_file(&good).unwrap(), 9000);

        let bad = temp_file("bad.conf", "host=a");
        let err = port_from_file(&bad).unwrap_err();
        println!("{:?}", bad);
        println!("{:?}", err);
        println!("{:?}", err.to_string());
        println!("{:?}", err.root_cause().to_string());
        assert!(err.to_string().starts_with("parsing config"), "{err}");
        assert_eq!(err.root_cause().to_string(), "missing key: port");

        let err = port_from_file(Path::new("/nope.conf")).unwrap_err();
        assert_eq!(err.to_string(), "reading config /nope.conf");
    }

    // ---- Tests for the `_alt` versions: the same checks as above, plus the
    // ---- cases where the two versions behave differently.

    #[test]
    fn sums_alt() {
        assert_eq!(sum_all_alt(&["1", " 2", "3 "]), Ok(6));
        assert!(sum_all_alt(&["1", "two"]).is_err());
        assert_eq!(sum_all_alt(&[]), Ok(0));
    }

    #[test]
    fn parse_config_alt_matches_original() {
        let full = "# demo\nhost = example.com\n\nport=8080\nworkers = 4\ndebug = true\ncolor = blue\n";
        assert_eq!(parse_config_alt(full), parse_config(full));
        for text in [
            "host=a\nport=1",
            "host=a\nport=1\noops",
            "host=a",
            "port=1",
            "host=a\nport=1\ndebug=yes",
            "host=a\nport=x",
        ] {
            assert_eq!(parse_config_alt(text), parse_config(text), "{text:?}");
        }
        let err = parse_config_alt("host=a\nport=1\nworkers=999").unwrap_err();
        assert!(matches!(err, ConfigError::BadNumber { ref key, .. } if key == "workers"));
        assert!(err.source().is_some());
    }

    #[test]
    fn parse_config_alt_differences() {
        // A value containing '=': yours says BadLine, split_once keeps "a=b".
        assert_eq!(parse_config("host=a=b\nport=1"), Err(ConfigError::BadLine { line_no: 1 }));
        assert_eq!(parse_config_alt("host=a=b\nport=1").unwrap().host, "a=b");
        // A line of only spaces and an indented comment: yours says BadLine, alt skips them.
        assert_eq!(parse_config("host=a\n   \nport=1"), Err(ConfigError::BadLine { line_no: 2 }));
        assert!(parse_config_alt("host=a\n   \n  # note\nport=1").is_ok());
        // Windows line endings work in both, because both trim the value.
        assert_eq!(parse_config_alt("host=a\r\nport=1\r\n").unwrap().port, 1);
    }

    #[test]
    fn kvs_errors_alt() {
        let mut kv = KvStore::default();
        kv.apply_alt("set a 1").unwrap();
        assert_eq!(kv.get_required_alt("a").unwrap(), "1");
        assert!(matches!(kv.get_required_alt("b"), Err(KvsError::KeyNotFound(k)) if k == "b"));
        assert!(matches!(kv.apply_alt("rm b"), Err(KvsError::KeyNotFound(_))));
        assert_eq!(kv.apply_alt("drop a").unwrap_err().to_string(), "unknown command: drop a");
        kv.apply_alt("rm a").unwrap();
        assert!(kv.get_required_alt("a").is_err());
    }

    #[test]
    fn kvs_load_alt() {
        let path = temp_file("cmds_alt", "set a 1\nset b 2\n\nrm a\n");
        let kv = KvStore::load_alt(&path).unwrap();
        assert_eq!(kv.get_required_alt("b").unwrap(), "2");
        assert!(kv.get_required_alt("a").is_err());
        assert!(matches!(KvStore::load_alt(Path::new("/definitely/not/here")), Err(KvsError::Io(_))));
    }

    #[test]
    fn load_stops_at_first_error() {
        let path = temp_file("cmds_bad", "set a 1\ndrop a\nset b 2\n");
        // Yours: the error from `drop a` is discarded and you get Ok.
        assert!(KvStore::load(&path).is_ok());
        // Alt: the first error comes back.
        assert!(matches!(KvStore::load_alt(&path), Err(KvsError::UnknownCommand(l)) if l == "drop a"));
    }
}
