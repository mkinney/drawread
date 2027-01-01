//! Rows that stand aslant. Two signs of one row show its direction by themselves: the line along their heads and the line
//! along their feet run the same way. From such a pair the row is followed to both of its ends, and all that `rows` asks
//! of a level row (like height, little room between two signs) is asked along and across this direction.
//! Provenance: original code.

use crate::draft::Draft;
use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::ink::Refusal;
use crate::judge::Judge;
use crate::net::NONE;
use crate::pieces::LARGEST;
use crate::rows::{FLAT, GAP, MOST_PAIRS, SpanOf, linked};
use crate::sheet::Sheet;
use crate::signs::plain;

/// The heads and the feet of a row stand on their lines, but for this part of a capital: a hand misses them by less.
const OFF: f64 = 0.15;
/// Two signs alone may miss them by so many times as much: no third one says that the hand did not slip.
const TWO: f64 = 1.3;
/// Only signs of at least this part of the height of the highest one say where the lines are.
const HIGH: f64 = 0.75;
/// Two pieces that are lower than this part of the signs of a row beside them are no row of their own.
const SMALL: f64 = 0.7;
/// So often a direction is made better by the signs as they stand in it.
const ROUNDS: usize = 4;
/// Fewer than one of so many signs of a row may be no sign at all.
const UNKNOWN: usize = 3;
/// To find the direction of a pair costs as much as so many looks at a pair.
const COST: usize = 50;

/// How far the heads and the feet of these signs climb or fall for each step along the row: [heads, feet].
fn climbs(spans: &[Span]) -> [f64; 2] {
    let most = spans.iter().map(Span::high).fold(0.0, f64::max);
    let high: Vec<&Span> = spans.iter().filter(|s| s.high() >= HIGH * most).collect();
    let n = high.len().max(1) as f64;
    let along = |s: &Span| (s.u0 + s.u1) / 2.0;
    let mu = high.iter().map(|s| along(s)).sum::<f64>() / n;
    let uu: f64 = high.iter().map(|s| (along(s) - mu).powi(2)).sum();
    let climb = |of: fn(&Span) -> f64| {
        let uv: f64 = high.iter().map(|s| (along(s) - mu) * of(s)).sum();
        if uu > 0.0 { uv / uu } else { 0.0 }
    };
    [climb(|s| s.v0), climb(|s| s.v1)]
}

/// Do these signs stand on two lines along their frame? If not, heads and feet leave them the same way.
fn flush(spans: &[Span]) -> bool {
    let [heads, feet] = climbs(spans);
    let most = spans.iter().map(Span::high).fold(0.0, f64::max);
    let middles = || spans.iter().map(|s| (s.u0 + s.u1) / 2.0);
    let long = middles().fold(f64::MIN, f64::max) - middles().fold(f64::MAX, f64::min);
    let off = heads.abs().min(feet.abs()) * long.max(0.0);
    let loose = if spans.len() < 3 { TWO * OFF } else { OFF };
    heads * feet <= 0.0 || off <= loose * most
}

/// The way from the left to the right, or from below to above: as a drawing is read.
fn readable([x, y]: [f64; 2]) -> Frame {
    let long = x.hypot(y);
    let sign = if x - y < 0.0 { -1.0 } else { 1.0 };
    Frame {
        dir: [sign * x / long, sign * y / long],
    }
}

/// The frame in which the heads and the feet of these pieces run along the row.
fn straight(which: &[usize], mut frame: Frame, span: SpanOf) -> (Frame, Vec<Span>) {
    let of = |frame: &Frame| which.iter().map(|i| span(&[*i], frame)).collect();
    let mut spans: Vec<Span> = of(&frame);
    for _ in 0..ROUNDS {
        let [heads, feet] = climbs(&spans);
        frame = frame.turn(-((heads + feet) / 2.0).atan().to_degrees());
        spans = of(&frame);
    }
    (frame, spans)
}

/// What one piece says by itself in a row with these lines.
pub type Reads<'a> = &'a dyn Fn(usize, &Frame, &Lines) -> char;

struct Found {
    frame: Frame,
    /// In the order of reading.
    members: Vec<usize>,
    /// How high its highest sign is.
    high: f64,
    /// How little room is between its signs, from 0 to 1.
    tight: f64,
}

/// So many more pairs were looked at, or what costs as much.
fn looked(pairs: &mut usize, more: usize) -> Result<(), Refusal> {
    *pairs += more;
    match *pairs > MOST_PAIRS {
        true => Err(Refusal::TooMuch),
        false => Ok(()),
    }
}

