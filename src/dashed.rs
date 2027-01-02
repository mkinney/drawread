//! Lines of the drawing in a picture that are too short to be taken out as lines: the dashes of a hidden edge or of a middle
//! line, which lie end to end, and a circle with nothing written in it. Alone each of them looks like a 1, an l, a minus or an O.
//! Provenance: original code.

use crate::blobs::Blob;
use crate::lines::Plane;

/// A dash is at least this many times as long as it is thick.
const SLIM: f64 = 2.5;
/// Pixels: so far beside the middle of a dash its ink may lie, over half of its thickness.
const PLAY: f64 = 1.0;
/// Two dashes of a line: the gap between them, in parts of the longer one. Two numbers above each other have more room, so that a
/// column of plain 1 is none.
const GAP: f64 = 0.4;
/// So many dashes, end to end, are a line. Two can be an I over an I.
const LINE: usize = 3;
/// The steps from dash to dash are even if none is longer than the shortest by more than this factor.
const EVEN: f64 = 1.4;
/// More bars than this on a page are not compared with each other.
const MOST: usize = 4000;
/// A circle of the drawing is higher than a capital by this much; a letter O of a title is not alone.
const LARGE: f64 = 1.3;
/// Of a circle so much has to be there, in parts of its round of 32.
const ROUND: u32 = 30;

/// A straight piece of ink: its middle, its direction, half its length and how thick it is.
#[derive(Clone, Copy, Debug)]
struct Bar {
    at: [f64; 2],
    way: [f64; 2],
    half: f64,
    thick: f64,
}

/// The ink of a blob; `but`: without what stands directly at a line that was taken out, as far as something else is left.
fn pixels(blob: &Blob, but: Option<&Plane>) -> Vec<[f64; 2]> {
    let runs = blob.runs.iter();
    let all = runs.flat_map(|r| (r.x0..=r.x1).map(|x| [x as isize, r.y as isize]));
    let near = |p: &[isize; 2]| {
        but.is_some_and(|plane| {
            (-2..=2).any(|dy| (-2..=2).any(|dx| plane.taken(p[0] + dx, p[1] + dy)))
        })
    };
    all.filter(|p| !near(p))
        .map(|p| p.map(|v| v as f64))
        .collect()
}

fn bar(ink: &[[f64; 2]]) -> Option<Bar> {
    let n = ink.len() as f64;
    if ink.len() < 4 {
        return None;
    }
    let sum = |f: &dyn Fn(&[f64; 2]) -> f64| ink.iter().map(f).sum::<f64>() / n;
    let (mx, my) = (sum(&|p| p[0]), sum(&|p| p[1]));
    let (xx, yy) = (sum(&|p| (p[0] - mx).powi(2)), sum(&|p| (p[1] - my).powi(2)));
    let xy = sum(&|p| (p[0] - mx) * (p[1] - my));
    let (sin, cos) = (0.5 * (2.0 * xy).atan2(xx - yy)).sin_cos();
    let along = |p: &[f64; 2]| (p[0] - mx) * cos + (p[1] - my) * sin;
    let aside = |p: &[f64; 2]| ((p[1] - my) * cos - (p[0] - mx) * sin).abs();
    let (low, high) = ink
        .iter()
        .map(along)
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let long = high - low + 1.0;
    let thick = n / long;
    let middle = (low + high) / 2.0;
    let straight = ink.iter().all(|p| aside(p) <= thick / 2.0 + PLAY);
    (straight && long >= SLIM * thick).then_some(Bar {
        at: [mx + middle * cos, my + middle * sin],
        way: [cos, sin],
        half: long / 2.0,
        thick,
    })
}

/// Do these two lie end to end as dashes of one line?
fn on_one_line(a: &Bar, b: &Bar) -> bool {
    let (a, b) = if a.half >= b.half { (a, b) } else { (b, a) };
    let (dx, dy) = (b.at[0] - a.at[0], b.at[1] - a.at[1]);
    let along = (dx * a.way[0] + dy * a.way[1]).abs();
    let aside = (dy * a.way[0] - dx * a.way[1]).abs();
    let bent = (a.way[0] * b.way[1] - a.way[1] * b.way[0]).abs() * b.half;
    let gap = along - a.half - b.half;
    aside <= PLAY + 0.05 * along
        && bent <= PLAY
        && (a.thick - b.thick).abs() <= PLAY.max(0.3 * a.thick)
        && (-PLAY..=GAP * 2.0 * a.half).contains(&gap)
}

