//! What is only the rest of a value is never sure. Two things leave a rest:
//! - **A line of the drawing:** an edge through `64` hangs together with the 4 or takes ink out of it, and a 6 stays that looks whole.
//!   So a text is in doubt where ink of a sign stands in its row that is in no text (`hidden.rs`).
//! - **A gap:** `2x .787` comes out as `2x` and `.787`. What only together says the value is not sure alone: a count, or what stands
//!   before a number, and the text that follows it on the same line, and a ± with the numbers on both of its sides.
//!
//! It is asked last, of the texts as they would go out, and gives them a doubt and nothing else: no letter changes here, and no text
//! gets sure. Provenance: original code.

use std::collections::BTreeSet;

use crate::doubt::Doubt;
use crate::frame::{LEVEL, Span};
use crate::hidden::Hidden;
use crate::read::{Found, Reader};
use crate::row::Row;
use crate::sheet::Sheet;

/// Two parts of one value have at most this much room between them, in heights of a capital. `rows` puts together what is nearer than
/// 0.9; two blanks of a wide font are more.
const ROOM: f64 = 1.6;
/// Their feet stand on one line, but for this part of a capital.
const LINE: f64 = 0.2;

/// What a drawing writes before a number, and what is no value without it: a count with its X, or the sign or letter of a size.
fn leads(text: &str) -> bool {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let text = text.to_uppercase();
    let count = text.trim_start_matches('(').trim_end_matches(')');
    let count = count.strip_suffix(['X', '×']);
    let count = count.is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
    count || ["Ø", "R", "M", "SR", "CR", "SØ", "±"].contains(&text.as_str())
}

/// Is there a number in it?
fn number(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
}

/// Do these two, the first one before the second, only together say a value? A ± alone has a number on each of its sides.
fn one_value(first: &str, second: &str) -> bool {
    leads(first) && number(second) || number(first) && second.trim() == "±"
}

impl Reader {
    /// Gives each text of a page that can be the rest of a value its doubt.
    pub(crate) fn hold_rests(&self, sheet: &Sheet, texts: &mut [Found]) {
        let mut of = vec![None; sheet.count()];
        for (i, text) in texts.iter().enumerate() {
            text.pieces.iter().for_each(|piece| of[*piece] = Some(i));
        }
        let heads = texts.iter().map(|t| leads(&t.claim.value().letters));
        let heads: Vec<bool> = heads.collect();
        let boxes = (0..of.len()).map(|piece| sheet.span(&[piece], &LEVEL));
        let ink = heads.contains(&true).then(|| Near::new(boxes));
        let hidden = Hidden::new(sheet, texts);
        let mut doubts: Vec<(usize, Doubt)> = Vec::new();
        for (i, text) in texts.iter().enumerate() {
            let Some(row) = &text.row else {
                continue;
            };
            if text.claim.is_sure() && hidden.at(sheet, text, row) {
                doubts.push((i, Doubt::Crossed));
            }
            let Some(ink) = &ink else {
                continue;
            };
            let place = sheet.span(&text.pieces, &LEVEL);
            let near = ink.around(&place, ROOM * row.lines.cap());
            let others: BTreeSet<usize> = near.filter_map(|piece| of[piece]).collect();
            for other in others.into_iter().filter(|other| *other != i) {
                if (heads[i] || heads[other]) && is_one(sheet, text, row, &texts[other]) {
                    doubts.extend([(i, Doubt::Beside), (other, Doubt::Beside)]);
                }
            }
        }
        for (i, doubt) in doubts {
            // What has a doubt already is asked for as it is.
            if texts[i].claim.is_sure() {
                texts[i].claim.doubt(doubt);
            }
        }
    }
}

/// Do these two texts only together say a value? `row`: how the first of them stands, whichever is read first.
fn is_one(sheet: &Sheet, text: &Found, row: &Row, other: &Found) -> bool {
    let cap = row.lines.cap();
    let side = |t: &Found| sheet.span(&t.pieces, &row.frame);
    let mut both = [(side(text), text), (side(other), other)];
    both.sort_by(|a, b| a.0.u0.total_cmp(&b.0.u0));
    let [(own, first), (next, second)] = both;
    (-LINE * cap..=ROOM * cap).contains(&(next.u0 - own.u1))
        && (next.v1 - own.v1).abs() <= LINE * cap
        && one_value(&first.claim.value().letters, &second.claim.value().letters)
}

/// The boxes of the pieces on the page, from the left, so that only what begins near a place is looked at.
struct Near {
    all: Vec<(Span, usize)>,
    widest: f64,
}

impl Near {
    fn new(boxes: impl Iterator<Item = Span>) -> Self {
        let mut all: Vec<(Span, usize)> = boxes.enumerate().map(|(i, s)| (s, i)).collect();
        all.sort_by(|a, b| a.0.u0.total_cmp(&b.0.u0));
        let widest = all.iter().map(|(s, _)| s.wide()).fold(0.0, f64::max);
        Self { all, widest }
    }

    /// Those that are at most `far` from this box.
    fn around(&self, place: &Span, far: f64) -> impl Iterator<Item = usize> {
        let (from, to) = (place.u0 - far - self.widest, place.u1 + far);
        let first = self.all.partition_point(|(s, _)| s.u0 < from);
        let place = *place;
        let some = self.all[first..].iter();
        let some = some.take_while(move |(s, _)| s.u0 <= to);
        some.filter(move |(s, _)| s.shared(&place).iter().all(|d| -d <= far))
            .map(|(_, i)| *i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_and_the_sign_of_a_size_are_no_value_alone() {
        for text in ["2x", "4X", "12 ×", "(3X)", "Ø", "R", "SR", "±"] {
            assert!(leads(text), "{text}");
        }
        for text in ["25", "2X5", "MAX", "A", "", "THRU", "R5"] {
            assert!(!leads(text), "{text}");
        }
        for (first, second) in [("2x", ".787"), ("R", ".25"), ("±", ".005"), (".500", "±")] {
            assert!(one_value(first, second), "{first} {second}");
        }
        for (first, second) in [("2x", "THRU"), (".787", "2x"), ("25", "12"), ("25", "±0.2")] {
            assert!(!one_value(first, second), "{first} {second}");
        }
    }

    #[test]
    fn what_is_near_is_found_and_what_is_far_is_not() {
        let at = |u0: f64, u1: f64| Span {
            u0,
            u1,
            v0: 0.0,
            v1: 10.0,
        };
        let near = Near::new([at(50.0, 60.0), at(0.0, 30.0)].into_iter());
        let around = |u0: f64, u1: f64| near.around(&at(u0, u1), 5.0).collect::<Vec<_>>();
        assert_eq!(around(33.0, 40.0), [1]);
        assert_eq!(around(33.0, 46.0), [1, 0]);
        assert!(around(36.0, 44.0).is_empty());
    }
}