/// The direction of two pieces, when they are as high as each other along it.
fn pair(a: usize, b: usize, boxes: &[Span], span: SpanOf) -> Option<Frame> {
    let mid = |i: usize| {
        let s = &boxes[i];
        [(s.u0 + s.u1) / 2.0, (s.v0 + s.v1) / 2.0]
    };
    let (p, q) = (mid(a), mid(b));
    let step = [q[0] - p[0], q[1] - p[1]];
    if step == [0.0, 0.0] {
        return None;
    }
    let (frame, spans) = straight(&[a, b], readable(step), span);
    let [a, b] = [spans[0], spans[1]];
    let off = (a.v0 - b.v0).abs().max((a.v1 - b.v1).abs());
    (off <= OFF * a.high().max(b.high()) && linked(&a, &b).is_some()).then_some(frame)
}

/// The row that goes on from a pair to both of its ends.
fn follow(
    two: [usize; 2],
    frame: Frame,
    near: &[Vec<usize>],
    span: SpanOf,
    pairs: &mut usize,
) -> Result<Found, Refusal> {
    let (mut frame, mut members) = (frame, two.to_vec());
    let along = |i: usize, frame: &Frame| span(&[i], frame);
    members.sort_by(|a, b| along(*a, &frame).u0.total_cmp(&along(*b, &frame).u0));
    let mut ends = [true; 2];
    while ends.contains(&true) {
        for (side, open) in ends.iter_mut().enumerate() {
            let end = members[if side == 0 { 0 } else { members.len() - 1 }];
            let here = along(end, &frame);
            let next = near[end].iter().filter(|i| !members.contains(i));
            let next = next.filter_map(|i| {
                let s = along(*i, &frame);
                let mid = (s.u0 + s.u1) / 2.0;
                let goes_on = if side == 0 {
                    mid < here.u0
                } else {
                    mid > here.u1
                };
                linked(&here, &s).filter(|_| goes_on).map(|t| (*i, t))
            });
            let next = next.max_by(|a, b| a.1.total_cmp(&b.1));
            *open = next.is_some();
            if let Some((i, _)) = next {
                members.insert(if side == 0 { 0 } else { members.len() }, i);
                frame = straight(&members, frame, span).0;
                looked(pairs, ROUNDS * members.len() + near[end].len())?;
            }
        }
    }
    let spans: Vec<Span> = members.iter().map(|i| along(*i, &frame)).collect();
    let tight = spans.windows(2).filter_map(|w| linked(&w[0], &w[1]));
    Ok(Found {
        high: spans.iter().map(Span::high).fold(0.0, f64::max),
        tight: tight.fold(1.0, f64::min),
        frame,
        members,
    })
}

/// Do the pieces of this row read as writing, from one of its ends? Dashes, crosses and specks of a drawing stand in line
/// too: one sign has to be none of the shapes that a drawing has everywhere, and most have to be signs.
fn says_something(row: &Draft, reads: Reads) -> bool {
    let lines = row.lines;
    let head = Lines {
        top: -lines.base,
        base: -lines.top,
        ..lines
    };
    let ways = [(row.frame, lines), (row.frame.on_its_head(), head)];
    ways.iter().any(|(frame, lines)| {
        let signs = || row.members.iter().map(|i| reads(*i, frame, lines));
        let unknown = signs().filter(|c| *c == NONE).count();
        UNKNOWN * unknown < row.members.len() && signs().any(|c| c != NONE && !plain(c))
    })
}

/// Level, or on its side: what is nearer to this frame.
fn quarter(frame: &Frame) -> Frame {
    let [x, y] = frame.dir;
    if x.abs() > y.abs() { LEVEL } else { UPRIGHT }
}

/// Are these two signs of which one is a small letter with a tail (`Sp`)? It hangs below its row, and the two look as if
/// they stood aslant. Such a p can come out as a P, as only two signs say how high a capital is.
fn tail(which: &[usize], frame: &Frame, span: SpanOf, reads: Reads) -> bool {
    let level = Draft::along(which.to_vec(), quarter(frame), span);
    let says = |i: &usize| reads(*i, &level.frame, &level.lines);
    let all: Vec<char> = level.members.iter().map(says).collect();
    all.len() == 2 && !all.contains(&NONE) && all.iter().any(|c| "gjpqyP".contains(*c))
}