/// A whole ring: how high it is. None: it is something else, or a part of it is missing.
fn circle(blob: &Blob) -> Option<f64> {
    let [x0, y0, x1, y1] = blob.sides().map(f64::from);
    let (wide, high) = (x1 - x0 + 1.0, y1 - y0 + 1.0);
    if (wide - high).abs() > (0.05 * high).max(1.0) {
        return None;
    }
    let (mx, my, outer) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, wide.max(high) / 2.0);
    let (mut round, mut inner) = (0_u32, outer);
    for p in pixels(blob, None) {
        let (dx, dy) = (p[0] - mx, p[1] - my);
        inner = inner.min(dx.hypot(dy));
        let part = (dy.atan2(dx) / std::f64::consts::TAU + 0.5) * 32.0;
        round |= 1 << (part as u32).min(31);
    }
    // A thin ring, and not a full dot.
    (round.count_ones() >= ROUND && inner >= 0.75 * outer).then_some(high)
}

/// Where the line of these dashes goes on at both of its ends, if its steps are even: the places, and the step from each of them on.
fn goes_on(line: &[Bar]) -> Option<[[[f64; 2]; 2]; 2]> {
    let way = line.iter().max_by(|a, b| a.half.total_cmp(&b.half))?.way;
    let along = |b: &Bar| b.at[0] * way[0] + b.at[1] * way[1];
    let mut line = line.to_vec();
    line.sort_by(|a, b| along(a).total_cmp(&along(b)));
    let steps = || line.windows(2).map(|w| along(&w[1]) - along(&w[0]));
    let (low, high) = steps().fold((f64::MAX, 0.0_f64), |(a, b), s| (a.min(s), b.max(s)));
    let (first, last) = (line.first()?.at, line.last()?.at);
    let n = (line.len() - 1) as f64;
    let step = [(last[0] - first[0]) / n, (last[1] - first[1]) / n];
    let next = |from: [f64; 2], sign: f64| {
        let step = step.map(|v| v * sign);
        [[from[0] + step[0], from[1] + step[1]], step]
    };
    (high <= EVEN * low).then(|| [next(first, -1.0), next(last, 1.0)])
}

/// Is this ink a dash as long as `like`, with its middle at this place? A point of a number is shorter.
fn is_next(ink: &[[f64; 2]], like: &Bar, place: [f64; 2], step: f64) -> bool {
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    let on_it = ink.iter().all(|p| {
        let (dx, dy) = (p[0] - place[0], p[1] - place[1]);
        let along = dx * like.way[0] + dy * like.way[1];
        (low, high) = (low.min(along), high.max(along));
        (dy * like.way[0] - dx * like.way[1]).abs() <= like.thick / 2.0 + 1.5 * PLAY
    });
    let long = (high - low + 1.0) / (2.0 * like.half);
    on_it && (0.6..1.5).contains(&long) && (low + high).abs() / 2.0 <= 0.25 * step
}

