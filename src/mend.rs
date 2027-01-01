//! What belongs to a sign is put back where a line was taken out of a picture: the piece of the line that lies between ink
//! on both of its sides is the stroke of a sign that crosses it. And the crumbs that a ragged line leaves are swept away.
//! Provenance: original code.

use crate::blobs::Blob;
use crate::lines::{ACROSS, BACK, DOWN, Plane};

/// Is there ink that no line took, at most `reach` beside a place, on the pixel line that runs along the line of ink?
fn ink_near(plane: &Plane, x: isize, y: isize, reach: isize, across: bool) -> bool {
    (-reach..=reach).any(|d| match across {
        true => plane.stayed(x + d, y),
        false => plane.stayed(x, y + d),
    })
}

/// Puts back what a sign lost to a line. `pixels`: the ink that was looked at. `thick`: pixels; a line that is thicker is
/// not mended.
pub fn put_back(plane: &mut Plane, pixels: &[[u32; 2]], thick: usize) {
    let w = plane.w;
    let mut back: Vec<usize> = Vec::new();
    for (flag, across) in [(ACROSS, true), (DOWN, false)] {
        let (dx, dy) = if across { (0, 1) } else { (1, 0) };
        let taken = |x: isize, y: isize| {
            let inside = x >= 0 && y >= 0 && (x as usize) < plane.w && (y as usize) < plane.h;
            inside && plane.v[y as usize * w + x as usize] & flag != 0
        };
        for [x, y] in pixels {
            let (x, y) = (*x as isize, *y as isize);
            // the first pixel of the line, counted through it
            if !taken(x, y) || taken(x - dx, y - dy) {
                continue;
            }
            let mut n = 1;
            while taken(x + n * dx, y + n * dy) && n as usize <= thick {
                n += 1;
            }
            if n as usize > thick {
                continue;
            }
            // one pixel farther out too: the line took the last pixel of a stroke that stands at it
            let out = |k: isize| ink_near(plane, x + k * dx, y + k * dy, n, across);
            let (before, behind) = (out(-1) || out(-2), out(n) || out(n + 1));
            if before && behind {
                back.extend((0..n).map(|k| (y + k * dy) as usize * w + (x + k * dx) as usize));
            }
        }
    }
    for i in back {
        plane.v[i] |= BACK;
    }
}

/// The blobs that are left, without the crumbs of the lines: a blob of which each pixel touches ink that was taken out
/// is the ragged edge of a line. With each blob: it touches such ink, so something of it can be missing.
pub fn without_crumbs(rest: Vec<Blob>, plane: &Plane) -> Vec<(Blob, bool)> {
    let mut out = Vec::new();
    for blob in rest {
        let (mut all, mut touching) = (0_usize, 0_usize);
        for r in &blob.runs {
            for x in r.x0..=r.x1 {
                let (x, y) = (x as isize, r.y as isize);
                all += 1;
                let touches =
                    (-1..=1).any(|dy| (-1..=1).any(|dx: isize| plane.gone(x + dx, y + dy)));
                touching += usize::from(touches);
            }
        }
        if touching < all {
            out.push((blob, touching > 0));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blobs::hung;
    use crate::lines::take_out;

    #[test]
    fn a_stroke_through_a_line_is_whole_again_and_a_crumb_is_gone() {
        // a level line of three pixels; a stem aslant that crosses it; a stem that only stands on it; a crumb on its edge
        let ink = |x: usize, y: usize| {
            let line = (5..195).contains(&x) && (40..43).contains(&y);
            let crossing = (20..62).contains(&y) && (x as i32 - (60 + y as i32 / 2)).abs() <= 1;
            let standing = (120..123).contains(&x) && (20..40).contains(&y);
            let crumb = (150..152).contains(&x) && y == 39;
            line || crossing || standing || crumb
        };
        let (w, h) = (200, 80);
        let pixels: Vec<[u32; 2]> = (0..w * h)
            .filter(|i| ink(i % w, i / w))
            .map(|i| [(i % w) as u32, (i / w) as u32])
            .collect();
        let mut plane = Plane::new(w, h);
        take_out(&mut plane, &pixels, 60);
        put_back(&mut plane, &pixels, 12);
        let rest = hung(w, h, &|i| plane.is_ink(i));
        let rest = without_crumbs(rest, &plane);
        let boxes: Vec<[u32; 4]> = rest.iter().map(|(b, _)| b.sides()).collect();
        assert_eq!(
            rest.len(),
            2,
            "the crossing stem in one piece, and the standing one: {boxes:?}"
        );
        let high = |b: &Blob| b.sides()[3] - b.sides()[1];
        let mut highs: Vec<u32> = rest.iter().map(|(b, _)| high(b)).collect();
        highs.sort();
        assert!(
            highs[0] >= 17 && highs[0] <= 19 && highs[1] == 41,
            "{highs:?}"
        );
        assert!(rest.iter().all(|(_, torn)| *torn));
    }
}