/// Takes the pieces of this row from where they stand today. `home`: in which draft each piece stands.
fn put(drafts: &mut Vec<Draft>, home: &[usize], row: Draft, span: SpanOf) {
    for piece in &row.members {
        let d = &mut drafts[home[*piece]];
        if d.members.contains(piece) {
            let all = d.members.iter().copied();
            let rest: Vec<usize> = all.filter(|i| !row.members.contains(i)).collect();
            let frame = if rest.len() > 1 { d.frame } else { LEVEL };
            *d = Draft::new(rest, frame, span);
        }
    }
    drafts.push(row);
}

/// Finds the rows that stand aslant among the pieces that stand in no level or upright row, or in one whose signs climb or
/// fall like stairs, and puts them in the place of what those pieces were.
pub fn aslant(
    count: usize,
    drafts: &mut Vec<Draft>,
    span: SpanOf,
    reads: Reads,
    pairs: &mut usize,
) -> Result<(), Refusal> {
    // How many have to stand in a row that takes a piece from where it stands today; none: it stays.
    let mut least: Vec<Option<usize>> = vec![None; count];
    let mut home = vec![0; count];
    for (at, d) in drafts.iter().enumerate() {
        let many = d.members.len();
        // By its nearest quarter: a small sign behind a level row, as a limit, can have tilted it.
        let quarter = quarter(&d.frame);
        let spans: Vec<Span> = d.members.iter().map(|i| span(&[*i], &quarter)).collect();
        let least_of = match !flush(&spans) {
            true => Some(2),
            // Two can stand level by chance, and what was found tilted already can be a part of a longer row.
            false => (many < 3 || d.frame != quarter).then_some(many + 1),
        };
        for i in &d.members {
            (least[*i], home[*i]) = (least_of, at);
        }
    }
    let boxes: Vec<Span> = (0..count).map(|i| span(&[i], &LEVEL)).collect();
    let mut order: Vec<usize> = (0..count).filter(|i| least[*i].is_some()).collect();
    order.sort_by(|a, b| boxes[*a].u0.total_cmp(&boxes[*b].u0));
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut seeds = Vec::new();
    for (k, a) in order.iter().enumerate() {
        for b in &order[k + 1..] {
            if boxes[*b].u0 > boxes[*a].u1 + GAP * LARGEST {
                break;
            }
            looked(pairs, 1)?;
            let size = |s: &Span| s.wide().max(s.high());
            let (size, gaps) = (
                size(&boxes[*a]).max(size(&boxes[*b])),
                boxes[*a].shared(&boxes[*b]),
            );
            if gaps.iter().all(|g| -g <= GAP * size) {
                looked(pairs, COST)?;
                near[*a].push(*b);
                near[*b].push(*a);
                seeds.extend(pair(*a, *b, &boxes, span).map(|frame| ([*a, *b], frame)));
            }
        }
    }
    let mut found: Vec<Found> = Vec::new();
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); count];
    for ([a, b], frame) in seeds {
        // Both stand in one row that was found already.
        if of[a].iter().any(|row| of[b].contains(row)) {
            continue;
        }
        let row = follow([a, b], frame, &near, span, pairs)?;
        row.members.iter().for_each(|i| of[*i].push(found.len()));
        found.push(row);
    }
    let mut order_of: Vec<usize> = (0..found.len()).collect();
    order_of.sort_by(|a, b| {
        let (a, b) = (&found[*a], &found[*b]);
        let long = b.members.len().cmp(&a.members.len());
        long.then(b.tight.total_cmp(&a.tight))
    });
    // The rows that have a piece near one of these.
    let beside = |which: &[usize]| -> Vec<usize> {
        let near = which.iter().flat_map(|i| &near[*i]);
        near.flat_map(|i| &of[*i]).copied().collect()
    };
    let mut taken = vec![false; count];
    let mut stands = vec![false; found.len()];
    for at in order_of {
        let row = &found[at];
        let fits = |i: &usize| !taken[*i] && least[*i].is_some_and(|n| n <= row.members.len());
        if !row.members.iter().all(fits) {
            continue;
        }
        // Two small pieces beside a row are marks of it: a plus with its bar looks like two signs from the side.
        let low = |o: &usize| row.high < SMALL * found[*o].high;
        if row.members.len() == 2 && beside(&row.members).iter().any(low) {
            continue;
        }
        let draft = Draft::along(row.members.clone(), row.frame, span);
        if !says_something(&draft, reads) || tail(&row.members, &row.frame, span, reads) {
            continue;
        }
        row.members.iter().for_each(|i| taken[*i] = true);
        stands[at] = true;
        put(drafts, &home, draft, span);
    }
    // And two pieces above each other, of which one lies flat, are one sign of the row beside them (±).
    for a in &order {
        for b in near[*a].iter().filter(|b| *b > a) {
            if taken[*a] || taken[*b] {
                continue;
            }
            let rows = beside(&[*a, *b]);
            let rows = rows.iter().filter(|o| stands[**o]).map(|o| &found[*o]);
            let one = rows.map(|o| (o.high, Draft::along(vec![*a, *b], o.frame, span)));
            let one = one.into_iter().find(|(high, d)| {
                let flat = d.spans.iter().any(|s| s.high() < FLAT * s.wide());
                flat && d.signs().len() == 1 && d.all().high() <= *high
            });
            if let Some((_, one)) = one {
                (taken[*a], taken[*b]) = (true, true);
                put(drafts, &home, one, span);
            }
        }
    }
    drafts.retain(|d| !d.members.is_empty());
    Ok(())
}

