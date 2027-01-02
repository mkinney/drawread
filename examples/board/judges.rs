//! What each judge prints, as counts. Where it says a number twice, as rows and as a sum, both have to be the same: that is how a row that
//! is renamed, new, missing or there twice is seen. What a judge prints behind its sum (what is not as its list says) is never counted.
//! Provenance: original code.

use crate::counted::{Counts, before, numbers, only, rows_above, summed, table, verdicts};

const SILENT: &str = " WRONG without a mark";

/// Right, right with a mark, wrong with a mark, WRONG, nothing.
fn five([right, right_marked, wrong_marked, silent, nothing]: [u64; 5]) -> Counts {
    Counts {
        right: Some(right),
        right_marked: Some(right_marked),
        wrong_marked: Some(wrong_marked),
        nothing: Some(nothing),
        unsure: None,
        silent,
    }
}

/// The table by angle that stands right before the line of this set, `traps: 576 values at an angle, 0 WRONG without a mark`.
pub fn by_angle(text: &str, head: &str) -> Option<Counts> {
    const HEAD: &str = "angle right right, marked wrong, marked WRONG nothing";
    let lines: Vec<&str> = text.lines().collect();
    let at = only(&lines, head)?;
    let is_head = |line: &&str| line.split_whitespace().eq(HEAD.split_whitespace());
    let from = lines[..at].iter().rposition(is_head)?;
    let last = lines[at - 1].trim_start();
    let counts = five(table(&lines[from..at], HEAD)?);
    let fits = numbers(lines[at]).first() == Some(&counts.all())
        && before(lines[at], SILENT) == Some(counts.silent);
    (last.starts_with("all ") && fits).then_some(counts)
}

/// The sizes beside level texts. `way`: ` on its head` or ` level`, the end of the name of a row. Both ways have the same sizes.
pub fn beside(text: &str, way: &str) -> Option<Counts> {
    const WAYS: [&str; 2] = [", on its head", ", level"];
    let lines: Vec<&str> = text.lines().collect();
    let at = only(&lines, "beside: ")?;
    let mut ways = [Counts::default(); 2];
    for (name, counts) in rows_above(&lines, at) {
        let i = WAYS.iter().position(|way| name.ends_with(way))?;
        ways[i].add(counts);
    }
    let fits = ways[0].all() == ways[1].all()
        && numbers(lines[at]).first() == Some(&(ways[0].all() + ways[1].all()))
        && before(lines[at], SILENT) == Some(ways[0].silent + ways[1].silent);
    let i = WAYS.iter().position(|one| *one == way)?;
    fits.then_some(ways[i])
}

/// A small ring at the head of a number: a row for each kind, and their sum.
pub fn limits(text: &str) -> Option<Counts> {
    let (mut out, mut sum) = (Counts::default(), None);
    for line in text.lines().filter(|line| line.starts_with("limits: ")) {
        match line.split_once(" values with a small ring, ") {
            Some((n, _)) => {
                let both = (numbers(n).first().copied()?, before(line, SILENT)?);
                if sum.replace(both).is_some() {
                    return None;
                }
            }
            None => out.add(verdicts(line.rsplit_once(": ")?.1)?),
        }
    }
    (sum == Some((out.all(), out.silent))).then_some(out)
}

/// The first table of doors.py, by door; behind it is the same once more, by where the letters are from.
pub fn signs(text: &str) -> Option<Counts> {
    const HEAD: &str = "door by right unsure none WRONG all";
    let lines: Vec<&str> = text.lines().collect();
    let [right, unsure, nothing, silent, all] = table(&lines, HEAD)?;
    let counts = Counts {
        right: Some(right),
        unsure: Some(unsure),
        nothing: Some(nothing),
        silent,
        ..Counts::default()
    };
    let said = lines[only(&lines, "WRONG without a mark: ")?];
    let said = said.split([' ', ',']).find_map(|n| n.parse().ok());
    (counts.all() == all && said == Some(silent)).then_some(counts)
}

