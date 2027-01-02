//! What "sure" means, at the one place where the answer goes out. A text that was read surely stays so only when the page allows no
//! other reading of it that is nearly as good:
//! - **another turn:** the same ink from its other end (`ends.rs`);
//! - **another split:** a gap in a number that is wider than its others can be a blank, and no number has two points;
//! - **another sign:** a letter before a degree sign, or alone behind it, is a digit that leans;
//! - **a neighbour:** a small mark beside a number that is in no sure text can be its point, its comma or its minus, and ink that was
//!   not read but stands on the same two lines is a part of what is written there;
//! - **a sign on a line:** ink of a sign in its row that is in no text, as it hangs together with an edge of the part (`hidden.rs`);
//! - **the rest of it:** a text beside it that a sign binds to it, such as `±0.3` behind `6.11` (`torn.rs`).
//!
//! It gives a text a doubt or another reading, and nothing else: no letter changes here, and no text gets sure. So no page can be sure
//! here where it was not before: that holds by how it is made, as a `Claim` has no way to take a doubt away.
//! Provenance: original code. The limits were measured on made-up pages (docs/letters.md).

use crate::doubt::Doubt;
use crate::frame::{LEVEL, Span};
use crate::gap::Points;
use crate::hidden::Hidden;
use crate::ink::Page;
use crate::read::{Found, Reader};
use crate::row::{Lead, Row, lead};
use crate::seam::Written;
use crate::sheet::Sheet;

/// A gap between two digits can be a blank from this part of a digit on, the room beside a slim 1 taken off, where it is wider than
/// the narrowest gap of the same number by the second part. The digits of a typewriter stand as wide, but evenly.
const BLANK: f64 = 0.45;
const WIDER: f64 = 0.25;
/// Two digits alone have no other gap to be held against: the whole gap, or the gap without the room of a 1, is so wide.
const ALONE: [f64; 2] = [0.72, 0.6];
/// No digit but a 1 is slimmer than this part of a capital.
const SLIM: f64 = 0.5;
/// The point, comma or minus of a number is so large, and stands at most so far before or behind it, in heights of a capital.
const MARK: [f64; 2] = [0.06, 0.45];
const NEAR: f64 = 0.65;
/// Ink that was not read counts so far away, in heights of a capital, where its head and its foot miss those of the text by less than
/// the second number. No sign is wider than the third.
const FAR: f64 = 3.0;
const LINED: f64 = 0.08;
const WIDE: f64 = 1.2;

/// A letter of a text and the box of its sign.
type Sign = (char, Span);

/// A piece of ink on the page, and the text that it is in.
struct Ink {
    piece: usize,
    here: Span,
    text: Option<usize>,
}

/// What speaks against a text: another reading, or only a doubt.
enum Against {
    Other(String),
    Beside,
    Crossed,
}

/// The text that is asked about.
struct Own<'a> {
    text: usize,
    row: &'a Row,
    signs: &'a [Sign],
}

fn digit(signs: &[Sign], i: usize) -> bool {
    signs.get(i).is_some_and(|s| s.0.is_ascii_digit())
}

/// The signs of a text, where each of its letters is one.
fn signs(text: &Found, row: &Row) -> Option<Vec<Sign>> {
    let letters = text.claim.value().letters.chars();
    let letters: Vec<char> = letters.filter(|c| !c.is_whitespace()).collect();
    let all = letters.len() == row.spans.len();
    all.then(|| letters.into_iter().zip(row.spans.iter().copied()).collect())
}

