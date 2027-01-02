//! One value, one test: each row of tests/values.tsv is a value with its picture, and what the reader makes of it today. Red when
//! one does worse, and when one does better, so that the list stays true. tests/values/README.md says what the columns are.
//! Each value is read once more at an angle that its own number decides, for tests/answers/turned.tsv.
//!
//!     cargo test --release --test values -- --nocapture                  the count, on one line
//!     VALUES_WRITE=1 cargo test --release --test values                  writes what is read today into the list
//!
//! Provenance: original code.

#[path = "../examples/score/case.rs"]
mod case;
#[path = "../examples/each/mod.rs"]
mod each;
#[allow(dead_code)]
#[path = "../examples/score/judge.rs"]
mod judge;
#[allow(dead_code)]
#[path = "../examples/score/labels.rs"]
mod labels;
#[allow(dead_code)]
#[path = "../examples/file/load.rs"]
mod load;
mod turned;

use drawread::{Page, Picture, Reader};
use judge::{Part, Said, VERDICTS};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use turned::Turn;

const HEAD: [&str; 9] = [
    "name", "way", "says", "parts", "picture", "source", "licence", "verdict", "read",
];

/// The columns of the list of the same values, each at its angle.
const TURNED: [&str; 4] = ["name", "angle", "verdict", "read"];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

/// The page of a PNG, and a value that is all of it.
fn png(name: &str) -> Result<Page, String> {
    let bytes = std::fs::read(folder().join("values").join(name)).map_err(|e| e.to_string())?;
    let grey = load::load(&bytes).map_err(|why| why.said().to_string())?;
    let step = 72.0 / grey.dpi;
    Ok(Page {
        width: grey.w as f64 * step,
        height: grey.h as f64 * step,
        pictures: vec![Picture {
            w: grey.w,
            h: grey.h,
            to_page: [step, 0.0, 0.0, step, step / 2.0, step / 2.0],
            grey: grey.v,
        }],
        ..Page::default()
    })
}

/// A page, and how much room it has around its value, in points.
type Drawn = (Page, f64);

/// `own 17` is row 17 of the pack tests/values/own.tsv, `NAME.png` a picture beside the packs.
fn drawn(picture: &str, packs: &HashMap<String, labels::Table>) -> Result<Drawn, String> {
    let Some((pack, number)) = picture.split_once(' ') else {
        return Ok((png(picture)?, 0.0));
    };
    let pack = packs.get(pack).ok_or("there is no such pack")?;
    let rows = pack.columns(["number", "cap", "wide", "high", "ink"])?;
    let row = rows.iter().find(|r| r[0] == number);
    let [_, cap, wide, high, ink] = row.ok_or("there is no such row in the pack")?;
    Ok((case::page(cap, wide, high, ink)?, case::ROOM))
}

/// The parts that a row names. None are named: the value is one text, wherever it stands.
fn parts(says: &str, cell: &str) -> Result<Vec<Part>, String> {
    if cell.is_empty() {
        let anywhere = [
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ];
        return Ok(vec![Part::whole(says, anywhere)]);
    }
    let one = |text: &str| {
        let (part, says) = Part::of(text)?;
        let says = says.to_string();
        Ok(Part { says, ..part })
    };
    cell.split('|').map(one).collect()
}

fn packs() -> HashMap<String, labels::Table> {
    let files = std::fs::read_dir(folder().join("values")).expect("the folder of the packs");
    let names = files.filter_map(|f| f.ok()?.file_name().into_string().ok());
    let packs = names.filter_map(|n| n.strip_suffix(".tsv").map(str::to_string));
    let read = |name: String| {
        let table = labels::table(&folder().join(format!("values/{name}.tsv")));
        (name, table.expect("a pack is a table"))
    };
    packs.map(read).collect()
}

type Read = (judge::Verdict, Said);

fn count<'a>(what: &str, now: impl Iterator<Item = &'a Read>) {
    let now: Vec<judge::Verdict> = now.map(|n| n.0).collect();
    let count = |v| now.iter().filter(|n| **n == v).count();
    let counts = VERDICTS.map(|(v, name)| format!("{} {name}", count(v)));
    println!("{} {what}: {}", now.len(), counts.join("; "));
}

