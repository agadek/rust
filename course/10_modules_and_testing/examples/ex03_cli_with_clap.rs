//! Worked example 03: a command-line interface with clap's derive API.
//! This is the shape of milestone M7's `kvs-client`.
//!
//! Try:
//!   cargo run -p step10_modules_and_testing --example ex03_cli_with_clap -- --help
//!   cargo run -p step10_modules_and_testing --example ex03_cli_with_clap -- set name ferris
//!   cargo run -p step10_modules_and_testing --example ex03_cli_with_clap -- -v get name
//!   cargo run -p step10_modules_and_testing --example ex03_cli_with_clap -- --addr 10.0.0.1:4000 rm name
//!
//! Scala equivalents: scopt, decline. clap generates parsing, validation,
//! `--help` and error messages from the type definitions.

use clap::{Parser, Subcommand};
use std::net::SocketAddr;

/// A key-value store client.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Server address
    #[arg(long, default_value = "127.0.0.1:4000")]
    addr: SocketAddr, // parsed and validated via FromStr

    /// Print more details
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Get the value of a key
    Get { key: String },
    /// Set a key to a value
    Set { key: String, value: String },
    /// Remove a key
    Rm { key: String },
}

fn main() {
    let cli = Cli::parse(); // exits with a helpful message on bad input
    if cli.verbose {
        println!("parsed: {cli:#?}");
    }
    match cli.command {
        Command::Get { key } => println!("would GET {key} from {}", cli.addr),
        Command::Set { key, value } => println!("would SET {key}={value} on {}", cli.addr),
        Command::Rm { key } => println!("would RM {key} on {}", cli.addr),
    }
}
