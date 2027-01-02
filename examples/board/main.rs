//! The numbers of the front page: takes them out of the logs that `./check.sh` leaves in target/check, and draws three badges and a table.
//!
//!     cargo run --release --example board -- check OUT LOGS...      the sets of ./check.sh
//!     cargo run --release --example board -- daily OUT LOGS...      those of ./check.sh --daily
//!
//! OUT/board.tsv has the data; when it is there already, only the rows of this run are made new in it. LOGS are folders with NAME.log.
//! GITHUB_SHA is the commit, BOARD_DAY the day, and BOARD_RED=1 says that the run was red. BOARD_ALL has the steps that count something, and
//! BOARD_RAN those of this run (tests/judge/parts.py says them). It ends with 1 when a step has no row in the table or a row no step, when a
//! step of this run left no log, and when the counts of a set are not found in its log: nothing drops out of the front page unseen. Not after
//! a red run, whose logs can be missing: what it did not count keeps its older numbers, with their day and commit.
//! It opens these files only, and has no network. docs/score.md says what the sets are.
//! Provenance: original code.

mod counted;
mod data;
mod judges;
#[cfg(test)]
mod logs;
mod picture;
mod sets;
#[cfg(test)]
mod tests;

use data::{Board, From, Steps};
use sets::{Run, SETS};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// NAME.log of the one folder that has it. Two computers that both ran a step, and say it in two ways: which one is true?
fn log_of(name: &str, folders: &[PathBuf]) -> Result<Option<String>, String> {
    let files = folders.iter().map(|f| f.join(format!("{name}.log")));
    let mut texts = files
        .filter_map(|file| std::fs::read(file).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let first = texts.next();
    match texts.any(|text| Some(&text) != first.as_ref()) {
        true => Err(format!(
            "{name}.log is there more than once, and not the same"
        )),
        false => Ok(first),
    }
}

fn made(
    run: Run,
    out: &Path,
    folders: &[PathBuf],
    from: &From,
    steps: &Steps,
) -> Result<String, String> {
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
    let mut logs = BTreeMap::new();
    for set in SETS.iter().filter(|set| set.run == run) {
        logs.insert(set.log, log_of(set.log, folders)?);
    }
    let off = board.take(run, from, steps, |name| logs.get(name).cloned().flatten());
    if !off.is_empty() && !from.red {
        return Err(format!(
            "The front page would not be whole:\n  {}\nexamples/board/sets.rs has the rows, and judges.rs reads what a judge prints",
            off.join("\n  ")
        ));
    }
    std::fs::create_dir_all(out).map_err(|why| fault(out, &why))?;
    let pictures = picture::all(&board);
    let data = ("board.tsv", board.written());
    for (name, text) in pictures.into_iter().chain([data]) {
        let file = out.join(name);
        std::fs::write(&file, text).map_err(|why| fault(&file, &why))?;
    }
    let (wrong, missing) = board.silent();
    let of = format!("board of: {}\n", steps.ran.join(" "));
    Ok(match (run, missing) {
        (Run::Daily, _) => format!("{of}board: the daily sets are drawn"),
        (_, 0) => format!("{of}board: {wrong} WRONG without a mark over all sets of the check"),
        _ => format!(
            "{of}board: {wrong} WRONG without a mark, and {missing} sets of the check are not counted here"
        ),
    })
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
    let steps = |name: &str| said(name).split_whitespace().map(str::to_string).collect();
    let from = From {
        commit: said("GITHUB_SHA"),
        day: said("BOARD_DAY"),
        red: said("BOARD_RED") == "1",
    };
    let folders: Vec<PathBuf> = folders.iter().map(PathBuf::from).collect();
    let steps = Steps {
        all: steps("BOARD_ALL"),
        ran: steps("BOARD_RAN"),
    };
    match made(run, Path::new(out), &folders, &from, &steps) {
        Ok(line) => println!("{line}"),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}
