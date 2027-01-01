//! What is doubtful beside a row that stands aslant: signs and marks that can belong to it or to the row next to it, as those
//! of a limit beside a size. Nothing is moved here; the texts get their doubt.
//! Provenance: original code.

use crate::aslant::ALIKE;
use crate::draft::Draft;
use crate::frame::{Lines, Span};
use crate::ink::Refusal;
use crate::judge::Sign;
use crate::rows::{GAP, Row, SpanOf, count_pairs};

/// What is left beside a row can be of it when its middle stands at most so far out of its lines, in heights of a capital.
const OUT: f64 = 0.4;
/// And beside its ends at most so far away: a limit stands farther from its size than one sign from the next.
const AWAY: f64 = 1.5;
/// The digits of one number miss the lines of their row by at most this part of a capital.
const OFF: f64 = 0.1;

/// Are these two a size and its limit, or two limits of one size (`limits`)? Then it is known which digits
/// belong to which, and only a small mark that was put to one of them can be of the other.
fn of_one(a: &Draft, b: &Draft) -> bool {
    let of = |a: &Draft, b: &Draft| a.limit.is_some_and(|i| b.members.contains(&i));
    of(a, b) || of(b, a) || a.limit.is_some() && a.limit == b.limit
}

/// Beside a row that was found aslant, when all pieces stand in their rows: a sign or a mark that is left there can belong to
/// it, and one of another such row that is as high as its own can have been taken from it. Then none of the two is sure, nor
/// what is left beside the one that was left.
pub fn torn(drafts: &mut [Draft], span: SpanOf, pairs: &mut usize) -> Result<(), Refusal> {
    let mut from: Vec<usize> = (0..drafts.len()).filter(|i| drafts[*i].aslant).collect();
    while let Some(at) = from.pop() {
        let row = &drafts[at];
        let (own, cap, aslant) = (row.all(), row.high(), row.aslant);
        let band = row.lines.top - OUT * cap..row.lines.base + OUT * cap;
        let mut all = Vec::new();
        for (other, d) in drafts.iter().enumerate().filter(|(o, _)| *o != at) {
            let known = of_one(row, d);
            count_pairs(pairs, d.members.len())?;
            for (i, s) in d.members.iter().map(|i| (i, span(&[*i], &row.frame))) {
                let [along, down] = own.shared(&s);
                let high = cap.max(s.high());
                let (room, next) = (AWAY * high, GAP * high);
                let goes_on = -along <= next && band.contains(&((s.v0 + s.v1) / 2.0));
                // A point of this row that was put to the other one.
                let lent = d.guests.contains(i) && along > 0.0;
                let lent = lent && (row.lines.top..row.lines.base).contains(&((s.v0 + s.v1) / 2.0));
                // And a sign that stands at its end, as the minus of a limit, and was put to the other one.
                let signed = d.guests.contains(i) && goes_on;
                let as_high = (ALIKE * cap..=cap / ALIKE).contains(&s.high());
                if known {
                    all.extend(
                        (lent || signed && row.limit.is_some() && d.limit.is_none())
                            .then_some([at, other])
                            .into_iter()
                            .flatten(),
                    );
                } else if d.aslant
                    && aslant
                    && (lent || signed || goes_on && as_high && down > cap / 2.0)
                {
                    all.extend([at, other]);
                } else if !d.aslant && -along <= room && -down <= room {
                    all.push(other);
                    all.extend(goes_on.then_some(at));
                }
            }
        }
        for i in all {
            if !drafts[i].torn && !drafts[i].aslant {
                from.push(i);
            }
            drafts[i].torn = true;
        }
    }
    Ok(())
}

