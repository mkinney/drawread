//! A number with a point: in `10.00` and `R2.00` a ring is a zero and a bar is a one, whatever the shape said, because no
//! word is written so. A number is worth more than a word, and a zero that comes out as an O is a size that is lost.
//! Provenance: original code.

use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::{digit_for, twins};

fn point(c: char) -> bool {
    ".,".contains(c)
}

/// A digit, or a ring or bar that can be one.
fn digit_like(c: char) -> bool {
    c.is_ascii_digit() || digit_for(c).is_some()
}

/// A digit that no letter looks like.
fn plain_digit(c: char) -> bool {
    c.is_ascii_digit() && twins(c).next().is_none()
}

/// For each sign of one word: it stands in a number with a point. Such a number is a run of digits, rings, bars and
/// one point that has a digit, ring or bar behind it; and before it too, or it begins the run (`.50`). Behind a
/// letter (`NO.2`) the run counts only with a digit that no letter looks like before its point, or with two signs
/// behind it (`R1.00`).
pub fn in_number(word: &[Sign]) -> Vec<bool> {
    let mut found = vec![false; word.len()];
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
            let firm = run[..*at].iter().any(|s| plain_digit(s.letter)) || behind >= 2;
            if behind >= 1 && (!after_letter || firm) {
                found[from..to].fill(true);
            }
        }
        from = to;
    }
    found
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
        found.iter().map(|n| if *n { '1' } else { '0' }).collect()
    }

    #[test]
    fn a_run_of_digits_with_one_point_is_a_number_and_a_word_with_points_is_not() {
        assert_eq!(numbers("lO.OO"), "11111");
        assert_eq!(numbers(".5O"), "111");
        assert_eq!(numbers("2XR2.O0"), "0001111");
        assert_eq!(numbers("R1.OO"), "01111");
        assert_eq!(numbers("O.D."), "0000");
        assert_eq!(numbers("I.D"), "000");
        assert_eq!(numbers("NO."), "000");
        assert_eq!(numbers("NO.2"), "0000", "a number of a list, not a decimal");
        assert_eq!(numbers("1.2.3"), "00000", "two points are no number");
        assert_eq!(numbers("10"), "00", "without a point the row decides");
    }
}
