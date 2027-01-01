//! One value, one test: each row of tests/values.tsv is a value with its picture, and what the reader makes of it today. Red when
//! one does worse, and when one does better, so that the list stays true. tests/values/README.md says what the columns are.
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

use drawread::{Page, Picture, Reader};
use judge::{Part, Said, VERDICTS};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

const HEAD: [&str; 9] = [
    "name", "way", "says", "parts", "picture", "source", "licence", "verdict", "read",
];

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

#[test]
fn each_value_gives_what_the_list_says() {
    let file = folder().join("values.tsv");
    let list = labels::table(&file).expect("the list");
    let rows = list.columns(HEAD).expect("the columns of the list");
    let (packs, reader) = (
        packs(),
        Reader::new().expect("the numbers of the crate are whole"),
    );
    let one = |row: &[&str; 9]| -> Result<(judge::Verdict, Said), String> {
        let [name, _, says, cell, picture, ..] = row;
        let of = |e: String| format!("{name}: {e}");
        let (page, room) = drawn(picture, &packs).map_err(of)?;
        let said = case::said(&reader, &page, room);
        Ok((judge::judge(&parts(says, cell).map_err(of)?, &said), said))
    };
    let now = each::each(&rows, one).expect("the work is done");
    let now: Vec<(judge::Verdict, Said)> = now.into_iter().map(|r| r.expect("a value")).collect();

    let count = |v| now.iter().filter(|n| n.0 == v).count();
    let counts = VERDICTS.map(|(v, name)| format!("{} {name}", count(v)));
    println!("{} values: {}", now.len(), counts.join("; "));

    if std::env::var_os("VALUES_WRITE").is_some() {
        let mut text = HEAD.join("\t") + "\n";
        for (row, (verdict, said)) in rows.iter().zip(&now) {
            let read = said.line();
            let line = [&row[..7], &[verdict.name(), &read]].concat();
            text += &(line.join("\t") + "\n");
        }
        std::fs::write(&file, text).expect("the list is written");
        return;
    }
    let mut other = String::new();
    for (row, (verdict, said)) in rows.iter().zip(&now) {
        let (was, read) = (row[7], row[8]);
        if (verdict.name(), said.line().as_str()) != (was, read) {
            let (is, says) = (verdict.name(), said.line());
            other += &format!("\n  {}: {was} ({read}) => {is} ({says})", row[0]);
        }
    }
    assert!(
        other.is_empty(),
        "what is read has changed. Look at each, and then ./check.sh --write:{other}"
    );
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