/// Is a digit of this row, which was found aslant, not on both of its lines? It can be one of a limit beside it.
pub fn off_its_lines(row: &Row, signs: &[Sign]) -> bool {
    let (Lines { top, base, .. }, most) = (row.lines, OFF * row.lines.cap());
    let off = |s: &Span| (s.v0 - top).abs().max((s.v1 - base).abs()) > most;
    let mut signs = signs.iter().zip(&row.spans);
    row.aslant && signs.any(|(s, span)| s.letter.is_ascii_digit() && off(span))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{Frame, LEVEL};

    /// Level boxes do for it: what counts is only which rows were found aslant. Each row: its boxes, whether it was found
    /// aslant, the limit of which piece it is, and its guests.
    type Given<'a> = (&'a [usize], bool, Option<usize>, &'a [usize]);

    fn told(boxes: &[[f64; 4]], rows: &[Given]) -> Vec<bool> {
        let span = |which: &[usize], frame: &Frame| {
            let corners = |i: &usize| {
                let [l, t, r, b] = boxes[*i];
                [[l, t], [r, b]]
            };
            let points = which.iter().flat_map(corners);
            points.fold(Span::NOTHING, |a, p| a.with(frame.of(p), 0.0))
        };
        let draft = |(which, aslant, limit, guests): &Given| Draft {
            aslant: *aslant,
            limit: *limit,
            guests: guests.to_vec(),
            ..Draft::along(which.to_vec(), LEVEL, &span)
        };
        let mut drafts: Vec<Draft> = rows.iter().map(draft).collect();
        torn(&mut drafts, &span, &mut 0).unwrap();
        drafts.iter().map(|d| d.torn).collect()
    }

    fn marked(boxes: &[[f64; 4]], rows: &[(&[usize], bool)]) -> Vec<bool> {
        let given: Vec<Given> = rows.iter().map(|(w, a)| (*w, *a, None, &[][..])).collect();
        told(boxes, &given)
    }

    const SIGNS: [[f64; 4]; 4] = [
        [0.0, 0.0, 6.0, 10.0],
        [8.0, 0.0, 14.0, 10.0],
        [16.0, 0.0, 22.0, 10.0],
        [60.0, 0.0, 66.0, 10.0],
    ];

    #[test]
    fn a_sign_left_at_the_end_of_a_row_aslant_makes_both_doubtful() {
        let rows: [(&[usize], bool); 3] = [(&[0, 1], true), (&[2], false), (&[3], false)];
        assert_eq!(marked(&SIGNS, &rows), [true, true, false]);
        let level: [(&[usize], bool); 2] = [(&[0, 1], false), (&[2], false)];
        assert_eq!(marked(&SIGNS, &level), [false; 2], "a level sheet has none");
    }

    #[test]
    fn a_limit_beside_its_size_is_no_part_of_it() {
        let signs = [
            &SIGNS[..2],
            &[[16.0, -5.0, 20.0, 2.0], [22.0, -5.0, 26.0, 2.0]],
        ]
        .concat();
        let rows: [(&[usize], bool); 2] = [(&[0, 1], true), (&[2, 3], true)];
        assert_eq!(marked(&signs, &rows), [false; 2]);
        let rows: [(&[usize], bool); 2] = [(&[0], false), (&[2, 3], true)];
        assert_eq!(
            marked(&signs, &rows),
            [true, false],
            "a sign left beside it"
        );
        let rows: [(&[usize], bool); 2] = [(&[1], false), (&[2, 3], true)];
        assert!(marked(&signs, &rows)[0], "half of a size that was cut");
    }

    #[test]
    fn a_size_and_its_known_limit_are_apart_but_for_a_point_between_them() {
        let pair = |limit, guests| {
            let rows: [Given; 2] = [(&[0, 2], true, None, &[]), (&[1], true, limit, guests)];
            told(&SIGNS, &rows)
        };
        assert_eq!(pair(None, &[]), [true; 2], "nobody says what they are");
        assert_eq!(pair(Some(0), &[]), [false; 2]);
        assert_eq!(pair(Some(0), &[1]), [true; 2], "a point of the size");
        let limit: [Given; 2] = [(&[0, 1], true, None, &[1]), (&[2], true, Some(0), &[])];
        assert_eq!(told(&SIGNS, &limit), [true; 2], "the plus of the limit");
    }
}