/// Which of these blobs are dashes of a line or a circle of the drawing. `cap`: pixels; how high the letters are.
pub fn lines(list: &[Blob], torn: &[bool], plane: &Plane, cap: f64) -> Vec<bool> {
    let mut drawn = vec![false; list.len()];
    let bars = list.iter().zip(torn).enumerate().filter_map(|(i, (b, t))| {
        let own = bar(&pixels(b, t.then_some(plane)))?;
        Some((i, own))
    });
    let bars: Vec<(usize, Bar)> = bars.collect();
    if bars.len() <= MOST {
        let mut seen = vec![false; bars.len()];
        for first in 0..bars.len() {
            if std::mem::replace(&mut seen[first], true) {
                continue;
            }
            let (mut line, mut next) = (vec![first], 0);
            while let Some(here) = line.get(next).copied() {
                next += 1;
                for (k, (_, other)) in bars.iter().enumerate() {
                    if !seen[k] && on_one_line(&bars[here].1, other) {
                        seen[k] = true;
                        line.push(k);
                    }
                }
            }
            if line.len() >= LINE {
                line.iter().for_each(|k| drawn[bars[*k].0] = true);
                let own: Vec<Bar> = line.iter().map(|k| bars[*k].1).collect();
                for [mut place, step] in goes_on(&own).into_iter().flatten() {
                    let long = step[0].hypot(step[1]);
                    let next = |place: [f64; 2], drawn: &[bool]| {
                        let near = |b: &Blob| {
                            let [x0, y0, x1, y1] = b.sides().map(f64::from);
                            let off = [(x0 + x1) / 2.0 - place[0], (y0 + y1) / 2.0 - place[1]];
                            off[0].hypot(off[1]) < long
                        };
                        (0..list.len()).find(|i| {
                            let b = &list[*i];
                            !drawn[*i] && near(b) && is_next(&pixels(b, None), &own[0], place, long)
                        })
                    };
                    while let Some(i) = next(place, &drawn) {
                        drawn[i] = true;
                        place = [place[0] + step[0], place[1] + step[1]];
                    }
                }
            }
        }
    }
    let is_bar: Vec<bool> = (0..list.len())
        .map(|i| bars.binary_search_by_key(&i, |b| b.0).is_ok())
        .collect();
    for (i, blob) in list.iter().enumerate() {
        if circle(blob).is_some_and(|high| high > LARGE * cap) {
            let [x0, y0, x1, y1] = blob.sides();
            let high = y1 - y0;
            // Something written in it or beside it: a balloon, or a large letter.
            let company = list.iter().enumerate().any(|(j, other)| {
                let [a0, b0, a1, b1] = other.sides();
                let over = b0 < y1 && b1 > y0 && a0 < x1 + high && a1 + high > x0;
                let inside = a0 > x0 && a1 < x1 && b0 > y0 && b1 < y1;
                j != i && over && !is_bar[j] && (inside || 2 * (b1 - b0) > high)
            });
            drawn[i] = !company;
        }
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blobs::hung;

    fn found(ink: impl Fn(f64, f64) -> bool) -> Vec<bool> {
        let (w, h) = (200, 200);
        let list = hung(w, h, &|i| ink((i % w) as f64, (i / w) as f64));
        lines(&list, &vec![false; list.len()], &Plane::default(), 20.0)
    }

    /// Upright bars of this length under each other, with this much room between them.
    fn bars(x: f64, y: f64, many: usize, long: f64, room: f64) -> bool {
        let place = (y - 10.0) / (long + room);
        let inside = place >= 0.0 && (place as usize) < many;
        inside && (50.0..52.0).contains(&x) && (y - 10.0) % (long + room) < long
    }

    #[test]
    fn dashes_end_to_end_are_a_line_and_two_of_them_or_a_column_of_ones_are_not() {
        assert_eq!(found(|x, y| bars(x, y, 4, 20.0, 5.0)), [true; 4]);
        assert_eq!(found(|x, y| bars(x, y, 2, 20.0, 5.0)), [false; 2]);
        assert_eq!(found(|x, y| bars(x, y, 4, 20.0, 12.0)), [false; 4]);
        assert_eq!(found(|x, y| bars(y, x, 4, 20.0, 5.0)), [true; 4], "level");
        let three = |x: f64, y: f64| (10.0..30.0).contains(&y) && x % 8.0 < 2.0 && x < 24.0;
        assert_eq!(found(three), [false; 3], "side by side, as III");
    }

    #[test]
    fn a_line_goes_on_with_its_own_step_and_a_point_behind_it_is_none() {
        // three dashes of 10 with 3 between them, and a fourth one further away than that
        let line = |x: f64, y: f64, last: f64| {
            let dash = |from: f64, long: f64| (from..from + long).contains(&x);
            let on_it = (50.0..52.0).contains(&y);
            on_it && (dash(10.0, 10.0) || dash(23.0, 10.0) || dash(36.0, 10.0) || dash(50.5, last))
        };
        assert_eq!(found(|x, y| line(x, y, 7.5)), [true; 4]);
        assert_eq!(found(|x, y| line(x, y, 2.0)), [true, true, true, false]);
    }

    #[test]
    fn a_circle_with_nothing_in_it_is_a_line_and_a_balloon_is_not() {
        let ring = |x: f64, y: f64, r: f64| {
            let far = ((x - 100.0).powi(2) + (y - 100.0).powi(2)).sqrt();
            (r - 2.0..r).contains(&far)
        };
        assert_eq!(found(|x, y| ring(x, y, 20.0)), [true]);
        assert_eq!(
            found(|x, y| ring(x, y, 11.0)),
            [false],
            "as high as a capital"
        );
        let angle = |x: f64, y: f64| {
            (95.0..107.0).contains(&x) && (90.0..93.0).contains(&y)
                || (95.0..98.0).contains(&x) && (90.0..110.0).contains(&y)
        };
        assert_eq!(found(|x, y| ring(x, y, 24.0) || angle(x, y)), [false; 2]);
        let stem = |x: f64, y: f64| {
            (130.0..133.0).contains(&x) && (80.0..120.0).contains(&y)
                || (130.0..150.0).contains(&x) && (80.0..83.0).contains(&y)
        };
        assert_eq!(
            found(|x, y| ring(x, y, 20.0) || stem(x, y)),
            [false; 2],
            "a large letter with another one beside it"
        );
    }
}
