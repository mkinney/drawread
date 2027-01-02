//! Logs for the tests of the board, in the words of the judges. The numbers are made up, and nothing in them is WRONG but for one text that
//! was invented on a damaged sheet, and 13 numbers that were made up beside a screenshot.
//! Below them: whatever is changed in such a log, no set may get another number by it.
//! Provenance: original code.

use crate::sets::SETS;
use crate::tests::checked;
use std::collections::BTreeSet;

const DOORS: &str = "door             by    right  unsure  none  WRONG   all\n\
    letters          font     85     117    14      0   216\n\
    letters-filled   hand    620    1005    75      0  1700\n\
    all                      705    1122    89      0  1916\n\n\
    By where the letters are from: a typeface that the teaching had, strokes of our own\n\
    door       by                right  unsure  none  WRONG   all\n\
    all doors  font, taught        191     394    22      0   607\n\
    all doors  hand                514     728    67      0  1309\n\
    all                            705    1122    89      0  1916\n\n\
    WRONG without a mark: 0\n\n";

const ANGLES: &str = "angle  right  right, marked  wrong, marked  WRONG  nothing\n\
    \x20   0     40             74             23      0        7\n\
    \x20  90     24            185            176      0       47\n\
    \x20 all     64            259            199      0       54\n";

const SURE: &str = "#24  GONE  2 .5 in stencil-slanted, its own blank, at 90 degrees: nothing\n\
    issue  WRONG  GONE  marked  right, marked  right\n\
    #2  0 WRONG  0 GONE  16 marked  153 right, marked  55 right\n\
    #19  0 WRONG  0 GONE  8 marked  2 right, marked  2 right\n\
    sure: 236 examples, 0 WRONG without a mark, 0 with a text gone and no mark\n\
    As the list of known faults says\n";

const BESIDE: &str = "15 sizes beside 25, on its head: 1 right, 145 right, marked, 118 wrong, marked, 0 WRONG, 6 nothing\n\
    15 sizes beside 25, level: 175 right, 52 right, marked, 41 wrong, marked, 0 WRONG, 2 nothing\n\
    9 sizes beside 25, 12.5, R4 and SECTION, on its head: 1 right, 75 right, marked, 81 wrong, marked, 0 WRONG, 5 nothing\n\
    9 sizes beside 25, 12.5, R4 and SECTION, level: 110 right, 32 right, marked, 18 wrong, marked, 0 WRONG, 2 nothing\n\
    beside: 864 values beside level texts, 0 WRONG without a mark\n\
    As the list of known faults says\n";

const TESTS: &str = "test hands_of_all_levels ... ok\n\
    open: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n|---|---|---|---|---|---|---|\n\
    | sign | 280 | 812 | 522 | 0 | 323 | 1937 |\n| touch | 0 | 0 | 10 | 0 | 43 | 53 |\n| near | 33 | 112 | 221 | 0 | 37 | 403 |\n\
    | fraction | 0 | 3 | 115 | 0 | 11 | 129 |\n| word | 6 | 32 | 125 | 0 | 8 | 171 |\n| row | 0 | 2 | 24 | 0 | 1 | 27 |\n\
    | number | 2 | 29 | 55 | 0 | 3 | 89 |\n| size | 5 | 10 | 222 | 0 | 9 | 246 |\n\
    open, single signs by book: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n\
    |---|---|---|---|---|---|---|\n| fox | 280 | 812 | 522 | 0 | 323 | 1937 |\n\
    test only: | right | right, marked | wrong, marked | WRONG without a mark | nothing | all |\n|---|---|---|---|---|---|---|\n\
    | sign | 115 | 214 | 120 | 0 | 63 | 512 |\n| touch | 0 | 0 | 0 | 0 | 0 | 0 |\n| near | 0 | 0 | 0 | 0 | 0 | 0 |\n\
    | fraction | 0 | 0 | 0 | 0 | 0 | 0 |\n| word | 1 | 2 | 3 | 0 | 4 | 10 |\n| row | 0 | 0 | 0 | 0 | 0 | 0 |\n\
    | number | 0 | 0 | 0 | 0 | 0 | 0 |\n| size | 0 | 0 | 0 | 0 | 0 | 0 |\n\
    531 values: 170 right; 195 right, marked; 166 wrong, marked; 0 WRONG; 0 nothing\n\
    531 values turned: 46 right; 168 right, marked; 298 wrong, marked; 0 WRONG; 19 nothing\n\
    test values each_value_gives_what_the_lists_say ... ok\ntests: 142 ran, 0 are red\n";

