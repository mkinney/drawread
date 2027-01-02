//! A row read one way: each of its signs by the two witnesses, then what the row itself says about them.
//! Provenance: original code.

use crate::gap::Points;
use crate::judge::{Sign, slim};
use crate::limits::{as_limit, at_head};
use crate::line::{breaks, letters};
use crate::net::NONE;
use crate::read::Reader;
use crate::rows::Row;
use crate::settle::settle;
use crate::sheet::Sheet;

/// A point at the end of a row stands at most this far behind the sign before it, in heights of a capital.
const APART: f64 = 0.25;
/// A point is at least this part of a capital wide and high.
const TINY: f64 = 0.08;

/// A row as it was read one way.
pub(crate) struct Line {
    pub signs: Vec<Sign>,
    pub breaks: Vec<bool>,
    /// For each sign: the gap before it stands at a point and can be a blank or not (`gap`).
    pub open: Vec<bool>,
    /// In a picture: how many pixels high a capital of the row is.
    pub pixels: Option<f64>,
    /// For each sign: its ink reaches much farther one way than the other.
    pub slim: Vec<bool>,
}

impl Line {
    pub fn is_sure(&self) -> bool {
        self.signs
            .iter()
            .all(|s| s.sure && !s.open && s.letter != NONE)
    }

    pub fn letters(&self) -> String {
        letters(&self.signs, &self.breaks).0
    }
}

impl Reader {
    pub(crate) fn line(&self, sheet: &Sheet, row: &Row, points: &Points) -> Line {
        let mut pixels: Option<f64> = None;
        let unknown = Sign {
            letter: NONE,
            alts: Vec::new(),
            sure: false,
            open: false,
            bare: false,
            nothing: false,
        };
        let (mut signs, mut thin): (Vec<Sign>, Vec<bool>) = (Vec::new(), Vec::new());
        for which in &row.signs {
            let seen = sheet.seen(which, &row.frame, &row.lines);
            let high = seen.and_then(|(_, high)| high);
            pixels = high.map(|h| pixels.map_or(h, |p| p.min(h))).or(pixels);
            thin.push(seen.is_some_and(|(input, _)| slim(&input)));
            signs.push(seen.map_or(unknown.clone(), |(input, _)| self.judge.sign(&input)));
        }
        // A point that is smaller than the points of this writing can be is dust as likely as a point.
        let cap = row.lines.cap().max(f64::MIN_POSITIVE);
        for (sign, span) in signs.iter_mut().zip(&row.spans) {
            let tiny = span.high().max(span.wide()) < TINY * cap;
            sign.sure &= !(tiny && ".,".contains(sign.letter));
        }
        // In a row aslant a letter can lean against the row, and a point that lies under it can stand on either side of it.
        for i in (0..signs.len()).filter(|_| row.aslant) {
            let mid = (row.spans[i].u0 + row.spans[i].u1) / 2.0;
            let beside = [i.checked_sub(1), Some(i + 1)].into_iter().flatten();
            let mut beside = beside.filter_map(|k| row.spans.get(k));
            let under = beside.any(|s| (s.u0..s.u1).contains(&mid));
            signs[i].sure &= !(under && ".,".contains(signs[i].letter));
        }
        // In a picture, a point behind the last sign and a gap away from it is a speck as likely as a point.
        if let (Some(_), [.., before, last], [.., point]) =
            (pixels, row.spans.as_slice(), signs.as_mut_slice())
        {
            point.sure &= !(".,".contains(point.letter) && last.u0 - before.u1 > APART * cap);
        }
        // With a ring around it a bar is no line of the drawing.
        for (sign, _) in signs
            .iter_mut()
            .zip(&row.rings)
            .filter(|(_, r)| !r.is_empty())
        {
            sign.bare = false;
        }
        let mut breaks = breaks(&row.spans, &row.lines);
        let open = points.cut(&signs, &row.spans, &row.lines, &mut breaks);
        let tall: Vec<f64> = match row.lines.placed {
            true => row.spans.iter().map(|s| s.high() / cap).collect(),
            false => Vec::new(),
        };
        settle(&mut signs, &breaks, &tall);
        if row.limit.is_some() {
            as_limit(&mut signs);
        }
        at_head(&mut signs, row);
        // A dash behind the last digit of a row is what is left of a dimension line: no number ends so. In a picture a
        // dash before the first digit can be the same, and a minus is too much worth to guess it.
        if let [.., before, last] = signs.as_mut_slice() {
            last.sure &= !(last.letter == '-' && before.letter.is_ascii_digit());
        }
        if let (Some(_), [first, next, ..]) = (pixels, signs.as_mut_slice()) {
            first.sure &=
                !(first.letter == '-' && (next.letter.is_ascii_digit() || next.letter == '.'));
        }
        Line {
            signs,
            breaks,
            open,
            pixels,
            slim: thin,
        }
    }
}
