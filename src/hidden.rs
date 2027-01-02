//! Ink of a picture that stands in the row of a text and is in no text: a sign that a line of the drawing runs through hangs together
//! with that line, and is no piece of its own. So the picture itself is asked, and not its pieces. The first sign of a number is asked
//! for apart: a point or a slim 1 is no wider than the line that hides it, and without it a size is ten to a thousand times too large.
//! Provenance: original code.

use std::collections::BTreeMap;

use crate::blobs::{Blob, hung};
use crate::frame::{Lines, Span};
use crate::ink::Picture;
use crate::paint::Map;
use crate::read::Found;
use crate::row::Row;
use crate::sheet::Sheet;

/// So far behind the ends of a text, in heights of its capital, ink is looked for: where the next sign of the row can stand, and
/// as much of it as tells it from a line.
const FAR: f64 = 0.9;
/// The next sign of a row begins at most so far behind the one before it, in the same measure; the blank before a word is wider.
const NEXT: f64 = 0.55;
/// Ink is a sign, with or without a line, where it takes this part of a capital along the row and the second part of it from head to
/// foot. A line across the row is slimmer, and one along it is lower.
const SIGN: [f64; 2] = [0.3, 0.4];

/// In most fonts at most this much room lies between a number and the point, the minus or the 1 before it. Any ink there can hold that
/// sign when it comes down into the second part of a capital above the feet of the row, or when it is higher than the third. Only the
/// end of a level line at half height is neither: dimension lines end there, and a minus that lies along one is not found.
const CLOSE: f64 = 0.33;
const FOOT: f64 = 0.3;
const THICK: f64 = 0.25;
/// In fonts whose signs are all as wide the point stands up to so far off. There a plain line says nothing: it is as wide at the foot
/// of the row as above. A sign on it makes it wider, and a corner ends it.
const OFF: f64 = 0.65;
/// What is no larger than this part of a capital, or than one pixel, is no sign and no difference: a speck of the paper, or the ragged
/// edge of a line. A point of two pixels is one in small letters.
const PLAIN: f64 = 0.05;
const PIXELS: f64 = 1.1;
/// So many slices of the row, from head to foot, are held against each other.
const SLICES: usize = 5;

/// What is known of a pixel: it is in no text, or in one that has a doubt, or in a sure one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Read {
    Not,
    Doubtful,
    Sure,
}

/// For each picture of a page, which of its pixels are in a text.
pub struct Hidden {
    read: BTreeMap<usize, Vec<Read>>,
}

impl Hidden {
    pub fn new(sheet: &Sheet, texts: &[Found]) -> Self {
        let mut all: BTreeMap<usize, Vec<Read>> = BTreeMap::new();
        for text in texts {
            let how = match text.claim.is_sure() {
                true => Read::Sure,
                false => Read::Doubtful,
            };
            for piece in &text.pieces {
                let Some((p, picture, blobs, blob)) = sheet.pictured(*piece) else {
                    continue;
                };
                let own = all
                    .entry(p)
                    .or_insert_with(|| vec![Read::Not; picture.w * picture.h]);
                // With the soft edge around it.
                for run in blobs.list.get(blob).iter().flat_map(|b| &b.runs) {
                    let (x0, x1) = ((run.x0 as usize).saturating_sub(1), run.x1 as usize + 1);
                    for y in (run.y as usize).saturating_sub(1)..=(run.y as usize + 1) {
                        if y < picture.h {
                            let row = y * picture.w;
                            let here = &mut own[row + x0..=row + x1.min(picture.w - 1)];
                            here.iter_mut().for_each(|pixel| *pixel = how.max(*pixel));
                        }
                    }
                }
            }
        }
        Self { read: all }
    }

