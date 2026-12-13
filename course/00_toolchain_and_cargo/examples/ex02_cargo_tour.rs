//! Worked example 02: cargo commands you will use every day, with sbt equivalents.
//!
//! Run it:   cargo run -p step00_toolchain_and_cargo --example ex02_cargo_tour
//!
//! | sbt                          | cargo                                         |
//! |------------------------------|-----------------------------------------------|
//! | `sbt compile`                | `cargo build` (or the faster `cargo check`)   |
//! | `sbt run`                    | `cargo run`                                   |
//! | `sbt test`                   | `cargo test`                                  |
//! | `sbt "testOnly *Foo*"`       | `cargo test foo` (substring filter)           |
//! | `sbt ~test`                  | `cargo watch -x test` / `bacon`               |
//! | `sbt project foo` + cmd      | `cargo <cmd> -p foo`                          |
//! | `libraryDependencies += ..`  | `cargo add serde`                             |
//! | `sbt doc`                    | `cargo doc --open` (includes your deps' docs) |
//! | scalafmt                     | `cargo fmt`                                   |
//! | scalafix / wartremover       | `cargo clippy`                                |
//! | `sbt assembly`               | `cargo build --release` (one native binary)   |
//!
//! `cargo check` only type-checks; it is several times faster than `build`.
//! rust-analyzer runs it on save, which is where your red squiggles come from.

fn main() {
    // `env!` and `option_env!` read environment variables at *compile* time.
    // Cargo sets several for every crate it builds.
    println!("package: {}", env!("CARGO_PKG_NAME"));
    println!("version: {}", env!("CARGO_PKG_VERSION"));

    // `cfg!` checks build configuration. Debug builds check integer overflow,
    // release builds do not (see bug02 in this package).
    if cfg!(debug_assertions) {
        println!("debug build: try `cargo run --release --example ex02_cargo_tour`");
    } else {
        println!("release build");
    }

    // Command-line arguments: `cargo run --example ex02_cargo_tour -- a b c`
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args after `--`: {args:?}");
}
