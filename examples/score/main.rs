//! Scores the reader on a set of values that must not be shown: cut out of drawings that are private. It prints how many values of
//! each kind come out right, and never a value, a name or a place.
//!
//!     cargo run --release --example score -- FOLDER
//!
//! FOLDER lies outside of this repository and has `cases.tsv` and the labels of two readers, `labels-a*.tsv` and `labels-b*.tsv`.
//! docs/score.md says what is in them. It opens these files and nothing else, writes nothing, and has no network.
//! Provenance: original code.

mod case;
#[path = "../each/mod.rs"]
mod each;
mod judge;
mod labels;
#[cfg(test)]
mod tests;
mod value;

use drawread::Reader;
use judge::{LIMITS, Part, Said, VERDICTS, Verdict, plain};
use std::collections::HashMap;
use std::path::Path;
use value::KINDS;

/// A value that is judged: its kind, and what it says, what was read, and the verdict.
type Judged = (usize, (String, String, Verdict));

enum Case {
    Judged(Judged),
    /// A shape of it has no label, or its two labels differ.
    Open,
    /// A piece of a value, or two values in one cut.
    Piece,
}

fn parts(cell: &str, labels: &HashMap<&str, Option<&str>>) -> Result<Option<Vec<Part>>, String> {
    let one = |text: &str| {
        let (part, keys) = Part::of(text)?;
        Ok(value::named(part, keys, labels))
    };
    cell.split('|').map(one).collect()
}

fn judged(parts: Option<Vec<Part>>, said: &Said) -> Case {
    let Some(parts) = parts else {
        return Case::Open;
    };
    let parts = value::rows(parts);
    let text = value::whole(&parts);
    if text.is_empty() || parts.iter().any(|p| p.two) || value::is_piece(&text) {
        return Case::Piece;
    }
    let verdict = judge::judge(&parts, said);
    let kind = value::kind_of(&parts, &text);
    Case::Judged((kind, (text, said.line(), verdict)))
}

/// Is every letter right, and only the texts are cut at a wrong place?
fn is_in_pieces(says: &str, read: &str) -> bool {
    let bare = |text: &str| {
        let text = plain(&text.replace(LIMITS, "").replace(" ⏎ ", ""));
        let mut all: Vec<char> = text.chars().filter(|c| *c != ' ').collect();
        all.sort_unstable();
        all
    };
    bare(says) == bare(read)
}

fn scored(folder: &Path) -> Result<Vec<Case>, String> {
    let table = labels::table(&folder.join("cases.tsv"))?;
    let of_cases = |e: String| format!("cases.tsv: {e}");
    let ink = table.columns(["cap", "wide", "high", "ink"]);
    let ink = ink.map_err(of_cases)?;
    let numbered: Vec<(usize, [&str; 4])> = ink.iter().copied().enumerate().collect();
    let reader = Reader::new().ok_or("the numbers of the reader are broken")?;
    let said = each::each(&numbered, |(n, [cap, wide, high, ink])| {
        let page = case::page(cap, wide, high, ink);
        let page = page.map_err(|e| format!("cases.tsv: case {}: {e}", n + 1))?;
        Ok::<_, String>(case::said(&reader, &page, case::ROOM))
    })?;
    let said = said.into_iter().collect::<Result<Vec<Said>, String>>()?;
    if table.has("says") {
        // Somebody wrote down what each case says: each is one text, and there are no labels.
        let says = table.columns(["says"]).map_err(of_cases)?;
        let whole = |([says], [_, wide, high, _]): (&[&str; 1], &[&str; 4])| {
            let side = |s: &str| s.parse().unwrap_or_default();
            vec![Part::whole(says, [0.0, 0.0, side(wide), side(high)])]
        };
        let parts = says.iter().zip(&ink).map(whole);
        let all = parts.zip(&said).map(|(p, said)| judged(Some(p), said));
        return Ok(all.collect());
    }
    let list = |reader: &str| {
        let files = labels::files(folder, reader)?;
        if files.is_empty() {
            return Err(format!("there is no {reader}.tsv"));
        }
        labels::list(&files)
    };
    let (a, b) = (list("labels-a")?, list("labels-b")?);
    let labels = labels::agreed(&a, &b);
    let cells = table.columns(["parts"]).map_err(of_cases)?;
    let one = |(n, ([cell], said)): (usize, (&[&str; 1], &Said))| {
        let parts = parts(cell, &labels);
        let parts = parts.map_err(|e| format!("cases.tsv: case {}: {e}", n + 1))?;
        Ok(judged(parts, said))
    };
    cells.iter().zip(&said).enumerate().map(one).collect()
}

fn report(cases: Vec<Case>) -> String {
    // Each different value with each different answer: its kind, and at how many places it stands.
    let mut found: HashMap<(String, String, Verdict), (usize, usize)> = HashMap::new();
    let (mut open, mut pieces, mut in_pieces) = (0, 0, 0);
    for case in cases {
        match case {
            Case::Open => open += 1,
            Case::Piece => pieces += 1,
            Case::Judged((kind, one)) => found.entry(one).or_insert((kind, 0)).1 += 1,
        }
    }
    let mut places = [[0; VERDICTS.len()]; KINDS.len() + 1];
    let mut different = [0; KINDS.len() + 1];
    for ((says, read, verdict), (kind, count)) in &found {
        for kind in [*kind, KINDS.len()] {
            places[kind][*verdict as usize] += count;
            different[kind] += 1;
        }
        if *verdict == Verdict::Wrong && KINDS[*kind] != "signs" && is_in_pieces(says, read) {
            in_pieces += count;
        }
    }
    let mut out = format!(
        "| kind | {} | places | different |\n|---|{}",
        VERDICTS.map(|v| v.1).join(" | "),
        "---|".repeat(VERDICTS.len() + 2)
    );
    for (kind, name) in KINDS.iter().chain(&["all"]).enumerate() {
        out += &format!(
            "\n| {name} | {} | {} | {} |",
            places[kind].map(|n| n.to_string()).join(" | "),
            places[kind].iter().sum::<usize>(),
            different[kind]
        );
    }
    out + &format!(
        "\n\n{in_pieces} of the WRONG have each letter right, and are cut into texts at a wrong place.\n\
         {open} places have a shape without a sure label and are no test; {pieces} are a piece or two values in one cut, and no test either."
    )
}

/// A private folder inside of the repository would sooner or later be committed.
fn outside(folder: &str) -> Result<&Path, String> {
    let whole = |path: &str| std::fs::canonicalize(path);
    let here = whole(env!("CARGO_MANIFEST_DIR")).ok();
    let there = whole(folder).map_err(|e| format!("the folder: {e}"))?;
    match here.is_some_and(|here| there.starts_with(here)) {
        true => Err("the folder lies inside of this repository: move it out".into()),
        false => Ok(Path::new(folder)),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder] = args.as_slice() else {
        eprintln!("score FOLDER");
        std::process::exit(2);
    };
    match outside(folder).and_then(scored) {
        Ok(cases) => println!("{}", report(cases)),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}
