//! Finds the threads and the number drills of a text, and looks each of them up in the lists (table.rs).
//! Provenance: original code. How threads are written: see usual.rs.

use crate::form::NOTES;
use crate::net::NONE;
use crate::table::{drills, threads};

/// What the lists say about a text, the strongest last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Say {
    /// No thread stands there.
    Nothing,
    /// Each thread is in the list.
    Usual,
    /// Something begins as a thread and does not go on as one: `M1O`.
    Broken,
    /// A thread is not in the list.
    Unusual,
}

/// The classes of ISO 965-1, tables 8 and 9.
const METRIC_CLASSES: &str = " 5G 6G 7G 8G 4H 5H 6H 7H 8H 6e 7e6e 8e 9e8e 6f 4g 5g4g 5g6g 6g 7g6g 8g 9g8g 3h4h 4h 5h4h 5h6h 6h 7h6h ";
/// The classes of unified threads, those of CS24-43 (`-2`), and those of Acme threads (Handbook H28, Part III, section XII).
const INCH_CLASSES: &str = " 1A 2A 3A 1B 2B 3B 1 2 3 4 5 2G 3G 4G 2C 3C 4C 5C 6C ";
/// The side of a thread, and how long it is in its nut (ISO 965-1, clause 5).
const MORE: [&str; 5] = ["LH", "RH", "S", "N", "L"];
/// Behind a number: it is a length or how many, and no pitch.
const NO_PITCH: [&str; 9] = [
    "MM", "CM", "DEEP", "DP", "DEPTH", "LG", "LONG", "PL", "HOLE",
];
/// A text about a screw: the number behind its size can be its length.
const SCREW: [&str; 10] = [
    "DIN", "ISO", "EN", "SCREW", "SCREWS", "BOLT", "BOLTS", "SHCS", "LG", "LONG",
];

fn cross(c: char) -> bool {
    "Xx×".contains(c)
}

fn dash(c: char) -> bool {
    "-–".contains(c)
}

/// A text, and the place in it from which on something is read.
struct Line<'a> {
    signs: &'a [char],
    upper: String,
}

/// A number, the place behind it, and whether it has no point.
struct Number {
    value: f64,
    end: usize,
    whole: bool,
}

