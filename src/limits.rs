//! The limits of a size: digits that are clearly lower than those of the number before them, with a gap between the two, are
//! no part of that number. They are a row of their own, which is read by its own height: a 4 with a lower limit of 0 is
//! not 40, and that 0 is no small o. One ring alone at the head of a number is no limit: it is the sign of its degrees.
//! Provenance: original code. The bounds are measured on our own values and sheets.

use crate::alike::doubtful;
use crate::aslant::agree;
use crate::draft::Draft;
use crate::form::{bar, digit_like, letter, plain_digit, ring};
use crate::frame::{Frame, LEVEL, Lines, Span};
use crate::ink::Refusal;
use crate::judge::Sign;
use crate::net::NONE;
use crate::read::{Found, Reader};
use crate::rows::{LIKE, Row, SpanOf, count_pair};
use crate::sheet::Sheet;
use crate::signs::digit_for;

/// A limit is at most this part of the height of its size, and at least the other one. Digits by one hand differ by less.
pub const LOWER: f64 = 0.82;
pub const LEAST: f64 = 0.4;
/// The gap between a size and its limit, in heights of the size. In the widest one a sign of the limit has room.
pub const GAP: [f64; 2] = [0.25, 1.3];
/// So far from its size all of a limit lies, in heights of the size.
pub const REACH: f64 = 4.0;
/// So far below the foot of its size the sign of a lower limit can stand.
pub const BELOW: f64 = 0.5;
/// A limit tilts the row of its size by fewer degrees than this.
const TILT: f64 = 15.0;
/// A ring hangs at the head of a number when its middle lies less than this part of the number's height below that head.
const HEAD: f64 = 0.4;

/// What a piece says when it is read by itself in a row with these lines: `Judge::says`.
pub type Reads<'a> = &'a dyn Fn(usize, &Frame, &Lines) -> char;

/// These signs are a limit: digits, with a sign before them. Bars alone are lines of the drawing.
fn is_limit(d: &Draft, reads: Reads) -> bool {
    let says = |i: &usize| reads(*i, &d.frame, &d.lines);
    let all: Vec<char> = d.members.iter().map(says).collect();
    all.iter().all(|c| digit_like(*c) || "+±".contains(*c))
        && all.iter().any(|c| digit_like(*c) && !bar(*c))
}

/// A size ends in a digit, and is more than bars. One ring or bar behind a letter is none: the number behind `NO` is no limit.
fn is_size(d: &Draft, reads: Reads) -> bool {
    let says = |i: &usize| reads(*i, &d.frame, &d.lines);
    let all: Vec<char> = d.members.iter().map(says).collect();
    let digits = all.iter().rev().take_while(|c| digit_like(**c)).count();
    let number = digits > 1 || all.last().is_some_and(|c| plain_digit(*c));
    digits > 0
        && (number || !all.iter().any(|c| letter(*c)))
        && all.iter().any(|c| *c != NONE && !bar(*c))
}

/// `limit` stands behind `last`, the last sign of a size, and is clearly lower. Both are boxes in the frame of the size.
fn behind(last: &Span, limit: &Span) -> bool {
    let high = last.high();
    let [along, down] = last.shared(limit);
    lower(last, limit)
        && limit.u0 > last.u0
        && (GAP[0] * high..=GAP[1] * high).contains(&-along)
        && down > 0.0
}

pub fn lower(last: &Span, limit: &Span) -> bool {
    (LEAST * last.high()..=LOWER * last.high()).contains(&limit.high())
}

/// A row that goes on from a size into its limit, as two rows. A limit at the foot of its size tilts the row by a few
/// degrees: the two are read the way in which the row was read before.
fn in_two(d: &Draft, span: SpanOf, reads: Reads) -> Option<[Draft; 2]> {
    let limit = |i: &usize| {
        let (last, rest) = (&d.spans[i - 1], &d.spans[*i..]);
        behind(last, &rest[0]) && rest.iter().all(|s| lower(last, s))
    };
    let cut = (1..d.spans.len()).find(limit)?;
    let tilt = (d.frame.turned() - d.base.turned()).abs();
    let frame = if tilt < TILT { d.base } else { d.frame };
    let (size, limit) = d.members.split_at(cut);
    let [size, limit] = [size, limit].map(|some| {
        let own = Draft::new(some.to_vec(), frame, span);
        Draft {
            aslant: d.aslant,
            agree: d.aslant && agree(&own),
            ..own
        }
    });
    (is_size(&size, reads) && is_limit(&limit, reads)).then_some([size, limit])
}

