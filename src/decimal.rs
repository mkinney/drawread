//! A number with a point: in `10.00` and `R2.00` a ring is a zero and a bar is a one, whatever the shape said, because no
//! word is written so. A number is worth more than a word, and a zero that comes out as an O is a size that is lost.
//! Behind a letter that stands before no size (`NO.10`) that holds only for what is behind the point.
//! Provenance: original code.

use crate::alike::doubtful;
use crate::form::{digit_like, known, plain_digit, ring, size_begins};
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::digit_for;

fn point(c: char) -> bool {
    ".,".contains(c)
}

/// Where a sign stands in a number with a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    No,
    /// In a number that nothing speaks against.
    Number,
    /// Before the point of a run behind a letter that stands before no size: alone, or with others.
    Before {
        alone: bool,
    },
    /// Behind the point of such a run. `digits`: the run has a digit that no letter looks like.
    Behind {
        digits: bool,
    },
}

/// For each sign of one word: how it stands in a number with a point. Such a number is a run of digits, rings, bars and
/// one point that has a digit, ring or bar behind it; and before it too, or it begins the run (`.50`). Behind a
/// letter (`NO.2`) the run counts only with a digit that no letter looks like before its point, with two signs
/// behind it (`R1.00`), or where the letter stands before a size (`R0.2`).
pub fn in_number(word: &[Sign]) -> Vec<Place> {
    let mut found = vec![Place::No; word.len()];
    let mut from = 0;
    while from < word.len() {
        let of_run = |s: &Sign| digit_like(s.letter) || point(s.letter);
        if !of_run(&word[from]) {
            from += 1;
            continue;
        }
        let to = (from..word.len())
            .find(|i| !of_run(&word[*i]))
            .unwrap_or(word.len());
        let run = &word[from..to];
        let points: Vec<usize> = (0..run.len()).filter(|i| point(run[*i].letter)).collect();
        if let [at] = points.as_slice() {
            let behind = run.len() - at - 1;
            let after_letter =
                from > 0 && word[from - 1].letter.is_alphabetic() && word[from - 1].letter != NONE;
            let digits = |some: &[Sign]| some.iter().any(|s| plain_digit(s.letter));
            let firm = digits(&run[..*at]) || size_begins(word, from);
            let loose = after_letter && !firm;
            if behind >= 1 && (!loose || behind >= 2) {
                for (i, place) in found[from..to].iter_mut().enumerate() {
                    *place = match loose {
                        false => Place::Number,
                        true if i < *at => Place::Before { alone: *at == 1 },
                        true => Place::Behind {
                            digits: digits(run),
                        },
                    };
                }
            }
        }
        from = to;
    }
    found
}

/// A ring or bar of a number with a point is made its digit; false: it stands in none. What a letter speaks against and no
/// second witness speaks for is not sure.
pub fn as_digit(word: &mut [Sign], i: usize, place: Place) -> bool {
    let sign = &word[i];
    let (c, open) = (sign.letter, sign.open);
    let digit = if c.is_ascii_digit() {
        c
    } else {
        digit_for(c).unwrap_or(c)
    };
    // `NO.10`: the word says that the ring is an O.
    let of_word = place == Place::Before { alone: true } && ring(c) && known(word, i + 1);
    let sign = &mut word[i];
    let sure = match place {
        Place::No => return false,
        Place::Number => true,
        Place::Before { .. } if of_word => c == 'O' && !open,
        Place::Before { alone: true } if ring(c) => false,
        Place::Before { .. } => c == digit && !open,
        Place::Behind { digits } => digits || open || c == digit,
    };
    let wanted = if of_word { 'O' } else { digit };
    sign.take(wanted);
    if !sure {
        let other = match (of_word, digit) {
            (true, _) => '0',
            (_, '0') => 'O',
            _ => 'I',
        };
        doubtful(sign, other);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> String {
        let word: Vec<Sign> = text
            .chars()
            .map(|letter| Sign {
                letter,
                alts: Vec::new(),
                sure: true,
                open: false,
                bare: false,
                nothing: false,
            })
            .collect();
        let found = in_number(&word);
        let short = |p: &Place| match p {
            Place::No => '0',
            Place::Number => '1',
            Place::Before { .. } => '<',
            Place::Behind { .. } => '>',
        };
        found.iter().map(short).collect()
    }

    #[test]
    fn a_run_of_digits_with_one_point_is_a_number_and_a_word_with_points_is_not() {
        assert_eq!(numbers("lO.OO"), "11111");
        assert_eq!(numbers(".5O"), "111");
        assert_eq!(numbers("2XR2.O0"), "0001111");
        assert_eq!(numbers("R1.OO"), "01111");
        assert_eq!(numbers("RO.2"), "0111", "what stands before a size");
        assert_eq!(numbers("O.D."), "0000");
        assert_eq!(numbers("I.D"), "000");
        assert_eq!(numbers("NO."), "000");
        assert_eq!(numbers("NO.2"), "0000", "a number of a list, not a decimal");
        assert_eq!(numbers("NO.10"), "0<>>>", "nor is this one");
        assert_eq!(numbers("1.2.3"), "00000", "two points are no number");
        assert_eq!(numbers("10"), "00", "without a point the row decides");
    }
}
