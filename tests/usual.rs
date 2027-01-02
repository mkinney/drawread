//! The list of the usual threads and drills (src/tables), and the mark for what is not in it: how threads are written, special ones,
//! and each row with one sign read as its look-alike, for tests/answers/misread.tsv. Nothing is drawn here: tests/judge/usual.py
//! draws each row.
//!
//!     cargo test --release --all-features --test usual -- --nocapture    the counts
//!     VALUES_WRITE=1 cargo test --release --all-features --test usual    writes them, and what is silent by name
//!
//! Provenance: original code.
#![cfg(feature = "inside")]

use drawread::inside::usual::alike;
use drawread::{Thread, clearances, drills, threads, unusual};
use std::collections::BTreeSet;
use std::path::Path;

/// As a drawing writes it, with its class.
fn whole(t: &Thread) -> String {
    let number = if t.size.contains('/') || t.major >= Some(1.0) || t.series == "NPT" {
        ""
    } else {
        "#"
    };
    match t.series {
        "coarse" | "fine" => format!("{}x{}-6H", t.size, t.pitch),
        "NPT" | "ACME" => format!("{}-{} {}", t.size, t.pitch, t.series),
        _ => format!("{number}{}-{} {}-2B", t.size, t.pitch, t.series),
    }
}

/// All that the lists have, metric and inch apart: what a drawing writes, and how many of its signs are the thread itself.
fn written() -> [Vec<(String, usize)>; 2] {
    let (mut mm, mut inch) = (Vec::new(), Vec::new());
    for t in threads() {
        let own = whole(&t);
        let signs = own.chars().count();
        match t.is_metric() {
            true => mm.push((own, signs)),
            false => inch.push((own, signs)),
        }
        if t.series == "coarse" {
            mm.push((t.size.to_string(), t.size.len()));
        }
    }
    let numbers = drills().filter(|d| d.name.starts_with('#'));
    inch.extend(numbers.map(|d| (format!("{} DRILL", d.name), d.name.len())));
    [mm, inch]
}

#[test]
fn each_row_is_usual_in_each_way_of_writing() {
    for t in threads() {
        let (size, pitch) = (t.size, t.pitch);
        let mut ways = vec![whole(&t)];
        if t.is_metric() {
            let comma = pitch.to_string().replace('.', ",");
            ways.extend([
                format!("{size}x{pitch}"),
                format!("{size}X{pitch:.2}"),
                format!("{size}×{pitch}-6H"),
                format!("{size} X {pitch}"),
                format!("{size}-{pitch}"),
                format!("{size}x{comma}"),
                format!("4X {size}x{pitch} - 6g THRU"),
                format!("4-{size}x{pitch}"),
                format!("{size}x{pitch}x20 LG"),
                format!("{size}x{pitch} 6H"),
            ]);
        }
        if t.series == "coarse" {
            ways.extend([
                size.to_string(),
                format!("4-{size}"),
                format!("{size}-6H"),
                format!("{size} ISO 4762"),
                format!("DIN 912 {size}x20"),
                format!("ISO 4762 {size} x 120 - 8.8"),
                format!("{size} x 12 DEEP"),
                format!("{size}THRU"),
            ]);
        }
        if t.series.starts_with("UN") {
            let hash = if whole(&t).starts_with('#') { "#" } else { "" };
            ways.extend([
                format!("4X {hash}{size}-{pitch} {} - 2B x .50 DEEP", t.series),
                format!("{hash}{size} - {pitch}{}2A", t.series),
                format!("{size}-{pitch} {}", t.series),
                format!("{hash}{size}-{pitch}"),
            ]);
        }
        if t.series == "NPT" {
            ways.push(format!("{size} NPT"));
        }
        for way in ways {
            assert_eq!(unusual(&way), None, "{way}");
        }
    }
    for text in [
        "#7 DRILL",
        "DRILL NO. 7",
        "M6-6H/6g",
        "1/4\"-20 UNC",
        ".250-20 UNC",
    ] {
        assert_eq!(unusual(text), None, "{text}");
    }
}

/// What is no thread gets no mark: sizes, limits, sections, notes, other kinds of threads.
#[test]
fn what_is_no_thread_gets_no_mark() {
    for text in [
        "12.5",
        "Ø8.1 THRU",
        "Ø17/33",
        "1/2-3/4",
        "10-30",
        "A-A",
        "8-8",
        "MAT",
        "M",
        "MIN",
        "SCALE 1:2",
        "#3",
        "NOTE 1-3",
        "1/2-3",
        "M38999/20",
        "SM5",
        "2X 45°",
        "G1/4-19 BSPP",
        "3/8-10 STUB ACME",
        "1.5-7",
        "R1/8",
        "6.60 DRILL",
        "2027-01-02",
        "Ø10 H7",
        "0.25-0.30",
        "",
        "M x",
    ] {
        assert_eq!(unusual(text), None, "{text}");
    }
}

