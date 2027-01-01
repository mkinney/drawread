//! Rows that stand aslant. Two signs of one row show its direction by themselves (`slope`). From such a pair the row is
//! followed to both of its ends, and all that `rows` asks of a level row (like height, little room between two signs) is
//! asked along and across this direction.
//! Provenance: original code.

use crate::chain::{Seed, chains, looked};
use crate::draft::Draft;
use crate::frame::{Frame, LEVEL, Lines, Span};
use crate::ink::Refusal;
use crate::judge::Judge;
use crate::net::NONE;
use crate::pieces::LARGEST;
use crate::rows::{FLAT, GAP, SpanOf};
use crate::sheet::Sheet;
use crate::signs::plain;
use crate::slope::{STEEP, flush, on_lines, pair, quarter};

/// Two pieces that are lower than this part of the signs of a row beside them are no row of their own.
const SMALL: f64 = 0.7;
/// Of two signs that are a row by themselves the lower one has at least this part of the height of the other.
pub const ALIKE: f64 = 0.9;
/// The signs of a row that was written aslant miss its lines by at most this part of a capital. Level ones miss them by more.
const EXACT: f64 = 0.06;
/// Fewer than one of so many signs of a row may be no sign at all.
const UNKNOWN: usize = 3;
/// To find the direction of a pair costs as much as so many looks at a pair.
const COST: usize = 50;

/// What one piece says by itself in a row with these lines.
pub type Reads<'a> = &'a dyn Fn(usize, &Frame, &Lines) -> char;

/// Do all signs of this row stand on both of its lines?
fn exact(row: &Draft) -> bool {
    let Lines { top, base, .. } = row.lines;
    let off = |s: &Span| (s.v0 - top).abs().max((s.v1 - base).abs());
    row.spans.iter().all(|s| off(s) <= EXACT * row.high())
}