/// The table of score.py. What the PDF names itself is not read, and not counted; what was invented is wrong in silence too.
pub fn sheets(text: &str) -> Option<Counts> {
    const HEAD: &str =
        "style letters right right, marked asked wrong, marked WRONG named INVENTED texts";
    let lines: Vec<&str> = text.lines().collect();
    let [
        right,
        right_marked,
        asked,
        wrong_marked,
        wrong,
        named,
        invented,
        texts,
    ] = table(&lines, HEAD)?;
    let counts = five([right, right_marked, wrong_marked, wrong + invented, asked]);
    let said = lines[only(&lines, "WRONG WITHOUT A MARK: ")?];
    let fits = counts.all() + named == texts + invented
        && before(said, " (") == Some(counts.silent)
        && before(said, " texts and ") == Some(wrong);
    fits.then_some(counts)
}

/// The two tables of tests/hand.rs, by level, each with just these rows: right, right with a mark, wrong with a mark, WRONG, nothing, all.
pub fn by_hand(text: &str) -> Option<Counts> {
    const HEAD: &str =
        "right | right, marked | wrong, marked | WRONG without a mark | nothing | all |";
    const LEVELS: [&str; 8] = [
        "sign", "touch", "near", "fraction", "word", "row", "number", "size",
    ];
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Counts::default();
    for name in ["open", "test only"] {
        let at = only(&lines, &format!("{name}: | {HEAD}"))?;
        let rows = lines[at + 1..].iter();
        let rows = rows.take_while(|line| line.starts_with('|')).skip(1);
        let mut levels = Vec::new();
        for row in rows {
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            let (level, cells) = cells.split_first()?;
            let cells: Option<Vec<u64>> = cells.iter().map(|n| n.parse().ok()).collect();
            let [right, right_marked, wrong_marked, silent, nothing, all] =
                cells?.try_into().ok()?;
            let counts = five([right, right_marked, wrong_marked, silent, nothing]);
            if counts.all() != all {
                return None;
            }
            out.add(counts);
            levels.push(*level);
        }
        if levels != LEVELS {
            return None;
        }
    }
    Some(out)
}

/// `weak: 3432 pages, seed 1, right / ... / nothing: 1415 / 800 / 1134 / 24 / 59`. A row of its table begins with `weak: ` too.
pub fn weak(text: &str) -> Option<Counts> {
    const ORDER: &str = ", right / right, marked / wrong, marked / WRONG / nothing: ";
    let mut lines = text.lines().filter_map(|line| line.split_once(ORDER));
    let (head, said) = lines.next()?;
    let cells: Option<Vec<u64>> = said.split(" / ").map(|n| n.trim().parse().ok()).collect();
    let counts = five(cells?.try_into().ok()?);
    let fits = head.starts_with("weak: ") && before(head, " pages, seed ") == Some(counts.all());
    (lines.next().is_none() && fits).then_some(counts)
}

/// A row for each issue: `#19  3 WRONG  0 GONE  8 marked  2 right, marked  2 right`. A text that is gone without a mark is wrong in silence.
pub fn examples(text: &str) -> Option<Counts> {
    let lines: Vec<&str> = text.lines().collect();
    let from = only(&lines, "issue  WRONG  GONE  marked  right, marked  right")?;
    let at = only(&lines, "sure: ")?;
    let (mut out, mut wrong, mut gone) = (Counts::default(), 0, 0);
    for row in lines.get(from + 1..at)? {
        let (_, said) = row.strip_prefix('#')?.split_once("  ")?;
        let (w, said) = said.split_once(" WRONG  ")?;
        let (g, said) = said.split_once(" GONE  ")?;
        let (w, g): (u64, u64) = (w.trim().parse().ok()?, g.trim().parse().ok()?);
        out.add(verdicts(&format!("{} WRONG, {said}", w + g))?);
        (wrong, gone) = (wrong + w, gone + g);
    }
    let fits = before(lines[at], " examples, ") == Some(out.all())
        && before(lines[at], SILENT) == Some(wrong)
        && before(lines[at], " with a text gone and no mark") == Some(gone);
    fits.then_some(out)
}

