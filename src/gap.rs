//! The room around a decimal point. Some fonts give the point as much room as a digit, and the gap at it then looks like a
//! blank. What stands on both sides and how wide the digits of this text are say which of the two it is.
//! `whole.rs` puts two rows together that are one number by this rule. What is sure on a page on which a number was joined is
//! decided by `twice.rs`, and not here.
//! Provenance: original code.

use crate::form::digit_like;
use crate::frame::{Lines, Span};
use crate::judge::Sign;
use std::cell::Cell;

/// The gaps on the two sides of a point are even when they differ by less than this part of a digit: no blank is so narrow.
const EVEN: f64 = 0.25;
/// A digit fills at least two thirds of its room: the gap between two is at most this part of its width.
const GAP: f64 = 0.5;
/// What the shapes of two digits add to the room between them, in widths of a digit.
const PLAY: f64 = 0.2;
/// No digit but a 1 is slimmer than this part of a capital.
const SLIM: f64 = 0.5;
/// The digits of one number are equally high and stand on one line, and a point stands at their feet, but for this part of
/// a capital. And so large is a point at most.
pub const ALIKE: f64 = 0.15;
pub const POINT: f64 = 0.35;
/// So far a slanted digit leans over the point behind it, in heights of a capital.
pub const LEAN: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Room {
    /// Even gaps: one number.
    One,
    /// The room of one digit, or a point and a blank: `1.6` of one font is `1. 6` of another.
    Either,
    /// The same with the wider gap before the point: `21.8` or `21 .8`.
    Before,
    /// More than that, or no point between two digits of one line.
    Two,
}

/// How the numbers of a page are cut at their points, and whether one was joined that the gaps alone cut.
pub struct Points {
    /// By the rule of this file; else by the gaps alone (`line::breaks`), the old way.
    pub by_rule: bool,
    joined: Cell<bool>,
}

impl Points {
    pub fn new(by_rule: bool) -> Self {
        let joined = Cell::new(false);
        Self { by_rule, joined }
    }

    pub fn join(&self) {
        self.joined.set(true);
    }

    pub fn any_joined(&self) -> bool {
        self.joined.get()
    }

    /// `at_points`, where the rule holds. The old way has no open gaps.
    pub fn cut(
        &self,
        signs: &[Sign],
        spans: &[Span],
        lines: &Lines,
        breaks: &mut [bool],
    ) -> Vec<bool> {
        if !self.by_rule {
            return Vec::new();
        }
        let before = breaks.to_vec();
        let open = at_points(signs, spans, lines, breaks);
        if breaks != before {
            self.join();
        }
        open
    }
}

/// How wide the widest digit of the number at the point `at` is, and the widest gap between two that stand beside each other.
pub fn digits(signs: &[Sign], spans: &[Span], cap: f64, at: usize) -> (f64, Option<f64>) {
    let is = |s: &&Sign| digit_like(s.letter);
    let from = at - signs[..at].iter().rev().take_while(is).count();
    let to = at + 1 + signs[at + 1..].iter().take_while(is).count();
    let both = [&spans[from..at], &spans[at + 1..to]];
    let wide = both.iter().flat_map(|some| some.iter()).map(Span::wide);
    let pairs = both.iter().flat_map(|some| some.windows(2));
    let gaps = pairs.map(|w| w[1].u0 - w[0].u1);
    (wide.fold(SLIM * cap, f64::max), gaps.reduce(f64::max))
}

/// Does `point` stand at the feet of two signs of one line, between them?
pub fn between(before: &Span, point: &Span, after: &Span) -> bool {
    let cap = before.high().max(after.high());
    let near = |a: f64, b: f64| (a - b).abs() <= ALIKE * cap;
    near(before.v0, after.v0)
        && near(before.v1, after.v1)
        && near(point.v1, before.v1.max(after.v1))
        && point.wide().max(point.high()) <= POINT * cap
        && point.u0 >= before.u1 - LEAN * cap
        && point.u1 <= after.u0
}