const GAPS: &str = "only one of them: 320 other signs, with a mark\nonly one of them: 74 sure\none or two: 64 both readings, with a mark\n\
    one or two: 2 not one number, with a mark\none or two: 40 other signs, with a mark\n\
    gaps: 500 pages, seed 1; 106 can be one number or two, 2 of them without a mark or a reading\nAs the list of known faults says\n\
    before: 10 pages with a blank before the point: 4 right, 3 right, marked, 2 wrong, marked, 1 nothing, 0 WRONG without a mark\n\
    As the list of known faults says\n\
    rows: 3057 texts on 700 pages with more than one text: 692 right, 896 right with a mark, 1469 other ones with a mark, 0 WRONG without a mark\n";

fn sheets(invented: u64) -> String {
    format!(
        "What the reader hands on\n\
         style  letters  right  right, marked  asked  wrong, marked  WRONG  named  INVENTED  texts\n\
         scan   by hand  0      0              3      2              0      0      {invented}         5\n\
         tidy   plain    57     4              0      0              0      1300   0         1361\n\
         all             57     4              3      2              0      1300   {invented}         1366\n\
         The signs of a size, one by one, plain (texts that the PDF named are left out)\n\
         \x20 digits  2808  1569  122  0  4499\n\
         WRONG WITHOUT A MARK: {invented} (0 texts and {invented} invented)\n"
    )
}

/// What the small and the large set of screenshots print.
const SHOTS: &str = "look       nothing  marked  WRONG  made up  all\ncut-start        1      27      8        0   36\n\n\
    shots: 324 screenshots of whole dimensions: 171 right; 70 right, marked; 81 wrong, marked; 0 WRONG; 2 nothing. 106 cut off: 12 nothing; 94 marked; 0 WRONG. 13 made up\n";

/// The five whole sheets: right, right with a mark, in pieces, and with `wrong` texts in the title block that are WRONG.
pub fn whole([right, marked, pieces]: [u64; 3], wrong: u64) -> String {
    let row = "WRONG WITHOUT A MARK: 04-step-block 100 frame Step block WRONG step block\n";
    format!(
        "      view                right  right, marked      in pieces  wrong, marked          WRONG        nothing   all\n\
         size  100                 {right}             {marked}              {pieces}              0              0              0    {}\n\
         size  200-jpeg             10              0              0              0              0              0    10\n\
         frame 100                  67             35              0             25              {wrong}              0   {}\n\
         frame 200-jpeg              0              0              0              0              0              0     0\n\
         junk  100                  52 with a mark, 0 without one\n{}\
         whole: {} sizes and notes on whole sheets: {} right; {marked} right, marked; {pieces} in pieces; 0 wrong, marked; 0 WRONG; 0 nothing; junk: 52 with a mark, 0 without one\n",
        right + marked + pieces,
        127 + wrong,
        row.repeat(wrong as usize),
        right + marked + pieces + 10,
        right + 10
    )
}

/// What the judges of today print, and no log of those that are still to come.
pub fn today(name: &str) -> Option<String> {
    let text = match name {
        "tests" => TESTS.into(),
        "signs" => format!(
            "{DOORS}doors: 1916 answers, 0 are not those of tests/answers/doors.tsv\n\
             1728 words: 627 right, 708 right, marked, 393 marked, 0 WRONG\n\nalike: 1728 answers, 0 are not those of tests/answers/alike.tsv\n\
             {ANGLES}traps: 576 values at an angle, 0 WRONG without a mark\nAs the list of known faults says\n{BESIDE}{SURE}"
        ),
        "cad" => "cad: 24 pictures of dimensions of CAD programs: 14 right; 7 right, marked; 3 wrong, marked; 0 WRONG; 0 nothing\n".into(),
        "cadfonts" => "cadfonts: 24 signs and texts in 10 fonts of CAD drawings: 12 right, 7 right, marked, 3 wrong, marked, 0 WRONG, 2 nothing\n".into(),
        "limits" => "limits: two limits: 170 right, 818 right, marked, 548 wrong, marked, 0 WRONG, 0 nothing\n\
            limits: angle, limits: 121 right, 393 right, marked, 1020 wrong, marked, 0 WRONG, 2 nothing\n\
            limits: 3072 values with a small ring, 0 WRONG without a mark\nAs the list says\n".into(),
        "sheets" => sheets(0),
        "gaps" => GAPS.into(),
        "weak" => "weak: 2 right, 1 right, marked, 1 wrong, marked, 0 WRONG, 1 nothing\n\
            weak: 10 pages, seed 1, right / right, marked / wrong, marked / WRONG / nothing: 4 / 3 / 2 / 0 / 1\n".into(),
        "signs-large" => DOORS.into(),
        "chance" => format!("{ANGLES}chance: 576 values at an angle, seed 1, 0 WRONG without a mark\nAs the list of known faults says\n"),
        "sizes" => "level: 4032 pages, the size is right and sure in 1460, WRONG without a mark 119\n\
            beside a level digit: 2000 pages, the size is right and sure in 481, WRONG without a mark 9\nsizes: 6032 pages, seed 1, 128 WRONG without a mark\n".into(),
        "damaged" => sheets(1),
        _ => return None,
    };
    Some(text)
}

