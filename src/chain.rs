//! From two signs that show a direction to the whole row in it: it is followed to both of its ends.
//! Provenance: original code.

use crate::frame::{Frame, Span};
use crate::ink::Refusal;
use crate::rows::{MOST_PAIRS, SpanOf, linked};
use crate::slope::{ROUNDS, straight};

/// Two pieces, and the direction that they show.
pub type Seed = ([usize; 2], Frame);

/// A row that goes on from a pair.
pub struct Found {
    pub frame: Frame,
    /// In the order of reading.
    pub members: Vec<usize>,
    /// How high its highest sign is.
    pub high: f64,
    /// How little room is between its signs, from 0 to 1.
    pub tight: f64,
}

/// So many more pairs were looked at, or what costs as much.
pub fn looked(pairs: &mut usize, more: usize) -> Result<(), Refusal> {
    *pairs += more;
    match *pairs > MOST_PAIRS {
        true => Err(Refusal::TooMuch),
        false => Ok(()),
    }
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

/// The rows that go on from these pairs, and for each piece in which of them it stands.
pub fn chains(
    seeds: Vec<Seed>,
    near: &[Vec<usize>],
    span: SpanOf,
    pairs: &mut usize,
) -> Result<(Vec<Found>, Vec<Vec<usize>>), Refusal> {
    let mut found: Vec<Found> = Vec::new();
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); near.len()];
    for ([a, b], frame) in seeds {
        // Both stand in one row that was found already.
        if of[a].iter().any(|row| of[b].contains(row)) {
            continue;
        }
        let row = follow([a, b], frame, near, span, pairs)?;
        row.members.iter().for_each(|i| of[*i].push(found.len()));
        found.push(row);
    }
    Ok((found, of))
}
