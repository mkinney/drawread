//! Draws the data of the board as small SVGs for the front page: three badges and one table. Green is only what is right.
//! What is not measured yet is no failure and is never red. What is WRONG without a mark is red.
//! Each picture brings its own ground, so it can be read on a light and on a dark page.
//! Provenance: the badge, the look and the rows of the table are from mkinney/drawing-to-part, tools/score/src/picture.rs (Apache-2.0, ours).

use crate::counted::Counts;
use crate::data::{Board, From};
use crate::sets::{COMING, FRAMES, GOLDENS, Run, SETS, TESTS};

pub const GREEN: &str = "#1a7f37";
pub const RED: &str = "#b42318";
pub const BLUE: &str = "#1f6098";
pub const GREY: &str = "#59636e";

/// Pixels: the table is as wide as a phone shows it nearly in full size.
const WIDE: usize = 440;
const ROW: usize = 24;
const EDGE: usize = 12;
/// The middle of each column: right, right with a mark, wrong with a mark, nothing, WRONG.
const COLUMNS: [usize; 5] = [196, 249, 303, 356, 408];

const STYLE: &str = ".g{fill:#fff;stroke:#d1d9e0}.h{fill:#f2f4f7}.l{stroke:#d1d9e0}text{fill:#1f2328;font:13px -apple-system,'Segoe UI',Helvetica,Arial,sans-serif}\
.b{font-weight:600}.q{fill:#59636e}.ok{fill:#1a7f37;font-weight:600}.bad{fill:#b42318;font-weight:700}.m{text-anchor:middle}\
@media(prefers-color-scheme:dark){.g{fill:#0d1117;stroke:#3d444d}.h{fill:#1a2028}.l{stroke:#3d444d}text{fill:#f0f6fc}.q{fill:#9ba4ae}.ok{fill:#4ac15f}.bad{fill:#ff8078}}";

/// Text as it may stand in an SVG, in an attribute too.
fn escaped(text: &str) -> String {
    let one = |c: char| match c {
        '&' => "&amp;".to_string(),
        '<' => "&lt;".to_string(),
        '>' => "&gt;".to_string(),
        '"' => "&quot;".to_string(),
        '\'' => "&#39;".to_string(),
        c if c.is_control() => " ".to_string(),
        c => c.to_string(),
    };
    text.chars().map(one).collect()
}

/// 65915 as 65,915.
fn number(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn badge(label: &str, says: &str, ground: &str) -> String {
    // No font is at hand to measure with: each text gets a length, and the reader's font is fitted to it.
    let long = |text: &str| text.chars().count() * 13 / 2;
    let (a, b) = (long(label), long(says));
    let (left, wide) = (a + 12, a + b + 24);
    let (label, says) = (escaped(label), escaped(says));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{wide}\" height=\"20\" viewBox=\"0 0 {wide} 20\" role=\"img\" aria-label=\"{label}: {says}\">\
         <title>{label}: {says}</title><clipPath id=\"c\"><rect width=\"{wide}\" height=\"20\" rx=\"3\"/></clipPath>\
         <g clip-path=\"url(#c)\"><rect width=\"{left}\" height=\"20\" fill=\"#3d444d\"/><rect x=\"{left}\" width=\"{}\" height=\"20\" fill=\"{ground}\"/></g>\
         <g fill=\"#fff\" font-family=\"Verdana,'DejaVu Sans',sans-serif\" font-size=\"11\">\
         <text x=\"6\" y=\"14\" textLength=\"{a}\" lengthAdjust=\"spacingAndGlyphs\">{label}</text>\
         <text x=\"{}\" y=\"14\" textLength=\"{b}\" lengthAdjust=\"spacingAndGlyphs\">{says}</text></g></svg>\n",
        b + 12,
        left + 6
    )
}

