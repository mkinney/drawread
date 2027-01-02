//! The numbers of the front page: takes them out of the logs that `./check.sh` leaves in target/check, and draws three badges and a table.
//!
//!     cargo run --release --example board -- check OUT LOGS...      the sets of ./check.sh
//!     cargo run --release --example board -- daily OUT LOGS...      those of ./check.sh --daily
//!
//! OUT/board.tsv has the data; when it is there already, only the rows of this run are made new in it. LOGS are folders with NAME.log.
//! GITHUB_SHA is the commit, BOARD_DAY the day, and BOARD_RED=1 says that the run was red. It ends with 1 when a log is there and the
//! counts of a set are not found in it, as a judge that says it in another way must not drop out of the front page unseen; not after a
//! red run, whose logs can end in the middle. It opens these files only, and has no network. docs/score.md says what the sets are.
//! Provenance: original code.

mod counted;
mod data;
mod picture;
mod sets;
#[cfg(test)]
mod tests;

use data::{Board, From};
use sets::Run;
use std::path::{Path, PathBuf};

fn made(run: Run, out: &Path, folders: &[PathBuf], from: &From) -> Result<String, String> {
    let fault = |file: &Path, why: &dyn std::fmt::Display| format!("{}: {why}", file.display());
    let file = out.join("board.tsv");
    let mut board = match std::fs::read_to_string(&file) {
        // Of another form, as after a change of this program: what this run counts is there again at once, the rest with its next run.
        Ok(text) => Board::of(&text).unwrap_or_else(|why| {
            eprintln!("{}; the board begins anew", fault(&file, &why));
            Board::default()
        }),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Board::default(),
        Err(why) => return Err(fault(&file, &why)),
    };
    let log = |name: &str| {
        let files = folders.iter().map(|f| f.join(format!("{name}.log")));
        files
            .filter_map(|file| std::fs::read(file).ok())
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .next()
    };
    let lost = board.take(run, from, log);
    std::fs::create_dir_all(out).map_err(|why| fault(out, &why))?;
    let pictures = picture::all(&board);
    let data = ("board.tsv", board.written());
    for (name, text) in pictures.into_iter().chain([data]) {
        let file = out.join(name);
        std::fs::write(&file, text).map_err(|why| fault(&file, &why))?;
    }
    if !lost.is_empty() && !from.red {
        return Err(format!(
            "the log is there, and the counts are not found in it: {}. Has its judge changed what it prints? examples/board/counted.rs reads it",
            lost.join(", ")
        ));
    }
    let (wrong, missing) = board.silent();
    Ok(format!(
        "board: {wrong} WRONG without a mark over the sets of the check, {missing} of them not counted in its last run"
    ))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (run, out, folders) = match args.as_slice() {
        [run, out, logs @ ..] if run == "check" && !logs.is_empty() => (Run::Check, out, logs),
        [run, out, logs @ ..] if run == "daily" && !logs.is_empty() => (Run::Daily, out, logs),
        _ => {
            eprintln!("board check|daily OUT LOGS...");
            std::process::exit(2);
        }
    };
    let said = |name: &str| std::env::var(name).unwrap_or_default();
    let from = From {
        commit: said("GITHUB_SHA"),
        day: said("BOARD_DAY"),
        red: said("BOARD_RED") == "1",
    };
    let folders: Vec<PathBuf> = folders.iter().map(PathBuf::from).collect();
    match made(run, Path::new(out), &folders, &from) {
        Ok(line) => println!("{line}"),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}
