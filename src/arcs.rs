//! Arcs and circles of the drawing in a picture, taken out after the straight lines: the outline of a hole that a number
//! touches. A ring of ink that is longer than a sign can be and too wide for a letter is an arc.
//! Provenance: original code. A circle is tried through three pixels of the ink, many times, and the one that most pixels
//! lie on is kept (the textbook way known as RANSAC); it is then fitted to those pixels by least squares, with the circle
//! written as `x² + y² + Dx + Ey + F = 0` so that the sums are linear (the fit known by the name of Kåsa).

use crate::blobs::Blob;
use crate::lines::{ACROSS, DOWN, Plane};

/// So many pixels of one blob stand for all of it when circles are tried.
const SAMPLES: usize = 500;
const TRIES: usize = 160;
/// A pixel lies on a circle when it is at most this far from it.
const ON: f64 = 2.0;
/// This part of the blob has to lie on the circle.
const SHARE: f64 = 0.3;
/// Pixels: where the pixels that stand for an arc lie farther apart along it, the arc has a gap.
const GAP: f64 = 4.0;
/// More pixels than this in one blob are not looked at: it is no thin line.
const MOST: usize = 400_000;
/// A line is at most this thick, in pixels beside its middle.
const THICKEST: f64 = 7.5;

#[derive(Clone, Copy, Debug)]
struct Circle {
    x: f64,
    y: f64,
    r: f64,
}

impl Circle {
    fn off(&self, p: &[f64; 2]) -> f64 {
        (((p[0] - self.x).powi(2) + (p[1] - self.y).powi(2)).sqrt() - self.r).abs()
    }
}

/// The circle through three places; none when they lie in a line.
fn through(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<Circle> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-9 {
        return None;
    }
    let sq = |p: [f64; 2]| p[0] * p[0] + p[1] * p[1];
    let x = (sq(a) * (b[1] - c[1]) + sq(b) * (c[1] - a[1]) + sq(c) * (a[1] - b[1])) / d;
    let y = (sq(a) * (c[0] - b[0]) + sq(b) * (a[0] - c[0]) + sq(c) * (b[0] - a[0])) / d;
    let r = ((a[0] - x).powi(2) + (a[1] - y).powi(2)).sqrt();
    Some(Circle { x, y, r })
}

/// The circle that fits these places best, by least squares.
fn fitted(places: &[[f64; 2]]) -> Option<Circle> {
    let n = places.len() as f64;
    if places.len() < 3 {
        return None;
    }
    let (mx, my) = places
        .iter()
        .fold((0.0, 0.0), |m, p| (m.0 + p[0] / n, m.1 + p[1] / n));
    let mut s = [0.0_f64; 8];
    for p in places {
        let (x, y) = (p[0] - mx, p[1] - my);
        let z = x * x + y * y;
        let all = [x * x, x * y, y * y, x, y, x * z, y * z, z];
        s.iter_mut().zip(all).for_each(|(sum, v)| *sum += v);
    }
    let [xx, xy, yy, sx, sy, xz, yz, sz] = s;
    // [xx xy sx; xy yy sy; sx sy n] [D E F] = -[xz yz sz]
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let m = [[xx, xy, sx], [xy, yy, sy], [sx, sy, n]];
    let whole = det(m);
    if whole.abs() < 1e-9 {
        return None;
    }
    let right = [-xz, -yz, -sz];
    let with = |k: usize| {
        let mut own = m;
        (0..3).for_each(|row| own[row][k] = right[row]);
        det(own) / whole
    };
    let (d, e, f) = (with(0), with(1), with(2));
    let r2 = d * d / 4.0 + e * e / 4.0 - f;
    (r2 > 0.0).then(|| Circle {
        x: mx - d / 2.0,
        y: my - e / 2.0,
        r: r2.sqrt(),
    })
}

/// How long the arc is that these places cover on the circle: from each to the next one around it, where the two are
/// not farther apart than a gap in a line of ink can be.
fn covered(circle: &Circle, on: &[[f64; 2]]) -> f64 {
    let mut along: Vec<f64> = on
        .iter()
        .map(|p| (p[1] - circle.y).atan2(p[0] - circle.x) * circle.r)
        .collect();
    along.sort_by(f64::total_cmp);
    let steps = along.windows(2).map(|w| w[1] - w[0]);
    steps.filter(|s| *s <= GAP).sum()
}

