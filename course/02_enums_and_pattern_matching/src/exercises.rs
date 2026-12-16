//! Implementation exercises for step 02: algebraic data types, `match`,
//! `Option`, and parsing into an enum (milestone M1 of the kvs project).

use std::fmt;
// ---------------------------------------------------------------------------
// 1. An expression language.
//
// Scala:
//   sealed trait Expr
//   case class Num(v: Double) extends Expr
//   case class Add(l: Expr, r: Expr) extends Expr
//   ...
// A recursive enum needs `Box` because Rust must know each type's size.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

// Small constructors so tests read nicely: add(num(1.0), var("x")).
pub fn num(v: f64) -> Expr {
    Expr::Num(v)
}
pub fn var(name: &str) -> Expr {
    Expr::Var(name.to_string())
}
pub fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}
pub fn add(l: Expr, r: Expr) -> Expr {
    Expr::Add(Box::new(l), Box::new(r))
}
pub fn mul(l: Expr, r: Expr) -> Expr {
    Expr::Mul(Box::new(l), Box::new(r))
}
pub fn div(l: Expr, r: Expr) -> Expr {
    Expr::Div(Box::new(l), Box::new(r))
}

/// Evaluates `e`, looking variables up with `env`.
/// Returns `None` for an unknown variable or a division by zero.
///
/// `env` is a function from name to value. `&dyn Fn` is explained in steps
/// 06 and 07; for now, call it like a function: `env(name)`.
/// The `?` operator works on `Option`: `let x = eval(l, env)?;` returns `None`
/// early, like a `for`-comprehension over `Option` in Scala.
pub fn eval(e: &Expr, env: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Var(name) => env(name),
        Expr::Neg(e) => eval(e, env).map(|v| -v),
        Expr::Add(l, r) => eval(l, env).and_then(|l| eval(r, env).map(|r| l + r)),
        Expr::Mul(l, r) => eval(l, env).and_then(|l| eval(r, env).map(|r| l * r)),
        Expr::Div(l, r) => {
            let up = eval(l, env)?;
            let down = eval(r, env)?;
            if down == 0f64 { None } else { Some(up / down) }
        }
    }
}

/// Applies these rewrite rules bottom-up (simplify children first):
///
/// - `x + 0`, `0 + x` → `x`
/// - `x * 1`, `1 * x` → `x`
/// - `x * 0`, `0 * x` → `0`
/// - `-(-x)` → `x`
/// - `Num op Num` → the computed `Num` (for `+` and `*` only)
///
/// Hint: match on the *simplified* children as a tuple, e.g.
/// `match (simplify(l), simplify(r)) { (Expr::Num(a), Expr::Num(b)) => .. }`.
/// For floats, compare in a guard rather than with a literal pattern:
/// `(x, Expr::Num(z)) if z == 0.0 => x`. Or-patterns (`p1 | p2`) can share a
/// guard as long as both sides bind the same names.
pub fn simplify(e: &Expr) -> Expr {
    match e {
        // Leaves: nothing to simplify.
        Expr::Num(_) | Expr::Var(_) => e.clone(),

        // -(-x) -> x. Simplify the child first, then look at what came back.
        Expr::Neg(inner) => match simplify(inner) {
            Expr::Neg(x) => *x,
            other => neg(other),
        },

        Expr::Add(l, r) => match (simplify(l), simplify(r)) {
            (Expr::Num(a), Expr::Num(b)) => Expr::Num(a + b),
            (x, Expr::Num(z)) | (Expr::Num(z), x) if z == 0.0 => x,
            (x, y) => add(x, y),
        },

        Expr::Mul(l, r) => match (simplify(l), simplify(r)) {
            (Expr::Num(a), Expr::Num(b)) => Expr::Num(a * b),
            (_, Expr::Num(z)) | (Expr::Num(z), _) if z == 0.0 => Expr::Num(0.0),
            (x, Expr::Num(o)) | (Expr::Num(o), x) if o == 1.0 => x,
            (x, y) => mul(x, y),
        },

        // No rules for division, but its children may still simplify.
        Expr::Div(l, r) => div(simplify(l), simplify(r)),
    }
}

/// Prints with full parentheses around every binary operation:
/// `add(num(1.0), mul(var("x"), num(2.0)))` → `(1 + (x * 2))`, `neg(var("y"))` → `-y`.
/// Numbers use `{}` formatting (so `2.0` prints as `2`).
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(v) => write!(f, "{}", v),
            Expr::Var(name) => write!(f, "{}", name),
            Expr::Neg(e) => write!(f, "-{}", e),
            Expr::Add(l, r) => write!(f, "({} + {})", l, r),
            Expr::Mul(l, r) => write!(f, "({} * {})", l, r),
            Expr::Div(l, r) => write!(f, "({} / {})", l, r),
        }
    }
}

// ---------------------------------------------------------------------------
// 2. A state machine: enums with data, and transitions as a `match` on a tuple.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Door {
    Open,
    Closed,
    Locked { code: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Open,
    Close,
    Lock(u32),
    Unlock(u32),
}

/// Applies `action` to `door`. Invalid transitions (opening a locked door,
/// unlocking with the wrong code, locking an open door, ...) leave the door
/// unchanged. `Unlock` with the right code gives `Closed`.
pub fn transition(door: Door, action: Action) -> Door {
    match (door, action) {
        (Door::Open, Action::Close) => Door::Closed,
        (Door::Closed, Action::Open) => Door::Open,
        (Door::Closed, Action::Lock(code)) => Door::Locked { code },
        (Door::Locked { code }, Action::Unlock(ucode)) if code == ucode => Door::Closed,
        (state, _) => state,
    }
}