/// The sizes and notes of the five whole sheets that are read right and sure. A right one with a mark is a question to a person, so it is
/// not green. What is WRONG counts wherever it stands on them. A badge has no room for a day, so it has no number of an older run.
pub fn badge_of_goldens(board: &Board) -> String {
    let Some(row) = board.row(GOLDENS) else {
        return badge("goldens", "not measured yet", GREY);
    };
    if !board.is_new(row) {
        return badge("goldens", "not counted", GREY);
    }
    let c = &row.counts;
    let right = c.right.unwrap_or(0);
    let marked = [c.right_marked, c.wrong_marked, c.nothing];
    let others = marked.into_iter().flatten().sum::<u64>() + c.silent;
    let wrong = c.silent + board.row(FRAMES).map_or(0, |row| row.counts.silent);
    let says = format!(
        "{} of {} texts right and sure",
        number(right),
        number(right + others)
    );
    if wrong > 0 {
        let says = format!("{says}, {} WRONG", number(wrong));
        return badge("goldens", &says, RED);
    }
    let all = right > 0 && others == 0 && !row.from.red;
    badge("goldens", &says, if all { GREEN } else { BLUE })
}

pub fn badge_of_tests(board: &Board) -> String {
    let last = board.last(Run::Check);
    let red = last.is_some_and(|from| from.red);
    let row = board.row(TESTS).filter(|row| board.is_new(row));
    let Some(row) = row else {
        return match red {
            true => badge("tests", "the check is red", RED),
            false => badge("tests", "not counted", GREY),
        };
    };
    let passed = number(row.counts.right.unwrap_or(0));
    match (row.counts.silent, red) {
        (0, false) => badge("tests", &format!("{passed} passed"), GREEN),
        (0, true) => badge("tests", &format!("{passed} passed, the check is red"), RED),
        (failed, _) => badge("tests", &format!("{passed} passed, {failed} failed"), RED),
    }
}

/// Green only at 0, and with each set of the check counted in its last run. The sum of a part of them is no number for the front page.
pub fn badge_of_wrong(board: &Board) -> String {
    let label = "wrong without a mark";
    let (wrong, missing) = board.silent();
    let red = board.last(Run::Check).is_none_or(|from| from.red);
    match (wrong, missing) {
        (0, 0) if !red => badge(label, "0", GREEN),
        (0, 0) => badge(label, "0, the check is red", GREY),
        (_, 0) => badge(label, &number(wrong), RED),
        (0, _) => badge(label, "not all is counted", GREY),
        _ => badge(label, "not all is counted", RED),
    }
}

/// The first letters of a commit.
fn short(from: &From) -> String {
    from.commit.chars().take(7).collect()
}

/// The rows of the table, one below the other.
struct Table {
    body: String,
    y: usize,
}

impl Table {
    /// A text in this row. `class`: the look.
    fn text(&mut self, x: usize, class: &str, text: &str) {
        let y = self.y + 16;
        self.body += &format!(
            "<text x=\"{x}\" y=\"{y}\" class=\"{class}\">{}</text>",
            escaped(text)
        );
    }

    fn line(&mut self) {
        self.y += ROW;
        self.body += &format!("<path d=\"M1 {0}H{1}\" class=\"l\"/>", self.y, WIDE - 1);
    }

    fn head(&mut self, name: &str) {
        self.body += &format!(
            "<rect x=\"1\" y=\"{}\" width=\"{}\" height=\"{ROW}\" class=\"h\"/>",
            self.y,
            WIDE - 2
        );
        self.text(EDGE, "b", name);
        for (x, text) in COLUMNS
            .into_iter()
            .zip(["right", "right ?", "wrong ?", "nothing"])
        {
            self.text(x, "m q", text);
        }
        self.text(COLUMNS[4], "m b", "WRONG");
        self.line();
    }

    fn counted(&mut self, name: &str, c: &Counts) {
        self.text(EDGE, "", name);
        let cell = |n: Option<u64>| n.map_or("–".to_string(), number);
        self.text(COLUMNS[0], "m", &cell(c.right));
        if let Some(unsure) = c.unsure {
            let between = (COLUMNS[1] + COLUMNS[2]) / 2;
            self.text(between, "m", &format!("{}*", number(unsure)));
        } else {
            self.text(COLUMNS[1], "m", &cell(c.right_marked));
            self.text(COLUMNS[2], "m", &cell(c.wrong_marked));
        }
        self.text(COLUMNS[3], "m q", &cell(c.nothing));
        let look = if c.silent == 0 { "m ok" } else { "m bad" };
        self.text(COLUMNS[4], look, &number(c.silent));
    }

