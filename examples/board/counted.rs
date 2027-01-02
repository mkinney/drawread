//! The counts of a set, read from the log that its judge leaves in target/check.
//! A line that is not understood gives no counts, never wrong ones: where a judge prints a sum beside its counts, they have to fit.
//! Provenance: original code.

/// How many answers of each kind. None: the judge of this set does not count that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub right: Option<u64>,
    pub right_marked: Option<u64>,
    pub wrong_marked: Option<u64>,
    /// With a mark, right or wrong: the judge does not say which.
    pub unsure: Option<u64>,
    /// Nothing was read, or "I do not know".
    pub nothing: Option<u64>,
    /// WRONG without a mark.
    pub silent: u64,
}

impl Counts {
    fn all(&self) -> u64 {
        let marked = [
            self.right,
            self.right_marked,
            self.wrong_marked,
            self.unsure,
        ];
        marked.into_iter().flatten().sum::<u64>() + self.nothing.unwrap_or(0) + self.silent
    }

    fn add(&mut self, other: Counts) {
        let put = |to: &mut Option<u64>, n: Option<u64>| {
            if let Some(n) = n {
                *to = Some(to.unwrap_or(0) + n);
            }
        };
        put(&mut self.right, other.right);
        put(&mut self.right_marked, other.right_marked);
        put(&mut self.wrong_marked, other.wrong_marked);
        put(&mut self.unsure, other.unsure);
        put(&mut self.nothing, other.nothing);
        self.silent += other.silent;
    }
}

pub fn both(mut a: Counts, b: Counts) -> Counts {
    a.add(b);
    a
}

/// `147 right; 195 right, marked; 23 WRONG` as counts. None when a word is no verdict, or one of the four is missing.
fn verdicts(text: &str) -> Option<Counts> {
    let mut out = Counts::default();
    let mut silent = None;
    let mut rest = text.trim();
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit())?;
        let n: u64 = rest[..digits].parse().ok()?;
        let after = &rest[digits..];
        let end = after
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(after.len());
        let one = match after[..end].trim_matches([' ', ',', ';']) {
            "right" => &mut out.right,
            "right, marked" | "right with a mark" => &mut out.right_marked,
            "wrong, marked" | "marked" | "other ones with a mark" => &mut out.wrong_marked,
            "nothing" => &mut out.nothing,
            "WRONG" | "WRONG without a mark" => &mut silent,
            _ => return None,
        };
        if one.replace(n).is_some() {
            return None;
        }
        rest = &after[end..];
    }
    out.silent = silent?;
    (out.right.is_some() && out.right_marked.is_some() && out.wrong_marked.is_some()).then_some(out)
}

/// All numbers of a row of a table, and nothing for a row with none.
fn numbers(row: &str) -> Vec<u64> {
    let words = row.split([' ', '|']).filter(|w| !w.is_empty());
    words.filter_map(|w| w.parse().ok()).collect()
}

/// The one line with `mark` in it: a sum before it, and the verdicts behind it, which have to give that sum.
pub fn summed(text: &str, mark: &str) -> Option<Counts> {
    let mut lines = text.lines().filter_map(|line| line.split_once(mark));
    let (before, said) = lines.next()?;
    let counts = verdicts(said)?;
    let sum = numbers(before).into_iter().next()?;
    (lines.next().is_none() && counts.all() == sum).then_some(counts)
}

/// The sum of all lines that begin with `head` and have their verdicts behind the last `mark`.
pub fn each(text: &str, head: &str, mark: &str) -> Option<Counts> {
    let mut out: Option<Counts> = None;
    for line in text.lines().filter(|line| line.starts_with(head)) {
        if let Some((_, said)) = line.rsplit_once(mark) {
            out = Some(both(out.unwrap_or_default(), verdicts(said)?));
        }
    }
    out
}

