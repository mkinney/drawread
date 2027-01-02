//! Does a row stand alone, or is there other ink at it in a picture? Whatever that ink was taken for, a line of the drawing, a speck,
//! a sign too pale to be read or nothing at all, it can hide a sign of the row, and then what was read is not the whole text. Where
//! this cannot be told for sure, the answer is that there is some.
//! Provenance: original code.

use crate::blobs::Blobs;
use crate::frame::{Frame, Span};
use crate::ink::Picture;
use crate::paint::Map;
use std::collections::HashSet;

/// How far beyond the ends of a row, and beyond its heads and feet, is looked for it: in heights of a capital. A sign behind a
/// blank stands within the first.
const NEAR: [f64; 2] = [1.1, 0.1];
/// Pixels: pale ink so near to the ink of the row is its soft edge.
const EDGE: usize = 2;
/// A place is known when it goes to the page and back with at most this fault, in heights of a capital.
const FAULT: f64 = 0.01;
/// The sums of a map lose less than this part of their largest number.
const LOSS: f64 = 1e-14;
/// Pixels: where more of them lie at a row they are not looked at, as a hostile page has a row for each of its marks.
const MOST: usize = 4_000_000;

/// A piece of a row that is less than this part as dark as its darkest one is pale: what it was read as is not worth much.
const FADED: f64 = 0.5;

/// How dark the darkest pixel of each of these blobs of a picture is, in greys below the paper.
pub fn darks(blobs: &Blobs, picture: &Picture, own: &[usize]) -> Vec<f64> {
    let grey = blobs.grey(picture);
    let darkest = |b: &usize| {
        let runs = &blobs.list.get(*b)?.runs;
        let places = runs.iter().map(|r| {
            let row = r.y as usize * picture.w;
            row + r.x0 as usize..row + r.x1 as usize + 1
        });
        let pixels = places.filter_map(|some| grey.get(some)).flatten();
        pixels.min().map(|g| blobs.paper - f64::from(*g))
    };
    own.iter().filter_map(darkest).collect()
}

/// One piece of a row is much paler than another: of these, how dark each is.
pub fn faded(darks: &[f64]) -> bool {
    let most = darks.iter().copied().fold(0.0, f64::max);
    darks.iter().any(|dark| *dark < FADED * most)
}

/// Some ink of the picture lies at a row and is not of these blobs, its own; none of them, when the row lies in another picture or
/// in none. `row`: its box in the frame.
pub fn other_ink(
    blobs: &Blobs,
    picture: &Picture,
    own: &[usize],
    frame: &Frame,
    row: &Span,
    cap: f64,
) -> bool {
    let to_frame = Map(picture.to_page).followed_by(&frame.map());
    let [a, b, c, d, e, f] = to_frame.0;
    let (wide, high) = (picture.w as f64, picture.h as f64);
    // Without the numbers for it (too large, or none at all) nothing is known. A comparison with what is no number is false.
    let largest =
        [[a, c, e], [b, d, f]].map(|[x, y, z]| (x * wide).abs() + (y * high).abs() + z.abs());
    if !largest.iter().all(|most| most * LOSS < FAULT * cap) {
        return true;
    }
    // A pixel is a box: its middle may lie half of it beyond.
    let [along, down] = [
        NEAR[0] * cap + (a.abs() + c.abs()) / 2.0,
        NEAR[1] * cap + (b.abs() + d.abs()) / 2.0,
    ];
    let us = [row.u0 - along, row.u1 + along];
    let vs = [row.v0 - down, row.v1 + down];
    let sides = [[0.0, 0.0], [wide, 0.0], [0.0, high], [wide, high]];
    let sheet = sides
        .iter()
        .fold(Span::NOTHING, |s, p| s.with(to_frame.of(*p), 0.0));
    if sheet.u1 < us[0] || sheet.u0 > us[1] || sheet.v1 < vs[0] || sheet.v0 > vs[1] {
        return false;
    }
    let Some(back) = to_frame.back() else {
        return true;
    };
    let mut all = Span::NOTHING;
    for p in us.iter().flat_map(|u| vs.map(|v| [*u, v])) {
        let there = back.of(p);
        let again = to_frame.of(there);
        let known = |i: usize| (again[i] - p[i]).abs() <= FAULT * cap;
        if !(known(0) && known(1)) {
            return true;
        }
        all = all.with(there, 1.0);
    }
    let across = pixels(all.u0, all.u1, picture.w);
    let rows = pixels(all.v0, all.v1, picture.h);
    if across.len().saturating_mul(rows.len()) > MOST {
        return true;
    }
    let mine: HashSet<[usize; 2]> = own
        .iter()
        .filter_map(|b| blobs.list.get(*b))
        .flat_map(|b| &b.runs)
        .flat_map(|r| (r.x0..=r.x1).map(|x| [x as usize, r.y as usize]))
        .collect();
    let at_edge = |x: usize, y: usize| {
        let mut rows = y.saturating_sub(EDGE)..=y.saturating_add(EDGE);
        let columns = x.saturating_sub(EDGE)..=x.saturating_add(EDGE);
        rows.any(|y| columns.clone().any(|x| mine.contains(&[x, y])))
    };
    let is_other = |x: usize, y: usize| {
        let i = y * picture.w + x; // smaller than w times h
        let pale = blobs.can_be_ink(picture, i, own.is_empty());
        if !pale && !blobs.is_ink(picture, i) {
            return false;
        }
        let [u, v] = to_frame.of([x as f64, y as f64]);
        let inside = (us[0]..=us[1]).contains(&u) && (vs[0]..=vs[1]).contains(&v);
        let soft = || !blobs.is_ink(picture, i) && at_edge(x, y);
        inside && !mine.contains(&[x, y]) && !soft()
    };
    rows.into_iter()
        .any(|y| across.clone().any(|x| is_other(x, y)))
}