impl Judge {
    /// What one piece says by itself in a row with these lines.
    pub fn alone(&self, sheet: &Sheet, piece: usize, frame: &Frame, lines: &Lines) -> char {
        let seen = sheet.seen(&[piece], frame, lines);
        seen.map_or(NONE, |(input, _)| self.sign(&input).letter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Boxes of a level row, `[left, top, right, bottom]`, turned against the clock, as drafts of one piece each.
    fn rows(boxes: &[[f64; 4]], degrees: f64, says: char) -> Vec<Draft> {
        let page = LEVEL.turn(-degrees);
        let corners = |[l, t, r, b]: [f64; 4]| [[l, t], [r, t], [r, b], [l, b]].map(|p| page.of(p));
        let all: Vec<_> = boxes.iter().map(|b| corners(*b)).collect();
        let span = |which: &[usize], frame: &Frame| {
            let points = which.iter().flat_map(|i| &all[*i]);
            points.fold(Span::NOTHING, |a, p| a.with(frame.of(*p), 0.0))
        };
        let one = |i: usize| Draft::new(vec![i], LEVEL, &span);
        let mut drafts: Vec<Draft> = (0..boxes.len()).map(one).collect();
        aslant(boxes.len(), &mut drafts, &span, &|_, _, _| says, &mut 0).unwrap();
        drafts
    }

    const NUMBER: [[f64; 4]; 5] = [
        [0.0, 0.0, 6.0, 10.0],
        [8.0, 0.0, 14.0, 10.0],
        [15.5, 8.8, 16.7, 10.0],
        [18.2, 0.0, 24.2, 10.0],
        [26.0, 0.0, 28.0, 10.0],
    ];

    #[test]
    fn a_row_is_found_at_any_angle_over_its_point() {
        for degrees in [17.0, 30.0, 44.0, 61.5, 112.0, -38.0] {
            let found = rows(&NUMBER, degrees, '4');
            let row = found.last().unwrap();
            assert_eq!(row.members, [0, 1, 3, 4], "at {degrees}");
            assert!((row.frame.turned() - degrees).abs() < 0.1, "at {degrees}");
            assert!((row.lines.cap() - 10.0).abs() < 0.1, "at {degrees}");
            assert_eq!(found.len(), 2, "the point waits for its row");
        }
    }

    #[test]
    fn dashes_in_line_are_no_row() {
        assert_eq!(rows(&NUMBER, 30.0, '/').len(), 5);
        assert_eq!(rows(&NUMBER, 30.0, NONE).len(), 5);
    }

    #[test]
    fn a_plus_and_its_bar_are_one_sign_of_the_row_beside_them() {
        let sign = [[30.0, 2.5, 35.0, 7.5], [30.0, 8.8, 35.0, 10.0]];
        let found = rows(&[&NUMBER[..], &sign].concat(), 30.0, '4');
        let sign = found.iter().find(|d| d.members.contains(&5)).unwrap();
        assert_eq!((sign.members.len(), sign.signs().len()), (2, 1));
        assert!((sign.frame.turned() - 30.0).abs() < 0.1);
    }

    #[test]
    fn a_hand_may_miss_its_line_a_little_and_stairs_are_no_line() {
        let span = |u0: f64, v0: f64| Span {
            u0,
            u1: u0 + 6.0,
            v0,
            v1: v0 + 10.0,
        };
        assert!(flush(&[span(0.0, 0.0), span(8.0, 1.0), span(16.0, 0.5)]));
        assert!(!flush(&[span(0.0, 0.0), span(8.0, 3.0), span(16.0, 6.0)]));
        assert!(!flush(&[span(0.0, 0.0), span(8.0, 3.0)]));
    }
}
