//! Two rows that are one number with much room at its point: they are put together, by the rule of `gap.rs`.
//! Provenance: original code.

use crate::aslant::in_line;
use crate::form::digit_like;
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::gap::{ALIKE, LEAN, POINT, Points, Room, between, digits, room};
use crate::read::Reader;
use crate::rows::Row;
use crate::sheet::Sheet;

/// Two rows run the same way when they differ by fewer degrees.
const ONE_WAY: f64 = 10.0;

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

/// A way in which rows of the page run, and whether one was found so by its own direction (`aslant`).
type Along = (Frame, bool);

impl Reader {
    /// Puts two rows together that are one number with much room at its point. The point can stand in any row: a sign
    /// alone does not say which way it is read, and the point was put to the sign that is nearest to it.
    pub(crate) fn whole_numbers(
        &self,
        sheet: &Sheet,
        mut rows: Vec<Row>,
        points: &Points,
    ) -> Vec<Row> {
        // Level, on its side, and each way in which a row of this page lies aslant.
        let mut frames: Vec<Along> = vec![(LEVEL, false), (UPRIGHT, false)];
        for row in &rows {
            if frames.iter().all(|(f, _)| !one_way(f, &row.frame)) {
                frames.push((row.frame, row.aslant));
            }
        }
        for along in frames {
            // A row can go on at both of its ends: each round puts it together with one other.
            for _ in 0..3 {
                let found = self.in_two(sheet, &rows, &along);
                if found.is_empty() {
                    break;
                }
                points.join();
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

    fn in_two(&self, sheet: &Sheet, rows: &[Row], along: &Along) -> Vec<Whole> {
        let (ends, small) = seen(sheet, rows, &along.0);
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
                // A slanted digit ends behind the place where its point begins.
                let from = end - LEAN * a.last.high();
                let at = small.partition_point(|s| s.1.u0 < from);
                let here = small[at..].iter().take_while(|s| s.1.u0 < b.first.u0);
                let mut here = here.filter(|s| between(&a.last, &s.1, &b.first));
                let (Some((point, _)), None) = (here.next(), here.next()) else {
                    continue;
                };
                let row = joined(sheet, [&rows[a.row], &rows[b.row]], point, along);
                if self.is_one(sheet, &row, point) {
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

    /// Is this row one number at the point, sure or with a mark?
    fn is_one(&self, sheet: &Sheet, row: &Row, point: &[usize]) -> bool {
        let line = self.line(sheet, row, &Points::new(true));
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
        let (wide, own) = digits(&line.signs, &row.spans, row.lines.cap(), at);
        let three = [&row.spans[at - 1], &row.spans[at], &row.spans[at + 1]];
        written && number && matches!(room(three, wide, own), Room::One | Room::Either)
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
fn joined(sheet: &Sheet, two: [&Row; 2], point: &[usize], along: &Along) -> Row {
    let [a, b] = two.map(|row| without(row.clone(), point).unwrap_or_else(|| row.clone()));
    let host = if b.signs.len() > a.signs.len() {
        &b
    } else {
        &a
    };
    // One sign alone did not say which way it is read.
    let frame = match host.signs.len() > 1 {
        true => host.frame,
        false => along.0,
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
    let aslant = a.aslant || b.aslant || along.1;
    let digits = signs.iter().zip(&spans).filter(|(s, _)| *s != point);
    let digits: Vec<Span> = digits.map(|(_, span)| *span).collect();
    Row {
        frame,
        lines,
        aslant,
        agree: aslant && in_line(&digits, &lines, &frame),
        torn: a.torn || b.torn,
        signs,
        rings,
        spans,
        led: a.led || b.led,
        beside: a.beside || b.beside,
        crossed: a.crossed || b.crossed,
        guests: [a.guests, b.guests].concat(),
        limit: a.limit.or(b.limit),
        paired: a.paired || b.paired,
    }
}
