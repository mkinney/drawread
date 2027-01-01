//! The room around a decimal point. Some fonts give the point as much room as a digit, and the gap at it then looks like a
//! blank. What stands on both sides and how wide the digits of this text are say which of the two it is.
//! Provenance: original code.

use crate::form::digit_like;
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::judge::Sign;
use crate::read::Reader;
use crate::rows::Row;
use crate::sheet::Sheet;

/// A blank stands on one side of a point only. The gaps on its two sides are even when they differ by less than this part
/// of a digit: no blank is so narrow.
const EVEN: f64 = 0.35;
/// A digit fills at least two thirds of its room. Two digits with the room of a third one between them then stand at most
/// this many widths of a digit apart.
const MOST: f64 = 2.0;
/// What the shapes of two digits add to the room between them, in widths of a digit.
const PLAY: f64 = 0.2;
/// No digit but a 1 is slimmer than this part of a capital.
const SLIM: f64 = 0.5;
/// The digits of one number are equally high and stand on one line, and a point stands at their feet, but for this part of
/// a capital. And so large is a point at most.
const ALIKE: f64 = 0.15;
const POINT: f64 = 0.35;
/// Two rows run the same way when they differ by fewer degrees.
const ONE_WAY: f64 = 10.0;
/// Another text on the same line is at most this many capitals away.
const NEAR: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Room {
    /// No blank is at the point: one number.
    One,
    /// The room of one digit, or a point and a blank: `1.6` of one font is `1. 6` of another.
    Either,
    /// More than that, or no point between two digits of one line.
    Two,
}

