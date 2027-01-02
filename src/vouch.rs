//! What the word itself vouches for, where the two witnesses leave a sign open and only one other reading stands against it that
//! is never written so:
//! - a Ø that can be a `#`, directly before a number with a point: `#` stands before the whole number of a drill or a screw;
//! - a ring in a word that drawings have (`SLOT`). Letters alone do not vouch for it: a zero stands in a code (`AB0CD`);
//! - a ring behind a 1 with its flag (`10`): `1O` is no word and no size;
//! - a slanted bar that can be a stroke, between the two numbers of an inch fraction (`1/4`): this one only changes what is read
//!   first, and stays not sure, as 114 is a number too.
//!
//! A sign with any other candidate is left as it is. And a row of a picture with other ink at it is not asked (`company`): that
//! ink can hide a sign, and then the word is not the whole word.
//! Provenance: original code.

use crate::decimal::{Place, in_number};
use crate::form::{bar, is_word, letter, ring};
use crate::frame::Span;
use crate::judge::Sign;

/// So wide is a slanted stroke at least, in heights of a capital. An upright bar is about as wide as its pen.
const SLANTED: f64 = 0.25;
/// The lower numbers of inch fractions.
const PARTS: [u32; 6] = [2, 4, 8, 16, 32, 64];

fn clear(sign: &Sign) -> bool {
    sign.sure && !sign.open
}

/// A Ø against which only a `#` stands, and behind it a number with a point.
fn diameter(word: &[Sign], i: usize) -> bool {
    let only = word[i].letter == 'Ø' && word[i].alts == ['#'];
    only && word.len() > i + 1 && in_number(word)[i + 1] == Place::Number
}

/// A ring beside a clear letter, in a word that drawings have.
fn in_word(word: &[Sign], i: usize) -> bool {
    let rings = ring(word[i].letter) && word[i].alts.iter().all(|c| ring(*c));
    let is = |j: usize| word.get(j).is_some_and(|s| letter(s.letter) && clear(s));
    let beside = i > 0 && is(i - 1) || is(i + 1);
    let plain = |s: &Sign| s.letter.is_ascii_digit() && !ring(s.letter) && !bar(s.letter);
    rings && beside && !word.iter().any(plain) && is_word(word, i)
}

/// Before the row decides (`settle`): each word of it.
pub fn vouch(signs: &mut [Sign], breaks: &[bool]) {
    let mut first = 0;
    while first < signs.len() {
        let next = (first + 1..signs.len()).find(|i| breaks[*i]);
        let last = next.unwrap_or(signs.len());
        in_one(&mut signs[first..last]);
        first = last;
    }
}

fn in_one(word: &mut [Sign]) {
    for i in 0..word.len() {
        if !word[i].sure && (diameter(word, i) || in_word(word, i)) {
            word[i].sure = true;
        }
    }
    // A 1 with its flag is no bar, and no letter looks like it.
    if let [one, rings @ ..] = word
        && one.letter == '1'
        && clear(one)
        && !one.bare
        && one.alts.is_empty()
        && rings.iter().all(|s| ring(s.letter))
    {
        rings.iter_mut().for_each(|s| s.take('0'));
    }
}