/// A 1 is slim and leaves more room around it: so much on each side.
fn slim(digit: &Span, wide: f64) -> f64 {
    (wide - digit.wide()).max(0.0) / 2.0
}

/// `wide`: a digit of this text. `own`: the gap between two of its digits, where two stand beside each other.
pub fn room([before, point, after]: [&Span; 3], wide: f64, own: Option<f64>) -> Room {
    let (left, behind) = (point.u0 - before.u1, after.u0 - point.u1);
    // The smaller gap at the point is the room between two digits at most, unless the text itself shows more. Where a slanted
    // digit leans over its point, the gap there says nothing.
    let least = if left > 0.0 { left.min(behind) } else { behind };
    let gap = least.min(GAP * wide).max(own.unwrap_or(0.0));
    let across = after.u0 - before.u1 - slim(before, wide) - slim(after, wide);
    let left = left.max(0.0);
    if !between(before, point, after) || across > wide + 2.0 * gap + PLAY * wide {
        Room::Two
    } else if left - behind > EVEN * wide {
        // The room of a slim 1 counts here: nobody can tell it from a blank.
        Room::Before
    } else if (left - slim(before, wide) - behind).abs() <= EVEN * wide {
        // And here it is taken off: it would hide a blank behind the point.
        Room::One
    } else {
        Room::Either
    }
}