/// What is not as the list says, line by line. Where the lists are to be written: nothing, and the list is new.
fn held(file: &Path, head: &[&str], new: &[String]) -> String {
    let new = [&[head.join("\t")], new].concat();
    if std::env::var_os("VALUES_WRITE").is_some() {
        std::fs::write(file, new.join("\n") + "\n").expect("the list is written");
        return String::new();
    }
    let old = std::fs::read_to_string(file).expect("the list");
    let old: BTreeSet<&str> = old.lines().filter(|l| !l.starts_with('#')).collect();
    let new: BTreeSet<&str> = new.iter().map(String::as_str).collect();
    let was = old.difference(&new).map(|l| format!("\n  was: {l}"));
    let is = new.difference(&old).map(|l| format!("\n  is:  {l}"));
    was.chain(is).collect()
}

#[test]
fn each_value_gives_what_the_lists_say() {
    let file = folder().join("values.tsv");
    let list = labels::table(&file).expect("the list");
    let rows = list.columns(HEAD).expect("the columns of the list");
    let (packs, reader) = (
        packs(),
        Reader::new().expect("the numbers of the crate are whole"),
    );
    let one = |row: &[&str; 9]| -> Result<(Read, Read), String> {
        let [name, _, says, cell, picture, ..] = row;
        let of = |e: String| format!("{name}: {e}");
        let (page, room) = drawn(picture, &packs).map_err(of)?;
        let parts = parts(says, cell).map_err(of)?;
        let judged = |said: Said| (judge::judge(&parts, &said), said);
        let level = judged(case::said(&reader, &page, room));
        let turn = Turn::of(&page, turned::angle(picture));
        let page = turn.page(page);
        Ok((level, judged(turn.said(&reader, &page, room))))
    };
    let now = each::each(&rows, one).expect("the work is done");
    let now: Vec<(Read, Read)> = now.into_iter().map(|r| r.expect("a value")).collect();
    count("values", now.iter().map(|n| &n.0));
    count("values turned", now.iter().map(|n| &n.1));

    let (mut level, mut turned, mut lost) = (Vec::new(), Vec::new(), Vec::new());
    let right = |v| matches!(v, judge::Verdict::Right | judge::Verdict::RightMarked);
    for (row, ((verdict, said), (at_angle, said_there))) in rows.iter().zip(&now) {
        let (angle, read, there) = (turned::angle(row[4]), said.line(), said_there.line());
        level.push([&row[..7], &[verdict.name(), &read]].concat().join("\t"));
        turned.push([row[0], &angle.to_string(), at_angle.name(), &there].join("\t"));
        if right(*verdict) && !right(*at_angle) {
            let is = at_angle.name();
            lost.push(format!("\n  {} at {angle} degrees: {is} ({there})", row[0]));
        }
    }
    println!(
        "{} are right level and not turned{}",
        lost.len(),
        lost.concat()
    );
    let other =
        held(&file, &HEAD, &level) + &held(&folder().join("answers/turned.tsv"), &TURNED, &turned);
    assert!(
        other.is_empty(),
        "what is read has changed. Look at each, and then ./check.sh --write:{other}"
    );
}

/// The rule of a text aslant, for each value level and at its angle: none is sure that is not sure without the rows aslant, with the
/// same letters at the same place. tests/judge/aslant.py asks the same of the pages of the judges.
#[cfg(feature = "inside")]
#[test]
fn no_value_is_sure_only_with_the_rows_aslant() {
    let packs = packs();
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let list = labels::table(&folder().join("values.tsv")).expect("the list");
    let rows = list.columns(HEAD).expect("the columns of the list");
    let one = |row: &[&str; 9]| -> usize {
        let mut seen = 0;
        let (page, _) = drawn(row[4], &packs).expect("the case is drawn");
        let turn = Turn::of(&page, turned::angle(row[4]));
        for page in [page.clone(), turn.page(page)] {
            let first = reader
                .read_level(&page)
                .expect("a small page is read")
                .texts;
            for text in reader.read(&page).expect("a small page is read").texts {
                let same = |t: &&drawread::Text| (&t.letters, t.area) == (&text.letters, text.area);
                let held = first.iter().find(same).is_some_and(|t| t.is_sure());
                assert!(held || !text.is_sure(), "{}: {}", row[0], text.letters);
                seen += usize::from(text.doubts.contains(&drawread::Doubt::Aslant));
            }
        }
        seen
    };
    let seen = each::each(&rows, one).expect("the rule holds for each value");
    let seen: usize = seen.iter().sum();
    assert!(seen > 100, "{seen} with the doubt");
}

