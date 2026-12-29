//! What the row decides and a single shape cannot: whether a ring is a zero or an O, a stroke a one or an I, where a word
//! ends, and whether the row says anything at all.
//! Provenance: original code. The gaps that part two words follow `reader/src/scan/text.rs` of pull request #275.

use crate::frame::{Lines, Span};
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::{capital_for, digit_for, small, twins};

/// So much of a capital is a gap between two words; beside a slim sign, as a 1 has more room, it is more.
const WORD: f64 = 0.45;
const SLIM_WORD: f64 = 0.62;
const SLIM: f64 = 0.3;

/// Before which signs a new word begins.
pub fn breaks(spans: &[Span], lines: &Lines) -> Vec<bool> {
    let cap = lines.cap();
    let slim = |s: &Span| s.wide() < SLIM * cap;
    let gap =
        |a: &Span, b: &Span| b.u0 - a.u1 > cap * if slim(a) || slim(b) { SLIM_WORD } else { WORD };
    std::iter::once(false)
        .chain(spans.windows(2).map(|w| gap(&w[0], &w[1])))
        .collect()
}

fn is_digit_like(s: &Sign) -> bool {
    !s.open && (s.letter.is_ascii_digit() || "Ø±°.,".contains(s.letter))
}

fn is_letter_like(s: &Sign) -> bool {
    !s.open && s.letter.is_alphabetic() && s.letter != 'Ø'
}

fn take(sign: &mut Sign, letter: char) {
    if letter != sign.letter {
        sign.alts.retain(|c| *c != letter);
        sign.alts.insert(0, sign.letter);
        sign.letter = letter;
    }
    sign.open = false;
}

/// The twins that a shape left open, chosen by the signs of the same word: between digits a digit, between letters a
/// letter, and a letter as large or as small as the letters beside it. What the word cannot choose stays open.
pub fn settle(signs: &mut [Sign], breaks: &[bool]) {
    let mut first = 0;
    while first < signs.len() {
        let last = (first + 1..signs.len())
            .find(|i| breaks[*i])
            .unwrap_or(signs.len());
        let word = &mut signs[first..last];
        let digits = word.iter().filter(|s| is_digit_like(s)).count();
        let letters = word.iter().filter(|s| is_letter_like(s)).count();
        let (capitals, smalls) = (
            word.iter()
                .filter(|s| is_letter_like(s) && s.letter.is_uppercase())
                .count(),
            word.iter()
                .filter(|s| is_letter_like(s) && s.letter.is_lowercase())
                .count(),
        );
        for sign in word.iter_mut().filter(|s| s.open) {
            let c = sign.letter;
            let digit = if c.is_ascii_digit() {
                Some(c)
            } else {
                digit_for(c)
            };
            let twin = |c: char| {
                twins(c).find(|t| t.is_uppercase() != c.is_uppercase() && t.is_alphabetic())
            };
            match digit {
                Some(digit) if digits > 0 && letters == 0 => take(sign, digit),
                Some(_) if letters > 0 && digits == 0 => {
                    let letter = if c.is_ascii_digit() {
                        capital_for(c).unwrap_or(c)
                    } else {
                        c
                    };
                    take(
                        sign,
                        if smalls > capitals && letter.is_uppercase() {
                            twin(letter).unwrap_or(letter)
                        } else {
                            letter
                        },
                    );
                }
                Some(_) => {}
                None if capitals > 0 && smalls == 0 => take(sign, capital_for(c).unwrap_or(c)),
                None if smalls > 0 && capitals == 0 && c.is_uppercase() => {
                    take(sign, twin(c).unwrap_or(c))
                }
                // Only how large it is was open, and nothing beside it says so: the shape's own choice stands.
                None => sign.open = false,
            }
        }
        first = last;
    }
}

/// The letters of the row with a blank between two words, and the place of each sign in them. Two strokes of an inch sign
/// that were read as two primes are one sign.
pub fn letters(signs: &[Sign], breaks: &[bool]) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut places = Vec::new();
    let mut count = 0;
    for (i, sign) in signs.iter().enumerate() {
        if breaks[i] {
            out.push(' ');
            count += 1;
        }
        if sign.letter == '\''
            && !breaks[i]
            && i > 0
            && signs[i - 1].letter == '\''
            && out.ends_with('\'')
        {
            out.pop();
            out.push('"');
            places.push(count - 1);
            continue;
        }
        out.push(sign.letter);
        places.push(count);
        count += 1;
    }
    (out, places)
}