impl Line<'_> {
    fn at(&self, i: usize) -> Option<char> {
        self.signs.get(i).copied()
    }

    fn is(&self, i: usize, what: impl Fn(char) -> bool) -> bool {
        self.at(i).is_some_and(what)
    }

    fn blanks(&self, mut i: usize) -> usize {
        while self.is(i, char::is_whitespace) {
            i += 1;
        }
        i
    }

    fn digits(&self, mut i: usize) -> usize {
        while self.is(i, |c| c.is_ascii_digit()) {
            i += 1;
        }
        i
    }

    /// `8`, `1.25`, `1,25` or `.5`.
    fn number(&self, from: usize) -> Option<Number> {
        let point = self.digits(from);
        let more = match self.is(point, |c| ".,".contains(c)) {
            true => self.digits(point + 1),
            false => point,
        };
        let whole = more <= point + 1;
        let end = if whole { point } else { more };
        let own = self.signs[from..end].iter().collect::<String>();
        let value = own.replace(',', ".").parse().ok()?;
        Some(Number { value, end, whole })
    }

    /// The letters from here on, in capitals.
    fn word(&self, from: usize) -> String {
        let letters = self.signs[from.min(self.signs.len())..].iter();
        let own = letters.take_while(|c| c.is_ascii_alphabetic());
        own.map(char::to_ascii_uppercase).collect()
    }

    fn begins(&self, from: usize, words: &[&str]) -> bool {
        let word = self.word(from);
        words.iter().any(|w| word.starts_with(w))
    }

    /// What stands directly behind a number goes on with it: it was not read to its end.
    fn goes_on(&self, end: usize) -> bool {
        let Some(c) = self.at(end) else {
            return false;
        };
        if ".,".contains(c) {
            return self.is(end + 1, |c| !c.is_whitespace());
        }
        let note = self.begins(end, &NOTES) || self.begins(end, &MORE[..2]);
        "/([".contains(c) || c == NONE || c.is_ascii_alphanumeric() && !cross(c) && !note
    }

    /// The class behind a thread: `-6H`, ` 2B`, `-5g6g-L`. What is no class and only a look-alike away from one is not usual.
    fn class(&self, end: usize, known: &str) -> Say {
        let mut from = self.blanks(end);
        let dashed = self.is(from, dash);
        if dashed {
            from = self.blanks(from + 1);
        }
        let ends = |c: &char| c.is_whitespace() || dash(*c) || ",;:)/".contains(*c);
        let own: String = self.signs[from..].iter().take_while(|c| !ends(c)).collect();
        let is = |own: &str| known.contains(&format!(" {own} "));
        // `-/B` is no class, and `-1B` is.
        if dashed && own.is_empty() && self.is(from, |c| c == '/') {
            return Say::Broken;
        }
        if own.is_empty() || MORE.contains(&own.as_str()) {
            return Say::Usual;
        }
        if is(&own) {
            // `UN5` is no class 5.
            let glued = from == end && own.len() == 1;
            return if glued { Say::Broken } else { Say::Usual };
        }
        let signs: Vec<char> = own.chars().collect();
        let near = (0..signs.len()).any(|i| {
            crate::usual::alike(signs[i]).any(|other| {
                let mut new = signs.clone();
                new[i] = other;
                new.len() > 1 && is(&new.iter().collect::<String>())
            })
        });
        // `M8x1.25 56`: a number that stands alone is no class.
        let number = signs.iter().all(char::is_ascii_digit);
        if near && (dashed || !number || known == INCH_CLASSES) {
            return Say::Unusual;
        }
        let word = signs.len() > 2 && signs.iter().all(char::is_ascii_alphabetic);
        let behind = self.digits(from);
        let note = behind > from && self.begins(behind, &NOTES);
        if !dashed || word || note || own.parse::<f64>().is_ok() {
            return Say::Usual;
        }
        match signs[0].is_ascii_digit() && signs.len() <= 4 && !signs.contains(&'.') {
            true => Say::Unusual,
            false => Say::Broken,
        }
    }

    /// `M8`, `M8x1.25-6H`, `M8 - 1,25`: what the list says, and where it ends.
    fn metric(&self, from: usize) -> Option<(Say, usize)> {
        if self.at(from) != Some('M') {
            return None;
        }
        let size = self.number(from + 1 + usize::from(self.at(from + 1) == Some(' ')))?;
        if size.value <= 0.0 || size.value >= 1000.0 {
            return None;
        }
        let end = size.end;
        if self.goes_on(end) {
            return Some((Say::Broken, end));
        }
        // No thread is written `M07`.
        let zero = |i: usize| self.at(i) == Some('0') && self.is(i + 1, |c| c.is_ascii_digit());
        if zero(from + 1) {
            return Some((Say::Unusual, end));
        }
        // Without a pitch it is the coarse one.
        let of_size = match threads().any(|t| t.series == "coarse" && t.major == Some(size.value)) {
            true => Say::Usual,
            false => Say::Unusual,
        };
        let next = self.blanks(end);
        let crossed = self.is(next, cross);
        if !crossed && !self.is(next, dash) {
            return Some((of_size.max(self.class(end, METRIC_CLASSES)), end));
        }
        let Some(pitch) = self.number(self.blanks(next + 1)) else {
            let class = match crossed {
                true => Say::Broken,
                false => self.class(end, METRIC_CLASSES),
            };
            return Some((of_size.max(class), end));
        };
        let class = self.class(end, METRIC_CLASSES);
        let letter = self.is(pitch.end, |c| c.is_ascii_alphabetic() && !cross(c));
        if !crossed && letter && pitch.whole && !self.begins(pitch.end, &NOTES) {
            // `M8-6H` and not a pitch of 6.
            return Some((of_size.max(class), pitch.end));
        }
        if self.goes_on(pitch.end) || zero(self.blanks(next + 1)) {
            // `M8x1.ZS` is a pitch that was read wrong, whatever it was. Behind a dash many things can stand.
            let say = if crossed { Say::Unusual } else { Say::Broken };
            return Some((say, pitch.end));
        }
        let same = |t: &crate::table::Thread| {
            t.is_metric() && t.major == Some(size.value) && (t.pitch - pitch.value).abs() < 1e-9
        };
        if threads().any(|t| same(&t)) {
            return Some((self.class(pitch.end, METRIC_CLASSES), pitch.end));
        }
        let words = |w: &str| SCREW.contains(&w);
        let screw = self.upper.split(|c: char| !c.is_ascii_alphabetic());
        let length = self.begins(self.blanks(pitch.end), &NO_PITCH)
            || crossed && pitch.whole && screw.into_iter().any(words);
        let say = if length { of_size } else { Say::Unusual };
        Some((say, pitch.end))
    }

    /// The name of an inch size as the list writes it, where it ends, and whether nothing but a thread is written so (`#10`, `1/4`).
    fn size(&self, from: usize) -> Option<(String, usize, bool)> {
        let hash = self.is(from, |c| c == '#');
        let no = self.begins(from, &["NO"]) && self.is(from + 2, |c| c == '.');
        let start = match (hash, no) {
            (true, _) => self.blanks(from + 1),
            (_, true) => self.blanks(from + 3),
            _ => from,
        };
        let first = self.number(start)?;
        let text = |a: usize, b: usize| self.signs[a..b].iter().collect::<String>();
        if !first.whole {
            let known = threads().find(|t| {
                !t.is_metric() && t.major.is_some_and(|m| (m - first.value).abs() < 6e-4)
            });
            let name = known.map_or_else(|| text(start, first.end), |t| t.size.to_string());
            return Some((name, first.end, false));
        }
        if self.is(first.end, |c| c == '/') {
            let end = self.digits(first.end + 1);
            return (end > first.end + 1).then(|| (text(start, end), end, true));
        }
        Some((text(start, first.end), first.end, hash || no))
    }

    /// What stands behind a size from `end` on: threads for an inch, series and class.
    fn inch_of(&self, size: &str, end: usize, firm: bool, first: bool) -> Option<(Say, usize)> {
        let end = end + usize::from(self.is(end, |c| c == '"'));
        let mut next = self.blanks(end);
        let dashed = self.is(next, dash);
        if dashed {
            next = self.blanks(next + 1);
        }
        let of = |say: bool| if say { Say::Usual } else { Say::Unusual };
        if self.word(next) == "NPT" {
            let known = threads().any(|t| t.series == "NPT" && t.size == size);
            return Some((of(known), next + 3));
        }
        let pitch = self.number(next).filter(|_| dashed)?;
        let fraction = size.rsplit('-').next().and_then(|f| f.split_once('/'));
        let no_fraction = fraction.is_some_and(|(a, b)| {
            let (a, b) = (a.parse::<u32>(), b.parse::<u32>());
            !matches!((a, b), (Ok(a), Ok(b)) if a < b && b.is_power_of_two() && b <= 64)
        });
        let at = self.blanks(pitch.end);
        let at = self.blanks(at + usize::from(self.is(at, dash)));
        let word = self.word(at);
        let (series, own) = match word.as_str() {
            "UNC" | "NC" => ("UNC", true),
            "UNF" | "NF" => ("UNF", true),
            "UNEF" | "NEF" => ("UNEF", true),
            "UNS" | "NS" => ("UNS", true),
            "NPT" | "ACME" => (word.as_str(), true),
            "UN" => ("", true),
            // Other threads, which this list does not have.
            "NPTF" | "NPS" | "NPSM" | "NPSC" | "NPSF" | "BSP" | "BSPT" | "BSPP" | "STUB"
            | "BUTT" => return None,
            _ => ("", false),
        };
        if !own && self.goes_on(pitch.end) || no_fraction {
            return Some((Say::Broken, pitch.end));
        }
        let end = if own { at + word.len() } else { pitch.end };
        if own && self.is(end, |c| c == '[') {
            return Some((Say::Broken, end));
        }
        let fits = |s: &str| match series {
            "" => s.starts_with("UN"),
            _ => s == series,
        };
        let known = threads()
            .any(|t| !t.is_metric() && t.size == size && t.pitch == pitch.value && fits(t.series));
        if !own && !firm {
            // `10-32` is a thread, and `10-30` can be anything.
            let alone = first
                && (self.at(at).is_none()
                    || self.begins(at, &NOTES)
                    || self.is(at, |c| c.is_ascii_digit()));
            return (known && alone).then(|| (self.class(end, INCH_CLASSES), end));
        }
        // `1/2-3`: from one length to another.
        if !known && !own && pitch.value < 4.0 {
            return Some((Say::Broken, end));
        }
        Some((of(known).max(self.class(end, INCH_CLASSES)), end))
    }

    /// `1/4-20 UNC-2B`, `#10-32`, `1-1/8-7`, `1/4 NPT`. `first`: nothing but a count stands before it.
    fn inch(&self, from: usize, first: bool) -> Option<(Say, usize)> {
        let (size, end, firm) = self.size(from)?;
        // `1.5-6` can be a limit and its number.
        let first = first && self.number(from).is_none_or(|n| n.whole);
        // `1-1/4-7` is a size of 1 1/4, and `4-1/4-20` is four times 1/4-20.
        let sign = self.at(end);
        if !firm && sign.is_some_and(|c| dash(c) || c == ' ') {
            let fraction = self.size(end + 1).filter(|f| f.0.contains('/'));
            if let Some((own, end, _)) = fraction {
                let whole = self.inch_of(&format!("{size}-{own}"), end, true, first);
                let count = self.inch_of(&own, end, true, first);
                let many = size.parse::<u32>().is_ok_and(|n| n > 1);
                return match whole {
                    Some((Say::Usual, _)) => whole,
                    _ if many => count,
                    _ => whole,
                };
            }
        }
        self.inch_of(&size, end, firm, first)
    }

    /// `#7 DRILL`, `DRILL NO. 7`: there are 80 of them.
    fn drill(&self, from: usize) -> Option<(Say, usize)> {
        let (size, end, true) = self.size(from)? else {
            return None;
        };
        let before: String = self.signs[..from].iter().collect();
        let said = before.trim_end().to_uppercase().ends_with("DRILL")
            || self.begins(self.blanks(end), &["DR"]);
        if size.contains('/') {
            return None;
        }
        if self.goes_on(end) {
            return Some((Say::Broken, end));
        }
        let name = format!("#{size}");
        let known = drills().any(|d| d.name == name);
        said.then_some((if known { Say::Usual } else { Say::Unusual }, end))
    }

    /// How many: nothing else stands before this place.
    fn only_count(&self, to: usize) -> bool {
        let count = |c: &char| c.is_ascii_digit() || cross(*c) || "()- ".contains(*c);
        self.signs[..to].iter().all(count)
    }

    /// A thread can begin here: no number and no word runs into this place.
    fn free(&self, at: usize) -> bool {
        let Some(before) = at.checked_sub(1).and_then(|i| self.at(i)) else {
            return true;
        };
        let count = || {
            let digits = self.signs[..at - 1].iter().rev();
            let many = digits.clone().take_while(|c| c.is_ascii_digit()).count();
            let head = digits.clone().nth(many);
            many > 0 && head.is_none_or(|c| c.is_whitespace() || *c == '(')
        };
        match before {
            c if cross(c) => count(),
            // `1/4-(8 NPT` is no pipe thread of 8, and in `(4-8 NPT` the bracket can be a 1.
            '(' => {
                (at == 1 || self.is(at - 2, char::is_whitespace)) && self.signs[at..].contains(&')')
            }
            c if dash(c) => self.is(at, |c| "M#".contains(c)) && count(),
            c => c == 'Ø' || !c.is_alphanumeric() && !"./,#".contains(c) && c != NONE,
        }
    }
}

/// What the lists say of all threads and number drills of a text, and how many there are.
pub fn judge(signs: &[char]) -> (Say, usize) {
    let upper = signs.iter().collect::<String>().to_uppercase();
    let line = Line { signs, upper };
    let (mut all, mut many, mut at) = (Say::Nothing, 0, 0);
    while at < signs.len() {
        let found = line.free(at).then(|| {
            let inch = || line.inch(at, line.only_count(at));
            line.metric(at).or_else(inch).or_else(|| line.drill(at))
        });
        let (say, end) = found.flatten().unwrap_or((Say::Nothing, 0));
        all = all.max(say);
        many += usize::from(say != Say::Nothing);
        at = end.max(at + 1);
    }
    (all, many)
}
