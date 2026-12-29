//! A row seen another way, to try whether it reads better so: from its other end, a sign alone on each of its sides, and two
//! pieces above each other as two signs of a row on its side.
//! Provenance: original code. That a row is tried from its other end follows rule 10 of `docs/standards/RULES.md` (branch
//! `issue-301-rules`): level first, then from the right, and a mark where both read.

use crate::frame::{Lines, Span};
use crate::rows::Row;
use crate::sheet::Sheet;

pub fn on_its_head(row: &Row) -> Row {
    let turn = |s: &Span| Span {
        u0: -s.u1,
        u1: -s.u0,
        v0: -s.v1,
        v1: -s.v0,
    };
    let lines = Lines {
        top: -row.lines.base,
        base: -row.lines.top,
        placed: row.lines.placed,
    };
    Row {
        frame: row.frame.on_its_head(),
        lines,
        signs: row.signs.iter().rev().cloned().collect(),
        rings: row.rings.iter().rev().cloned().collect(),
        spans: row.spans.iter().rev().map(turn).collect(),
        ..row.clone()
    }
}

/// A sign alone, turned on by a quarter.
pub fn on_its_side(sheet: &Sheet, row: &Row, degrees: f64) -> Row {
    let frame = row.frame.turn(degrees);
    let all: Vec<usize> = row.signs.iter().flatten().copied().collect();
    let span = sheet.span(&all, &frame);
    let whole = sheet.span(&row.pieces(), &frame);
    let top = span.v1 - row.lines.cap().max(span.high());
    let lines = Lines {
        top,
        base: span.v1,
        placed: false,
    };
    Row {
        frame,
        lines,
        signs: row.signs.clone(),
        rings: row.rings.clone(),
        spans: vec![whole],
        ..row.clone()
    }
}

/// Two pieces above each other that were taken as one sign (a bar below a plus), as two signs of a row that is read from
/// the right of the sheet: two digits on their side look the same.
pub fn as_two(sheet: &Sheet, row: &Row) -> Option<Row> {
    let [sign] = row.signs.as_slice() else {
        return None;
    };
    let ([a, b], true) = (sign.as_slice(), row.rings.iter().all(Vec::is_empty)) else {
        return None;
    };
    let frame = row.frame.turn(90.0);
    let mut two = [
        (*a, sheet.span(&[*a], &frame)),
        (*b, sheet.span(&[*b], &frame)),
    ];
    two.sort_by(|x, y| x.1.u0.total_cmp(&y.1.u0));
    let lines = Lines {
        top: two[0].1.v0.min(two[1].1.v0),
        base: two[0].1.v1.max(two[1].1.v1),
        placed: true,
    };
    Some(Row {
        frame,
        lines,
        signs: two.iter().map(|(piece, _)| vec![*piece]).collect(),
        rings: vec![Vec::new(), Vec::new()],
        spans: two.iter().map(|(_, span)| *span).collect(),
        led: true,
        ..row.clone()
    })
}