/// True threads that the list does not have. The metric ones: Handbook H28, Part III, table 14.1, page 63. The inch ones: Commercial
/// Standard CS24-43 and the page on unified threads, both named in src/tables/threads.tsv.
#[test]
fn a_special_thread_gets_a_mark_and_nothing_else() {
    let special = [
        "M1.2x0.25",
        "M1.4x0.3",
        "M38x1.5",
        "M39x4",
        "M39x3",
        "M42x4.5",
        "M42x3",
        "M45x4.5",
        "M45x3",
        "M48x5",
        "M48x3",
        "M50x3",
        "M52x5",
        "M55x4",
        "M56x5.5",
        "M58x4",
        "M64x6",
        "M68x6",
        "M72x6",
        "1-3/4-5 UNC",
        "2-4.5 UNC",
        "2-1/4-4.5 UNC",
        "2-1/2-4 UNC",
        "2-3/4-4 UNC",
        "3-4 UNC",
        "1-5/8-18 UNEF",
        "1-3/4-16 UNEF",
        "2-16 UNEF",
    ];
    for text in special {
        assert_eq!(unusual(text), Some(vec![]), "{text}");
    }
}

#[test]
fn what_is_read_wrong_gets_the_right_one() {
    for (read, right) in [
        ("1/4-2O", "1/4-20"),
        ("M8X1.2S", "M8X1.25"),
        ("#1O-32", "#10-32"),
        ("4X MB THRU 2", "4X M8 THRU 2"),
        ("MS", "M5"),
        ("M8-I.25", "M8-1.25"),
        ("M8x1,2S-6H", "M8x1,25-6H"),
        ("M8x1.25-GH", "M8x1.25-6H"),
        ("1/4-20 UNC-28", "1/4-20 UNC-2B"),
        ("1/4-20 UNC-/B", "1/4-20 UNC-1B"),
        ("M8 AND M8x1.2S", "M8 AND M8x1.25"),
        ("#7O DRILL", "#70 DRILL"),
        ("1O-32", "10-32"),
    ] {
        let near = unusual(read).unwrap_or_default();
        assert!(near.iter().any(|n| n == right), "{read}: {near:?}");
        // No proposal takes the thread away.
        assert!(!near.iter().any(|n| n.contains("MB")), "{read}: {near:?}");
    }
    // A point that was lost makes a pitch that no size has.
    assert_eq!(unusual("M8X125"), Some(vec![]));
    assert_eq!(unusual("#81 DRILL"), Some(vec![]));
    assert_eq!(unusual("DIN 912 M8x1.ZS"), Some(vec![]), "two signs");
    assert_eq!(unusual("M67"), Some(vec![]), "and not M07");
    assert_eq!(unusual("2.\u{fffd}M0\u{fffd}ALL BURRS"), None);
}

/// A row as long as a page can be made to hold: marked, without proposals, and at once.
#[test]
fn a_very_long_text_is_marked_without_proposals() {
    let usual = "M8 ".repeat(5000);
    assert_eq!(unusual(&usual), None);
    for bad in ["M8x1.2S", "M13"] {
        assert_eq!(unusual(&format!("{usual}{bad}")), Some(vec![]), "{bad}");
    }
    let note = format!("{}M8x1.2S", "M8 ".repeat(60));
    assert_eq!(unusual(&note), Some(vec![note.replace("1.2S", "1.25")]));
}

/// Marked, the right one among the proposals, the right one alone, and in silence.
#[derive(Default)]
struct Count {
    all: usize,
    marked: usize,
    right: usize,
    alone: usize,
    silent: Vec<String>,
}

fn misread(rows: &[(String, usize)], names: &BTreeSet<&str>) -> Count {
    let mut count = Count::default();
    for (own, signs) in rows {
        let all: Vec<char> = own.chars().collect();
        for at in 0..*signs {
            for other in alike(all[at]) {
                let mut read = all.clone();
                read[at] = other;
                let read: String = read.iter().collect();
                count.all += 1;
                let Some(near) = unusual(&read) else {
                    assert!(names.contains(read.as_str()), "{own} as {read}: in silence");
                    count.silent.push(format!("{own}\t{read}"));
                    continue;
                };
                count.marked += 1;
                assert!(near.contains(own), "{own} as {read}: only {near:?}");
                count.right += 1;
                count.alone += usize::from(near.len() == 1);
            }
        }
    }
    count
}