    /// Does a line run through this text, or stands a sign at one of its ends that is in no text, or can one be lost before it?
    pub fn at(&self, sheet: &Sheet, text: &Found, row: &Row) -> bool {
        let Some((p, picture, blobs, _)) = text.pieces.iter().find_map(|i| sheet.pictured(*i))
        else {
            return false;
        };
        let Some(read) = self.read.get(&p) else {
            return false;
        };
        let (cap, own) = (row.lines.cap(), sheet.span(&text.pieces, &row.frame));
        let window = |u0: f64, u1: f64| Span { u0, u1, ..own };
        let map = Map(picture.to_page).followed_by(&row.frame.map());
        let is_ink = |pixel: usize| read[pixel] == Read::Not && blobs.inked(picture, pixel);
        let signs = |area: Span, wide: f64| {
            let all = ink_in(picture, &map, &area, &is_ink).into_iter();
            let near = |ink: &Span| -ink.shared(&own)[0] <= NEXT * cap;
            let mut some = all.filter(|ink| ink.wide() >= wide * cap && near(ink));
            some.any(|ink| ink.high() >= SIGN[1] * cap)
        };
        let gaps = row.spans.windows(2).map(|w| window(w[0].u1, w[1].u0));
        let ends = [
            window(own.u0 - FAR * cap, own.u0),
            window(own.u1, own.u1 + FAR * cap),
        ];
        // What is left of a line beside a number is often read as a text with a doubt, and that explains nothing.
        let is_open = |pixel: usize| read[pixel] < Read::Sure && blobs.inked(picture, pixel);
        let open = |area: &Span| ink_in(picture, &map, area, &is_open);
        let letters = text.claim.value().letters.trim_start();
        let number = letters.strip_prefix('.').unwrap_or(letters);
        let number = number.starts_with(|c: char| c.is_ascii_digit());
        gaps.into_iter().any(|gap| signs(gap, 0.0))
            || ends.into_iter().any(|end| signs(end, SIGN[0]))
            || number && can_lead(own.u0, &row.lines, picture.step(), &open)
    }
}

/// Can the first sign of a number, such as its point, be lost in the ink before it? `from`: where the number begins; `open`: the boxes
/// of the ink in a box of the row that no sure text explains.
fn can_lead(from: f64, lines: &Lines, pixel: f64, open: &dyn Fn(&Span) -> Vec<Span>) -> bool {
    let cap = lines.cap();
    let before = |far: f64, v0: f64, v1: f64| Span {
        u0: from - far * cap,
        u1: from,
        v0,
        v1,
    };
    let least = (PLAIN * cap).max(PIXELS * pixel);
    let low = lines.base - FOOT * cap;
    let sign = |ink: &Span| {
        ink.wide().max(ink.high()) > least && (ink.v1 > low || ink.high() > THICK * cap)
    };
    let close = open(&before(CLOSE, lines.top, lines.base));
    if close.iter().any(sign) {
        return true;
    }
    let high = cap / SLICES as f64;
    let wides: Vec<f64> = (0..SLICES)
        .map(|k| lines.top + k as f64 * high)
        .map(|v0| open(&before(OFF, v0, v0 + high)))
        .map(|all| all.iter().fold(Span::NOTHING, |a, b| a.and(b)))
        .map(|all| all.wide().max(0.0))
        .collect();
    let slim = wides.iter().copied().fold(f64::MAX, f64::min);
    let wide = wides.iter().copied().fold(0.0, f64::max);
    let at_foot = wides.last().is_some_and(|wide| *wide > 0.0);
    at_foot && wide - slim > least
}

