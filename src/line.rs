//! Where a word of a row ends, what its letters are as one text, and whether the row says anything at all.
//! Provenance: original code. The gaps that part two words follow `reader/src/scan/text.rs` of pull request #275 of pdf2sc.

use crate::frame::{Lines, Span};
use crate::judge::Sign;
use crate::net::NONE;
use crate::signs::small;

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
            alts: Vec::new(),
            sure: true,
            open,
            bare: false,
            nothing: false,
        }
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