    /// The sets of one run. Each row that is not of the last check says of which day and commit it is.
    fn sets(&mut self, board: &Board, run: Run) {
        for set in SETS.iter().filter(|set| set.run == run) {
            let Some(row) = board.row(set.name) else {
                if COMING.contains(&set.log) && set.name != GOLDENS {
                    continue;
                }
                self.text(EDGE, "", set.title);
                self.text(COLUMNS[2], "m q", "not measured yet");
                self.line();
                continue;
            };
            self.counted(set.title, &row.counts);
            if run == Run::Daily || !board.is_new(row) {
                self.of(&row.from);
            }
            self.line();
        }
    }

    /// Of which run the row above is.
    fn of(&mut self, from: &From) {
        self.y += ROW - 8;
        let commit = short(from);
        let of = if commit.is_empty() {
            "a run by hand".to_string()
        } else {
            format!("commit {commit}")
        };
        self.text(EDGE, "q", &format!("of {}, {of}", from.day));
    }

    /// A line of small print.
    fn note(&mut self, class: &str, text: &str) {
        self.text(EDGE, class, text);
        self.y += ROW - 4;
    }
}

pub fn table(board: &Board) -> String {
    let mut t = Table {
        body: String::new(),
        y: 6,
    };
    let last = board.last(Run::Check);
    let commit = last.map(short).unwrap_or_default();
    let day = last.map(|from| from.day.as_str()).unwrap_or_default();
    let name = if commit.is_empty() {
        "Numbers of a run by hand".to_string()
    } else {
        format!("Commit {commit} of {day}")
    };
    t.text(EDGE, "b", &name);
    match last {
        Some(from) if from.red => t.text(250, "bad", "its check is RED"),
        Some(_) => t.text(250, "ok", "its check is green"),
        None => t.text(250, "q", "not checked yet"),
    }
    t.y += ROW + 4;

    t.head("The check of main");
    t.sets(board, Run::Check);
    let (wrong, missing) = board.silent();
    t.text(EDGE, "b", "All WRONG of the check");
    match (wrong, missing) {
        (0, 0) => t.text(COLUMNS[4], "m ok", "0"),
        (_, 0) => t.text(COLUMNS[4], "m bad", &number(wrong)),
        _ => t.text(COLUMNS[3], "m q", "not all is counted"),
    }
    t.line();
    t.text(EDGE, "", "Rust tests");
    match board.row(TESTS) {
        Some(row) => {
            let passed = row.counts.right.unwrap_or(0);
            let says = format!("{} passed", number(passed));
            t.text(COLUMNS[1], "m", &says);
            let look = if row.counts.silent == 0 { "q" } else { "bad" };
            let says = format!("{} failed", number(row.counts.silent));
            t.text(COLUMNS[3], &format!("m {look}"), &says);
            if !board.is_new(row) {
                t.of(&row.from);
            }
        }
        None => t.text(COLUMNS[2], "m q", "not counted"),
    }
    t.line();
    t.head("Once a day");
    t.sets(board, Run::Daily);

    t.y += 4;
    if missing > 0 {
        let says = format!("Sets without numbers of the last check: {missing}.");
        t.note("bad", &says);
    }
    if board.last(Run::Daily).is_some_and(|from| from.red) {
        t.note(
            "bad",
            "The last daily run is RED: what it did not count is older.",
        );
    }
    t.note(
        "q",
        "WRONG: wrong, and nothing says so. It has to become 0.",
    );
    t.note("q", "?: with a mark that says that it is not sure.");
    t.note(
        "q",
        "*: with a mark, and its judge does not say if it is right.",
    );
    t.note("q", "–: its judge does not count that.");
    let high = t.y + 8;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDE}\" height=\"{high}\" viewBox=\"0 0 {WIDE} {high}\" role=\"img\" aria-label=\"What is read right and wrong today\">\
         <title>What is read right and wrong today</title><style>{STYLE}</style>\
         <rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"6\" class=\"g\"/>{}</svg>\n",
        WIDE - 1,
        high - 1,
        t.body
    )
}

/// Each picture with the name of its file.
pub fn all(board: &Board) -> [(&'static str, String); 4] {
    [
        ("badge-goldens.svg", badge_of_goldens(board)),
        ("badge-tests.svg", badge_of_tests(board)),
        ("badge-wrong.svg", badge_of_wrong(board)),
        ("table.svg", table(board)),
    ]
}
