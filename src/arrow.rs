//! The heads of arrows in a picture. Where a line was taken out, its head stays behind as a small wedge, and beside a number it
//! looks like a point or a mark. A head is known by the whole ink as it was: from a line it widens at once to its foot, then
//! narrows evenly to its tip, full and alike on both sides. No letter is so. `heads.rs` does this for filled shapes.
//! Provenance: original code.

use crate::blobs::Blob;
use crate::lines::Plane;

/// Directions that are tried in half a turn, and how far beside the middle of the ink the line can run, in pixels.
const WAYS: usize = 60;
const ASIDE: i32 = 3;
/// A head is at least this many pixels wide at its foot, and so many wider than its line.
const WIDE: f64 = 4.0;
const WIDER: f64 = 2.0;
/// How long a head is, in parts of its foot.
const LONG: [f64; 2] = [1.0, 6.0];
/// Pixels, and part of the foot: so far may the width of a head be from an even one. Each of its two edges goes in whole pixels.
const EDGE: f64 = 2.0;
const PART: f64 = 0.15;
/// This part of the ink that is left has to lie in the head.
const SHARE: f64 = 0.95;

/// A way through the picture: a place on it, and a step of one pixel along it.
struct Axis {
    at: [f64; 2],
    step: [f64; 2],
}

impl Axis {
    fn place(&self, along: f64, aside: f64) -> [isize; 2] {
        let x = self.at[0] + along * self.step[0] - aside * self.step[1];
        let y = self.at[1] + along * self.step[1] + aside * self.step[0];
        [x.round() as isize, y.round() as isize]
    }

    /// How far the ink reaches to each side of the way, in pixels; nothing where the way itself has no ink.
    fn reach(&self, plane: &Plane, along: f64, most: f64) -> [f64; 2] {
        let ink = |aside: f64| {
            let [x, y] = self.place(along, aside);
            plane.was_ink(x, y)
        };
        if !ink(0.0) {
            return [0.0; 2];
        }
        [-1.0, 1.0].map(|side| {
            let mut n = 0.5;
            while n < most && ink(side * (n + 0.5)) {
                n += 1.0;
            }
            n
        })
    }
}

/// The head that begins at the step `foot` of these reaches and narrows from there on: how many steps it is long, how wide at
/// its foot, and how wide its line is.
fn head(reach: &[[f64; 2]], foot: usize) -> Option<(usize, f64, f64)> {
    let wide = |i: usize| reach.get(i).map(|r| r[0] + r[1]);
    let first = wide(foot)?;
    // The line comes to the foot: thin, and without a gap.
    let run = (first / 2.0).ceil().max(3.0) as usize;
    let line = reach.get(foot.checked_sub(run + 1)?..foot.checked_sub(1)?)?;
    let widths = || line.iter().map(|r| r[0] + r[1]);
    let thin = widths().fold(0.0, f64::max);
    if widths().any(|w| w <= 0.0) || first < WIDE || first < thin + WIDER {
        return None;
    }
    let long = (1..).find_map(|n| match wide(foot + n) {
        Some(w) if w <= thin => Some(Some(n)),
        Some(_) => None,
        None => Some(None),
    })??;
    let play = EDGE.max(PART * first);
    let even = (0..long).all(|n| {
        let [a, b] = reach[foot + n];
        let wanted = first + (thin - first) * n as f64 / long as f64;
        (a + b - wanted).abs() <= play && (a - b).abs() <= play + 1.0
    });
    let fits = (LONG[0] * first..=LONG[1] * first).contains(&(long as f64));
    (even && fits).then_some((long, first, thin))
}