/// The row `all` of the table that stands before the line of this set.
pub fn by_angle(text: &str, head: &str) -> Option<Counts> {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|line| line.starts_with(head))?;
    let before = lines[..at].iter().rev();
    let row = before
        .map(|line| line.trim())
        .find(|line| line.starts_with("all "))?;
    let [right, right_marked, wrong_marked, silent, nothing] = numbers(row).try_into().ok()?;
    let counts = Counts {
        right: Some(right),
        right_marked: Some(right_marked),
        wrong_marked: Some(wrong_marked),
        nothing: Some(nothing),
        unsure: None,
        silent,
    };
    (numbers(lines[at]).first() == Some(&counts.all())).then_some(counts)
}

/// The first table of doors.py: right, unsure, none, WRONG, all.
pub fn signs(text: &str) -> Option<Counts> {
    let table = text.lines().skip_while(|line| !line.starts_with("door "));
    let row = table.skip(1).find(|line| line.starts_with("all "))?;
    let [right, unsure, nothing, silent, all] = numbers(row).try_into().ok()?;
    let counts = Counts {
        right: Some(right),
        unsure: Some(unsure),
        nothing: Some(nothing),
        silent,
        ..Counts::default()
    };
    (counts.all() == all).then_some(counts)
}

/// The table of score.py. What the PDF names itself is not read, and not counted; what was invented is wrong in silence too.
pub fn sheets(text: &str) -> Option<Counts> {
    let mut rows = text.lines().filter(|line| line.starts_with("all "));
    let row = numbers(rows.next()?);
    let [
        right,
        right_marked,
        asked,
        wrong_marked,
        wrong,
        named,
        invented,
        texts,
    ] = row.try_into().ok()?;
    let counts = Counts {
        right: Some(right),
        right_marked: Some(right_marked),
        wrong_marked: Some(wrong_marked),
        nothing: Some(asked),
        unsure: None,
        silent: wrong + invented,
    };
    (counts.all() + named == texts + invented).then_some(counts)
}

/// The two tables of tests/hand.rs, by level: right, right with a mark, wrong with a mark, WRONG, nothing, all.
pub fn by_hand(text: &str) -> Option<Counts> {
    let mut out = Counts::default();
    for head in ["open: | right |", "test only: | right |"] {
        let table = text.lines().skip_while(|line| !line.starts_with(head));
        let rows = table.skip(1).take_while(|line| line.starts_with('|'));
        let mut some = false;
        for row in rows.filter(|row| !row.starts_with("|---")) {
            let [right, right_marked, wrong_marked, silent, nothing, all] =
                numbers(row).try_into().ok()?;
            let counts = Counts {
                right: Some(right),
                right_marked: Some(right_marked),
                wrong_marked: Some(wrong_marked),
                nothing: Some(nothing),
                unsure: None,
                silent,
            };
            if counts.all() != all {
                return None;
            }
            out.add(counts);
            some = true;
        }
        if !some {
            return None;
        }
    }
    Some(out)
}

/// `weak: 3432 pages, seed 1, ...: 1415 / 800 / 1134 / 24 / 59`. A row of its table begins with `weak: ` too.
pub fn weak(text: &str) -> Option<Counts> {
    let line = text
        .lines()
        .find(|line| line.starts_with("weak: ") && line.contains(" pages, seed "))?;
    let (before, said) = line.rsplit_once(": ")?;
    let cells = said.split(" / ").map(|n| n.trim().parse().ok());
    let cells: Vec<u64> = cells.collect::<Option<_>>()?;
    let [right, right_marked, wrong_marked, silent, nothing] = cells.try_into().ok()?;
    let counts = Counts {
        right: Some(right),
        right_marked: Some(right_marked),
        wrong_marked: Some(wrong_marked),
        nothing: Some(nothing),
        unsure: None,
        silent,
    };
    (numbers(before).first() == Some(&counts.all())).then_some(counts)
}

