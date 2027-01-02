//! Does a row of a picture stand alone, or is there other ink at it? Whatever that ink was taken for, a line of the drawing, a
//! speck or nothing at all, it can hide a sign of the row, and then what was read is not the whole text.
//! Provenance: original code.

use crate::blobs::Blobs;
use crate::frame::{Frame, Span};
use crate::ink::Picture;
use crate::paint::Map;
use std::collections::HashSet;

/// How far beyond the ends of a row, and beyond its heads and feet, is looked for it: in heights of a capital. A sign behind a
/// blank stands within the first.
const NEAR: [f64; 2] = [1.1, 0.1];

/// Some ink of the picture lies at a row and is not of these blobs, its own. `row`: its box in the frame.
pub fn other_ink(
    blobs: &Blobs,
    picture: &Picture,
    own: &[usize],
    frame: &Frame,
    row: &Span,
    cap: f64,
) -> bool {
    let to_frame = Map(picture.to_page).followed_by(&frame.map());
    let Some(back) = to_frame.back() else {
        return true;
    };
    let [along, down] = NEAR.map(|n| n * cap);
    let us = [row.u0 - along, row.u1 + along];
    let vs = [row.v0 - down, row.v1 + down];
    let corners = us.iter().flat_map(|u| vs.map(|v| back.of([*u, v])));
    let all = corners.fold(Span::NOTHING, |s, p| s.with(p, 0.0));
    let pixels = |from: f64, to: f64, count: usize| {
        from.floor().max(0.0) as usize..(to.ceil().max(0.0) as usize + 1).min(count)
    };
    let own: HashSet<[usize; 2]> = own
        .iter()
        .filter_map(|b| blobs.list.get(*b))
        .flat_map(|b| &b.runs)
        .flat_map(|r| (r.x0..=r.x1).map(|x| [x as usize, r.y as usize]))
        .collect();
    let is_other = |x: usize, y: usize| {
        let [u, v] = to_frame.of([x as f64, y as f64]);
        let inside = (us[0]..=us[1]).contains(&u) && (vs[0]..=vs[1]).contains(&v);
        inside && blobs.is_ink(picture, y * picture.w + x) && !own.contains(&[x, y])
    };
    let across = pixels(all.u0, all.u1, picture.w);
    pixels(all.v0, all.v1, picture.h).any(|y| across.clone().any(|x| is_other(x, y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::LEVEL;

    /// A row of two bars, 20 high, from x = 40 to 54 and y = 20 to 40, and another mark.
    fn beside(mark: &dyn Fn(usize, usize) -> bool) -> bool {
        let (w, h) = (120, 60);
        let bar = |x: usize| (40..44).contains(&x) || (50..54).contains(&x);
        let ink = |i: usize| bar(i % w) && (20..40).contains(&(i / w)) || mark(i % w, i / w);
        let picture = Picture {
            w,
            h,
            grey: (0..w * h).map(|i| if ink(i) { 0 } else { 255 }).collect(),
            to_page: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        };
        let blobs = Blobs::of(&picture, 50.0, Some(20.0));
        let bars = [[40, 20, 43, 39], [50, 20, 53, 39]];
        let own = (0..blobs.list.len()).filter(|b| bars.contains(&blobs.list[*b].sides()));
        let own: Vec<usize> = own.collect();
        assert_eq!(own.len(), 2);
        let row = own.iter().fold(Span::NOTHING, |all, b| {
            all.and(&blobs.span(&picture, *b, &LEVEL))
        });
        other_ink(&blobs, &picture, &own, &LEVEL, &row, 20.0)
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
}