/// Size, upper and lower limit are three texts, and each limit says which of them is its size.
#[test]
fn each_limit_names_its_size() {
    let packs = packs();
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let list = labels::table(&folder().join("values.tsv")).expect("the list");
    let rows = list.columns(HEAD).expect("the columns of the list");
    let mut seen = 0;
    for row in rows {
        let parts: Vec<&str> = row[2].split(judge::LIMITS).collect();
        let [size, limits @ ..] = parts.as_slice() else {
            continue;
        };
        // What is not read right is counted by the list.
        if !row[0].ends_with("small digits") || limits.len() != 2 || !row[7].starts_with("right") {
            continue;
        }
        let (page, _) = drawn(row[4], &packs).expect("the case is drawn");
        let texts = reader.read(&page).expect("a small page is read").texts;
        let of = |t: &drawread::Text| t.limit_of.map(|i| texts[i].letters.as_str());
        let mut said: Vec<&str> = texts
            .iter()
            .filter(|t| of(t) == Some(size))
            .map(|t| t.letters.as_str())
            .collect();
        let mut wanted = limits.to_vec();
        said.sort_unstable();
        wanted.sort_unstable();
        assert_eq!(said, wanted, "{}", row[0]);
        assert_eq!(texts.iter().filter(|t| of(t).is_none()).count(), 1);
        seen += 1;
    }
    assert!(seen > 20, "{seen}");
}

#[test]
fn each_value_has_a_name_of_its_own_a_source_and_a_licence() {
    let list = labels::table(&folder().join("values.tsv")).expect("the list");
    let rows = list.columns(HEAD).expect("the columns of the list");
    let names: BTreeSet<&str> = rows.iter().map(|r| r[0]).collect();
    assert_eq!(names.len(), rows.len(), "a name is used twice");
    for row in rows {
        let whole = [0, 1, 2, 4, 5, 6].iter().all(|i| !row[*i].is_empty());
        assert!(whole, "{}: a cell is empty", row[0]);
    }
}

/// A point that is given back to one limit is taken from the other one, and a mark on the first says nothing about the second: here
/// each text has to be right or to have a mark of its own. The list above looks at the value as a whole.
#[test]
fn no_limit_beside_a_joined_number_is_sure_and_wrong() {
    let (packs, mut seen) = (packs(), 0);
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let list = labels::table(&folder().join("values.tsv")).expect("the list");
    for row in list.columns(HEAD).expect("the columns of the list") {
        if !row[1].starts_with("two limits, the point of the upper one") {
            continue;
        }
        let parts: Vec<&str> = row[2].split(judge::LIMITS).map(str::trim).collect();
        let (page, _) = drawn(row[4], &packs).expect("the case is drawn");
        for text in reader.read(&page).expect("a small page is read").texts {
            let good = parts.contains(&text.letters.as_str());
            assert!(good || !text.is_sure(), "{}: {}", row[0], text.letters);
        }
        seen += 1;
    }
    assert_eq!(seen, 4);
}

/// A ring at the head of a number that can be its degree sign or a limit of 0: no text of the group is sure, and each says why.
#[test]
fn no_text_is_sure_where_a_ring_can_be_a_degree_sign_or_a_limit() {
    let (packs, mut seen) = (packs(), 0);
    let reader = Reader::new().expect("the numbers of the crate are whole");
    let list = labels::table(&folder().join("values.tsv")).expect("the list");
    for row in list.columns(HEAD).expect("the columns of the list") {
        let kinds = ["the 0 above the 1", "sign 0.35 behind", "one 0 at the head"];
        if !kinds.iter().any(|kind| row[0].contains(kind)) {
            continue;
        }
        let (page, _) = drawn(row[4], &packs).expect("the case is drawn");
        for text in reader.read(&page).expect("a small page is read").texts {
            let why = text.doubts.contains(&drawread::Doubt::Limit);
            assert!(why && !text.is_sure(), "{}: {}", row[0], text.letters);
        }
        seen += 1;
    }
    assert_eq!(seen, 6);
}