/// The arc that most of these pixels lie on, and how far beside its middle its ink reaches. `seed` makes the tries the same
/// in each run.
fn arc(pixels: &[[f64; 2]], long: f64, seed: usize) -> Option<(Circle, f64)> {
    let step = pixels.len().div_ceil(SAMPLES).max(1);
    let some: Vec<[f64; 2]> = pixels.iter().step_by(step).copied().collect();
    if some.len() < 12 {
        return None;
    }
    let mut dice = seed as u64 ^ 0x9E37_79B9_7F4A_7C15;
    let mut next = |n: usize| {
        dice = dice
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((dice >> 33) as usize) % n
    };
    let fits = |c: &Circle| c.r >= long / 3.0 && c.r <= 60.0 * long;
    let count = |c: &Circle| some.iter().filter(|p| c.off(p) <= ON).count();
    let mut best: Option<(usize, Circle)> = None;
    for _ in 0..TRIES {
        let (a, b, c) = (
            some[next(some.len())],
            some[next(some.len())],
            some[next(some.len())],
        );
        let Some(circle) = through(a, b, c).filter(fits) else {
            continue;
        };
        let on = count(&circle);
        if best.is_none_or(|(most, _)| on > most) {
            best = Some((on, circle));
        }
    }
    let (_, mut circle) = best?;
    for _ in 0..2 {
        let on: Vec<[f64; 2]> = some
            .iter()
            .filter(|p| circle.off(p) <= ON)
            .copied()
            .collect();
        circle = fitted(&on).filter(fits)?;
    }
    let on: Vec<[f64; 2]> = some
        .iter()
        .filter(|p| circle.off(p) <= ON)
        .copied()
        .collect();
    let all = pixels.iter().filter(|p| circle.off(p) <= ON);
    let all: Vec<[f64; 2]> = all.copied().collect();
    if (on.len() as f64) < SHARE * some.len() as f64 || covered(&circle, &all) < long {
        return None;
    }
    // as thick as the ink goes on beside the middle of the line
    let ring = |from: f64| {
        pixels
            .iter()
            .filter(|p| (from..from + 1.0).contains(&circle.off(p)))
            .count()
    };
    let core = ring(0.0).max(1);
    let mut thick = 1.5;
    while thick < THICKEST && 2 * ring(thick) >= core {
        thick += 1.0;
    }
    Some((circle, thick))
}

/// Marks the ink of arcs in the blobs that are left when the straight lines are out. `long`: pixels, as for the lines.
/// Gives how many arcs were taken.
pub fn take_out(plane: &mut Plane, rest: &[Blob], long: usize) -> usize {
    let mut taken = 0;
    for (n, blob) in rest.iter().enumerate() {
        let [x0, y0, x1, y1] = blob.sides();
        let all: usize = blob.runs.iter().map(|r| (r.x1 - r.x0 + 1) as usize).sum();
        if ((x1 - x0).max(y1 - y0) as usize) < long || all > MOST {
            continue;
        }
        let mut pixels: Vec<[f64; 2]> = blob
            .runs
            .iter()
            .flat_map(|r| (r.x0..=r.x1).map(|x| [f64::from(x), f64::from(r.y)]))
            .collect();
        for round in 0..3 {
            let Some((circle, thick)) = arc(&pixels, long as f64, n * 3 + round) else {
                break;
            };
            taken += 1;
            pixels.retain(|p| {
                if circle.off(p) > thick {
                    return true;
                }
                // at its top and foot an arc runs across, at its sides down
                let across = (p[1] - circle.y).abs() > (p[0] - circle.x).abs();
                let flag = if across { ACROSS } else { DOWN };
                plane.v[p[1] as usize * plane.w + p[0] as usize] |= flag;
                false
            });
            if pixels.len() < long {
                break;
            }
        }
    }
    taken
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blobs::hung;
    use crate::lines::INK;

    fn plane_of(w: usize, h: usize, ink: impl Fn(f64, f64) -> bool) -> (Plane, Vec<Blob>) {
        let mut plane = Plane::new(w, h);
        for (i, v) in plane.v.iter_mut().enumerate() {
            if ink((i % w) as f64, (i / w) as f64) {
                *v = INK;
            }
        }
        let rest = hung(w, h, &|i| plane.v[i] & INK != 0);
        (plane, rest)
    }

    #[test]
    fn a_circle_with_a_stroke_on_it_is_taken_and_the_stroke_stays() {
        let ring = |x: f64, y: f64| {
            let far = ((x - 100.0).powi(2) + (y - 100.0).powi(2)).sqrt();
            (58.5..61.5).contains(&far)
        };
        let stroke = |x: f64, y: f64| (99.0..103.0).contains(&x) && (20.0..42.0).contains(&y);
        let (mut plane, rest) = plane_of(200, 200, |x, y| ring(x, y) || stroke(x, y));
        assert!(take_out(&mut plane, &rest, 60) >= 1);
        assert!(plane.gone(160, 100) && plane.gone(100, 160) && plane.gone(40, 100));
        assert!(plane.stayed(100, 25) && plane.stayed(101, 35));
    }

    #[test]
    fn letters_that_touch_are_no_arc() {
        // three rings of radius 12 in a row, as a row of O that touch
        let rings = |x: f64, y: f64| {
            [30.0, 54.0, 78.0].iter().any(|cx| {
                let far = ((x - cx).powi(2) + (y - 30.0).powi(2)).sqrt();
                (10.5..13.0).contains(&far)
            })
        };
        let (mut plane, rest) = plane_of(110, 60, rings);
        assert_eq!(rest.len(), 1);
        assert_eq!(take_out(&mut plane, &rest, 60), 0);
    }

    #[test]
    fn the_fit_finds_a_circle_from_a_part_of_it() {
        let places: Vec<[f64; 2]> = (0..40)
            .map(|k| {
                let a = f64::from(k) * 0.04;
                [50.0 + 80.0 * a.cos(), -20.0 + 80.0 * a.sin()]
            })
            .collect();
        let c = fitted(&places).unwrap();
        assert!(
            (c.x - 50.0).abs() < 1e-6 && (c.y + 20.0).abs() < 1e-6 && (c.r - 80.0).abs() < 1e-6
        );
        assert!(through([0.0, 0.0], [1.0, 1.0], [2.0, 2.0]).is_none());
    }
}