/// A row for each issue: `#19  3 WRONG  0 GONE  8 marked  2 right, marked  2 right`. A text that is gone without a mark is wrong in silence.
pub fn examples(text: &str) -> Option<Counts> {
    let mut out = Counts::default();
    let rows = text
        .lines()
        .filter(|l| l.starts_with('#') && l.contains(" GONE "));
    for row in rows {
        let (_, said) = row.split_once("  ")?;
        let (wrong, said) = said.split_once(" WRONG  ")?;
        let (gone, said) = said.split_once(" GONE  ")?;
        let gone: u64 = gone.trim().parse().ok()?;
        let wrong: u64 = wrong.trim().parse().ok()?;
        out.add(verdicts(&format!("{} WRONG, {said}", wrong + gone))?);
    }
    let line = text.lines().find(|line| line.starts_with("sure: "))?;
    (numbers(line).first() == Some(&out.all())).then_some(out)
}

/// Pages whose ink can be one number or two: a sure answer is wrong in silence. Its judge asks no more.
pub fn gaps(text: &str) -> Option<Counts> {
    text.lines().find(|line| line.starts_with("gaps: "))?;
    let sure = text.lines().filter_map(|line| {
        let (n, what) = line.strip_prefix("one or two: ")?.split_once(' ')?;
        (what == "sure").then(|| n.parse::<u64>().ok())
    });
    Some(Counts {
        silent: sure.sum::<Option<u64>>()?,
        ..Counts::default()
    })
}

/// `level: 4032 pages, the size is right and sure in 1460, WRONG without a mark 119`. The rest is not told apart.
pub fn sizes(text: &str) -> Option<Counts> {
    let (mut right, mut silent, mut pages) = (0, 0, 0);
    for line in text.lines() {
        let Some((before, said)) = line.split_once(" pages, the size is right and sure in ") else {
            continue;
        };
        let (a, b) = said.split_once(", WRONG without a mark ")?;
        pages += numbers(before).last()?;
        right += a.parse::<u64>().ok()?;
        silent += b.trim().parse::<u64>().ok()?;
    }
    let line = text.lines().find(|line| line.starts_with("sizes: "))?;
    (pages > 0 && numbers(line).first() == Some(&pages)).then_some(Counts {
        right: Some(right),
        silent,
        ..Counts::default()
    })
}

/// The sizes and notes of the five whole sheets (#54). A text in pieces has all its letters right and a mark. What is WRONG without a mark
/// counts wherever it stands: in the title block and between the lines too, a row of the log for each.
pub fn goldens(text: &str) -> Option<Counts> {
    let line = text.lines().find(|line| line.starts_with("whole: "))?;
    let (line, _) = line.split_once("; junk: ")?;
    let (before, said) = line.rsplit_once(": ")?;
    let (pieces, said): (Vec<&str>, Vec<&str>) = said
        .split("; ")
        .partition(|one| one.ends_with(" in pieces"));
    let pieces = pieces
        .iter()
        .map(|one| numbers(one).into_iter().sum::<u64>());
    let mut counts = verdicts(&said.join("; "))?;
    counts.right_marked = counts.right_marked.map(|n| n + pieces.sum::<u64>());
    if numbers(before).first() != Some(&counts.all()) {
        return None;
    }
    let rows = text
        .lines()
        .filter(|line| line.starts_with("WRONG WITHOUT A MARK: "));
    counts.silent = counts.silent.max(rows.count() as u64);
    Some(counts)
}

/// The sums of what `cargo test` printed: its rows `test result: ok. 5 passed; 0 failed; ...`.
pub fn tests(text: &str) -> Option<Counts> {
    let (mut passed, mut failed) = (0, 0);
    let rows = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("test result: "));
    for row in rows {
        let count = |what: &str| -> Option<u64> {
            let mut parts = row.split(['.', ';']);
            let n = parts.find_map(|part| part.trim().strip_suffix(what))?;
            n.trim().parse().ok()
        };
        passed += count(" passed")?;
        failed += count(" failed")?;
    }
    (passed + failed > 0).then_some(Counts {
        right: Some(passed),
        silent: failed,
        ..Counts::default()
    })
}
