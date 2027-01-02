//! Ink of a picture that stands in the row of a text and is in no text: a sign that a line of the drawing runs through hangs together
//! with that line, and is no piece of its own. So the picture itself is asked, and not its pieces.
//! Provenance: original code.

use std::collections::BTreeMap;

use crate::blobs::{Blob, hung};
use crate::frame::Span;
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

/// For each picture of a page, which of its pixels are in a text.
pub struct Hidden {
    read: BTreeMap<usize, Vec<bool>>,
}

impl Hidden {
    pub fn new(sheet: &Sheet, texts: &[Found]) -> Self {
        let mut read: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
        for piece in texts.iter().flat_map(|t| &t.pieces) {
            let Some((p, picture, blobs, blob)) = sheet.pictured(*piece) else {
                continue;
            };
            let own = read
                .entry(p)
                .or_insert_with(|| vec![false; picture.w * picture.h]);
            // With the soft edge around it.
            for run in blobs.list.get(blob).iter().flat_map(|b| &b.runs) {
                let (x0, x1) = ((run.x0 as usize).saturating_sub(1), run.x1 as usize + 1);
                for y in (run.y as usize).saturating_sub(1)..=(run.y as usize + 1) {
                    if y < picture.h {
                        own[y * picture.w + x0..=y * picture.w + x1.min(picture.w - 1)].fill(true);
                    }
                }
            }
        }
        Self { read }
    }

    /// Does a line run through this text, or stands a sign at one of its ends that is in no text?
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
        let is_ink = |pixel: usize| !read[pixel] && blobs.inked(picture, pixel);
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
        gaps.into_iter().any(|gap| signs(gap, 0.0))
            || ends.into_iter().any(|end| signs(end, SIGN[0]))
    }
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
}
