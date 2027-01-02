//! Counts, and how they stand in a log: as words behind numbers, or as a table. judges.rs says which judge prints what.
//!
//! What is not understood gives no counts, never wrong ones. So nothing is read by its place alone: a table needs the head that is known,
//! and its rows have to add up to its last one; a number needs the word that says what it counts; and a line that should be there once is
//! refused when it is there twice.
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
    pub fn all(&self) -> u64 {
        let marked = [
            self.right,
            self.right_marked,
            self.wrong_marked,
            self.unsure,
        ];
        marked.into_iter().flatten().sum::<u64>() + self.nothing.unwrap_or(0) + self.silent
    }

    pub fn add(&mut self, other: Counts) {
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

/// `147 right; 195 right, marked; 23 WRONG` as counts. None when a word is no verdict, or is there twice, or one of the four is missing.
pub fn verdicts(text: &str) -> Option<Counts> {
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

/// All numbers of a line, without its words.
pub fn numbers(line: &str) -> Vec<u64> {
    let words = line.split([' ', '|']).filter(|w| !w.is_empty());
    words.filter_map(|w| w.parse().ok()).collect()
}

/// The number that stands right before these words, which are there once: 23 for ` WRONG` in `531 values, 23 WRONG`.
pub fn before(line: &str, words: &str) -> Option<u64> {
    let (before, after) = line.split_once(words)?;
    let n = before.rsplit([' ', '(']).next()?;
    (!after.contains(words)).then(|| n.parse().ok())?
}

/// The place of the one line that begins so. None when there is none, or more than one.
pub fn only(lines: &[&str], head: &str) -> Option<usize> {
    let mut at = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(head));
    let (first, _) = at.next()?;
    at.next().is_none().then_some(first)
}

/// The one line with `mark` in it: the sum of its texts is its first number, and the verdicts behind it have to give that sum.
pub fn summed(text: &str, mark: &str) -> Option<Counts> {
    let mut lines = text.lines().filter_map(|line| line.split_once(mark));
    let (before, said) = lines.next()?;
    let counts = verdicts(said)?;
    let sum = numbers(before).into_iter().next()?;
    (lines.next().is_none() && counts.all() == sum).then_some(counts)
}

/// The rows right above `at` that are `name: verdicts`, from the last one up. The first line that is none ends them: so a row that is not
/// understood is missing, and the sum has to show it.
pub fn rows_above<'a>(lines: &[&'a str], at: usize) -> Vec<(&'a str, Counts)> {
    let row = |line: &&'a str| {
        let (name, said) = line.rsplit_once(": ")?;
        Some((name, verdicts(said)?))
    };
    lines[..at].iter().rev().map_while(row).collect()
}

/// The last N numbers of the rows of a table: the lines behind the one that has just the words of `head`, until the row `all`. Each of them
/// has to have its numbers, and they have to add up to those of `all`, which are given back. `lines` begin with that head, or come to it.
pub fn table<const N: usize>(lines: &[&str], head: &str) -> Option<[u64; N]> {
    let words = |line: &str| line.split_whitespace().eq(head.split_whitespace());
    let at = lines.iter().position(|line| words(line))?;
    let mut sum = [0; N];
    for (i, line) in lines[at + 1..].iter().enumerate() {
        let cells: Vec<&str> = line.split_whitespace().collect();
        let first = cells.len().checked_sub(N)?;
        let row: Option<Vec<u64>> = cells[first..].iter().map(|n| n.parse().ok()).collect();
        let row: [u64; N] = row?.try_into().ok()?;
        if cells[0] == "all" && first == 1 {
            return (i > 0 && sum == row).then_some(row);
        }
        for (to, n) in sum.iter_mut().zip(row) {
            *to += n;
        }
    }
    None
}