/// Pages whose ink can be one number or two: a sure answer is wrong in silence. Its judge asks no more of the others, so they are not
/// counted here, but each row has to be one that is known, and they have to add up to what the line `gaps:` says.
pub fn gaps(text: &str) -> Option<Counts> {
    let lines: Vec<&str> = text.lines().collect();
    let at = only(&lines, "gaps: ")?;
    let (mut pages, mut both, mut faults, mut silent) = (0, 0, 0, 0);
    for line in lines[..at].iter().rev() {
        let (can_be_both, said) = match line.split_once(": ") {
            Some(("one or two", said)) => (true, said),
            Some(("only one of them", said)) => (false, said),
            _ => break,
        };
        let (n, what) = said.split_once(' ')?;
        let n: u64 = n.parse().ok()?;
        let fault = match what {
            "both readings, with a mark" | "other signs, with a mark" | "nothing" => false,
            "sure"
            | "not one number, with a mark"
            | "not two, with a mark"
            | "not one number nor two, with a mark" => true,
            _ => return None,
        };
        pages += n;
        if can_be_both {
            both += n;
            faults += if fault { n } else { 0 };
            silent += if what == "sure" { n } else { 0 };
        }
    }
    let sum = lines[at];
    let fits = pages > 0
        && before(sum, " pages, seed ") == Some(pages)
        && before(sum, " can be one number or two, ") == Some(both)
        && before(sum, " of them without a mark or a reading") == Some(faults);
    fits.then(|| Counts {
        silent,
        ..Counts::default()
    })
}

/// `level: 4032 pages, the size is right and sure in 1460, WRONG without a mark 119`, for each kind. The rest is not told apart.
pub fn sizes(text: &str) -> Option<Counts> {
    let (mut right, mut silent, mut pages) = (0, 0, 0);
    for line in text.lines() {
        let Some((n, said)) = line.split_once(" pages, the size is right and sure in ") else {
            continue;
        };
        let (a, b) = said.split_once(", WRONG without a mark ")?;
        pages += numbers(n).last()?;
        right += a.parse::<u64>().ok()?;
        silent += b.trim().parse::<u64>().ok()?;
    }
    let lines: Vec<&str> = text.lines().collect();
    let sum = lines[only(&lines, "sizes: ")?];
    let fits = pages > 0
        && before(sum, " pages, seed ") == Some(pages)
        && before(sum, SILENT) == Some(silent);
    fits.then_some(Counts {
        right: Some(right),
        silent,
        ..Counts::default()
    })
}

/// Each Rust test runs alone (examples/check), and the last line says how many: `tests: 191 ran, 0 are red`.
pub fn tests(text: &str) -> Option<Counts> {
    let lines: Vec<&str> = text.lines().collect();
    let line = lines[only(&lines, "tests: ")?];
    let (ran, red) = (before(line, " ran, ")?, before(line, " are red")?);
    let passed = ran.checked_sub(red)?;
    (ran > 0).then_some(Counts {
        right: Some(passed),
        silent: red,
        ..Counts::default()
    })
}