/// The pixels between two places, both counted in, of a side with so many. Held to the side before they become whole numbers.
fn pixels(from: f64, to: f64, count: usize) -> std::ops::Range<usize> {
    let held = |v: f64| v.clamp(0.0, count as f64) as usize;
    held(from.floor())..held(to.floor() + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::LEVEL;

    const AS_IT_IS: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

    fn picture(
        w: usize,
        h: usize,
        to_page: [f64; 6],
        grey: impl Fn(usize, usize) -> u8,
    ) -> Picture {
        Picture {
            w,
            h,
            grey: (0..w * h).map(|i| grey(i % w, i / w)).collect(),
            to_page,
        }
    }

    fn bar(x: usize, y: usize) -> bool {
        ((40..44).contains(&x) || (50..54).contains(&x)) && (20..40).contains(&y)
    }

    const ROW: Span = Span {
        u0: 39.5,
        u1: 53.5,
        v0: 19.5,
        v1: 39.5,
    };

    /// A row of two bars, 20 high, from x = 40 to 54 and y = 20 to 40, and another mark of this grey.
    fn beside_in(grey: u8, mark: &dyn Fn(usize, usize) -> bool) -> bool {
        let of = |x, y| match (bar(x, y), mark(x, y)) {
            (true, _) => 0,
            (_, true) => grey,
            _ => 255,
        };
        let picture = picture(120, 60, AS_IT_IS, of);
        let blobs = Blobs::of(&picture, 50.0, Some(20.0));
        let bars = [[40, 20, 43, 39], [50, 20, 53, 39]];
        let own = (0..blobs.list.len()).filter(|b| bars.contains(&blobs.list[*b].sides()));
        let own: Vec<usize> = own.collect();
        assert_eq!(own.len(), 2);
        other_ink(&blobs, &picture, &own, &LEVEL, &ROW, 20.0)
    }

    fn beside(mark: &dyn Fn(usize, usize) -> bool) -> bool {
        beside_in(0, mark)
    }

    #[test]
    fn a_line_and_a_speck_at_a_row_are_seen_and_what_is_far_is_not() {
        assert!(!beside(&|_, _| false));
        assert!(beside(&|x, _| x == 60), "a line of the drawing");
        assert!(beside(&|x, y| x == 60 && y > 30 && y < 50), "a short one");
        assert!(beside(&|x, y| x == 30 && y == 38), "a speck before it");
        assert!(beside(&|x, y| x == 47 && y == 38), "a speck within it");
        assert!(!beside(&|x, _| x == 80), "far behind it");
        assert!(!beside(&|_, y| y == 50), "below it");
    }

    #[test]
    fn a_pale_sign_at_a_row_is_seen_and_its_own_soft_edge_is_not() {
        for grey in [60, 140, 200, 220] {
            let sign = |x: usize, y: usize| (62..64).contains(&x) && (20..40).contains(&y);
            assert!(beside_in(grey, &sign), "{grey}");
            let edge = |x: usize, y: usize| {
                let near = |x: usize| bar(x, y.clamp(20, 39)) && (19..41).contains(&y);
                near(x + 1) || near(x.saturating_sub(1))
            };
            assert!(grey < 200 || !beside_in(grey, &edge), "{grey}");
        }
    }

    #[test]
    fn a_row_with_one_pale_piece_is_faded() {
        let of = |x, y| match bar(x, y) {
            true if x > 45 => 170,
            true => 0,
            false => 255,
        };
        let picture = picture(120, 60, AS_IT_IS, of);
        let blobs = Blobs::of(&picture, 50.0, Some(20.0));
        let found = darks(&blobs, &picture, &[0, 1]);
        assert!(found.len() == 2 && faded(&found), "{found:?}");
        assert!(!faded(&found[..1]) && !faded(&[]) && !faded(&[200.0, 120.0]));
    }

    /// Another picture on the page than the one of the row: it begins at x = 56 of the page.
    fn in_another(w: usize, h: usize, map: [f64; 6], grey: &dyn Fn(usize, usize) -> u8) -> bool {
        let picture = picture(w, h, map, grey);
        let blobs = Blobs::of(&picture, 50.0, Some(20.0));
        other_ink(&blobs, &picture, &[], &LEVEL, &ROW, 20.0)
    }

    #[test]
    fn ink_in_another_picture_is_seen_and_an_empty_one_is_not() {
        let at = |x: f64| [1.0, 0.0, 0.0, 1.0, x, 0.0];
        let sign = |ink: u8, paper: u8| {
            move |x: usize, y: usize| match (4..7).contains(&x) && (20..40).contains(&y) {
                true => ink,
                false => paper,
            }
        };
        assert!(!in_another(60, 60, at(56.0), &|_, _| 255));
        assert!(in_another(60, 60, at(56.0), &sign(0, 255)));
        assert!(!in_another(60, 60, at(90.0), &sign(0, 255)), "too far");
        // Nothing but a pale sign, which alone is not read at all; nothing but ink; and a sheet that is light on dark.
        assert!(in_another(60, 60, at(56.0), &sign(220, 255)));
        assert!(in_another(6, 60, at(56.0), &|_, _| 0));
        assert!(in_another(60, 60, at(56.0), &sign(230, 20)));
        // Two large pixels, and the middle of the dark one lies beyond what is looked at.
        let large = [60.0, 0.0, 0.0, 60.0, 90.0, 30.0];
        assert!(in_another(2, 1, large, &|x, _| if x == 0 {
            0
        } else {
            255
        }));
    }

    #[test]
    fn what_cannot_be_known_counts_as_ink() {
        let white = |map| in_another(30, 20, map, &|_, _| 255);
        assert!(!white(AS_IT_IS));
        let far = [1.0, 0.0, 0.0, 1.0, 1e19, 0.0];
        let large = [1e300, 0.0, 0.0, 1e300, 0.0, 0.0];
        let flat = [1e-7, 0.0, 0.0, 1e-7, 45.0, 30.0];
        assert!(white(far) && white(large) && white(flat));
    }

    /// Each of these pages is let in by `Page::check`. Three bars are a row, and a second picture with the same map lies on them.
    #[test]
    fn a_page_with_odd_maps_is_read_without_a_stop() {
        let reader = crate::Reader::new().unwrap();
        let bars = |x: usize, y: usize| x % 12 < 4 && (4..28).contains(&y) && (8..40).contains(&x);
        let [odd, places] = [
            [1e-300, 1e-12, 1e-7, 1.0, 1e6, 1e19, 1e300],
            [0.0, 20.0, -1e19, 1e25, -1e300, f64::MAX, 1e-300],
        ];
        let mut read = 0;
        for (a, d) in odd.iter().flat_map(|a| odd.map(|d| (*a, d))) {
            for e in places {
                for map in [[a, 0.0, 0.0, d, e, 10.0], [0.0, a, -d, 0.0, 10.0, e]] {
                    let of = |map| picture(48, 32, map, |x, y| if bars(x, y) { 0 } else { 255 });
                    for pictures in [vec![of(map)], vec![of(AS_IT_IS), of(map)]] {
                        let page = crate::Page {
                            width: 100.0,
                            height: 100.0,
                            pictures,
                            ..crate::Page::default()
                        };
                        read += usize::from(reader.read(&page).is_ok());
                    }
                }
            }
        }
        assert!(read > 500, "{read}");
    }
}
