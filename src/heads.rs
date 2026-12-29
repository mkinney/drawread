//! Which filled shapes are the heads of arrows: a triangle, or a head with a notch, that has a corner on a line longer than
//! itself. They are ink of the drawing and no letter, so that all other ink beside a text can be handed on with a mark.
//! Provenance: original code. No letter of the list of signs is a triangle; a filled bar (I, l, a dash) has four corners
//! and no notch, and stays.

use crate::ink::Page;
use pdf2sc_sheet::Point;
use std::collections::{BTreeMap, BTreeSet};

/// Points: the side of a square of the grid in which corners are looked up.
const CELL: f64 = 36.0;
/// The line is at least this many times as long as the head.
const LONGER: f64 = 1.5;
/// A corner lies on the line when it is nearer than half the pen and this part of the head.
const ON: f64 = 0.05;
/// So many squares are looked at, then no more heads are searched: what is left is marked, not lost.
const MOST: usize = 20_000_000;

fn corners(ring: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in ring {
        let same = |q: &Point| (q[0] - p[0]).abs() < 1e-6 && (q[1] - p[1]).abs() < 1e-6;
        if !out.last().is_some_and(same) {
            out.push(*p);
        }
    }
    if out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).abs() < 1e-6 {
        let (a, b) = (out[0], out[out.len() - 1]);
        if (a[1] - b[1]).abs() < 1e-6 {
            out.pop();
        }
    }
    out
}

/// A triangle, or four corners of which one points inward.
fn head(corners: &[Point]) -> bool {
    let turn = |i: usize| {
        let n = corners.len();
        let (a, b, c) = (corners[i], corners[(i + 1) % n], corners[(i + 2) % n]);
        (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
    };
    match corners.len() {
        3 => turn(0).abs() > 0.0,
        4 => (0..4).any(|i| turn(i) > 0.0) && (0..4).any(|i| turn(i) < 0.0),
        _ => false,
    }
}

fn size(points: &[Point]) -> f64 {
    let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in points {
        for k in 0..2 {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    (high[0] - low[0]).max(high[1] - low[1]).max(0.0)
}

fn away(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy, px, py) = (b[0] - a[0], b[1] - a[1], p[0] - a[0], p[1] - a[1]);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        ((px * dx + py * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - t * dx).hypot(py - t * dy)
}

fn cell(v: f64) -> i64 {
    (v / CELL).floor().clamp(-1e6, 1e6) as i64
}

/// The heads of arrows of a page: which filled shape, and which of its outlines.
pub fn heads(page: &Page) -> BTreeSet<[usize; 2]> {
    struct Corner {
        of: [usize; 2],
        at: Point,
        size: f64,
    }
    let mut found = BTreeSet::new();
    let mut places: BTreeMap<[i64; 2], Vec<Corner>> = BTreeMap::new();
    for (i, fill) in page.fills.iter().enumerate() {
        for (j, ring) in fill.rings.iter().enumerate() {
            let all = corners(ring);
            if head(&all) {
                let size = size(&all);
                for at in all {
                    let corner = Corner {
                        of: [i, j],
                        at,
                        size,
                    };
                    places
                        .entry([cell(at[0]), cell(at[1])])
                        .or_default()
                        .push(corner);
                }
            }
        }
    }
    if places.is_empty() {
        return found;
    }
    let mut looked = 0;
    for stroke in &page.strokes {
        let long = size(&stroke.points);
        for w in stroke.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let reach = stroke.pen.max(0.0) / 2.0 + ON * long / LONGER;
            let x = (cell(a[0].min(b[0]) - reach), cell(a[0].max(b[0]) + reach));
            let y = (cell(a[1].min(b[1]) - reach), cell(a[1].max(b[1]) + reach));
            for cx in x.0..=x.1 {
                for cy in y.0..=y.1 {
                    looked += 1;
                    if looked > MOST {
                        return found;
                    }
                    for c in places.get(&[cx, cy]).into_iter().flatten() {
                        let near = stroke.pen.max(0.0) / 2.0 + ON * c.size;
                        if long >= LONGER * c.size && away(c.at, a, b) <= near {
                            found.insert(c.of);
                        }
                    }
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::{Fill, Stroke};

    fn page(rings: Vec<Vec<Point>>, line: [Point; 2]) -> Page {
        Page {
            width: 100.0,
            height: 100.0,
            strokes: vec![Stroke {
                points: line.to_vec(),
                pen: 0.5,
            }],
            fills: rings.into_iter().map(|r| Fill { rings: vec![r] }).collect(),
            ..Page::default()
        }
    }

    #[test]
    fn a_triangle_at_the_end_of_a_line_is_a_head_and_a_letter_is_not() {
        let triangle = vec![[10.0, 50.0], [17.0, 48.8], [17.0, 51.2], [10.0, 50.0]];
        let notched = vec![[80.0, 50.0], [73.0, 48.0], [75.0, 50.0], [73.0, 52.0]];
        let bar = vec![[40.0, 44.0], [41.0, 44.0], [41.0, 50.0], [40.0, 50.0]];
        let away_from_it = vec![[10.0, 20.0], [17.0, 18.8], [17.0, 21.2]];
        let all = page(
            vec![triangle, notched, bar, away_from_it],
            [[10.0, 50.0], [80.0, 50.0]],
        );
        assert_eq!(heads(&all), BTreeSet::from([[0, 0], [1, 0]]));
    }

    #[test]
    fn a_short_line_has_no_head() {
        let triangle = vec![[10.0, 50.0], [17.0, 48.8], [17.0, 51.2]];
        assert!(heads(&page(vec![triangle], [[10.0, 50.0], [14.0, 50.0]])).is_empty());
    }
}
