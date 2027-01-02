//! Is a word that was read one look-alike away from a word of the list (table.rs)? `THRV` is, from `THRU`: then a sign was probably read
//! wrong. What was read stays as it is. It gets a mark, and the word of the list beside it. A word that is near to none of them is a
//! name or a remark and gets no mark, and a digit that belongs to a number is never taken for a letter.
//! Provenance: original code. The words: src/tables/words.tsv names their public sources; docs/letters.md has the rules.

use crate::net::NONE;
use crate::seam::Alt;
use crate::table::{Word, words};
use crate::usual::{LONGEST, alike};

/// Letters that are one stroke, or a part of one, away from each other, besides the look-alikes of `usual.rs`.
const PAIRS: [(char, &str); 9] = [
    ('O', "QDC6"),
    ('D', "0"),
    ('Q', "0"),
    ('C', "G"),
    ('E', "F"),
    ('F', "P"),
    ('V', "UYA"),
    ('S', "8"),
    ('I', "|l/"),
];

/// A word of fewer signs can be anything (`D1A`, `TAF`): it counts only behind a size.
const SHORT: usize = 4;

/// Can a sign that was read be this capital of the list? In a word of small letters an `I` can be an `l`.
fn is_like(read: char, of_list: char, small: bool) -> bool {
    let near = |a: char, b: char| {
        let pairs = |a: char, b: char| PAIRS.iter().any(|p| p.0 == a && p.1.contains(b));
        alike(a).any(|c| c == b) || pairs(a, b) || pairs(b, a)
    };
    small && of_list == 'L' && "1I|/".contains(read)
        || near(read, of_list)
        || read.is_ascii_lowercase() && near(read.to_ascii_uppercase(), of_list)
}

/// A text as a row of signs, in which a word of the list is laid on each place.
struct Row<'a> {
    signs: &'a [char],
    /// What else the reader has for single signs. None where the text is sure: a name that was read well stays one.
    alts: &'a [Alt],
}

/// Which sign of a text, and what stands there instead.
pub type Repair = (usize, char);

/// A word of the text, one sign away from one or more of the list.
struct Near {
    from: usize,
    to: usize,
    repairs: Vec<Repair>,
}