/// Before which of these signs a blank can stand that was not seen: each gap between two digits, against the others of the number.
fn blanks(signs: &[Sign], cap: f64) -> Vec<usize> {
    let digits = signs.iter().filter(|s| s.0.is_ascii_digit());
    let wide = digits.map(|s| s.1.wide()).fold(SLIM * cap, f64::max);
    let slim = |s: &Sign| match s.0 {
        '1' => (wide - s.1.wide()).max(0.0) / 2.0,
        _ => 0.0,
    };
    // The whole gap, and the gap without the room of a 1, in widths of a digit.
    let gap = |two: &[Sign]| {
        let gap = two[1].1.u0 - two[0].1.u1;
        [gap / wide, (gap - slim(&two[0]) - slim(&two[1])) / wide]
    };
    let number = |s: &Sign| s.0.is_ascii_digit() || ".,".contains(s.0);
    let gaps = signs.windows(2).enumerate();
    let gaps = gaps.filter(|(_, two)| two.iter().all(number));
    let gaps: Vec<(usize, [f64; 2])> = gaps.map(|(i, two)| (i + 1, gap(two))).collect();
    let can_be = |(i, own): &&(usize, [f64; 2])| {
        let others = || gaps.iter().filter(|(other, _)| other != i);
        let least = |k: usize| others().map(|(_, g)| g[k]).fold(f64::MAX, f64::min);
        let wider = match others().next() {
            Some(_) => (0..2).all(|k| own[k] - least(k) > WIDER),
            None => own[0] > ALONE[0] || own[1] > ALONE[1],
        };
        digit(signs, i - 1) && digit(signs, *i) && own[1] > BLANK && wider
    };
    gaps.iter().filter(can_be).map(|(i, _)| *i).collect()
}

/// A number with two points is two numbers, and nobody knows where the second one begins.
fn two_points(letters: &str) -> bool {
    let mut numbers = letters.split(|c: char| !c.is_ascii_digit() && c != '.');
    numbers.any(|n| n.trim_end_matches('.').matches('.').count() > 1)
}

/// With a digit for the letter that stands before a degree sign: a 5 that leans looks like an S. A letter alone behind the ring is the
/// same from its other end, where a 6 is a 9.
fn leaning(letters: &str) -> Option<String> {
    let like = |c: char| match c {
        'S' | 's' => Some('5'),
        'B' => Some('8'),
        'Z' => Some('2'),
        'G' => Some('6'),
        'O' => Some('0'),
        'I' | 'l' => Some('1'),
        _ => None,
    };
    let mut all: Vec<char> = letters.chars().collect();
    if let ['°', letter] = all[..] {
        let digit = like(letter)?;
        return Some(format!("{}°", if digit == '6' { '9' } else { digit }));
    }
    let before = |two: &[char]| two[1] == '°' && like(two[0]).is_some();
    let at = all.windows(2).position(before)?;
    all[at] = like(all[at])?;
    Some(all.into_iter().collect())
}

/// The letters with one more before the sign `at`, or behind the last one.
fn with(letters: &str, at: usize, more: char) -> String {
    let mut all: Vec<char> = letters.chars().collect();
    let mut places = (0..all.len()).filter(|i| !all[*i].is_whitespace());
    let place = places.nth(at).unwrap_or(all.len());
    all.insert(place, more);
    all.into_iter().collect()
}

/// How many of these signs stand before this ink.
fn before(signs: &[Sign], span: &Span) -> usize {
    let middle = |s: &Span| s.u0 + s.u1;
    let before = signs.iter().filter(|s| middle(&s.1) < middle(span));
    before.count()
}

