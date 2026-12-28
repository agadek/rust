# Step 13: Macros

**Time:** 1 to 2 days · **Package:** `step13_macros`

## Goals

- Read and write `macro_rules!` macros: fragments, repetitions, multiple rules, recursion.
- Understand hygiene and the double-evaluation trap.
- Know what procedural macros (`derive`, attribute, function-like) are, and use `serde` derive fluently.
- Know when *not* to write a macro.

## Scala → Rust

| Scala | Rust | What it means |
|---|---|---|
| Scala 3 `inline` / quotes and splices | `macro_rules!`: hygienic pattern-matching on token trees | Matches the input tokens against patterns and pastes them into a template. Names created inside don't clash with the caller's (hygiene). |
| Scala 2 def macros, compiler plugins | procedural macros: a separate crate, `TokenStream` in and out (`syn` + `quote`) | A Rust function that runs inside the compiler, taking tokens and returning new tokens; it must live in a crate of its own. |
| circe `deriveCodec`, Magnolia | `#[derive(Serialize, Deserialize)]` (serde) | Generates serialization and deserialization code for your type at compile time; the format, such as JSON, comes from a separate crate. |
| `s"..."`, `f"..."` interpolators | `format!`, `println!`, `write!` (checked at compile time) | The format string is parsed at compile time, so a wrong number or type of arguments is a compile error. |
| `@main`, annotations | attribute macros like `#[tokio::main]`, `#[test]` | An attribute that rewrites the item it sits on; for example `#[tokio::main]` wraps `main` in a runtime. |
| by-name parameters evaluated twice | macro args pasted twice are evaluated twice (bug03) | A macro pastes the expression, not its value, so using an argument twice runs it twice. Bind it to a local with `let` first. |

## Read

1. The Book, chapter 20.5 ("Macros").
2. [The Little Book of Rust Macros](https://veykril.github.io/tlborm/): the reference for `macro_rules!`.
3. [serde.rs](https://serde.rs): "Attributes" and "Enum representations".
4. Rustlings: `macros`.
5. Optional, if you want proc macros: David Tolnay's [proc-macro workshop](https://github.com/dtolnay/proc-macro-workshop) (`derive(Builder)` project).

## Worked examples

| Example | What it shows |
|---|---|
| `ex01_macro_rules` | rules, fragments, `stringify!`, repetition, generating items, recursive counting, hygiene, built-in macros |
| `ex02_derive_and_serde` | serde attributes, enum representations, error messages, `serde_json::Value`/`json!` |
| `ex03_how_macros_expand` | what `vec!`, `println!`, `derive`, `assert_eq!`, `matches!` expand to; `cargo expand` |

## Exercises (implementation)

`src/exercises.rs`. Each macro stub accepts anything and expands to `todo!()`:

1. `hashmap!{ k => v, .. }` with trailing comma and empty form.
2. `max!(a, b, ..)`, recursive, each argument evaluated once.
3. `assert_approx!(a, b)` / `assert_approx!(a, b, eps)`.
4. `newtype!(Name, Inner)`: fill in the generated `Display` and `From`.
5. **Milestone M10:** `cmds![set "a" "1", get "a", rm "a"]`, a tiny DSL with an internal `@one` rule.
6. serde attributes on `ServiceConfig` to match a given JSON shape.

## Debugging

```bash
cargo test -p step13_macros --features bug01
```

| Bug | Symptom |
|---|---|
| `bug01_separator` | "no rules expected the token `,`" |
| `bug02_hygiene` | E0425: cannot find value `total` (hygiene) |
| `bug03_double_evaluation` | test fails: argument evaluated twice |

<details><summary>Hints</summary>

- **bug01:** `($($s:expr),* $(,)?)`.
- **bug02:** pass the variable name in: `($total:ident, $amount:expr)`.
- **bug03:** expand to a block: `{ let v = $x; v * v }` (note the double braces `{{ }}` in the rule).

</details>

## Done when

- Tests and all `bugNN` features are green; clippy is clean.
- **Milestone M10** (your `kvs` crate): serde for the log and wire format, and a test DSL macro.
