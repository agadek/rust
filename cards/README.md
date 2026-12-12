# Rust microlearning cards

Bite-sized cards, one idea each, about a minute per card. Each card has:

- **Idea**: the concept in two or three sentences.
- **Scala lens**: how it maps to what you already know, and where the analogy breaks.
- **Code**: a tiny example. Every snippet is a full program you can paste into
  [the playground](https://play.rust-lang.org/) or a `src/main.rs`.
- **Check**: one question. Answer it in your head, then open the fold.

Snippets marked `// ❌ does not compile` are there to show you the error.
Paste them anyway and read what the compiler says: Rust's error messages are
part of the lesson.

The cards follow the order of `PROGRAM.md` and are meant as a quick warm-up or
review alongside the course steps, not a replacement for them.

## Decks

| Deck | Cards | Goes with |
|---|---|---|
| [01 Basics](01_basics.md) | 1–6: cargo, `let`/`mut`, shadowing, expressions, structs, enums | Steps 0–2 |
| [02 Ownership](02_ownership.md) | 7–11: owners, moves, `Copy` vs `Clone`, functions, `Drop` | Step 3 |
| [03 Borrowing](03_borrowing.md) | 12–16: `&`, `&mut`, `String` vs `&str`, slices, dangling refs | Step 4 |

## How to use them

- One deck per sitting, or one card a day.
- Got a Check wrong? Come back to that card tomorrow.
- Run `./check_snippets.sh` to compile every snippet (needs `rustc`).