/// The digits that stand loose behind a size, as rows. Two limits above each other are loose: each digit has a neighbour
/// beside it and one below it. `loose`: pieces with their boxes, from the left.
fn gathered(size: &Draft, loose: &[usize], span: SpanOf, reads: Reads) -> Vec<Draft> {
    let Some(last) = size.spans.last() else {
        return Vec::new();
    };
    let of = |piece: &usize| (*piece, span(&[*piece], &size.frame));
    let mut near: Vec<(usize, Span)> = loose.iter().map(of).collect();
    near.retain(|(_, s)| lower(last, s) && s.u0 > last.u1);
    near.sort_by(|a, b| a.1.u0.total_cmp(&b.1.u0));
    let mut rows: Vec<Vec<(usize, Span)>> = Vec::new();
    for (piece, own) in near {
        let goes_on = |row: &&mut Vec<(usize, Span)>| {
            row.last().is_some_and(|(_, s)| {
                let ([along, down], high) = (s.shared(&own), s.high().max(own.high()));
                down >= 0.5 * high && -along <= 0.9 * high
            })
        };
        match rows.iter_mut().find(goes_on) {
            Some(row) => row.push((piece, own)),
            None if behind(last, &own) => rows.push(vec![(piece, own)]),
            None => {}
        }
    }
    let rows = rows.into_iter().map(|row| {
        let members = row.into_iter().map(|(piece, _)| piece).collect();
        Draft::new(members, size.frame, span)
    });
    rows.filter(|d| is_limit(d, reads)).collect()
}

/// The middle of this sign lies at the head of the number whose sign `last` is, or above it.
pub fn is_high(last: &Span, sign: &Span) -> bool {
    (sign.v0 + sign.v1) / 2.0 - last.v0 < HEAD * last.high()
}

/// This sign hangs at the head of the number, as the sign of a degree does, and is as high as a limit can be.
fn hangs(last: &Span, sign: &Span) -> bool {
    lower(last, sign) && is_high(last, sign)
}

/// One ring at the head of the number, with no small sign below it. What stands below can be a bar, or begin far behind,
/// where its own sign is not put to it yet. `settled` says whether the choice is sure.
fn degree(last: &Span, one: &Draft, own: &Span, small: &[Span], reads: Reads) -> bool {
    let [piece] = one.members.as_slice() else {
        return false;
    };
    let below = |o: &Span| {
        let down = own.shared(o)[1];
        o.v0 > own.v0 && down <= 0.1 * own.high() && o.v0 < last.v1 + BELOW * last.high()
    };
    hangs(last, own) && ring(reads(*piece, &one.frame, &one.lines)) && !small.iter().any(below)
}