impl Row<'_> {
    fn is(&self, i: Option<usize>, what: impl Fn(char) -> bool) -> bool {
        i.and_then(|i| self.signs.get(i)).is_some_and(|c| what(*c))
    }

    /// The word ends before `from` and at `to`: a letter beside it makes it a part of another word.
    fn stands_alone(&self, from: usize, to: usize) -> bool {
        let letter = |c: char| c.is_alphabetic() && c != 'Ø' || c == NONE;
        let goes_on = |c: char| letter(c) || c.is_ascii_digit();
        !self.is(from.checked_sub(1), letter) && !self.is(Some(to), goes_on)
    }

    /// `PN-80SS`, `AB/5L0T-2`: a name or the number of a part, whose pieces are no words.
    fn in_a_name(&self, from: usize, to: usize) -> bool {
        let joint = |c: char| "-–/_".contains(c);
        if !self.is(from.checked_sub(1), joint) && !self.is(Some(to), joint) {
            return false;
        }
        let blank = |c: &char| c.is_whitespace();
        let begins = self.signs[..from].iter().rposition(blank);
        let ends = self.signs[to..].iter().position(blank);
        let before = &self.signs[begins.map_or(0, |i| i + 1)..from];
        let behind = &self.signs[to..ends.map_or(self.signs.len(), |i| to + i)];
        before.iter().chain(behind).any(char::is_ascii_digit)
    }

    /// Right before the word stands a size: `Ø12`, `.50`, `3/8`, `90°`.
    fn behind_a_size(&self, from: usize) -> bool {
        let blank = |c: &char| c.is_whitespace();
        let Some(end) = self.signs[..from].iter().rposition(|c| !blank(c)) else {
            return false;
        };
        let begins = self.signs[..end].iter().rposition(blank);
        let size = &self.signs[begins.map_or(0, |i| i + 1)..=end];
        size.iter().any(char::is_ascii_digit) && size.iter().any(|c| ".,Ø°±/\"".contains(*c))
    }

    /// A digit beside a digit, behind a point or behind a sign of a size belongs to a number. The dash within `EQUI-SP` is none.
    fn in_a_number(&self, at: usize, within: bool) -> bool {
        let digit = |c: char| c.is_ascii_digit();
        let of_size = |c: char| digit(c) || ".,Ø±+".contains(c) || !within && "-–".contains(c);
        let point = self.is(Some(at + 1), |c| ".,".contains(c));
        self.is(Some(at), digit)
            && (self.is(at.checked_sub(1), of_size)
                || self.is(Some(at + 1), digit)
                || point && self.is(Some(at + 2), digit))
    }

    /// The one sign by which the text at `from` is not the word. None: it is the word, or something else.
    fn differs(&self, from: usize, word: &str) -> Option<Repair> {
        let own = &self.signs[from..from + word.len()];
        let mut other = own
            .iter()
            .zip(word.chars())
            .enumerate()
            .filter(|(_, (read, c))| read.to_ascii_uppercase() != *c);
        let (i, (read, c)) = other.next()?;
        if other.next().is_some() {
            return None;
        }
        let (at, read) = (from + i, *read);
        let small = own.iter().any(char::is_ascii_lowercase);
        // Written small where most of the word is: `Thrv` is `Thru`.
        let low = i > 0 && 2 * own.iter().filter(|c| c.is_ascii_lowercase()).count() >= own.len();
        let alt = |a: &Alt| a.at == at && a.letter.to_ascii_uppercase() == c;
        let can = if read == NONE {
            word.len() >= SHORT
        } else {
            is_like(read, c, small) || self.alts.iter().any(alt)
        };
        let new = if low { c.to_ascii_lowercase() } else { c };
        (can && !self.in_a_number(at, i > 0)).then_some((at, new))
    }

    /// Words of the list and other true words: nothing that begins within one is looked at again.
    fn is_word(&self, from: usize, word: &str) -> bool {
        let Some(own) = self.signs.get(from..from + word.len()) else {
            return false;
        };
        let same = own.iter().zip(word.chars());
        same.clone().all(|(a, b)| a.to_ascii_uppercase() == b)
            && self.stands_alone(from, from + word.len())
    }

    fn near(&self) -> Vec<Near> {
        let list: Vec<Word> = words().collect();
        let (mut out, mut from): (Vec<Near>, usize) = (Vec::new(), 0);
        while from < self.signs.len() {
            let known = list
                .iter()
                .flat_map(|w| std::iter::once(w.word).chain(w.others()))
                .find(|w| self.is_word(from, w));
            if let Some(word) = known {
                from += word.len();
                continue;
            }
            let mut found: Option<Near> = None;
            for Word { word, .. } in &list {
                let to = from + word.len();
                if to > self.signs.len()
                    || found.as_ref().is_some_and(|f| f.to != to)
                    || !self.stands_alone(from, to)
                    || word.len() < SHORT && !self.behind_a_size(from)
                {
                    continue;
                }
                let Some(repair) = self.differs(from, word) else {
                    continue;
                };
                // `HOLE8` and `NOTE 5` without its blank: a word with its number, and no `HOLES`.
                let numbered = repair.0 + 1 == to
                    && self.is(Some(repair.0), |c| c.is_ascii_digit())
                    && list.iter().any(|w| w.word == &word[..word.len() - 1]);
                if numbered || self.in_a_name(from, to) {
                    continue;
                }
                let near = found.get_or_insert(Near {
                    from,
                    to,
                    repairs: Vec::new(),
                });
                near.repairs.push(repair);
            }
            from = found.as_ref().map_or(from + 1, |f| f.to.max(f.from + 1));
            out.extend(found);
        }
        out
    }
}

/// None: no word of the text is one look-alike away from a word of the list. Else what the text says with the words of the list in their
/// places: one reading, or several where a word is near to more than one. None of them changes a number.
///
/// ```
/// assert_eq!(drawread::near_word("4X Ø6.6 THRV"), Some(vec!["4X Ø6.6 THRU".to_string()]));
/// assert_eq!(drawread::near_word("4X Ø6.6 THRU"), None);
/// assert_eq!(drawread::near_word("BRACKET, LEFT"), None);
/// ```
pub fn near_word(text: &str) -> Option<Vec<String>> {
    or_word(text, &[])
}

/// The same, where the reader has other candidates for single signs.
pub fn or_word(text: &str, alts: &[Alt]) -> Option<Vec<String>> {
    let signs: Vec<char> = text.chars().collect();
    let signs = &signs;
    let near = Row { signs, alts }.near();
    if near.is_empty() {
        return None;
    }
    if signs.len() > LONGEST {
        return Some(Vec::new());
    }
    let repairs: Vec<Vec<Repair>> = near.into_iter().map(|n| n.repairs).collect();
    Some(repaired(signs, &repairs))
}

/// The text with all its faults repaired. Where one has several repairs, each of them comes up once.
pub fn repaired(signs: &[char], faults: &[Vec<Repair>]) -> Vec<String> {
    let most = faults.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<String> = Vec::new();
    for which in 0..most {
        let mut new = signs.to_vec();
        for repairs in faults {
            if let Some((at, c)) = repairs.get(which).or(repairs.first()) {
                new[*at] = *c;
            }
        }
        let new = new.into_iter().collect();
        if !out.contains(&new) {
            out.push(new);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_reader_offers_counts_too() {
        let alts = [Alt { at: 3, letter: 'U' }];
        assert_eq!(or_word("THRN", &[]), None);
        assert_eq!(or_word("THRN", &alts), Some(vec!["THRU".to_string()]));
        assert_eq!(or_word("THRU", &alts), None);
    }
}
