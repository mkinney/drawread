//! The list of the words of drawings (src/tables/words.tsv) and the rule of the inch fractions: what is in them gets no mark, what is one
//! look-alike away gets one with the right reading beside it, and names, remarks, part numbers and numbers are left alone. Nothing is drawn
//! here: tests/values.tsv and tests/judge/usual.py have each word in fonts.
//!
//!     cargo test --release --test words -- --nocapture    the counts
//!
//! Provenance: original code.

use drawread::{drills, near_word, odd_fraction, words};

/// What the reader takes for each other, as a person would say it: written here once more, so that the rule is not its own judge.
const ALIKE: [&str; 11] = [
    "O0", "OD", "OQ", "I1", "S5", "B8", "Z2", "G6", "UV", "PF", "EF",
];

fn alike(c: char) -> impl Iterator<Item = char> {
    let pairs = ALIKE.iter().filter(move |p| p.contains(c));
    pairs.flat_map(move |p| p.chars().filter(move |o| *o != c))
}

fn one(text: &str) -> Option<Vec<String>> {
    Some(vec![text.to_string()])
}

#[test]
fn each_word_gets_no_mark_in_each_way_of_writing() {
    assert!(words().count() >= 60);
    for w in words() {
        let word = w.word;
        for way in [
            word.to_string(),
            word.to_lowercase(),
            format!("4X Ø6.6 {word}"),
            format!(".50 {word}"),
            format!("Ø12{word}"),
            format!("{word}: 3"),
            format!("2 {word}, {word}"),
        ] {
            assert_eq!(near_word(&way), None, "{way}");
        }
    }
}

/// One sign of each word read as its look-alike: each is marked, behind a size, and the word is proposed.
#[test]
fn one_sign_of_a_word_read_wrong_is_marked_with_the_word_beside_it() {
    let (mut all, mut alone, mut numbers) = (0, 0, 0);
    for w in words() {
        let signs: Vec<char> = w.word.chars().collect();
        for at in 0..signs.len() {
            for other in alike(signs[at]) {
                let mut read = signs.clone();
                read[at] = other;
                let read: String = read.iter().collect();
                if w.others().any(|o| o == read) {
                    continue;
                }
                let text = format!("Ø12.5 {read}");
                // `HOLE5` can be the hole number 5: no mark by this rule. The reader marks such a 5 by its company (alike.rs).
                if ["HOLE5", "NOTE5", "TOLERANCE5"].contains(&read.as_str()) {
                    assert_eq!(near_word(&text), None, "{text}");
                    numbers += 1;
                    continue;
                }
                let near = near_word(&text).unwrap_or_default();
                let right = format!("Ø12.5 {}", w.word);
                assert!(near.contains(&right), "{text}: {near:?}");
                all += 1;
                alone += usize::from(near.len() == 1);
            }
        }
    }
    println!(
        "words: {} misreadings: {all} marked with the right word beside them, {alone} with only that; {numbers} can be a number",
        all + numbers
    );
}

#[test]
fn a_word_that_was_read_wrong_gets_the_right_one() {
    for (read, right) in [
        ("THRV", "THRU"),
        ("DEEF", "DEEP"),
        ("12 DEEF", "12 DEEP"),
        ("4X Ø6.6 THRV", "4X Ø6.6 THRU"),
        ("Ø6.6THRV", "Ø6.6THRU"),
        ("1.H0LE", "1.HOLE"),
        ("DR/LL", "DRILL"),
        ("DRI\u{fffd}L", "DRILL"),
        ("3 H0LES E0 SP", "3 H0LES EQ SP"),
        ("5PLACE5", "5PLACES"),
        ("Hoie SIZF", "Hoie SIZE"),
        ("Thrv", "Thru"),
        (".50 D1A", ".50 DIA"),
        ("3/8 TYF", "3/8 TYP"),
        ("SECTI0N A-A", "SECTION A-A"),
        ("SCAIE 1:2", "SCALE 1:2"),
    ] {
        let near = near_word(read);
        // Each fault of a text is repaired in one reading.
        let right = right.replace("H0LES", "HOLES");
        if read == "SCAIE 1:2" {
            assert_eq!(near, None, "an I is no L among capitals");
            continue;
        }
        assert_eq!(near, one(&right), "{read}");
    }
}

/// Names, remarks, numbers of parts and materials: made up, and none of them is a word of the list.
#[test]
fn names_remarks_and_part_numbers_get_no_mark() {
    for text in [
        "BRACKET, LEFT",
        "HOUSING",
        "FLANGE",
        "COVER PLATE",
        "SHAFT",
        "BUSHING",
        "WASHER",
        "A. SMITH",
        "HOLT",
        "DALE",
        "PAGE 3",
        "GATE",
        "RATE",
        "MILL",
        "GRILL",
        "TRILL",
        "DREAM",
        "REAL",
        "CREAM",
        "STEED",
        "STEEP",
        "KEEP",
        "PEEL",
        "HOSE",
        "POLE",
        "ROLE",
        "VOTE",
        "VIEWS",
        "SIDE",
        "TILE",
        "BONE",
        "BORN",
        "CORE",
        "TAPE",
        "TAPS",
        "TAF",
        "DIV",
        "REP",
        "REV",
        "THE",
        "TAG",
        "MAP",
        "MAC",
        "MAN",
        "MILS",
        "D1A",
        "M1N",
        "C5K",
        "R3F",
        "TVP",
        ".50 DIV",
        ".50 REP",
        "PN-80RE",
        "AB-5HEET-2",
        "H0LE-7",
        "X5/H0LE",
        "7075-T6",
        "6061",
        "1018 CRS",
        "AISI 4140",
        "S355",
        "C45E",
        "B1299",
        "G4244",
        "DEBURR",
        "ANODIZE",
        "HARDENED",
        "PRESS FIT",
        "SEE BOM",
        "PAINT BLACK",
        "MADE IN USA",
        "REVISIONS",
        "NOTED",
        "HOLED",
        "THROUGH",
        "THRUST",
        "A/F",
        "N/A",
        "W/O",
        "I/O",
        "10",
        "IO",
        "0.5",
        "5 0",
        "8-8",
        "1/4-20 UNC",
        "M8x1.25",
        "\u{fffd}",
        "\u{fffd}\u{fffd}LE",
        "",
        " ",
        "-",
    ] {
        assert_eq!(near_word(text), None, "{text}");
    }
}