/// The five whole sheets (#54): their sizes and notes, and the texts of their title blocks and frames. A text in pieces has all its letters
/// right and a mark. A sure text that was made of lines is WRONG, and counts with the frames. Each that is WRONG has a row of its own.
pub fn whole(text: &str) -> Option<[Counts; 2]> {
    const HEAD: &str = "view right right, marked in pieces wrong, marked WRONG nothing all";
    let lines: Vec<&str> = text.lines().collect();
    let parts = |[
        right,
        right_marked,
        pieces,
        wrong_marked,
        silent,
        nothing,
        all,
    ]: [u64; 7]| {
        let counts = five([right, right_marked + pieces, wrong_marked, silent, nothing]);
        (counts.all() == all).then_some(counts)
    };
    let from = lines
        .iter()
        .position(|line| line.split_whitespace().eq(HEAD.split_whitespace()))?;
    let (mut sizes, mut frames) = (Counts::default(), Counts::default());
    // No sum is printed for the frames: they have to be there for the same views as the sizes, each once.
    let mut views = [Vec::new(), Vec::new()];
    for line in &lines[from + 1..] {
        let (to, views) = match line.split_whitespace().next() {
            Some("size") => (&mut sizes, &mut views[0]),
            Some("frame") => (&mut frames, &mut views[1]),
            _ => break,
        };
        let cells: Vec<&str> = line.split_whitespace().collect();
        let cells: [&str; 9] = cells.try_into().ok()?;
        views.push(cells[1]);
        let cells: Option<Vec<u64>> = cells[2..].iter().map(|n| n.parse().ok()).collect();
        to.add(parts(cells?.try_into().ok()?)?);
    }
    let sum = lines[only(&lines, "whole: ")?];
    let (sum, junk) = sum.split_once("; junk: ")?;
    let (head, said) = sum.rsplit_once(": ")?;
    let (pieces, said): (Vec<&str>, Vec<&str>) = said
        .split("; ")
        .partition(|one| one.ends_with(" in pieces"));
    let mut again = verdicts(&said.join("; "))?;
    let [pieces] = pieces[..] else {
        return None;
    };
    again.right_marked = again
        .right_marked
        .zip(before(pieces, " in pieces"))
        .map(|(a, b)| a + b);
    frames.silent += before(junk, " without one")?;
    let rows = lines
        .iter()
        .filter(|line| line.starts_with("WRONG WITHOUT A MARK: "));
    let fits = again == sizes
        && before(head, " sizes and notes ") == Some(sizes.all())
        && views[0] == views[1]
        && rows.count() as u64 == sizes.silent + frames.silent;
    fits.then_some([sizes, frames])
}

/// The list of threads and drills (#57): a row for the metric ones and one for inch.
pub fn usual(text: &str) -> Option<Counts> {
    let mut out = summed(text, " metric rows in two fonts: ")?;
    out.add(summed(text, " inch rows in two fonts: ")?);
    let rows = text.lines().filter(|line| line.starts_with("usual: "));
    (rows.count() == 2).then_some(out)
}

/// Signs that look like lines (#68): a row for each kind of page right above the sum.
pub fn lost(text: &str) -> Option<Counts> {
    let lines: Vec<&str> = text.lines().collect();
    let at = only(&lines, "lost: ")?;
    let (head, said) = lines[at].split_once(" pages with signs that look like lines: ")?;
    let sum = verdicts(said)?;
    let mut rows = Counts::default();
    for line in lines[..at].iter().rev() {
        let Some(from) = line.find("  ") else { break };
        let Some(counts) = verdicts(&spaced(&line[from..])) else {
            break;
        };
        rows.add(counts);
    }
    (!numbers(head).is_empty() && rows == sum).then_some(sum)
}

/// A row of a table in which each number has its word, with one blank between two of them.
fn spaced(row: &str) -> String {
    row.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Screenshots of dimensions (#58), whole ones and those that are cut off at the edge, which are no value: `shots: 324 screenshots of whole
/// dimensions: 169 right; ...; 2 nothing. 106 cut off: 12 nothing; 83 marked; 11 WRONG. 0 made up`. A sure number that was made of the
/// lines beside a dimension is WRONG, and counts with the whole ones.
pub fn shots(text: &str) -> Option<[Counts; 2]> {
    let lines: Vec<&str> = text.lines().collect();
    let line = lines[only(&lines, "shots: ")?];
    let (head, said) = line.split_once(" screenshots of whole dimensions: ")?;
    let [said, cut, made_up] = said.split(". ").collect::<Vec<_>>()[..] else {
        return None;
    };
    let mut whole = verdicts(said)?;
    let (all_cut, of_cut) = cut.split_once(" cut off: ")?;
    let [nothing, marked, wrong] = of_cut.split("; ").collect::<Vec<_>>()[..] else {
        return None;
    };
    let cut = Counts {
        nothing: nothing.strip_suffix(" nothing")?.parse().ok(),
        unsure: marked.strip_suffix(" marked")?.parse().ok(),
        silent: wrong.strip_suffix(" WRONG")?.parse().ok()?,
        ..Counts::default()
    };
    let fits = numbers(head) == [whole.all()] && all_cut.parse() == Ok(cut.all());
    whole.silent += made_up
        .trim()
        .strip_suffix(" made up")?
        .parse::<u64>()
        .ok()?;
    fits.then_some([whole, cut])
}
