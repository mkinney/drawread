//! The Rust tests, each as a program of its own: so each has its seconds, which `cargo test` does not say, and the programs need not
//! wait for each other. Which tests there are is what the built programs list. A test that did not run, or that left no word of it, is red.
//! Provenance: original code.

use std::path::Path;
use std::process::{Command, Output};
use std::time::Instant;

use crate::each;

/// What `cargo test` of the CI has always asked for.
const WHAT: [&str; 3] = ["--locked", "--release", "--all-features"];
pub const TIMES: &str = "tests.tsv";

/// A built program with tests, and the name of what it was built from.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub name: String,
    pub file: String,
}

/// One thing to run: a test of a program, or the examples in the documentation, which only cargo can run.
enum Unit {
    Test(Program, String),
    Documentation,
}

struct Ran {
    name: String,
    well: bool,
    said: String,
    seconds: f64,
}

/// The string behind `key` in a line of JSON. Good enough for paths and names without quotes in them; another one is an error later.
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let (_, rest) = line.split_once(&format!("\"{key}\":\""))?;
    rest.split('"').next()
}

/// The programs with tests in what cargo says with `--message-format=json`, those of the crate itself last: theirs are short.
pub fn programs(said: &str) -> Vec<Program> {
    let built = |line: &&str| {
        let profile = line
            .split_once("\"profile\":{")
            .map_or("", |(_, rest)| rest);
        let profile = profile.split('}').next().unwrap_or_default();
        line.contains("\"reason\":\"compiler-artifact\"") && profile.contains("\"test\":true")
    };
    let one = |line: &str| {
        let (_, target) = line.split_once("\"target\":{")?;
        let of_lib = target.contains("\"kind\":[\"lib\"]");
        let name = value(target, "name")?.to_string();
        let file = value(line, "executable")?.to_string();
        Some((of_lib, Program { name, file }))
    };
    let mut all: Vec<_> = said.lines().filter(built).filter_map(one).collect();
    all.sort_by_key(|(of_lib, _)| *of_lib);
    all.into_iter().map(|(_, program)| program).collect()
}

/// The names in what a program lists with `--list --format terse`.
pub fn names(listed: &str) -> Vec<String> {
    let names = listed.lines().filter_map(|l| l.strip_suffix(": test"));
    names.map(str::to_string).collect()
}

/// Did this one test run, and was it well? The status alone is no proof: a name that is not there is well too, with 0 tests.
pub fn is_well(status: bool, said: &str) -> bool {
    status
        && said
            .lines()
            .any(|l| l.starts_with("test result: ok. 1 passed; 0 failed; 0 ignored;"))
}

fn output(call: &mut Command) -> Result<Output, String> {
    call.output().map_err(|e| format!("{call:?}: {e}"))
}

fn words(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn units() -> Result<Vec<Unit>, String> {
    let mut build = Command::new("cargo");
    build
        .arg("test")
        .args(WHAT)
        .args(["--no-run", "--message-format=json"]);
    let built = output(&mut build)?;
    if !built.status.success() {
        return Err(words(&built.stderr));
    }
    let mut out = vec![Unit::Documentation];
    for program in programs(&words(&built.stdout)) {
        let listed = output(Command::new(&program.file).args(["--list", "--format", "terse"]))?;
        let names = names(&words(&listed.stdout));
        if !listed.status.success() {
            return Err(format!("{} does not list its tests", program.name));
        }
        out.extend(
            names
                .into_iter()
                .map(|name| Unit::Test(program.clone(), name)),
        );
    }
    Ok(out)
}

fn ran(unit: &Unit) -> Result<Ran, String> {
    let since = Instant::now();
    let (name, done) = match unit {
        Unit::Test(program, name) => {
            let mut call = Command::new(&program.file);
            let done = output(call.args([name, "--exact", "--nocapture"]))?;
            (format!("{} {name}", program.name), done)
        }
        Unit::Documentation => {
            let done = output(Command::new("cargo").args(["test", "--doc"]).args(WHAT))?;
            ("the examples in the documentation".to_string(), done)
        }
    };
    let out = words(&done.stdout);
    let well = match unit {
        Unit::Test(..) => is_well(done.status.success(), &out),
        Unit::Documentation => done.status.success(),
    };
    Ok(Ran {
        name,
        well,
        said: out + &words(&done.stderr),
        seconds: since.elapsed().as_secs_f64(),
    })
}

/// What a test said itself, without the lines around it that each program prints.
fn own(said: &str) -> String {
    let around = |l: &&str| {
        let frame = l.starts_with("running ") || l.starts_with("test result: ok.");
        !l.is_empty() && !frame
    };
    said.lines()
        .filter(around)
        .map(|l| format!("{l}\n"))
        .collect()
}

pub fn run(folder: &Path) -> Result<(), String> {
    let units = units()?;
    let all = each::each(&units, ran)?;
    let all: Vec<Ran> = all.into_iter().collect::<Result<_, _>>()?;
    for one in all.iter().filter(|r| r.well) {
        print!("{}", own(&one.said));
        println!("test {} ... ok", one.name);
    }
    let red: Vec<&Ran> = all.iter().filter(|r| !r.well).collect();
    for one in &red {
        println!("{}\ntest {} ... FAILED", one.said, one.name);
    }
    let lines = all
        .iter()
        .map(|r| format!("{}\t{:.3}\n", r.name, r.seconds));
    let file = folder.join(TIMES);
    std::fs::write(&file, lines.collect::<String>())
        .map_err(|e| format!("{}: {e}", file.display()))?;
    println!("tests: {} ran, {} are red", all.len(), red.len());
    match red.is_empty() && all.len() > 1 {
        true => Ok(()),
        false => Err("not each test is well".to_string()),
    }
}