/// Takes the blanks at a point out of `breaks` where it is one number. True in the answer: the gap before this sign can be a
/// blank or not, and the text needs a mark.
fn at_points(signs: &[Sign], spans: &[Span], lines: &Lines, breaks: &mut [bool]) -> Vec<bool> {
    let mut open = vec![false; signs.len()];
    for i in 1..signs.len().saturating_sub(1) {
        let digit = |i: usize| digit_like(signs[i].letter);
        if !(".,".contains(signs[i].letter) && digit(i - 1) && digit(i + 1)) {
            continue;
        }
        let (wide, own) = digits(signs, spans, lines.cap(), i);
        let room = room([&spans[i - 1], &spans[i], &spans[i + 1]], wide, own);
        (open[i], open[i + 1]) = (room == Room::Before, room == Room::Either);
        if matches!(room, Room::One | Room::Either) {
            (breaks[i], breaks[i + 1]) = (false, false);
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(u0: f64, u1: f64, high: f64) -> Span {
        Span {
            u0,
            u1,
            v0: 10.0 - high,
            v1: 10.0,
        }
    }

    fn sign(letter: char) -> Sign {
        Sign {
            letter,
            alts: Vec::new(),
            sure: true,
            open: false,
            bare: false,
            nothing: false,
        }
    }

    fn lines() -> Lines {
        Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        }
    }

    /// The room at the point of `7.7`, with these gaps before and behind it.
    fn at(before: f64, behind: f64) -> Room {
        let point = span(7.0 + before, 8.4 + before, 1.4);
        let last = span(8.4 + before + behind, 15.4 + before + behind, 10.0);
        room([&span(0.0, 7.0, 10.0), &point, &last], 7.0, None)
    }

    #[test]
    fn a_blank_stands_on_one_side_of_a_point() {
        assert_eq!(at(1.5, 1.5), Room::One, "a point with little room");
        assert_eq!(at(5.5, 5.7), Room::One, "a typewriter: even, but wide");
        assert_eq!(at(2.0, 6.0), Room::Either, "the room of one digit");
        assert_eq!(at(2.0, 12.0), Room::Two, "a point and a wide blank");
        assert_eq!(at(10.0, 10.0), Room::Two, "a point alone between two sizes");
    }

    #[test]
    fn the_room_of_a_slim_1_hides_no_blank() {
        let is = |gap: f64| {
            let (one, point) = (span(3.0, 5.0, 10.0), span(8.5, 9.9, 1.4));
            room(
                [&one, &point, &span(9.9 + gap, 16.9 + gap, 10.0)],
                7.0,
                None,
            )
        };
        assert_eq!(is(1.0), Room::Before, "1.6 or 1 .6");
        assert_eq!(is(2.0), Room::One, "1.6");
        assert_eq!(is(4.0), Room::Either, "1.6 or 1. 6");
    }

    #[test]
    fn the_room_of_a_slim_1_can_be_a_blank_before_the_point() {
        let signs: Vec<Sign> = "1.8".chars().map(sign).collect();
        let open = |before: f64| {
            let spans = [
                span(3.0, 5.0, 10.0),
                span(5.0 + before, 6.4 + before, 1.4),
                span(7.9 + before, 14.9 + before, 10.0),
            ];
            at_points(&signs, &spans, &lines(), &mut [false; 3])
        };
        assert_eq!(open(3.0), [false; 3], "1.8");
        assert_eq!(open(4.0), [false, true, false], "1.8 or 1 .8");
    }

    #[test]
    fn a_slanted_digit_leans_over_its_point() {
        let (seven, point) = (span(0.0, 9.0, 10.0), span(7.5, 8.9, 1.4));
        let is = |gap: f64| {
            let after = span(8.9 + gap, 17.9 + gap, 10.0);
            room([&seven, &point, &after], 9.0, None)
        };
        assert_eq!(is(2.0), Room::One, "7.6");
        assert_eq!(is(6.0), Room::Either, "7.6 or 7. 6");
        let under = span(4.0, 5.4, 1.4);
        assert!(!between(&seven, &under, &span(10.0, 19.0, 10.0)));
    }

    #[test]
    fn a_point_stands_at_the_feet_of_two_digits_of_one_height() {
        let (seven, point) = (span(0.0, 7.0, 10.0), span(8.5, 9.9, 1.4));
        let is = |point: &Span, after: &Span| room([&seven, point, after], 7.0, None) != Room::Two;
        assert!(is(&point, &span(11.0, 18.0, 10.0)));
        assert!(!is(&point, &span(11.0, 16.0, 7.0)), "a limit beside a size");
        let high = Span {
            v0: 4.0,
            v1: 5.4,
            ..point
        };
        assert!(!is(&high, &span(11.0, 18.0, 10.0)), "a dot between them");
    }

    #[test]
    fn a_gap_that_can_be_a_blank_is_open_alone_and_beside_words() {
        let lines = lines();
        let signs: Vec<Sign> = "1.6H".chars().map(sign).collect();
        let spans = [
            span(0.0, 7.0, 10.0),
            span(9.0, 10.4, 1.4),
            span(16.4, 23.4, 10.0),
            span(30.0, 37.0, 10.0),
        ];
        let mut breaks = [false, false, true];
        let open = at_points(&signs[..3], &spans[..3], &lines, &mut breaks);
        assert_eq!(open, [false, false, true], "1.6 or 1. 6");
        assert_eq!(breaks, [false; 3], "one number");
        let mut breaks = [false, false, true, true];
        let open = at_points(&signs, &spans, &lines, &mut breaks);
        assert_eq!(open, [false, false, true, false], "1.6 H or 1. 6 H");
        assert_eq!(breaks, [false, false, false, true], "one number here too");
        let even = [spans[0], span(11.0, 12.4, 1.4), spans[2]];
        let open = at_points(&signs[..3], &even, &lines, &mut [false, true, true]);
        assert_eq!(open, [false; 3], "a typewriter stays sure");
        let signs: Vec<Sign> = "1.7".chars().map(sign).collect();
        let slim = [
            span(3.0, 4.5, 10.0),
            span(8.5, 9.9, 1.4),
            span(11.0, 18.0, 10.0),
        ];
        let open = at_points(&signs, &slim, &lines, &mut [false; 3]);
        assert_eq!(open, [false, true, false], "a slim 1, or a blank behind it");
    }
}