/// After the row has decided: the slanted bar of an inch fraction.
pub fn fractions(signs: &mut [Sign], spans: &[Span], breaks: &[bool], cap: f64) {
    let digit = |s: &Sign| s.letter.to_digit(10);
    for i in 1..signs.len().saturating_sub(1) {
        let (sign, wide) = (&signs[i], spans[i].wide());
        let slanted = bar(sign.letter) && !sign.sure && sign.alts.contains(&'/');
        if !slanted || wide < SLANTED * cap || breaks[i] || breaks[i + 1] {
            continue;
        }
        let first = (0..i).rev().take_while(|j| digit(&signs[*j]).is_some());
        let first = first.take_while(|j| *j + 1 == i || !breaks[*j + 1]);
        let from = first.last().unwrap_or(i);
        let to = (i + 1..signs.len())
            .find(|j| digit(&signs[*j]).is_none() || breaks[*j])
            .unwrap_or(signs.len());
        if from == i || i - from > 2 || to - i > 3 {
            continue;
        }
        let number = |some: &[Sign]| some.iter().filter_map(digit).fold(0, |n, d| 10 * n + d);
        let (upper, lower) = (number(&signs[from..i]), number(&signs[i + 1..to]));
        if upper % 2 == 1 && upper < lower && PARTS.contains(&lower) {
            signs[i].take('/');
            signs[i].sure = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The word with a sign that is not sure and has these candidates.
    fn word(text: &str, unsure: char, alts: &str) -> Vec<Sign> {
        let sign = |letter: char| Sign {
            letter,
            alts: match letter == unsure {
                true => alts.chars().collect(),
                false => Vec::new(),
            },
            sure: letter != unsure,
            open: false,
            bare: false,
            nothing: false,
        };
        text.chars().map(sign).collect()
    }

    fn sure(text: &str, unsure: char, alts: &str) -> bool {
        let mut word = word(text, unsure, alts);
        in_one(&mut word);
        word.iter().all(|s| s.sure)
    }

    #[test]
    fn a_diameter_sign_before_a_decimal_is_no_number_sign() {
        assert!(sure("Ø0.281", 'Ø', "#") && sure("Ø.5", 'Ø', "#") && sure("2XØ1.25", 'Ø', "#"));
        for (text, alts) in [("Ø8", "#"), ("Ø10", "#"), ("Ø0.281", "0"), ("Ø0.281", "#0")] {
            assert!(!sure(text, 'Ø', alts), "{text} {alts}");
        }
        assert!(!sure("Ø", 'Ø', "#") && !sure("Ø0.281", 'Ø', ""));
    }

    #[test]
    fn a_ring_in_a_word_of_drawings_is_an_o_and_in_a_code_it_can_be_a_zero() {
        for (text, alts) in [("SLOT", "0"), ("BORE", "0o"), ("OUTER", "0"), ("FOR", "0")] {
            assert!(sure(text, 'O', alts), "{text}");
        }
        for (text, alts) in [
            ("SLOT", "0Q"),
            ("SLOT", "D"),
            ("O", "0"),
            ("RO", "0"),
            ("TO", "0"),
            ("DO", "0"),
            ("TROH", "0"),
            ("ABOCD", "0"),
            ("PNOA", "0"),
            ("KFOT", "0o"),
            ("R2O", "0"),
            ("O8X", "0"),
        ] {
            assert!(!sure(text, 'O', alts), "{text} {alts}");
        }
    }

    #[test]
    fn a_ring_behind_a_one_with_its_flag_is_a_zero() {
        let read = |text: &str, bare: bool| {
            let mut word = word(text, ' ', "");
            word[1].open = true;
            word[0].bare = bare;
            in_one(&mut word);
            let letters: String = word.iter().map(|s| s.letter).collect();
            (letters, word[1].open)
        };
        assert_eq!(read("1O", false), ("10".to_string(), false));
        assert_eq!(read("1O", true), ("1O".to_string(), true), "a plain bar");
        assert_eq!(read("IO", false), ("IO".to_string(), true));
        assert_eq!(read("1OX", false), ("1OX".to_string(), true));
    }

    #[test]
    fn a_slanted_bar_of_an_inch_fraction_is_a_stroke_and_not_sure() {
        let read = |text: &str, wide: f64| {
            let mut signs = word(text, 'l', "I/");
            let span = Span {
                u0: 0.0,
                u1: wide,
                v0: 0.0,
                v1: 10.0,
            };
            let count = signs.len();
            fractions(&mut signs, &vec![span; count], &vec![false; count], 10.0);
            assert!(signs.iter().any(|s| !s.sure));
            signs.iter().map(|s| s.letter).collect::<String>()
        };
        assert_eq!(read("1l4-20", 4.0), "1/4-20");
        assert_eq!(read("13l16", 4.0), "13/16");
        assert_eq!(read("1l4-20", 1.2), "1l4-20", "it stands upright");
        for text in ["2l4", "5l4", "1l5", "3l", "l4", "113l16"] {
            assert_eq!(read(text, 4.0), text);
        }
    }
}