/// The same with the judges of #54, #57, #58 and #68.
pub fn log(name: &str) -> Option<String> {
    let text = match name {
        "whole" => whole([257, 39, 4], 0),
        "usual" => "usual: 586 metric rows in two fonts: 391 right, 195 right, marked, 0 marked, 0 WRONG\n\
            usual: 552 inch rows in two fonts: 200 right, 299 right, marked, 53 marked, 0 WRONG\n".into(),
        "lost" => "lists       45 right    27 right, marked    25 marked     0 WRONG\nwords       59 right    10 right, marked     6 marked     0 WRONG\n\
            lost: 821 pages with signs that look like lines: 104 right, 37 right, marked, 31 marked, 0 WRONG without a mark\nAs the list of known faults says\n".into(),
        "shots" | "screenshots" => SHOTS.into(),
        _ => return today(name),
    };
    Some(text)
}

/// A line of a log that is gone, there twice, or has another word or number: a set has the same counts then, or none, and never other ones.
#[test]
fn no_change_of_a_line_gives_another_number() {
    // What a judge says only once has nothing to be held against.
    let once = ["142", "1460", "481", "13"];
    let mut refused = BTreeSet::new();
    for set in &SETS {
        let text = log(set.log).expect("a log");
        let good = (set.read)(&text).expect("counts");
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let mut others = vec![String::new(), format!("{line}\n{line}\n")];
            for (at, word) in line.split(' ').enumerate() {
                let mut words: Vec<String> = line.split(' ').map(str::to_string).collect();
                words[at] = match word.parse::<u64>() {
                    Ok(_) if once.contains(&word) => continue,
                    Ok(n) => (n + 1).to_string(),
                    Err(_) if word.is_empty() => continue,
                    Err(_) => "other".to_string(),
                };
                others.push(words.join(" ") + "\n");
            }
            for other in others {
                let mut text: Vec<String> = lines.iter().map(|l| format!("{l}\n")).collect();
                text[i] = other.clone();
                match (set.read)(&text.concat()) {
                    Some(counts) => assert_eq!(counts, good, "{}: {line} -> {other}", set.name),
                    None => _ = refused.insert(set.name),
                }
            }
        }
    }
    assert_eq!(refused.len(), SETS.len(), "each set looks at its log");
}

/// The cases of the review of #69, with what the judge prints when main is red: the rows once more, behind the sum.
#[test]
fn what_stands_behind_the_sum_is_not_counted() {
    let text = today("signs").expect("a log");
    let good = checked("none", "");
    let more = "Not as the list of known faults says:\n  new: count: 15 sizes beside 25, on its head: 1 right, 145 right, marked, 118 wrong, marked, 7 WRONG, 6 nothing\n  \
        not wrong any more, take it out of the list: count: 15 sizes beside 25, on its head: 1 right, 145 right, marked, 118 wrong, marked, 6 WRONG, 6 nothing\n";
    let sum = "beside level texts, 0 WRONG without a mark\n";
    let board = checked("signs", &text.replace(sum, &format!("{sum}{more}")));
    for set in ["on-head", "level"] {
        assert_eq!(board.row(set), good.row(set));
    }
    let new = "9 sizes beside NOTE, on its head: 1 right, 0 right, marked, 0 wrong, marked, 7 WRONG, 0 nothing\nbeside: ";
    let sure = "one or two: 9 sure, one reading\none or two: 2 not one";
    for (name, file, was, is) in [
        (
            "on-head",
            "signs",
            "SECTION, on its head: ",
            "SECTION, head down: ",
        ),
        ("level", "signs", "beside: ", new),
        ("gaps", "gaps", "one or two: 2 not one", sure),
        (
            "gaps",
            "gaps",
            "one or two: 40 other",
            "one or two: 9 sure\none or two: 31 other",
        ),
        // Two columns that changed places have the same sum.
        (
            "signs",
            "signs",
            "all                      705    1122",
            "all                      1122    705",
        ),
    ] {
        let set = SETS.iter().find(|s| s.name == name).expect("a set");
        let text = today(file).expect("a log");
        assert!(text.contains(was) && (set.read)(&text).is_some());
        assert_eq!((set.read)(&text.replacen(was, is, 1)), None, "{is}");
    }
}