/// Are all signs of this row of one height?
fn alike(row: &Draft) -> bool {
    let highs = || row.spans.iter().map(Span::high);
    highs().fold(f64::MAX, f64::min) >= ALIKE * highs().fold(0.0, f64::max)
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

/// Are these two signs of which one is a small letter with a tail (`Sp`)? It hangs below its row, and the two look as if
/// they stood aslant. Such a p can come out as a P, as only two signs say how high a capital is.
fn tail(which: &[usize], frame: &Frame, span: SpanOf, reads: Reads) -> bool {
    let level = Draft::along(which.to_vec(), quarter(frame), span);
    let says = |i: &usize| reads(*i, &level.frame, &level.lines);
    let all: Vec<char> = level.members.iter().map(says).collect();
    all.len() == 2 && !all.contains(&NONE) && all.iter().any(|c| "gjpqyP".contains(*c))
}

/// Would a sign of the rows that these pieces stand in today be left in the middle of the new row? Then it is not the
/// row that is written there: one sign of another size (`.750` with a large 7) is not taken out of its number. A small one is a mark, and comes later.
fn leaves_a_gap(row: &Draft, drafts: &[Draft], home: &[usize], span: SpanOf) -> bool {
    let all = row.all();
    let today = row.members.iter().flat_map(|i| &drafts[home[*i]].members);
    let mut left = today.filter(|i| !row.members.contains(i));
    left.any(|i| {
        let own = span(&[*i], &row.frame);
        let (along, down) = ((own.u0 + own.u1) / 2.0, own.shared(&all)[1]);
        let high = own.high() >= SMALL * row.high();
        high && (all.u0..all.u1).contains(&along) && down > own.high() / 2.0
    })
}

/// Takes the pieces of this row from where they stand today. `home`: in which draft each piece stands.
fn put(drafts: &mut Vec<Draft>, home: &[usize], row: Draft, span: SpanOf) {
    for piece in &row.members {
        let d = &mut drafts[home[*piece]];
        if d.members.contains(piece) {
            let all = d.members.iter().copied();
            let rest: Vec<usize> = all.filter(|i| !row.members.contains(i)).collect();
            let frame = if rest.len() > 1 { d.frame } else { LEVEL };
            let torn = d.torn;
            *d = Draft {
                torn,
                ..Draft::new(rest, frame, span)
            };
        }
    }
    drafts.push(Draft {
        aslant: true,
        ..row
    });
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
    // What stands in a row of two signs that is level or on its side is not taken.
    let mut firm = vec![false; count];
    for a in &order {
        for b in near[*a].iter().filter(|b| *b > a) {
            looked(pairs, 1)?;
            if on_lines(*a, *b, span) {
                (firm[*a], firm[*b]) = (true, true);
            }
        }
    }
    // Nor are the signs that stand in one row with such two today.
    for d in drafts.iter() {
        if d.members.iter().any(|i| firm[*i]) {
            d.members.iter().for_each(|i| firm[*i] = true);
        }
    }
    // But where it can be a part of a longer row aslant, nothing of the two is sure.
    let (of_firm, seeds): (Vec<Seed>, Vec<Seed>) =
        (seeds.into_iter()).partition(|(two, _)| two.iter().any(|i| firm[*i]));
    for row in chains(of_firm, &near, span, pairs)?.0 {
        let draft = Draft::along(row.members, row.frame, span);
        // In one row with each other they stand today too, and that row found its direction by all of its signs. Two
        // count when each of them would be a text by itself.
        let other = draft
            .members
            .iter()
            .any(|i| home[*i] != home[draft.members[0]]);
        let lone = |i: &usize| drafts[home[*i]].members.len() == 1;
        let [x, y] = draft.frame.dir.map(f64::abs);
        let leans = x.min(y) > STEEP * x.max(y);
        let enough = draft.members.len() > 2 || leans && draft.members.iter().all(lone);
        let good = other && enough && exact(&draft);
        let good = good && says_something(&draft, reads);
        if good && !leaves_a_gap(&draft, drafts, &home, span) {
            for i in &draft.members {
                drafts[home[*i]].torn = true;
            }
        }
    }
    near.iter_mut().for_each(|n| n.retain(|i| !firm[*i]));
    let (found, of) = chains(seeds, &near, span, pairs)?;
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
        // Nothing but their height says that two signs alone are of one row: a limit beside a digit is lower.
        // The bar of a Ø stands out of its row.
        let barred = |i: &usize| reads(*i, &draft.frame, &draft.lines) == 'Ø';
        if row.members.len() == 2 && !alike(&draft) && !row.members.iter().any(barred) {
            continue;
        }
        if leaves_a_gap(&draft, drafts, &home, span)
            || !says_something(&draft, reads)
            || tail(&row.members, &row.frame, span, reads)
        {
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

    /// A size of two signs with a limit of one, which stands a little higher.
    const SIZE: [[f64; 4]; 3] = [
        [0.0, 0.0, 6.0, 10.0],
        [8.0, 0.0, 14.0, 10.0],
        [17.0, -3.0, 22.0, 5.0],
    ];

    #[test]
    fn two_level_signs_are_not_taken_by_a_row_with_their_limit() {
        for degrees in [0.0, 90.0] {
            let found = rows(&SIZE, degrees, '4');
            assert!(found.iter().all(|d| !d.aslant && !d.torn), "at {degrees}");
        }
        let found = rows(&SIZE, 45.0, '4');
        let size = found.iter().find(|d| d.members.contains(&0)).unwrap();
        assert!(
            size.aslant && size.members.contains(&1),
            "aslant they are a row"
        );
    }

    #[test]
    fn a_sign_of_another_size_is_not_taken_out_of_its_row() {
        let span = |which: &[usize], frame: &Frame| {
            let corners = |i: &usize| {
                let [l, t, r, b] = NUMBER[*i];
                [[l, t], [r, t], [r, b], [l, b]]
            };
            let points = which.iter().flat_map(corners);
            points.fold(Span::NOTHING, |a, p| a.with(frame.of(p), 0.0))
        };
        let today = [Draft::along(vec![0, 1, 3], LEVEL, &span)];
        let row = |which: &[usize]| Draft::along(which.to_vec(), LEVEL, &span);
        let gap = |which: &[usize]| leaves_a_gap(&row(which), &today, &[0; 5], &span);
        assert!(gap(&[0, 3]), "the sign between them stays behind");
        assert!(!gap(&[0, 1]), "one at the end can be another row");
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
}