impl Reader {
    /// The one test, for all texts of a page as they would go out.
    pub(crate) fn hold_sure(&self, page: &Page, sheet: &Sheet, texts: &mut [Found]) {
        let leads: Vec<Lead> = page.named.iter().map(lead).collect();
        self.ask_other_ends(sheet, texts, &leads, &Points::new(true));
        let mut of = vec![None; sheet.count()];
        for (i, text) in texts.iter().enumerate() {
            text.pieces.iter().for_each(|piece| of[*piece] = Some(i));
        }
        let one = |(piece, text)| {
            let here = sheet.span(&[piece], &LEVEL);
            Ink { piece, here, text }
        };
        // From the left, so that only what begins near a text is looked at.
        let mut ink: Vec<Ink> = of.into_iter().enumerate().map(one).collect();
        ink.sort_by(|a, b| a.here.u0.total_cmp(&b.here.u0));
        let hidden = Hidden::new(sheet, texts);
        let mut found: Vec<(usize, Vec<Against>)> = Vec::new();
        for (i, text) in texts.iter().enumerate() {
            let asked = !text.named && text.claim.is_sure();
            let Some(row) = text.row.as_ref().filter(|_| asked) else {
                continue;
            };
            let letters = &text.claim.value().letters;
            let mut against = Vec::new();
            against.extend(leaning(letters).map(Against::Other));
            against.extend(two_points(letters).then_some(Against::Beside));
            let crossed = hidden.at(sheet, text, row);
            against.extend(crossed.then_some(Against::Crossed));
            if let Some(signs) = signs(text, row) {
                let blanks = blanks(&signs, row.lines.cap()).into_iter();
                against.extend(blanks.map(|at| Against::Other(with(letters, at, ' '))));
                let own = Own {
                    text: i,
                    row,
                    signs: &signs,
                };
                against.extend(self.neighbours(sheet, texts, &ink, &own));
            }
            found.push((i, against));
        }
        let torn = self.torn(sheet, texts).into_iter();
        found.extend(torn.map(|i| (i, vec![Against::Beside])));
        for (i, against) in found {
            let claim = &mut texts[i].claim;
            let area = claim.value().area;
            for one in against {
                match one {
                    Against::Other(letters) => claim.or(Written {
                        letters,
                        area,
                        alts: Vec::new(),
                    }),
                    Against::Beside => claim.doubt(Doubt::Beside),
                    Against::Crossed => claim.doubt(Doubt::Crossed),
                }
            }
        }
    }

    /// The ink beside a text that can belong to it.
    fn neighbours(&self, sheet: &Sheet, texts: &[Found], ink: &[Ink], own: &Own) -> Vec<Against> {
        let (lines, mut out) = (&own.row.lines, Vec::new());
        let cap = lines.cap();
        let letters = &texts[own.text].claim.value().letters;
        let here = sheet.span(&texts[own.text].pieces, &LEVEL);
        let all = own.signs.iter().fold(Span::NOTHING, |a, s| a.and(&s.1));
        let from = ink.partition_point(|o| o.here.u0 < here.u0 - (FAR + WIDE) * cap);
        let near = ink[from..].iter();
        for o in near.take_while(|o| o.here.u0 <= here.u1 + FAR * cap) {
            let sure = |t: usize| t == own.text || texts[t].claim.is_sure();
            if o.text.is_some_and(sure) || -here.shared(&o.here)[1] > FAR * cap {
                continue;
            }
            let span = sheet.span(&[o.piece], &own.row.frame);
            let room = -span.shared(&all)[0];
            let off = (span.v0 - lines.top)
                .abs()
                .max((span.v1 - lines.base).abs());
            let sign = off < LINED * cap && span.wide() < WIDE * cap;
            if o.text.is_none() && sign && room < FAR * cap {
                out.push(Against::Beside);
            }
            if room > NEAR * cap || !own.can_have(&span) {
                continue;
            }
            // A mark of another text stands nearer to that one.
            let nearer = |t: usize| {
                let mut others = texts[t].pieces.iter().filter(|p| **p != o.piece);
                others.any(|p| {
                    let [along, down] = sheet.span(&[*p], &own.row.frame).shared(&span);
                    (-along).max(-down) <= room
                })
            };
            if !o.text.is_some_and(nearer) {
                let says = self.says(sheet, o.piece, &own.row.frame, lines);
                out.push(match ".,-".contains(says) {
                    true => Against::Other(with(letters, before(own.signs, &span), says)),
                    false => Against::Beside,
                });
            }
        }
        out
    }
}

