//! Where the time of `check.sh` went: each step by the clock and by the processors, the slowest packs and the slowest tests.
//! It reads what `step` of `check.sh` left (NAME.time), what `ask` left (asked.tsv) and what `check tests` left (tests.tsv).
//! Provenance: original code.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use crate::{spent, tests};
use spent::Asked;

const SLOWEST: usize = 10;

/// One step: when it began, its seconds on the clock, and what it and all that it started used of the processors.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub name: String,
    pub from: f64,
    pub clock: f64,
    pub processor: f64,
}

/// A file NAME.time: when the step began, then seconds on the clock, of the programs and of the system for them.
pub fn step(name: &str, text: &str) -> Option<Step> {
    let numbers = text
        .split_whitespace()
        .map(|n| n.replace(',', ".").parse().ok());
    let [from, clock, own, system] = numbers.collect::<Option<Vec<f64>>>()?.try_into().ok()?;
    Some(Step {
        name: name.to_string(),
        from,
        clock,
        processor: own + system,
    })
}

/// A table of Markdown that can be read as it is, too. The first column is on the left, the others on the right.
fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    let long = |i: usize| {
        let cells = rows.iter().map(|r| r[i].chars().count());
        cells.chain([head[i].chars().count()]).max().unwrap_or(0)
    };
    let wide: Vec<usize> = (0..head.len()).map(long).collect();
    let line = |cells: Vec<&str>| {
        let put = |(i, (cell, w)): (usize, (&str, &usize))| match i {
            0 => format!("{cell:<w$}"),
            _ => format!("{cell:>w$}"),
        };
        let cells: Vec<String> = cells.into_iter().zip(&wide).enumerate().map(put).collect();
        format!("| {} |\n", cells.join(" | "))
    };
    let rule = wide.iter().enumerate().map(|(i, w)| match i {
        0 => "-".repeat(w + 2),
        _ => "-".repeat(w + 1) + ":",
    });
    let rule = format!("|{}|\n", rule.collect::<Vec<_>>().join("|"));
    let rows = rows
        .iter()
        .map(|r| line(r.iter().map(String::as_str).collect()));
    line(head.to_vec()) + &rule + &rows.collect::<String>()
}

fn whole(seconds: f64) -> String {
    format!("{seconds:.0}")
}

/// The tables. `cores`: how many this computer has.
pub fn tables(steps: &[Step], asked: &[Asked], tests: &[(String, f64)], cores: usize) -> String {
    let mut steps = steps.to_vec();
    steps.sort_by(|a, b| b.clock.total_cmp(&a.clock));
    let reader = |name: &str| -> Option<f64> {
        let some = asked.iter().filter(|a| a.step == name);
        some.map(|a| a.processor).reduce(|a, b| a + b)
    };
    let row = |s: &Step| {
        let reader = reader(&s.name);
        let judge = reader.map_or("".to_string(), |r| whole((s.processor - r).max(0.0)));
        let reader = reader.map_or("".to_string(), whole);
        vec![
            s.name.clone(),
            whole(s.from),
            whole(s.clock),
            whole(s.processor),
            reader,
            judge,
        ]
    };
    let rows: Vec<_> = steps.iter().map(row).collect();
    let head = [
        "step",
        "began at",
        "clock",
        "processors",
        "of it the reader",
        "of it the judge",
    ];
    let end = steps.iter().map(|s| s.from + s.clock).fold(0.0, f64::max);
    let worked: f64 = steps.iter().map(|s| s.processor).sum();
    let could = (end * cores as f64).max(1.0);
    let mut out = format!(
        "Where the time went, in seconds:\n\n{}",
        table(&head, &rows)
    );
    let _ = writeln!(
        out,
        "\n{} s on the clock with {cores} cores: they could have worked {} s and did work {} s, {} %.",
        whole(end),
        whole(could),
        whole(worked),
        whole(100.0 * worked / could)
    );
    let mut packs = asked.to_vec();
    packs.sort_by(|a, b| b.processor.total_cmp(&a.processor));
    let row = |a: &Asked| {
        let name = format!("{}, {}", a.pack, a.how);
        vec![
            name,
            a.step.clone(),
            a.pages.to_string(),
            whole(a.clock),
            whole(a.processor),
        ]
    };
    let rows: Vec<_> = packs.iter().take(SLOWEST).map(row).collect();
    if !rows.is_empty() {
        let head = ["the slowest packs", "step", "pages", "clock", "processors"];
        let _ = write!(out, "\n{}", table(&head, &rows));
    }
    let mut tests = tests.to_vec();
    tests.sort_by(|a, b| b.1.total_cmp(&a.1));
    let row = |(name, seconds): &(String, f64)| vec![name.clone(), format!("{seconds:.1}")];
    let rows: Vec<_> = tests.iter().take(SLOWEST).map(row).collect();
    if !rows.is_empty() {
        let _ = write!(
            out,
            "\n{}",
            table(&["the slowest Rust tests", "clock"], &rows)
        );
    }
    out
}

/// A table that a step left; nothing where the step did not run or did not come so far.
fn left(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap_or_default()
}

pub fn show(folder: &Path) -> Result<(), String> {
    let files = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let one = |file: std::fs::DirEntry| {
        let name = file.file_name().into_string().ok()?;
        step(name.strip_suffix(".time")?, &left(&file.path()))
    };
    let steps: Vec<Step> = files.filter_map(|f| one(f.ok()?)).collect();
    let asked = left(&folder.join(spent::ASKED));
    let asked: Vec<Asked> = asked.lines().filter_map(Asked::of).collect();
    let tests = left(&folder.join(tests::TIMES));
    let of_test = |l: &str| {
        l.split_once('\t')
            .and_then(|(n, s)| Some((n.to_string(), s.parse().ok()?)))
    };
    let tests: Vec<(String, f64)> = tests.lines().filter_map(of_test).collect();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let said = tables(&steps, &asked, &tests, cores);
    print!("{said}");
    let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") else {
        return Ok(());
    };
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(summary);
    file.and_then(|mut f| f.write_all(said.as_bytes()))
        .map_err(|e| format!("the summary of the run: {e}"))
}
