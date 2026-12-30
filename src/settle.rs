//! What the row decides and a single shape cannot: whether a ring is a zero or an O, a bar a one or an I, and whether a
//! letter is the large or the small one. The witnesses are the signs of the same word that have no twin; where the word
//! has none, those of the row. Where they speak against a shape that was clear, the word wins and the sign stays unsure.
//! Provenance: original code. That a ring between digits is a zero follows `tests/signs/answers.py`.

use crate::decimal::in_number;
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::{capital_for, digit_for, twins};

/// A letter whose small form is the same ink is the capital from this part of a capital's height on, and the small one
/// below the second number. Between them the height does not say it.
const LARGE: f64 = 0.85;
const SMALL: f64 = 0.75;

/// The signs without a twin that a word or a row has: they say what stands beside them.
#[derive(Clone, Copy, Default)]
struct Seen {
    digits: usize,
    capitals: usize,
    smalls: usize,
}

impl Seen {
    fn of(signs: &[Sign]) -> Self {
        let mut seen = Self::default();
        for s in signs.iter().filter(|s| s.letter != NONE) {
            let c = s.letter;
            if twins(c).next().is_some() {
                continue;
            }
            seen.digits += usize::from(c.is_ascii_digit() || "Ø±°".contains(c));
            seen.capitals += usize::from(c.is_uppercase() && c != 'Ø');
            seen.smalls += usize::from(c.is_lowercase());
        }
        seen
    }

    fn letters(&self) -> usize {
        self.capitals + self.smalls
    }

    fn any(&self) -> bool {
        self.digits + self.letters() > 0
    }
}

fn take(sign: &mut Sign, letter: char) {
    if letter != sign.letter {
        sign.alts.retain(|c| *c != letter);
        sign.alts.insert(0, sign.letter);
        sign.letter = letter;
    }
    sign.open = false;
}

/// The small or the large letter that is the same ink as `c`.
fn other_size(c: char) -> Option<char> {
    twins(c).find(|t| t.is_alphabetic() && t.is_uppercase() != c.is_uppercase())
}

fn large(c: char) -> char {
    capital_for(c).unwrap_or(c)
}

fn small(c: char) -> char {
    let capital = large(c);
    other_size(capital).unwrap_or(capital)
}

/// A ring or a bar: a digit between digits, a letter between letters, and what it was where both stand beside it.
fn ring_or_bar(sign: &mut Sign, seen: Seen, strong: bool) {
    let c = sign.letter;
    let digit = if c.is_ascii_digit() {
        c
    } else {
        digit_for(c).unwrap_or(c)
    };
    let wanted = if seen.digits > 0 && seen.letters() == 0 {
        digit
    } else if seen.letters() > 0 && seen.digits == 0 {
        match seen.capitals >= seen.smalls {
            true => large(c),
            false => small(c),
        }
    } else {
        return;
    };
    // A shape that was clear and is overruled by one witness only stays unsure: the other reading is its candidate.
    let overruled = wanted != c && !sign.open;
    take(sign, wanted);
    sign.sure &= !overruled || strong;
}

/// A letter whose small form is the same ink: as high as a capital it is the capital, where the row shows how high that
/// is; else as large as the letters beside it; else what the shape said.
fn large_or_small(sign: &mut Sign, seen: Seen, tall: Option<f64>, two_heights: bool) {
    let c = sign.letter;
    let shown = two_heights || seen.digits + seen.capitals > 0;
    let by_height = tall.filter(|_| "SsZzCcVvWwXxUu".contains(c) && shown);
    let wanted = match by_height {
        Some(tall) if tall >= LARGE => Some(large(c)),
        Some(tall) if tall < SMALL && seen.smalls > 0 => Some(small(c)),
        Some(tall) if tall < SMALL && seen.capitals == 0 => Some(small(c)),
        Some(tall) if tall < SMALL => None,
        _ if seen.capitals > 0 && seen.smalls == 0 => Some(large(c)),
        _ if seen.smalls > 0 && seen.capitals == 0 => Some(small(c)),
        // Only how large it is was open, and nothing beside it says so: the shape's own choice stands.
        _ => Some(c),
    };
    match wanted {
        Some(wanted) => take(sign, wanted),
        // Between capitals, and too low for one: it stays open.
        None => sign.open = true,
    }
}

/// A bracket without its partner in the row can be a bar that a hand has bent: it is not sure, and an I is a candidate.
fn brackets(signs: &mut [Sign]) {
    let has = |signs: &[Sign], c: char| signs.iter().any(|s| s.letter == c);
    for (open, close) in [('(', ')'), ('[', ']')] {
        let (opens, closes) = (has(signs, open), has(signs, close));
        for sign in signs
            .iter_mut()
            .filter(|s| s.letter == open || s.letter == close)
        {
            if opens != closes {
                sign.sure = false;
                if !sign.alts.contains(&'I') {
                    sign.alts.push('I');
                }
            }
        }
    }
}