/// How wide the widest digit of the number at the point `at` is, and the widest gap between two that stand beside each other.
fn digits(signs: &[Sign], spans: &[Span], cap: f64, at: usize) -> (f64, Option<f64>) {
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
fn between(before: &Span, point: &Span, after: &Span) -> bool {
    let cap = before.high().max(after.high());
    let near = |a: f64, b: f64| (a - b).abs() <= ALIKE * cap;
    near(before.v0, after.v0)
        && near(before.v1, after.v1)
        && near(point.v1, before.v1.max(after.v1))
        && point.wide().max(point.high()) <= POINT * cap
        && point.u0 >= before.u1
        && point.u1 <= after.u0
}

/// `wide`: a digit of this text. `own`: the gap between two of its digits, where two stand beside each other.
fn room([before, point, after]: [&Span; 3], wide: f64, own: Option<f64>) -> Room {
    let (left, right) = (point.u0 - before.u1, after.u0 - point.u1);
    let across = after.u0 - before.u1;
    // The smaller gap at the point is the room between two digits at most, unless the text itself shows more.
    let gap = left.min(right).min((MOST - 1.0) / 2.0 * wide);
    let gap = gap.max(own.unwrap_or(0.0));
    if !between(before, point, after) {
        Room::Two
    } else if (left - right).abs() <= EVEN * wide && across <= MOST * wide {
        Room::One
    } else if across <= wide + 2.0 * gap + PLAY * wide {
        Room::Either
    } else {
        Room::Two
    }
}

/// Takes the blanks at a point out of `breaks` where they are none. True in the answer: the gap before this sign can be a
/// blank or not, and the text needs a mark.
pub fn at_points(signs: &[Sign], spans: &[Span], lines: &Lines, breaks: &mut [bool]) -> Vec<bool> {
    let mut open = vec![false; signs.len()];
    for i in 1..signs.len().saturating_sub(1) {
        let digit = |i: usize| digit_like(signs[i].letter);
        if !(".,".contains(signs[i].letter) && digit(i - 1) && digit(i + 1)) {
            continue;
        }
        let (wide, own) = digits(signs, spans, lines.cap(), i);
        let at = [&spans[i - 1], &spans[i], &spans[i + 1]];
        let (left, right) = (at[1].u0 - at[0].u1, at[2].u0 - at[1].u1);
        let behind = right > left;
        let gap = i + usize::from(behind);
        // A 1 is slim and leaves more room around it: where the row has no blank, that room is no sign of one.
        let beside = if behind { at[2] } else { at[0] };
        let slim = (wide - beside.wide()).max(0.0) / 2.0;
        let uneven = (left - right).abs() - slim > EVEN * wide;
        let words = (1..breaks.len()).any(|k| breaks[k] && k != i && k != i + 1);
        match room(at, wide, own) {
            Room::Two => {}
            // A font sets its point in the middle of its room or at the head of it, never at the end.
            Room::Either if words || !behind => open[gap] = breaks[gap] || uneven,
            Room::One | Room::Either => (breaks[i], breaks[i + 1]) = (false, false),
        }
    }
    open
}

/// A row in the frame in which two are compared: its first and its last sign that are no small mark.
struct Ends {
    row: usize,
    first: Span,
    last: Span,
}

/// Two rows that are one number: their places in the list, the point between them, and the one row that they are.
struct Whole {
    two: [usize; 2],
    point: Vec<usize>,
    row: Row,
}

impl Reader {
    /// Puts two rows together that are one number with much room at its point. The point can stand in any row: a sign
    /// alone does not say which way it is read, and the point was put to the sign that is nearest to it.
    pub(crate) fn whole_numbers(&self, sheet: &Sheet, mut rows: Vec<Row>) -> Vec<Row> {
        // Level, on its side, and each way in which a row of this page lies aslant.
        let mut frames = vec![LEVEL, UPRIGHT];
        for row in &rows {
            if frames.iter().all(|f| !one_way(f, &row.frame)) {
                frames.push(row.frame);
            }
        }
        for frame in frames {
            // A row can go on at both of its ends: each round puts it together with one other.
            for _ in 0..3 {
                let found = self.in_two(sheet, &rows, &frame);
                if found.is_empty() {
                    break;
                }
                let gone = |i: usize| found.iter().any(|w| w.two.contains(&i));
                let left = rows.into_iter().enumerate().filter(|(i, _)| !gone(*i));
                let mut left: Vec<Row> = left.map(|(_, row)| row).collect();
                for whole in found {
                    let rest = left.into_iter();
                    left = rest.filter_map(|r| without(r, &whole.point)).collect();
                    left.push(whole.row);
                }
                rows = left;
            }
        }
        rows
    }

    fn in_two(&self, sheet: &Sheet, rows: &[Row], frame: &Frame) -> Vec<Whole> {
        let (ends, small) = seen(sheet, rows, frame);
        let mut found: Vec<Whole> = Vec::new();
        for a in &ends {
            let end = a.last.u1;
            let from = ends.partition_point(|b| b.first.u0 < end);
            let near = ends[from..].iter();
            for b in near.take_while(|b| b.first.u0 <= end + 2.0 * a.last.high()) {
                let free = |i: usize| found.iter().all(|w| !w.two.contains(&i));
                if a.row == b.row || !free(a.row) || !free(b.row) {
                    continue;
                }
                let at = small.partition_point(|s| s.1.u0 < end);
                let here = small[at..].iter().take_while(|s| s.1.u0 < b.first.u0);
                let mut here = here.filter(|s| between(&a.last, &s.1, &b.first));
                let (Some((point, _)), None) = (here.next(), here.next()) else {
                    continue;
                };
                let row = joined(sheet, [&rows[a.row], &rows[b.row]], point, frame);
                if self.is_one(sheet, &row, point, beside(a, b, &ends)) {
                    found.push(Whole {
                        two: [a.row, b.row],
                        point: point.to_vec(),
                        row,
                    });
                }
            }
        }
        found
    }

    /// Is this row one number at the point? `beside`: other texts stand on its line.
    fn is_one(&self, sheet: &Sheet, row: &Row, point: &[usize], beside: bool) -> bool {
        let line = self.line(sheet, row);
        let Some(at) = row.signs.iter().position(|s| s == point) else {
            return false;
        };
        if at == 0 || at + 1 == row.signs.len() {
            return false;
        }
        // Two bars with a speck between them are lines of the drawing.
        let written = line.signs.iter().any(|s| !s.bare);
        let digit = |i: usize| digit_like(line.signs[i].letter);
        let number = ".,".contains(line.signs[at].letter) && digit(at - 1) && digit(at + 1);
        let blank = line.breaks[at] || line.breaks[at + 1] || line.open.contains(&true);
        let (wide, own) = digits(&line.signs, &row.spans, row.lines.cap(), at);
        let three = [&row.spans[at - 1], &row.spans[at], &row.spans[at + 1]];
        let even = room(three, wide, own) == Room::One;
        written && number && !blank && (even || !beside)
    }
}

fn one_way(a: &Frame, b: &Frame) -> bool {
    (a.turned() - b.turned()).abs() <= ONE_WAY
}

/// The ends of each row that can be read in this frame, and all signs, both in the order in which they begin.
fn seen<'a>(
    sheet: &Sheet,
    rows: &'a [Row],
    frame: &Frame,
) -> (Vec<Ends>, Vec<(&'a [usize], Span)>) {
    let large = |s: &Span| s.wide().max(s.high());
    let (mut ends, mut all) = (Vec::new(), Vec::new());
    for (i, row) in rows.iter().enumerate() {
        let spans: Vec<Span> = row.signs.iter().map(|s| sheet.span(s, frame)).collect();
        all.extend(
            row.signs
                .iter()
                .map(Vec::as_slice)
                .zip(spans.iter().copied()),
        );
        let most = spans.iter().map(large).fold(0.0, f64::max);
        let signs = || spans.iter().filter(|s| large(s) > POINT * most);
        // One sign alone can stand either way.
        if signs().count() > 1 && !one_way(&row.frame, frame) {
            continue;
        }
        let first = signs().min_by(|a, b| a.u0.total_cmp(&b.u0));
        let last = signs().max_by(|a, b| a.u1.total_cmp(&b.u1));
        if let (Some(first), Some(last)) = (first.copied(), last.copied()) {
            let row = i;
            ends.push(Ends { row, first, last });
        }
    }
    ends.sort_by(|a, b| a.first.u0.total_cmp(&b.first.u0));
    all.sort_by(|a, b| a.1.u0.total_cmp(&b.1.u0));
    (ends, all)
}

/// Another text stands on the line of these two, before or behind them.
fn beside(a: &Ends, b: &Ends, all: &[Ends]) -> bool {
    let cap = a.last.high().max(b.first.high());
    let other = all.iter().filter(|o| o.row != a.row && o.row != b.row);
    let mut other = other.filter(|o| o.first.high() > POINT * cap);
    other.any(|o| {
        let [_, down] = o.first.shared(&a.last);
        let apart = (o.first.u0 - b.last.u1).max(a.first.u0 - o.last.u1);
        down > SLIM * o.first.high().min(cap) && apart <= NEAR * cap
    })
}

/// The row without this point; nothing, when it was only the point.
fn without(mut row: Row, point: &[usize]) -> Option<Row> {
    if let Some(at) = row.signs.iter().position(|s| s == point) {
        row.signs.remove(at);
        row.rings.remove(at);
        row.spans.remove(at);
        row.guests.retain(|p| !point.contains(p));
        row.lines.placed = row.signs.len() > 1;
    }
    (!row.signs.is_empty()).then_some(row)
}

/// Two rows and the point between them as one row.
fn joined(sheet: &Sheet, two: [&Row; 2], point: &[usize], frame: &Frame) -> Row {
    let [a, b] = two.map(|row| without(row.clone(), point).unwrap_or_else(|| row.clone()));
    let host = if b.signs.len() > a.signs.len() {
        &b
    } else {
        &a
    };
    // One sign alone did not say which way it is read.
    let frame = match host.signs.len() > 1 {
        true => host.frame,
        false => *frame,
    };
    let signs = [&a.signs[..], &[point.to_vec()], &b.signs].concat();
    let rings = [&a.rings[..], &[Vec::new()], &b.rings].concat();
    let whole = signs.iter().zip(&rings);
    let span = |(sign, ring): (&Vec<usize>, &Vec<usize>)| {
        sheet.span(&[&sign[..], &ring[..]].concat(), &frame)
    };
    let spans: Vec<Span> = whole.map(span).collect();
    let most = spans.iter().map(Span::high).fold(0.0, f64::max);
    let high = spans.iter().filter(|s| s.high() >= (1.0 - ALIKE) * most);
    let middle = |of: fn(&Span) -> f64| {
        let mut all: Vec<f64> = high.clone().map(of).collect();
        all.sort_by(f64::total_cmp);
        all.get(all.len() / 2).copied().unwrap_or(0.0)
    };
    let lines = Lines {
        top: middle(|s| s.v0),
        base: middle(|s| s.v1),
        placed: true,
    };
    Row {
        frame,
        lines,
        signs,
        rings,
        spans,
        led: a.led || b.led,
        beside: a.beside || b.beside,
        crossed: a.crossed || b.crossed,
        guests: [a.guests, b.guests].concat(),
    }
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
    fn a_gap_that_can_be_a_blank_is_none_in_a_number_alone_and_open_beside_words() {
        let sign = |letter: char| Sign {
            letter,
            alts: Vec::new(),
            sure: true,
            open: false,
            bare: false,
            nothing: false,
        };
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        };
        let signs: Vec<Sign> = "1.6H".chars().map(sign).collect();
        let spans = [
            span(0.0, 7.0, 10.0),
            span(9.0, 10.4, 1.4),
            span(16.4, 23.4, 10.0),
            span(30.0, 37.0, 10.0),
        ];
        let mut breaks = [false, false, true];
        let open = at_points(&signs[..3], &spans[..3], &lines, &mut breaks);
        assert_eq!((open, breaks), (vec![false; 3], [false; 3]), "1.6");
        let mut breaks = [false, false, true, true];
        let open = at_points(&signs, &spans, &lines, &mut breaks);
        assert_eq!(open, [false, false, true, false], "1. 6 H");
        assert!(breaks[2], "the text stays as it was");
        let signs: Vec<Sign> = "1.7".chars().map(sign).collect();
        let slim = [
            span(3.0, 4.5, 10.0),
            span(8.5, 9.9, 1.4),
            span(11.0, 18.0, 10.0),
        ];
        let open = at_points(&signs, &slim, &lines, &mut [false; 3]);
        assert_eq!(open, [false; 3], "a slim 1 in the room of a digit");
    }
}