/// What a word says never touches a number.
#[test]
fn no_number_is_changed() {
    for text in [
        "15LOT",
        "1 5HEET",
        "Ø5HEET",
        ".5HEET",
        "+5HEET",
        "105PLACES",
        "SIZE 10",
        "HOLE8",
        "NOTE5",
        "TOLERANCE5",
        "HOLE 0",
        "H00E",
        "2.0RILL",
        "D0T",
    ] {
        assert!(near_word(text).is_none_or(|n| n == ["1 SHEET"]), "{text}");
    }
    for w in words() {
        let text = format!("Ø10.05 {} 101", w.word.replace('O', "0"));
        for near in near_word(&text).unwrap_or_default() {
            assert!(
                near.starts_with("Ø10.05 ") && near.ends_with(" 101"),
                "{near}"
            );
        }
    }
}

/// A row as long as a page can be made to hold: marked, without proposals, and at once.
#[test]
fn a_very_long_text_is_marked_without_proposals() {
    let usual = "THRU 3/8 ".repeat(5000);
    assert_eq!((near_word(&usual), odd_fraction(&usual)), (None, None));
    let bad = format!("{usual} THRV 1/18");
    assert_eq!(
        (near_word(&bad), odd_fraction(&bad)),
        (Some(vec![]), Some(vec![]))
    );
}

#[test]
fn the_fractions_of_a_rule_are_usual() {
    let mut seen = 0;
    for below in [2, 4, 8, 16, 32, 64] {
        for above in (1..below).step_by(2) {
            seen += 1;
            for way in [
                format!("{above}/{below}"),
                format!("1 {above}/{below}"),
                format!("1-{above}/{below}"),
                format!("Ø{above}/{below} DRILL"),
                format!("2X R{above}/{below}"),
                format!("{above}/{below}\" THRU"),
                format!("±{above}/{below}"),
                format!("{above}/{below}DIA"),
            ] {
                assert_eq!(odd_fraction(&way), None, "{way}");
            }
        }
    }
    assert_eq!(seen, 63);
    // Each fraction that the chart of the drills has is one of them.
    for d in drills().filter(|d| d.name.contains('/')) {
        assert_eq!(odd_fraction(d.name), None, "{}", d.name);
    }
}

#[test]
fn a_fraction_that_no_rule_has_is_marked() {
    for (read, near) in [
        ("1/18", vec!["1/16"]),
        ("2 1/18", vec!["2 1/16"]),
        ("3/9", vec!["3/8"]),
        ("6/16", vec!["5/16", "9/16"]),
        ("Ø3/B THRU", vec!["Ø3/8 THRU"]),
        ("1/1G", vec!["1/16"]),
        ("S/8", vec!["5/8"]),
        ("1S/16", vec!["15/16"]),
        ("3/Z", vec![]),
        ("2/3", vec![]),
        ("17/33", vec![]),
        ("4/8 - 1 1/2", vec![]),
        ("71/16", vec!["11/16"]),
        ("1/2-3/9", vec!["1/2-3/8"]),
        ("1/18 X 3/9", vec!["1/16 X 3/8"]),
    ] {
        let got = odd_fraction(read);
        if read == "3/Z" {
            assert_eq!(got, None, "no look-alike makes a fraction of it");
            continue;
        }
        let mut got = got.unwrap_or_else(|| panic!("{read} has no mark"));
        got.sort();
        assert_eq!(got, near, "{read}");
    }
}

#[test]
fn what_is_no_fraction_is_left_alone() {
    for text in [
        "1/4-20",
        "3/8 - 16 UNC-2B",
        "10/32-20",
        "SCALE 1/3",
        "SCALE: 1/10",
        "1:2",
        "1/1",
        "2/1",
        "12/31/2027",
        "2027/01/02",
        "DATE 12/26",
        "A/F",
        "N/A",
        "SHEET 2/3",
        "M6-6H/6g",
        "H7/g6",
        "3.2/1.6",
        "1.5/3",
        "1/2.5",
        "G1/8",
        "AB3/9",
        "A-3/9",
        "38999/20",
        "03/04",
        "B/7",
        "3/\u{fffd}",
        "/",
        "3/",
        "/9",
        "4/0 AWG",
        "50/60 HZ",
        "1/A",
        "VIEW 3/B",
    ] {
        assert_eq!(odd_fraction(text), None, "{text}");
    }
}