/// Parts each row in which a limit follows its size, and names for each limit its size.
pub fn apart(
    drafts: &mut Vec<Draft>,
    span: SpanOf,
    reads: Reads,
    pairs: &mut usize,
) -> Result<(), Refusal> {
    let mut parted: Vec<Option<usize>> = vec![None; drafts.len()];
    for (at, part) in parted.iter_mut().enumerate() {
        if let Some([size, limit]) = in_two(&drafts[at], span, reads) {
            drafts[at] = size;
            *part = Some(drafts.len());
            drafts.push(limit);
        }
    }
    // From the left, so that only what begins near a size is looked at.
    let boxes: Vec<Span> = drafts.iter().map(|d| span(&d.members, &LEVEL)).collect();
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|a, b| boxes[*a].u0.total_cmp(&boxes[*b].u0));
    for at in 0..boxes.len() {
        let size = &drafts[at];
        let (Some(last), Some(first)) = (size.spans.last().copied(), size.members.first().copied())
        else {
            continue;
        };
        let (here, reach) = (&boxes[at], REACH * last.high());
        let (mut rows, mut loose, mut beside) = (Vec::new(), Vec::new(), Vec::new());
        let from = order.partition_point(|i| boxes[*i].u0 < here.u0 - reach);
        let near = order[from..].iter().copied();
        for i in near.take_while(|i| boxes[*i].u0 <= here.u1 + reach) {
            count_pair(pairs)?;
            let d = &drafts[i];
            if i == at || -here.shared(&boxes[i])[1] > reach {
                continue;
            }
            beside.push(i);
            let across = (d.frame.turned() - size.frame.turned()).abs() > TILT;
            match d.members.len() {
                1 => loose.extend(&d.members),
                2 if across => loose.extend(&d.members),
                _ if !across && behind(&last, &span(&d.members, &size.frame)) => rows.push(i),
                _ => {}
            }
        }
        if rows.is_empty() && loose.is_empty() || !is_size(size, reads) {
            continue;
        }
        rows.retain(|i| is_limit(&drafts[*i], reads));
        let mut new = gathered(size, &loose, span, reads);
        for d in new.iter_mut() {
            // Each by its own signs: that those of the size agree says nothing of its limit.
            (d.aslant, d.agree) = (size.aslant, size.aslant && agree(d));
        }
        for piece in new.iter().flat_map(|d| &d.members) {
            drafts.iter_mut().for_each(|d| d.take_out(*piece));
        }
        let new_from = drafts.len();
        rows.extend(new_from..drafts.len() + new.len());
        drafts.extend(new);
        // A ring that was parted from this size can be its degree sign, also where the gap is a hair too narrow level.
        let own = parted.get(at).copied().flatten();
        let own = own.filter(|i| !rows.contains(i) && !drafts[*i].members.is_empty());
        let frame = drafts[at].frame;
        let small = |i: usize| {
            let spans = drafts[i].members.iter().map(|p| span(&[*p], &frame));
            let spans: Vec<Span> = spans.collect();
            let low = spans.iter().all(|s| s.high() <= LOWER * last.high());
            let behind = low && spans.iter().all(|s| s.u0 > last.u1);
            if behind { spans } else { Vec::new() }
        };
        let mut degrees = Vec::new();
        for i in rows.iter().copied().chain(own) {
            let (one, own) = (&drafts[i], span(&drafts[i].members, &frame));
            if degree(&last, one, &own, &[], reads) {
                let all = beside.iter().copied().chain(new_from..drafts.len());
                let all: Vec<Span> = all.flat_map(small).collect();
                degrees.extend(degree(&last, one, &own, &all, reads).then_some((i, own)));
            }
        }
        for (i, own) in degrees {
            rows.retain(|row| *row != i);
            for piece in drafts[i].members.clone() {
                drafts[i].take_out(piece);
                drafts[at].put_in(piece, own);
            }
        }
        drafts[at].paired |= !rows.is_empty();
        for limit in rows {
            (drafts[limit].limit, drafts[limit].paired) = (Some(first), true);
        }
    }
    drafts.retain(|d| !d.members.is_empty());
    Ok(())
}

/// In a limit a ring is a zero and a bar is a one. What the shape did not say is not sure.
pub fn as_limit(signs: &mut [Sign]) {
    for sign in signs.iter_mut() {
        let (c, open) = (sign.letter, sign.open);
        let Some(digit) = digit_for(c).or(Some(c).filter(|c| "01".contains(*c) && open)) else {
            continue;
        };
        sign.take(digit);
        doubtful(sign, if digit == '0' { 'O' } else { 'I' });
    }
}

/// A ring that was put to the head of a number is the sign of its degrees. Where its shape says a digit, or where it is as
/// high as a limit can be, it is not sure, and the other one is its candidate.
pub fn at_head(signs: &mut [Sign], row: &Row) {
    for i in 1..signs.len() {
        let (before, own) = (&row.spans[i - 1], &row.spans[i]);
        let put = row.signs[i].iter().any(|piece| row.guests.contains(piece));
        if !put || !digit_like(signs[i - 1].letter) || !hangs(before, own) {
            continue;
        }
        if ring(signs[i].letter) {
            doubtful(&mut signs[i], '°');
        } else if signs[i].letter == '°' && own.high() >= LIKE * before.high() {
            doubtful(&mut signs[i], '0');
        }
    }
}

/// For each text that is a limit: which text is its size.
pub fn sizes(texts: &[Found]) -> Vec<Option<usize>> {
    let of = |piece: usize| texts.iter().position(|t| t.pieces.contains(&piece));
    texts.iter().map(|t| t.limit.and_then(of)).collect()
}

impl Reader {
    pub(crate) fn says(&self, sheet: &Sheet, piece: usize, frame: &Frame, lines: &Lines) -> char {
        let seen = sheet.seen(&[piece], frame, lines);
        seen.map_or(NONE, |(input, _)| self.judge.says(&input))
    }
}
