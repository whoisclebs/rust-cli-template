//! Greets people. Replace this example with your program.

use std::{
    io::{self, Write},
    process::ExitCode,
};

use clap::Parser;

/// Greets people.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Who to greet
    name: String,

    /// Greet in capital letters
    #[arg(long)]
    loud: bool,
}

fn main() -> ExitCode {
    match run(&Cli::parse(), &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away, as in `my-project Ada | head -0`.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("my-project: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli, out: &mut impl Write) -> io::Result<()> {
    let greeting = format!("Hello, {}!", cli.name);
    if cli.loud {
        writeln!(out, "{}", greeting.to_uppercase())
    } else {
        writeln!(out, "{greeting}")
    }
}