/// A ring that was read as a zero in a word of letters alone, where each of them is the same ink large and small (`OZ`, `OX`):
/// they are no witnesses for how large a letter is, but none of them is a digit either. The zero is not sure, and an O is a
/// candidate. A bar beside it (`10X`) can be a one, so the word is left as it is.
fn zero_among_letters(word: &mut [Sign]) {
    let letter = |s: &Sign| twins(s.letter).next().is_some() && s.letter.is_alphabetic();
    let only = |s: &Sign| letter(s) && digit_for(s.letter).is_none();
    let mut zeros = (0..word.len()).filter(|i| word[*i].letter == '0');
    if let (Some(at), None) = (zeros.next(), zeros.next()) {
        let others = word.iter().enumerate().filter(|(i, _)| *i != at);
        if word.len() > 1 && others.map(|(_, s)| s).all(only) {
            word[at].sure = false;
            if !word[at].alts.contains(&'O') {
                word[at].alts.insert(0, 'O');
            }
        }
    }
}

/// `tall`: how high each sign is, in heights of a capital of its row; nothing where the row does not show that height.
pub fn settle(signs: &mut [Sign], breaks: &[bool], tall: &[f64]) {
    brackets(signs);
    let row = Seen::of(signs);
    // A row with high and low signs shows how high a capital is, also without a capital that has no twin.
    let two_heights = tall.iter().any(|t| *t < SMALL) && tall.iter().any(|t| *t >= LARGE);
    let mut first = 0;
    while first < signs.len() {
        let next = (first + 1..signs.len()).find(|i| breaks[*i]);
        let last = next.unwrap_or(signs.len());
        let word = Seen::of(&signs[first..last]);
        let (seen, strong) = match word.any() {
            true => (word, word.digits.max(word.letters()) > 1),
            false => (row, false),
        };
        let numbers = in_number(&signs[first..last]);
        for i in first..last {
            let c = signs[i].letter;
            if twins(c).next().is_none() {
                continue;
            }
            // In a number with a point a ring is a zero and a bar a one (`decimal`).
            let digit = if c.is_ascii_digit() {
                Some(c)
            } else {
                digit_for(c)
            };
            if let (true, Some(digit)) = (numbers[i - first], digit) {
                take(&mut signs[i], digit);
                continue;
            }
            if c.is_ascii_digit() || digit_for(c).is_some() {
                // A point or a comma directly beside it speaks for a digit: "1." and ".0".
                let point = |j: Option<usize>| {
                    let beside = j.and_then(|j| signs.get(j)).map(|s| s.letter);
                    beside.is_some_and(|c| ".,".contains(c))
                };
                let after = point(Some(i + 1)) && !breaks.get(i + 1).copied().unwrap_or(true);
                let before = point(i.checked_sub(1)) && !breaks[i];
                let mut seen = if word.any() || after || before {
                    word
                } else {
                    seen
                };
                seen.digits += usize::from(after) + usize::from(before);
                let from_row = !word.any() && !(after || before);
                let was_open = signs[i].open;
                ring_or_bar(&mut signs[i], seen, strong);
                // What only the row says, and no sign of the word, does not make an open shape sure.
                signs[i].sure &= !(from_row && was_open && row.any());
            } else {
                large_or_small(&mut signs[i], seen, tall.get(i).copied(), two_heights);
            }
        }
        zero_among_letters(&mut signs[first..last]);
        first = last;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::letters;

    fn sign(letter: char, open: bool) -> Sign {
        Sign {
            letter,
            alts: twins(letter).collect(),
            sure: true,
            open,
            bare: false,
            nothing: false,
        }
    }

    /// The row as it is after the rule: its letters, the signs that stayed open, the signs that are not sure.
    fn read_at(text: &str, open: &str, tall: &[f64]) -> String {
        let mut signs: Vec<Sign> = text
            .chars()
            .filter(|c| *c != ' ')
            .map(|c| sign(c, open.contains(c)))
            .collect();
        let mut breaks = Vec::new();
        text.chars().fold(false, |after_blank, c| {
            if c != ' ' {
                breaks.push(after_blank);
            }
            c == ' '
        });
        settle(&mut signs, &breaks, tall);
        let (letters, _) = letters(&signs, &breaks);
        let open: String = signs.iter().filter(|s| s.open).map(|s| s.letter).collect();
        let unsure: String = signs.iter().filter(|s| !s.sure).map(|s| s.letter).collect();
        format!("{letters}|{open}|{unsure}")
    }

    fn read(text: &str, open: &str) -> String {
        read_at(text, open, &[])
    }

    #[test]
    fn between_digits_a_ring_is_a_zero_and_between_letters_an_o() {
        assert_eq!(read("2O5", "O"), "205||");
        assert_eq!(read("Ø2O", "O"), "Ø20||");
        assert_eq!(read("l2.5", "l"), "12.5||");
        assert_eq!(read("B0LT", "0"), "BOLT||");
        assert_eq!(read("HOLE 2O", "O"), "HOLE 20||", "each word by itself");
        assert_eq!(read("lO.OO", ""), "10.00||", "a number with a point");
        assert_eq!(read("R2.O0", ""), "R2.00||");
        assert_eq!(read("O.D.", ""), "O.D.||");
        // alone, or with both beside it, it stays open: both are handed on
        assert_eq!(read("O", "O"), "O|O|");
        assert_eq!(read("M5O", "O"), "M5O|O|");
        assert_eq!(
            read("lO", "lO"),
            "lO|lO|",
            "two that are both open cannot choose for each other"
        );
    }

    #[test]
    fn a_bar_between_capitals_is_an_i_and_between_small_letters_an_l() {
        assert_eq!(read("TlTLE", "l"), "TITLE||");
        assert_eq!(read("MATERlAL", "l"), "MATERIAL||");
        assert_eq!(read("boIt", "I"), "bolt||");
        assert_eq!(read("DlMENSlONS lN MM", "l"), "DIMENSIONS IN MM||");
        assert_eq!(
            read("l OF l", "l"),
            "I OF I||II",
            "a word without a witness asks the row, and stays unsure"
        );
        assert_eq!(
            read("l.PACK", "l"),
            "l.PACK|l|",
            "a point beside it speaks for a digit, the letters for a letter"
        );
        assert_eq!(read("l.O", "lO"), "1.0||");
    }

    #[test]
    fn a_clear_shape_that_the_word_overrules_is_taken_and_stays_unsure_with_one_witness() {
        assert_eq!(read("DWGN0", ""), "DWGNO||", "four witnesses");
        assert_eq!(read("N0", ""), "NO||O", "one witness");
        assert_eq!(
            read("20", ""),
            "20||",
            "the same as the shape said: nothing changes"
        );
        assert_eq!(read("10", ""), "10||", "no witness: a clear shape stands");
    }

    #[test]
    fn a_letter_is_as_large_as_the_letters_beside_it() {
        assert_eq!(read("THRu", "u"), "THRU||");
        assert_eq!(read("thrU", "U"), "thru||");
        assert_eq!(
            read("sCALE", ""),
            "SCALE||",
            "also when the shape was clear"
        );
        assert_eq!(
            read("x", "x"),
            "x||",
            "only its size was open: the shape's choice stands"
        );
        assert_eq!(read("b0lt", "0"), "bolt||");
    }

    #[test]
    fn beside_digits_the_height_says_how_large_a_letter_is() {
        assert_eq!(read_at("c7265", "", &[0.98, 1.0, 1.0, 1.0, 1.0]), "C7265||");
        assert_eq!(read_at("5X", "", &[1.0, 0.7]), "5x||");
        assert_eq!(
            read_at("5x", "", &[1.0, 0.8]),
            "5x||",
            "between the two heights the shape's choice stands"
        );
        assert_eq!(
            read_at("AsB", "", &[1.0, 0.7, 1.0]),
            "AsB|s|",
            "too low for a capital between capitals: open"
        );
        assert_eq!(read_at("Scale", "", &[1.0, 0.7, 0.7, 1.0, 0.7]), "Scale||");
    }

    #[test]
    fn a_zero_among_letters_that_are_no_witnesses_is_not_sure() {
        assert_eq!(read("0Z", ""), "0Z||0");
        assert_eq!(read("OZ", ""), "OZ||", "read as an O it stands");
        assert_eq!(read("10X", ""), "10X||", "a count with its X");
        assert_eq!(read("0", ""), "0||");
        assert_eq!(read("20X", ""), "20X||", "a digit is a witness");
    }

    #[test]
    fn a_bracket_without_its_partner_is_not_sure() {
        assert_eq!(read("T(TLE", ""), "T(TLE||(");
        assert_eq!(read("(2X)", ""), "(2X)||");
    }

    #[test]
    fn the_taken_twin_keeps_the_other_as_a_candidate() {
        let mut signs = vec![sign('2', false), sign('O', true)];
        settle(&mut signs, &[false, false], &[]);
        assert_eq!(
            (signs[1].letter, signs[1].alts.as_slice()),
            ('0', &['O', 'o'][..])
        );
    }
}