/// A row that says nothing: only marks that a drawing has everywhere (dashes, dots, strokes, bows), or only shapes that
/// are no sign at all.
pub fn says_nothing(signs: &[Sign]) -> bool {
    let idle = |s: &Sign| {
        s.nothing
            || small(s.letter)
            || "/()_+[]".contains(s.letter)
            || (s.bare && !s.letter.is_ascii_digit())
    };
    let unknown = signs.iter().filter(|s| s.letter == NONE).count();
    signs.iter().all(idle) || (unknown == signs.len() && signs.len() < 3)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn read(text: &str, open: &str) -> String {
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
        settle(&mut signs, &breaks);
        let (letters, _) = letters(&signs, &breaks);
        let open: String = signs.iter().filter(|s| s.open).map(|s| s.letter).collect();
        format!("{letters}|{open}")
    }

    #[test]
    fn between_digits_a_ring_is_a_zero_and_between_letters_an_o() {
        assert_eq!(read("1O5", "O"), "105|");
        assert_eq!(read("Ø2O", "O"), "Ø20|");
        assert_eq!(read("l2.5", "l"), "12.5|");
        assert_eq!(read("B0LT", "0"), "BOLT|");
        assert_eq!(read("H0LE 1O", "0O"), "HOLE 10|", "each word by itself");
        assert_eq!(
            read("lO", "lO"),
            "lO|lO",
            "two that are both open cannot choose for each other"
        );
        assert_eq!(read("HOLE 2O", "O"), "HOLE 20|");
        // alone, or with both beside it, it stays open: both are handed on
        assert_eq!(read("O", "O"), "O|O");
        assert_eq!(read("M1O", "O"), "M1O|O");
    }

    #[test]
    fn a_letter_is_as_large_as_the_letters_beside_it() {
        assert_eq!(read("THRu", "u"), "THRU|");
        assert_eq!(read("thrU", "U"), "thru|");
        assert_eq!(
            read("x", "x"),
            "x|",
            "only its size was open: the shape's choice stands"
        );
        assert_eq!(read("b0lt", "0"), "bolt|");
    }

    #[test]
    fn the_taken_twin_keeps_the_other_as_a_candidate() {
        let mut signs = vec![sign('2', false), sign('O', true)];
        settle(&mut signs, &[false, false]);
        assert_eq!(
            (signs[1].letter, signs[1].alts.as_slice()),
            ('0', &['O', 'o'][..])
        );
    }

    #[test]
    fn words_and_the_inch_sign() {
        let span = |u0: f64, u1: f64| Span {
            u0,
            u1,
            v0: 0.0,
            v1: 10.0,
        };
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        };
        // a 1 is slim and has more room around it
        assert_eq!(
            breaks(
                &[
                    span(0.0, 6.0),
                    span(11.0, 17.0),
                    span(22.0, 23.0),
                    span(28.0, 34.0)
                ],
                &lines
            ),
            [false, true, false, false]
        );
        let signs: Vec<Sign> = "3''X".chars().map(|c| sign(c, false)).collect();
        assert_eq!(
            letters(&signs, &[false, false, false, true]),
            ("3\" X".to_string(), vec![0, 1, 1, 3])
        );
    }

    #[test]
    fn dashes_and_arrow_heads_say_nothing() {
        let of = |text: &str| text.chars().map(|c| sign(c, false)).collect::<Vec<_>>();
        assert!(says_nothing(&of("---")) && says_nothing(&of(".")) && says_nothing(&of("(/)")));
        assert!(!says_nothing(&of("-5")) && !says_nothing(&of("R")) && !says_nothing(&of("Ø")));
        assert!(
            says_nothing(&[sign(NONE, false)])
                && !says_nothing(&[sign(NONE, false), sign(NONE, false), sign(NONE, false)])
        );
        let bare_stroke = Sign {
            bare: true,
            ..sign('I', false)
        };
        let bare_one = Sign {
            bare: true,
            ..sign('1', false)
        };
        assert!(says_nothing(&[bare_stroke]) && !says_nothing(&[bare_one]));
    }
}
