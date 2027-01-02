//! What `check.sh` cannot do in a few lines of its own.
//!
//!     target/release/examples/check tests <folder>      runs each Rust test as a program of its own, and leaves its seconds in the folder
//!     target/release/examples/check times <folder>      where the time went, as tables; on GitHub also in the summary of the run
//!
//! Provenance: original code.

#[path = "../each/mod.rs"]
mod each;
#[path = "../spent/mod.rs"]
mod spent;
mod tests;
mod times;

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["tests", folder] => tests::run(Path::new(folder)),
        ["times", folder] => times::show(Path::new(folder)),
        _ => Err("check tests|times <folder>".to_string()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
