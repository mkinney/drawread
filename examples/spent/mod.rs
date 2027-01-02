//! What a program spent: seconds on the clock, and seconds of the processors. `ask` leaves a line of it for `check times`.
//! Provenance: original code; `clock` is the one of the C library, which each program of Rust on Linux and macOS has in it.

#![allow(dead_code)] // each example uses a part of it

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

unsafe extern "C" {
    /// What all threads of this program have used of the processors, in millionths of a second. Rust's own library cannot say it.
    safe fn clock() -> std::ffi::c_long;
}

/// The folder for the lines of `ask`, and the step that asks: `check.sh` sets both.
pub const FOLDER: &str = "CHECK_TIMES";
pub const STEP: &str = "CHECK_STEP";
pub const ASKED: &str = "asked.tsv";

/// One call of `ask`.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub step: String,
    pub pack: String,
    /// The options; `read` without any. With `again` the answer was there already.
    pub how: String,
    pub pages: usize,
    pub clock: f64,
    pub processor: f64,
}

/// Where `check.sh` wants the lines.
pub fn folder() -> Option<PathBuf> {
    std::env::var_os(FOLDER).map(PathBuf::from)
}

pub fn processor() -> f64 {
    clock() as f64 / 1e6
}

/// The pack as the tables name it: from the folder of the crate on, whoever asks.
pub fn named(pack: &str) -> String {
    let path = Path::new(pack);
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let short = path.strip_prefix(own).unwrap_or(path).to_string_lossy();
    short.trim_start_matches("target/letters/").to_string()
}

impl Asked {
    pub fn line(&self) -> String {
        let (step, pack, how) = (&self.step, &self.pack, &self.how);
        let (pages, clock, processor) = (self.pages, self.clock, self.processor);
        format!("{step}\t{pack}\t{how}\t{pages}\t{clock:.3}\t{processor:.3}\n")
    }

    pub fn of(line: &str) -> Option<Self> {
        let cells: Vec<&str> = line.split('\t').collect();
        let [step, pack, how, pages, clock, processor] = cells.try_into().ok()?;
        Some(Self {
            step: step.to_string(),
            pack: pack.to_string(),
            how: how.to_string(),
            pages: pages.parse().ok()?,
            clock: clock.parse().ok()?,
            processor: processor.parse().ok()?,
        })
    }
}

/// Leaves the line of a call that is done, when `check.sh` wants it. One write for a line, as the steps run side by side.
pub fn note(
    pack: &str,
    options: &[String],
    again: bool,
    pages: usize,
    since: Instant,
) -> Result<(), String> {
    let Some(folder) = folder() else {
        return Ok(());
    };
    let how = match options {
        [] => "read".to_string(),
        some => some.join(" "),
    } + if again { ", again" } else { "" };
    let asked = Asked {
        step: std::env::var(STEP).unwrap_or_default(),
        pack: named(pack),
        how,
        pages,
        clock: since.elapsed().as_secs_f64(),
        processor: processor(),
    };
    let file = folder.join(ASKED);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(asked.line().as_bytes()))
        .map_err(|e| format!("{}: {e}", file.display()))
}
