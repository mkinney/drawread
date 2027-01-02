//! The form of a word on a drawing, as a second witness for a ring or a bar: what stands before a size (`R10`, `M10`, `2X10`),
//! what stands behind one (`10MM`, `10THRU`), and the short words with a ring or a bar that one other letter cannot vouch for
//! (`NO`, `TO`, `IN`). Provenance: original code. The words are those that drawings are lettered with.

use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::digit_for;

/// What stands directly behind a size, where the blank between them was too small to be seen: how it begins.
pub const NOTES: [&str; 19] = [
    "TYP", "THR", "MAX", "MIN", "REF", "MM", "CM", "DIA", "DEEP", "DR", "HOLE", "PL", "REAM",
    "TAP", "UN", "BC", "CB", "CS", "X",
];

/// Short words in which a zero or a one makes no sense. `ID` is not here: `1D` is a depth of one diameter.
const WORDS: [&str; 15] = [
    "NO", "TO", "ON", "OF", "OR", "OD", "IN", "IS", "IT", "IF", "INTO", "ALSO", "AUTO", "ZERO",
    "RATIO",
];

/// More words of drawings with an O. A code is written with letters and a zero too (`AB0C`), so letters alone do not say that
/// a ring among them is an O: the word does.
const RINGED: &str = "\
    ABOVE ACROSS ALLOY ANODIZE ANODIZED APPROVED BELOW BLOCK BODY BOLT BOLTS BORE BORED BORES BOSS BOTH BOTTOM BOX \
    BRONZE CARBON CBORE COLD COLOR COMPONENT CONCENTRIC CONE CONICAL CONTOUR COPPER CORE CORNER CORNERS COUNTERBORE \
    COUNTERSINK COVER CROSS DIMENSION DIMENSIONS DIRECTION DOWEL DOWN FLOOR FOR FOUR FROM FRONT GROOVE GROOVES \
    GROUND HOLDER HOLE HOLES HORIZONTAL IRON JOINT LOCATION LOCK LONG LOWER MODEL MOLD NORMAL NOT NOTE NOTED NOTES ONE \
    ONLY OPEN OTHER OTHERWISE OUT OUTER OUTLINE OUTSIDE OVER OVERALL POCKET POINT POSITION PROFILE PROJECTION REMOVE \
    REVISION ROD ROOT ROUGH ROUGHNESS ROUND SECTION SHOP SHOULDER SHOWN SLOT SLOTS SOLID SPOT SPOTFACE STOCK STOP \
    THROUGH TOLERANCE TOLERANCES TOOL TOOLS TOP TORQUE TWO WITHOUT ZONE";

pub fn ring(c: char) -> bool {
    "0Oo".contains(c)
}

pub fn bar(c: char) -> bool {
    "1Il".contains(c)
}

/// A digit that no letter looks like.
pub fn plain_digit(c: char) -> bool {
    c.is_ascii_digit() && !ring(c) && !bar(c)
}

/// A digit, or a ring or bar that can be one.
pub fn digit_like(c: char) -> bool {
    c.is_ascii_digit() || digit_for(c).is_some()
}

/// A letter that is no ring and no bar.
pub fn letter(c: char) -> bool {
    c.is_alphabetic() && c != 'Ø' && c != NONE && !digit_like(c)
}

fn at(word: &[Sign], i: Option<usize>) -> Option<char> {
    i.and_then(|i| word.get(i)).map(|s| s.letter)
}

pub fn before(word: &[Sign], i: usize) -> Option<char> {
    at(word, i.checked_sub(1))
}

pub fn after(word: &[Sign], i: usize) -> Option<char> {
    at(word, Some(i + 1))
}

/// The digits, rings and bars that stand together with the sign `i`: from, and to (without it).
pub fn group(word: &[Sign], i: usize) -> (usize, usize) {
    let like = |s: &Sign| digit_like(s.letter);
    let from = i - word[..i].iter().rev().take_while(|s| like(s)).count();
    let to = i + word[i..].iter().take_while(|s| like(s)).count();
    (from, to)
}

/// An X that says how often: at the head of the word, or behind a count.
fn times(word: &[Sign], x: usize) -> bool {
    match before(word, x) {
        None | Some(')') => true,
        Some(c) if digit_like(c) => {
            let (from, _) = group(word, x - 1);
            before(word, from).is_none_or(|c| !letter(c))
        }
        Some(_) => false,
    }
}

/// What stands before the sign `from` is what a drawing writes before a size: Ø, R, SR, CR, the M of a thread, or a count
/// with its X.
pub fn size_begins(word: &[Sign], from: usize) -> bool {
    let free = |i: usize| match before(word, i) {
        None => true,
        Some('X' | 'x') => times(word, i - 1),
        Some(c) => !letter(c) && !digit_like(c),
    };
    match before(word, from) {
        Some('Ø') => true,
        Some('X' | 'x') => times(word, from - 1),
        Some('M') => free(from - 1),
        Some('R') if matches!(before(word, from - 1), Some('S' | 'C')) => free(from - 2),
        Some('R') => free(from - 1),
        _ => false,
    }
}

