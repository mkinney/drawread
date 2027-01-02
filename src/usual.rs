//! Is the thread that was read one of the list (table.rs)? `1/4-28` is, `1/4-23` is not: then a sign was probably read wrong, or the
//! thread is a special one. What was read stays as it is. It gets a mark, and beside it what one look-alike makes of it when that is
//! in the list. A size or a length never gets this mark: a hole can have any width.
//! Provenance: original code. How threads are written: ISO 965-1, clause 5 (src/tables/threads.tsv names the public copy), the Unified
//! Thread Standard page and Handbook H28 named there; docs/letters.md has the forms.

use crate::callout::{Say, judge};
use crate::seam::Alt;

/// What the reader takes for each other: the pairs of `alike.rs` and `signs.rs`, and those of its answers in tests/answers/alike.tsv
/// (tests/judge/usual.py counts them there). The likeliest first.
const PAIRS: [(char, &str); 7] = [
    ('1', "Il/("),
    ('0', "Oo"),
    ('5', "S"),
    ('6', "0OG"),
    ('8', "B"),
    ('2', "Z"),
    ('C', "["),
];

/// A longer text gets its mark and no proposals: each sign that is tried looks at the whole text again. A note is shorter.
pub const LONGEST: usize = 200;

/// What else this sign can be.
pub fn alike(c: char) -> impl Iterator<Item = char> {
    let there = PAIRS.iter().filter(move |p| p.0 == c);
    let back = PAIRS.iter().filter(move |p| p.1.contains(c)).map(|p| p.0);
    back.chain(there.flat_map(|p| p.1.chars()))
}

/// None: no thread stands in the text, or each one is usual. Else what the text says when one sign of it is a look-alike and all its
/// threads are usual: nothing, one or several.
///
/// ```
/// assert_eq!(drawread::unusual("4X M8x1.25-6H"), None);
/// assert_eq!(drawread::unusual("1/4-2O UNC"), Some(vec!["1/4-20 UNC".to_string()]));
/// assert_eq!(drawread::unusual("M8x1.1"), Some(vec![]));
/// assert_eq!(drawread::unusual("Ø8.1 THRU"), None);
/// ```
pub fn unusual(text: &str) -> Option<Vec<String>> {
    or_usual(text, &[])
}

/// The same, where the reader has other candidates for single signs. They count only where a thread stands already: an `M` that was
/// a far second for the `R` of `R14` makes no thread of it.
pub fn or_usual(text: &str, alts: &[Alt]) -> Option<Vec<String>> {
    let signs: Vec<char> = text.chars().collect();
    let (say, many) = judge(&signs);
    // Two letters alone can be a thread without a digit that is left (`MS`), and a word is none.
    let digits = signs.iter().any(|c| c.is_ascii_digit() || *c == '#');
    if say == Say::Usual || say == Say::Nothing && !digits && signs.len() != 2 {
        return None;
    }
    if signs.len() > LONGEST {
        return (say > Say::Usual).then(Vec::new);
    }
    let mut near: Vec<String> = Vec::new();
    for (at, sign) in signs.iter().enumerate() {
        let own = alts.iter().filter(|a| a.at == at && say != Say::Nothing);
        let own = own.map(|a| a.letter);
        for other in own.chain(alike(*sign)) {
            let mut changed = signs.clone();
            changed[at] = other;
            let new: String = changed.iter().collect();
            // `MBx1.2S` is no repair of `M8x1.2S` beside another thread: the thread is gone.
            let (then, left) = judge(&changed);
            if then == Say::Usual && left >= many && !near.contains(&new) {
                near.push(new);
            }
        }
    }
    (say == Say::Unusual || !near.is_empty()).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_alike_goes_both_ways() {
        let of = |c| alike(c).collect::<String>();
        assert_eq!(of('O'), "06");
        assert_eq!(of('0'), "6Oo");
        assert_eq!(of('S'), "5");
        assert_eq!(of('7'), "");
    }

    #[test]
    fn what_the_reader_offers_counts_too() {
        let alts = [Alt { at: 5, letter: '8' }];
        assert_eq!(unusual("1/4-23"), Some(vec![]));
        assert_eq!(or_usual("1/4-23", &alts), Some(vec!["1/4-28".to_string()]));
        assert_eq!(or_usual("1/4-20", &alts), None);
        let alts = [Alt { at: 0, letter: 'M' }];
        assert_eq!(or_usual("R14", &alts), None);
    }
}