/// The boxes of the ink that hangs together within this box of a frame. `map`: from the picture into the frame.
fn ink_in(picture: &Picture, map: &Map, area: &Span, is_ink: &dyn Fn(usize) -> bool) -> Vec<Span> {
    let Some(back) = map.back().filter(|_| area.is_something()) else {
        return Vec::new();
    };
    let corners = [
        [area.u0, area.v0],
        [area.u1, area.v0],
        [area.u0, area.v1],
        [area.u1, area.v1],
    ];
    let on = corners
        .iter()
        .fold(Span::NOTHING, |all, c| all.with(back.of(*c), 0.0));
    let side = |from: f64, to: f64, most: usize| {
        let least = from.floor().clamp(0.0, most as f64) as usize;
        least..((to.ceil().max(-1.0) + 1.0) as usize).clamp(least, most)
    };
    let (xs, ys) = (side(on.u0, on.u1, picture.w), side(on.v0, on.v1, picture.h));
    let place = |x: usize, y: usize| map.of([(xs.start + x) as f64, (ys.start + y) as f64]);
    let inside = |i: usize| {
        let (x, y) = (i % xs.len(), i / xs.len());
        let [u, v] = place(x, y);
        let here = (area.u0..=area.u1).contains(&u) && (area.v0..=area.v1).contains(&v);
        here && is_ink((ys.start + y) * picture.w + xs.start + x)
    };
    let half = map.scale() / 2.0;
    let boxed = |blob: Blob| {
        let ends = blob.runs.iter().flat_map(|r| [[r.x0, r.y], [r.x1, r.y]]);
        ends.fold(Span::NOTHING, |all, [x, y]| {
            all.with(place(x as usize, y as usize), half)
        })
    };
    let found = hung(xs.len(), ys.len(), &inside);
    found.into_iter().map(boxed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{Frame, LEVEL, UPRIGHT};

    #[test]
    fn a_sign_on_a_line_is_wider_than_the_line() {
        // A line down the picture with the bar of a sign on it, and a line alone.
        let (w, h) = (40, 30);
        let ink = |i: usize| {
            let (x, y) = (i % w, i / w);
            x == 10 || (10..18).contains(&x) && y == 15 || x == 30
        };
        let picture = Picture {
            w,
            h,
            grey: vec![0; w * h],
            to_page: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        };
        let sizes = |frame: Frame, [u0, u1, v0, v1]: [f64; 4]| -> Vec<[i64; 2]> {
            let map = Map(picture.to_page).followed_by(&frame.map());
            let all = ink_in(&picture, &map, &Span { u0, u1, v0, v1 }, &ink);
            let size = |s: &Span| [s.wide().round() as i64, s.high().round() as i64];
            all.iter().map(size).collect()
        };
        assert_eq!(sizes(LEVEL, [5.0, 35.0, 10.0, 19.0]), [[8, 10], [1, 10]]);
        // The same place, read from the right of the sheet.
        let on_its_side = [-19.0, -10.0, 5.0, 35.0];
        assert_eq!(sizes(UPRIGHT, on_its_side), [[10, 8], [10, 1]]);
        assert!(sizes(LEVEL, [-90.0, -50.0, 10.0, 19.0]).is_empty());
        assert!(
            sizes(LEVEL, [18.0, 12.0, 10.0, 19.0]).is_empty(),
            "no room between two signs"
        );
    }

    /// Boxes of ink before a number that begins at 0 and stands between 0 and 10, as a picture of a tenth of a capital gives them.
    fn leads(ink: &[[f64; 4]]) -> bool {
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        };
        let open = |area: &Span| -> Vec<Span> {
            let cut = |[u0, u1, v0, v1]: &[f64; 4]| Span {
                u0: u0.max(area.u0),
                u1: u1.min(area.u1),
                v0: v0.max(area.v0),
                v1: v1.min(area.v1),
            };
            let all = ink.iter().map(cut);
            all.filter(|s| s.wide() > 0.0 && s.high() > 0.0).collect()
        };
        can_lead(0.0, &lines, 0.1, &open)
    }

    #[test]
    fn a_line_at_the_place_of_the_point_can_hide_it() {
        assert!(!leads(&[]));
        assert!(leads(&[[-2.5, -1.8, -20.0, 30.0]]), "a line across the row");
        assert!(leads(&[[-90.0, -2.0, 9.0, 9.7]]), "one along its feet");
        assert!(
            leads(&[[-3.0, -2.3, -20.0, 5.0]]),
            "one that ends on a minus"
        );
        assert!(!leads(&[[-90.0, -2.0, 4.7, 5.4]]), "a dimension line");
        assert!(!leads(&[[-2.0, -1.6, 9.0, 9.4]]), "a speck");
        assert!(!leads(&[[-90.0, 90.0, 11.0, 11.7]]), "a line under the row");
    }

    #[test]
    fn farther_off_a_plain_line_hides_nothing_that_can_be_seen() {
        let line = [-5.5, -4.8, -20.0, 30.0];
        assert!(!leads(&[line]));
        assert!(leads(&[line, [-6.0, -4.2, 8.5, 10.0]]), "a point on it");
        assert!(leads(&[line, [-7.0, -5.5, 0.5, 2.0]]), "the flag of a 1");
        assert!(leads(&[[-5.5, -4.8, 9.0, 30.0]]), "a corner at the point");
        assert!(
            !leads(&[[-5.5, -4.8, -20.0, 5.0]]),
            "it ends above the feet"
        );
        assert!(!leads(&[[-7.5, -6.8, 9.0, 30.0]]), "too far off");
    }
}