/// From the sign `to` on stands what a drawing writes behind a size.
pub fn note_begins(word: &[Sign], to: usize) -> bool {
    let as_large = |s: &Sign| match s.letter {
        c if ring(c) => 'O',
        c if bar(c) => 'I',
        c => c.to_ascii_uppercase(),
    };
    let rest: String = word[to.min(word.len())..].iter().map(as_large).collect();
    NOTES.iter().any(|note| rest.starts_with(note))
}

/// The letters up to `to` are one of the short words, or end in `NO` (`DWGNO`): the second witness for its ring or bar.
pub fn known(word: &[Sign], to: usize) -> bool {
    let from = word[..to]
        .iter()
        .rposition(|s| !s.letter.is_alphabetic() && !digit_like(s.letter));
    let own = &word[from.map_or(0, |i| i + 1)..to];
    let as_letter = |s: &Sign| match s.letter {
        c if ring(c) => 'O',
        c if bar(c) => 'I',
        c => c.to_ascii_uppercase(),
    };
    let text: String = own.iter().map(as_letter).collect();
    WORDS.contains(&text.as_str()) || text.ends_with("NO")
}

/// The letters, rings and bars around the sign `i` are, all together, a word that drawings have. Two letters are too few to
/// say it: `D0` is a diameter, and `TO` is what is left of `ITO` when a line of the drawing has taken its I.
pub fn is_word(word: &[Sign], i: usize) -> bool {
    let own = |s: &&Sign| s.letter.is_alphabetic() || digit_like(s.letter);
    let from = i - word[..i].iter().rev().take_while(own).count();
    let to = i + word[i..].iter().take_while(own).count();
    let own = &word[from..to];
    // A bar can be an I or a small l.
    let same = |(c, s): (char, &Sign)| match s.letter {
        r if ring(r) => c == 'O',
        b if bar(b) => c == 'I' || c == 'L',
        other => c == other.to_ascii_uppercase(),
    };
    let is = |w: &str| own.len() > 2 && w.len() == own.len() && w.chars().zip(own).all(same);
    WORDS.into_iter().chain(RINGED.split_whitespace()).any(is)
}

/// These signs are written as a number, though none of them is a digit that no letter looks like: `R10`, `10MM`, `11X`. A
/// ring alone is not (`RO`), except behind a Ø.
pub fn is_number(word: &[Sign], (from, to): (usize, usize)) -> bool {
    let first = word[from].letter;
    if before(word, from) == Some('Ø') {
        return true;
    }
    let own = &word[from..to];
    let number = !ring(first) && own.iter().any(|s| !ring(s.letter));
    let ends = word.get(to).is_none_or(|s| !letter(s.letter)) || note_begins(word, to);
    let head = before(word, from).is_none_or(|c| !letter(c));
    number && (size_begins(word, from) && ends || head && note_begins(word, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str) -> Vec<Sign> {
        let sign = |letter| Sign {
            letter,
            alts: Vec::new(),
            sure: true,
            open: false,
            bare: false,
            nothing: false,
        };
        text.chars().map(sign).collect()
    }

    #[test]
    fn what_stands_before_and_behind_a_size() {
        let number = |text: &str, i: usize| {
            let word = word(text);
            is_number(&word, group(&word, i))
        };
        for (text, i) in [
            ("R10", 1),
            ("M10", 2),
            ("SR1", 2),
            ("2XR1", 3),
            ("Ø0", 1),
            ("10MM", 0),
            ("IOTHRU", 1),
            ("M10X1", 1),
            ("11X", 0),
            ("R1-R1", 1),
        ] {
            assert!(number(text, i), "{text}");
        }
        for (text, i) in [
            ("NO", 1),
            ("RO", 1),
            ("MIN", 1),
            ("RIB", 1),
            ("BOX1", 3),
            ("NOTE1", 4),
            ("HR1", 2),
            ("10", 0),
            ("OX", 0),
            ("INCH", 0),
        ] {
            assert!(!number(text, i), "{text}");
        }
    }

    #[test]
    fn short_words() {
        let is = |text: &str| known(&word(text), text.chars().count());
        assert!(is("N0") && is("DWGNO") && is("1N") && is("2.NO"));
        assert!(!is("REV0") && !is("A1") && !is("1D") && !is("R1"));
        let is = |text: &str, i: usize| is_word(&word(text), i);
        assert!(is("SL0T", 2) && is("(BORE)", 2) && is("hole", 1) && is("F0R", 1));
        assert!(!is("N0", 1) && !is("D0", 1) && !is("TO", 1));
        for text in ["AB0CD", "TR0H", "PN0A", "KF0T", "PN0", "XSLOT", "2BORE"] {
            assert!(!is(text, 2), "{text}");
        }
    }
}
