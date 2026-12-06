use anyhow::{Context, Result};
use clap::Parser;
use log::info;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

/// My name is grrs, a simple grep clone written in Rust.
#[derive(Parser)]
struct Cli {
    /// The pattern to look for
    pattern: String,

    /// The path to the file to read
    path: PathBuf,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    env_logger::init();
    info!("starting up");

    let file = File::open(&args.path)
        .with_context(|| format!("Could not open file '{}'", args.path.display()))?;
    let reader = BufReader::new(file);

    grrs::find_matches(reader, &args.pattern, &mut std::io::stdout())
        .with_context(|| format!("error processing '{}'", args.path.display()))?;

    Ok(())
}