/// Is what is left of this ink the head of an arrow? `most`: pixels; no head is longer.
pub fn is_head(blob: &Blob, plane: &Plane, most: f64) -> bool {
    let [x0, y0, x1, y1] = blob.sides().map(f64::from);
    let size = (x1 - x0).max(y1 - y0) + 1.0;
    if size > most {
        return false;
    }
    let pixels = || {
        let runs = blob.runs.iter();
        runs.flat_map(|r| (r.x0..=r.x1).map(|x| [f64::from(x), f64::from(r.y)]))
    };
    let all = pixels().count() as f64;
    let middle = pixels().fold([0.0; 2], |m, p| [m[0] + p[0] / all, m[1] + p[1] / all]);
    let far = (2.0 * size).ceil().max(12.0) as i32;
    (0..2 * WAYS).any(|k| {
        let (sin, cos) = (k as f64 * std::f64::consts::PI / WAYS as f64).sin_cos();
        (-ASIDE..=ASIDE).any(|aside| {
            let aside = f64::from(aside);
            let axis = Axis {
                at: [middle[0] - aside * sin, middle[1] + aside * cos],
                step: [cos, sin],
            };
            let reach: Vec<[f64; 2]> = (-far..=far)
                .map(|t| axis.reach(plane, f64::from(t), size + 2.0))
                .collect();
            (1..reach.len()).any(|foot| {
                let Some((long, wide, thin)) = head(&reach, foot) else {
                    return false;
                };
                // Its tip gets thinner than the line.
                let tip = long as f64 * wide / (wide - thin);
                let inside = pixels().filter(|p| {
                    let (dx, dy) = (p[0] - axis.at[0], p[1] - axis.at[1]);
                    let along = dx * cos + dy * sin + f64::from(far) - foot as f64;
                    let aside = (dy * cos - dx * sin).abs();
                    // A stub of its line can be left before the foot.
                    let half = match along < -1.5 {
                        true if along >= -wide => thin / 2.0,
                        false if along <= tip + 1.5 => {
                            wide * (1.0 - (along / tip).clamp(0.0, 1.0)) / 2.0
                        }
                        _ => return false,
                    };
                    aside <= half + 1.0
                });
                inside.count() as f64 >= SHARE * all
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blobs::hung;
    use crate::lines::take_out;
    use crate::mend::{put_back, without_crumbs};

    /// The blobs that are left of this ink when its long lines are out, and whether each is a head.
    fn left(ink: impl Fn(f64, f64) -> bool) -> Vec<bool> {
        let (w, h) = (220, 120);
        let is = |i: usize| ink((i % w) as f64, (i / w) as f64);
        let pixels: Vec<[u32; 2]> = (0..w * h)
            .filter(|i| is(*i))
            .map(|i| [(i % w) as u32, (i / w) as u32])
            .collect();
        let mut plane = Plane::new(w, h);
        take_out(&mut plane, &pixels, 60);
        put_back(&mut plane, &pixels, 15);
        let rest = without_crumbs(hung(w, h, &|i| plane.is_ink(i)), &plane);
        rest.iter().map(|(b, _)| is_head(b, &plane, 40.0)).collect()
    }

    /// A line from (10, 60) that runs so many pixels down over 150, and its head, 24 long and 8 wide.
    fn arrow(x: f64, y: f64, down: f64) -> bool {
        let long = (150.0_f64.powi(2) + down * down).sqrt();
        let (cos, sin) = (150.0 / long, down / long);
        let (dx, dy) = (x - 10.0, y - 60.0);
        let (along, aside) = (dx * cos + dy * sin, (dy * cos - dx * sin).abs());
        let head = (126.0..150.0).contains(&along) && aside <= (150.0 - along) / 6.0 + 0.5;
        head || (0.0..150.0).contains(&along) && aside <= 1.0
    }

    #[test]
    fn the_head_of_an_arrow_is_known_level_and_aslant() {
        for down in [0.0, 30.0, -45.0] {
            let found = left(|x, y| arrow(x, y, down));
            assert!(
                !found.is_empty() && found.iter().all(|h| *h),
                "{down}: {found:?}"
            );
        }
    }

    #[test]
    fn a_point_a_dash_and_a_digit_on_a_line_are_no_heads() {
        let line = |x: f64, y: f64| (10.0..200.0).contains(&x) && (60.0..62.0).contains(&y);
        let point = |x: f64, y: f64| (80.0..86.0).contains(&x) && (55.0..60.0).contains(&y);
        let dash = |x: f64, y: f64| (80.0..100.0).contains(&x) && (56.0..60.0).contains(&y);
        // a 4: its slanted stroke, its bar and its stem, which stands on the line
        let four = |x: f64, y: f64| {
            let stem = (100.0..104.0).contains(&x) && (30.0..60.0).contains(&y);
            let bar = (84.0..108.0).contains(&x) && (48.0..52.0).contains(&y);
            let slant = (30.0..50.0).contains(&y) && (x - (100.0 - (y - 30.0) * 0.8)).abs() < 2.5;
            stem || bar || slant
        };
        for sign in [&point as &dyn Fn(f64, f64) -> bool, &dash, &four] {
            let found = left(|x, y| line(x, y) || sign(x, y));
            assert!(!found.is_empty() && found.iter().all(|h| !h), "{found:?}");
        }
    }
}
