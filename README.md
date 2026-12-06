# grrs

A tiny grep clone written in Rust — searches a file and prints the lines that
contain a given pattern.

Built while working through the
[Command Line Applications in Rust](https://rust-cli.github.io/book/) book.

## Features

- 🔍 **Fast substring search** — prints every line matching your pattern
- 🚀 **Streaming I/O** — reads files line-by-line with a buffered reader,
  so memory usage stays constant no matter how big the file is
- 🧰 **Helpful error messages** — failures come with context
  (e.g. `Could not open file 'missing.txt'`) thanks to
  [anyhow](https://crates.io/crates/anyhow)
- 📝 **Optional logging** — set `RUST_LOG=info` to see what it's doing
- ✅ **Tested** — unit tests for the matching logic, integration tests for
  the CLI itself

## Installation

From [crates.io](https://crates.io):

cargo install grrs
Usage

Shell

grrs <PATTERN> <PATH>

Example

Shell

$ grrs hello test.txt
hello world
hello rust

If no lines match, nothing is printed.

If the file can't be opened, you get a clear error:

Shell

$ grrs hello missing.txt
Error: Could not open file 'missing.txt'

Caused by:
    The system cannot find the file specified. (os error 2)

Logging

Logging is off by default. Enable it with RUST_LOG:

Shell

# Linux / macOS
RUST_LOG=info grrs hello test.txt

# PowerShell
$env:RUST_LOG="info"; grrs hello test.txt

Development

Shell

cargo build                   # build
cargo run -- hello test.txt   # build and run
cargo test                    # run unit + integration tests

Project layout

    src/lib.rs — the find_matches search logic, generic over any BufRead
    input and Write output, with unit tests
    src/main.rs — CLI parsing with clap,
    error handling, and wiring
    tests/cli.rs — integration tests that run the compiled binary end-to-end
    with assert_cmd

License

Licensed under either of

    Apache License, Version 2.0
    MIT license


Only two things to do:

1. Replace `YOUR_USERNAME` (one spot, in Installation) with your actual GitHub username.
2. Make sure `LICENSE-MIT` and `LICENSE-APACHE` exist in the repo root — the README links to them, and `cargo publish` requires them since your `Cargo.toml` declares `MIT OR Apache-2.0`.

I left out the `cargo install grrs` crates.io line since you haven't published yet — after `cargo publish` succeeds, add this above the "From source" section:

```markdown
From [crates.io](https://crates.io):

```sh
cargo install grrs