impl Own<'_> {
    /// Can this be the point, the comma or the minus of the number, by its size and its place?
    fn can_have(&self, span: &Span) -> bool {
        let (lines, signs) = (&self.row.lines, self.signs);
        let cap = lines.cap();
        // From a minus down to a comma, which hangs below the feet.
        let low = lines.top + 0.35 * cap..lines.base + 0.3 * cap;
        let low = low.contains(&((span.v0 + span.v1) / 2.0));
        let size = span.wide().max(span.high()) / cap;
        // Beside a digit at the end of the number, or between two.
        let beside = match before(signs, span) {
            0 => digit(signs, 0) || signs.first().is_some_and(|s| s.0 == '.') && digit(signs, 1),
            at => digit(signs, at - 1) && (at == signs.len() || digit(signs, at)),
        };
        low && beside && (MARK[0]..=MARK[1]).contains(&size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Signs of a capital of 10, each with the gap before it and its width.
    fn row(signs: &[(char, f64, f64)]) -> Vec<Sign> {
        let mut at = 0.0;
        let one = |(letter, gap, wide): &(char, f64, f64)| {
            let u0 = at + gap;
            at = u0 + wide;
            let span = Span {
                u0,
                u1: at,
                v0: 0.0,
                v1: 10.0,
            };
            (*letter, span)
        };
        signs.iter().map(one).collect()
    }

    #[test]
    fn a_gap_that_is_wider_than_the_others_of_its_number_can_be_a_blank() {
        let at = |gap: f64| {
            let signs = [
                ('1', 0.0, 2.0),
                ('2', 1.4, 6.0),
                ('3', gap, 6.0),
                ('5', 1.0, 6.0),
            ];
            blanks(&row(&signs), 10.0)
        };
        assert_eq!(at(3.9), [2], "12 35");
        assert!(at(1.5).is_empty(), "1235");
        let wide = [('3', 0.0, 5.0), ('7', 3.2, 5.0), ('5', 3.3, 5.0)];
        assert!(blanks(&row(&wide), 10.0).is_empty(), "a typewriter");
    }

    #[test]
    fn two_digits_alone_need_more_room_for_a_blank() {
        let two = |gap: f64| blanks(&row(&[('2', 0.0, 5.0), ('5', gap, 5.0)]), 10.0);
        assert!(two(2.5).is_empty());
        assert_eq!(two(3.3), [1]);
        let one = |gap: f64| blanks(&row(&[('1', 0.0, 2.0), ('6', gap, 5.0)]), 10.0);
        assert!(one(3.5).is_empty(), "a 1 brings its room along");
        assert_eq!(one(4.0), [1]);
        let letters = [('M', 0.0, 8.0), ('6', 5.0, 5.0)];
        assert!(blanks(&row(&letters), 10.0).is_empty(), "no number");
    }

    #[test]
    fn a_number_has_one_point() {
        for text in ["1.52.5", "Ø1.52.5 THRU", ".5.5"] {
            assert!(two_points(text), "{text}");
        }
        for text in ["1.5", "1.5 2.5", "1.5X2.5", ".5.", "3.", "A.B.C", "1.5±0.5"] {
            assert!(!two_points(text), "{text}");
        }
    }

    #[test]
    fn a_letter_before_a_degree_sign_is_a_digit() {
        assert_eq!(leaning("S°").as_deref(), Some("5°"));
        assert_eq!(leaning("s°").as_deref(), Some("5°"));
        assert_eq!(leaning("4B°").as_deref(), Some("48°"));
        for (from_its_other_end, digit) in [("°S", "5°"), ("°s", "5°"), ("°G", "9°")] {
            assert_eq!(leaning(from_its_other_end).as_deref(), Some(digit));
        }
        assert_eq!(leaning("°C"), None);
        assert_eq!(leaning("45°"), None);
        assert_eq!(leaning("SR5"), None);
    }

    #[test]
    fn one_more_sign_is_put_at_its_place() {
        assert_eq!(with("02", 0, '.'), ".02");
        assert_eq!(with("2 15", 2, ','), "2 1,5");
        assert_eq!(with("15", 2, '.'), "15.");
    }
}