// ---------------------------------------------------------------------------
// 3. Slice patterns.
// ---------------------------------------------------------------------------

/// Describes a slice using slice patterns (`[]`, `[x]`, `[first, .., last]`):
///
/// - `[]` → `"empty"`
/// - `[x]` → `"one: x"`
/// - `[a, b]` → `"two: a and b"`
/// - longer, first == last → `"many, same ends: first"`
/// - longer → `"many: first..last"`
pub fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "empty".to_string(),
        [x] => format!("one: {}", x),
        [x1, x2] => format!("two: {} and {}", x1, x2),
        [x1, .., x2] if x1 == x2 => format!("many, same ends: {}", x1),
        [x1, .., x2] => format!("many: {}..{}", x1, x2),
    }
}

// ---------------------------------------------------------------------------
// 4. Milestone M1: parse a kvs command.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Get { key: String },
    Set { key: String, value: String },
    Remove { key: String },
}

/// Parses `"get <key>"`, `"set <key> <value>"` and `"rm <key>"`.
/// The verb is case-insensitive; words are separated by any whitespace; any
/// other shape returns `None`. Values have no spaces.
///
/// Hint: collect `line.split_whitespace()` into a `Vec<&str>` and match on
/// `.as_slice()` with slice patterns; lower-case the verb with
/// `to_ascii_lowercase()` and match it with `.as_str()`.
pub fn parse(line: &str) -> Option<Command> {
    let iter = line.to_ascii_lowercase();
    let iter = iter.split_whitespace();
    let iter = iter.collect::<Vec<_>>();
    match iter.as_slice() {
        ["get", key] => Some(Command::Get { key: key.to_string() }),
        ["rm", key] => Some(Command::Remove { key: key.to_string() }),
        ["set", key, value] => Some(Command::Set { key: key.to_string(), value: value.to_string() }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(name: &str) -> Option<f64> {
        match name {
            "x" => Some(3.0),
            "y" => Some(-2.0),
            _ => None,
        }
    }

    #[test]
    fn evaluates() {
        assert_eq!(eval(&add(num(1.0), mul(var("x"), num(2.0))), &env), Some(7.0));
        assert_eq!(eval(&neg(var("y")), &env), Some(2.0));
        assert_eq!(eval(&div(num(1.0), num(4.0)), &env), Some(0.25));
    }

    #[test]
    fn eval_failures() {
        assert_eq!(eval(&var("nope"), &env), None);
        assert_eq!(eval(&div(num(1.0), add(var("x"), num(-3.0))), &env), None);
    }

    #[test]
    fn simplifies() {
        assert_eq!(simplify(&add(var("x"), num(0.0))), var("x"));
        assert_eq!(simplify(&mul(num(1.0), var("x"))), var("x"));
        assert_eq!(simplify(&mul(var("x"), num(0.0))), num(0.0));
        assert_eq!(simplify(&neg(neg(var("x")))), var("x"));
        assert_eq!(simplify(&add(num(2.0), mul(num(3.0), num(4.0)))), num(14.0));
        // nested: (x * (1 + 0)) -> x
        assert_eq!(simplify(&mul(var("x"), add(num(1.0), num(0.0)))), var("x"));
        assert_eq!(simplify(&add(var("x"), var("y"))), add(var("x"), var("y")));
    }

    #[test]
    fn displays() {
        assert_eq!(add(num(1.0), mul(var("x"), num(2.0))).to_string(), "(1 + (x * 2))");
        assert_eq!(neg(var("y")).to_string(), "-y");
        assert_eq!(div(num(1.5), var("z")).to_string(), "(1.5 / z)");
    }

    #[test]
    fn door_transitions() {
        let d = Door::Closed;
        let d = transition(d, Action::Lock(1234));
        assert_eq!(d, Door::Locked { code: 1234 });
        let d = transition(d, Action::Open);
        assert_eq!(d, Door::Locked { code: 1234 });
        let d = transition(d, Action::Unlock(1111));
        assert_eq!(d, Door::Locked { code: 1234 });
        let d = transition(d, Action::Unlock(1234));
        assert_eq!(d, Door::Closed);
        let d = transition(d, Action::Open);
        assert_eq!(d, Door::Open);
        assert_eq!(transition(Door::Open, Action::Lock(1)), Door::Open);
    }

    #[test]
    fn describes_slices() {
        assert_eq!(describe(&[]), "empty");
        assert_eq!(describe(&[7]), "one: 7");
        assert_eq!(describe(&[1, 2]), "two: 1 and 2");
        assert_eq!(describe(&[4, 5, 4]), "many, same ends: 4");
        assert_eq!(describe(&[1, 2, 3, 9]), "many: 1..9");
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse("get a"), Some(Command::Get { key: "a".into() }));
        assert_eq!(parse("  SET  a   42 "), Some(Command::Set { key: "a".into(), value: "42".into() }));
        assert_eq!(parse("rm a"), Some(Command::Remove { key: "a".into() }));
        assert_eq!(parse("get"), None);
        assert_eq!(parse("set a"), None);
        assert_eq!(parse("drop table"), None);
        assert_eq!(parse(""), None);
    }
}