#[test]
fn one_sign_read_wrong_is_marked_or_another_true_entry() {
    let rows = written();
    let names: BTreeSet<&str> = rows.iter().flatten().map(|r| r.0.as_str()).collect();
    let mut lines = vec![
        "# One sign of each row of src/tables read as its look-alike. Written by tests/usual.rs."
            .to_string(),
    ];
    lines.push("# what\tmisreadings\tmarked\tthe right one proposed\tonly the right one\tin silence, as it is another true entry".into());
    for (what, rows) in ["metric", "inch"].iter().zip(&rows) {
        let c = misread(rows, &names);
        let counts = [c.all, c.marked, c.right, c.alone, c.silent.len()];
        let counts = counts.map(|n| n.to_string()).join("\t");
        println!("misread: {what}\t{counts}");
        lines.push(format!("{what}\t{counts}"));
        lines.extend(c.silent.iter().map(|s| format!("silent\t{s}")));
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/answers/misread.tsv");
    let new = lines.join("\n") + "\n";
    if std::env::var_os("VALUES_WRITE").is_some() {
        std::fs::write(&file, &new).expect("the list is written");
    }
    let old = std::fs::read_to_string(&file).expect("the list");
    assert!(
        old == new,
        "the counts have changed. Look at each, and then ./check.sh --write:\n{new}"
    );
}

/// The column `near` of the table names what the rule finds.
#[test]
fn the_table_names_the_rows_that_are_easily_taken_for_each_other() {
    let short = |t: &Thread| match t.is_metric() {
        true => format!("{}x{}", t.size, t.pitch),
        false => format!("{}-{} {}", t.size, t.pitch, t.series),
    };
    for t in threads() {
        let mut near = BTreeSet::new();
        for o in threads().filter(|o| *o != t) {
            let mut ways = vec![(short(&t), short(&o))];
            if t.series == "coarse" && o.series == "coarse" {
                ways.push((t.size.to_string(), o.size.to_string()));
            }
            let one = |(a, b): &(String, String)| {
                let other: Vec<_> = a.chars().zip(b.chars()).filter(|(a, b)| a != b).collect();
                let [(a_sign, b_sign)] = other.as_slice() else {
                    return false;
                };
                a.chars().count() == b.chars().count() && alike(*a_sign).any(|c| c == *b_sign)
            };
            if ways.iter().any(one) {
                near.insert(short(&o));
            }
        }
        let near: Vec<String> = near.into_iter().collect();
        assert_eq!(t.near, near.join(", "), "{}", short(&t));
    }
}

/// The two tables of pdf2sc, as of 2027-01-02 (plugin/src/build/thread_table.rs and reader/src/sizes/pitches.rs, at
/// https://github.com/mkinney/pdf2sc), are a part of this one: size, pitch and the width of the tap drill.
#[test]
fn what_pdf2sc_has_is_here() {
    let metric = "1.6 .35 1.25|2 .4 1.6|2.5 .45 2.05|3 .5 2.5|4 .7 3.3|5 .8 4.2|6 1 5|6 .75 5.25|7 1 6|7 .75 6.25|8 1.25 6.8|8 1 7|\
                  10 1.5 8.5|10 1.25 8.8|12 1.75 10.3|12 1.5 10.5|14 2 12.1|14 1.5 12.5";
    let inch = "0 80 .0469|2 56 .07|2 64 .07|4 40 .089|4 48 .0935|5 40 .1015|5 44 .104|6 32 .1065|6 40 .113|8 32 .136|8 36 .136|\
                10 24 .1495|10 32 .159|12 24 .177|12 28 .182|1/4 20 .201|1/4 28 .213|5/16 18 .257|5/16 24 .272|3/8 16 .3125|\
                3/8 24 .332|7/16 14 .368|7/16 20 .3906|1/2 13 .4219|1/2 20 .4531|9/16 12 .4844|9/16 18 .5062|5/8 11 .5312|\
                5/8 18 .5709|3/4 10 .6496|3/4 16 .6875|7/8 9 .7656|1 8 .875";
    let mut other = Vec::new();
    for (rows, is_metric) in [(metric, true), (inch, false)] {
        for row in rows.split('|') {
            let cells: Vec<&str> = row.split_whitespace().collect();
            let number = |i: usize| cells[i].parse::<f64>().expect("a number");
            let same = |t: &Thread| {
                let size = t.size.trim_start_matches('M') == cells[0];
                t.is_metric() == is_metric && size && t.pitch == number(1) && t.series != "ACME"
            };
            let found = threads().find(|t| same(t) && t.drill.is_some());
            let (_, wide) = found.and_then(|t| t.drill).expect(row);
            if (wide - number(2)).abs() > 1.01e-4 {
                other.push(format!("{row} is {wide} here"));
            }
        }
    }
    // ISO 2306 has these, and the two charts of pdf2sc have 0.05 to 0.1 mm more.
    let known = [
        "6 .75 5.25 is 5.2 here",
        "7 .75 6.25 is 6.2 here",
        "12 1.75 10.3 is 10.2 here",
        "14 2 12.1 is 12 here",
    ];
    assert_eq!(other, known);
}

/// ISO 273 has a hole for each coarse metric size of the list but these three.
#[test]
fn each_coarse_metric_size_has_its_clearance_holes() {
    let has = |t: &Thread| clearances().any(|c| c.size == t.size && c.medium.is_some());
    let coarse = threads().filter(|t| t.series == "coarse" && !has(t));
    let without: Vec<&str> = coarse.map(|t| t.size).collect();
    assert_eq!(without, ["M2.2", "M9", "M11"]);
}
